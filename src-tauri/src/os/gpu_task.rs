//! Two Windows tasks, "NVIDIA off" and "NVIDIA on", so that Windows does not ask for permission each
//! time. Each can only start this program, from Program Files, with that one argument. The installer
//! makes them, and only the user who installed the app may start them. Nobody but an admin can
//! change them. Without them Windows asks as before.

use super::{nvidia_power, system};
use std::{
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_FILE_NOT_FOUND, HANDLE, HLOCAL, LocalFree},
        Security::{
            Authorization::ConvertSidToStringSidW, GetTokenInformation, TOKEN_QUERY, TOKEN_USER,
            TokenUser,
        },
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
                CoTaskMemFree, CoUninitialize,
            },
            TaskScheduler::{
                IExecAction, IRegisteredTask, ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE,
                TASK_LOGON_INTERACTIVE_TOKEN, TASK_STATE_READY, TASK_STATE_RUNNING, TaskScheduler,
            },
            Threading::{GetCurrentProcess, OpenProcessToken},
            Variant::VARIANT,
        },
        UI::Shell::{FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, SHGetKnownFolderPath},
    },
    core::{BSTR, Interface, PWSTR},
};

pub const ARGUMENT: &str = "--tasks";
/// As long as Windows is given when it asks for permission.
const TIME_LIMIT: Duration = Duration::from_secs(60);
/// A task that has not begun by then will not.
const STARTS_WITHIN: Duration = Duration::from_secs(5);

fn name(on: bool) -> BSTR {
    BSTR::from(if on { "Control Center NVIDIA on" } else { "Control Center NVIDIA off" })
}

/// Makes or removes both. Needs admin rights. Answers with the exit code.
pub fn helper(make: bool) -> i32 {
    let result = with_folder(move |folder| {
        let mut present = [false; 2];
        for (index, on) in [false, true].into_iter().enumerate() {
            // Never replace or remove another task that happens to have the same name.
            // SAFETY: plain COM calls with values that outlive them.
            match unsafe { folder.GetTask(&name(on)) } {
                Ok(_) => {
                    find(folder, on)?;
                    present[index] = true;
                }
                Err(error) if error.code() == ERROR_FILE_NOT_FOUND.to_hresult() => {}
                Err(error) => return Err(text(error)),
            }
        }
        for (index, on) in [false, true].into_iter().enumerate() {
            if make {
                create(folder, on)?;
            } else if present[index] {
                // SAFETY: both task names were checked above.
                unsafe { folder.DeleteTask(&name(on), 0) }.map_err(text)?;
            }
        }
        Ok(())
    });
    i32::from(result.is_err())
}

/// True when this very program can switch without a question.
pub fn is_ready() -> bool {
    with_folder(|folder| find(folder, false).and(find(folder, true)).map(drop)).is_ok()
}

/// The exit code of the switch. `None` when it did not run, so that another way can be tried.
pub fn run(on: bool) -> Option<u32> {
    with_folder(move |folder| start(&find(folder, on)?)).ok()
}

/// Runs on a thread of its own, because COM has to be set up for each thread.
fn with_folder<T: Send + 'static>(
    work: impl FnOnce(&ITaskFolder) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let thread = thread::spawn(move || {
        // SAFETY: closed again below, after everything that uses it is gone.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok().map_err(text)?;
        let result = root().map_err(text).and_then(|folder| work(&folder));
        // SAFETY: matches the call above.
        unsafe { CoUninitialize() };
        result
    });
    thread.join().unwrap_or_else(|_| Err("the task thread ended".into()))
}

fn root() -> windows::core::Result<ITaskFolder> {
    let none = VARIANT::default();
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&none, &none, &none, &none)?;
        service.GetFolder(&BSTR::from("\\"))
    }
}

fn create(folder: &ITaskFolder, on: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // Anywhere else a program without admin rights could put itself in this one's place.
    if !system::is_this_laptop() || !exe.starts_with(program_files()?) {
        return Err("only for this laptop, and only from Program Files".into());
    }
    let user = user_sid()?;
    // Full access for admins and Windows; the user may look at it and start it.
    let rights = format!("D:P(A;;FA;;;BA)(A;;FA;;;SY)(A;;GRGX;;;{user})");
    let none = VARIANT::default();
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        folder.RegisterTask(
            &name(on),
            &BSTR::from(definition(&exe.display().to_string(), &user, on)),
            TASK_CREATE_OR_UPDATE.0,
            &none,
            &none,
            TASK_LOGON_INTERACTIVE_TOKEN,
            &VARIANT::from(BSTR::from(rights)),
        )
    }
    .map(drop)
    .map_err(text)
}

/// Windows does not start tasks on battery unless told so.
fn definition(exe: &str, user: &str, on: bool) -> String {
    let action = action(exe, on);
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
<RegistrationInfo><Description>{}</Description></RegistrationInfo>
<Principals><Principal id="A"><UserId>{user}</UserId><LogonType>InteractiveToken</LogonType><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
<Settings><MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy><DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries><StopIfGoingOnBatteries>false</StopIfGoingOnBatteries><AllowStartOnDemand>true</AllowStartOnDemand><ExecutionTimeLimit>PT2M</ExecutionTimeLimit><Priority>5</Priority></Settings>
<Actions Context="A"><Exec>{}{}</Exec></Actions>
</Task>"#,
        description(on),
        action[0],
        action[1]
    )
}

fn description(on: bool) -> String {
    let way = if on { "on" } else { "off" };
    format!(
        "Switches the NVIDIA GPU {way} for Control Center, without asking for permission each time."
    )
}

/// What the task starts, and with which argument. Windows may put a line break between the two.
fn action(exe: &str, on: bool) -> [String; 2] {
    let way = if on { "on" } else { "off" };
    [
        format!("<Command>{}</Command>", exe.replace('&', "&amp;")),
        format!("<Arguments>{} {way}</Arguments>", nvidia_power::ARGUMENT),
    ]
}

fn does(
    count: i32,
    path: &str,
    args: &str,
    directory: &str,
    detail: &str,
    exe: &str,
    on: bool,
) -> bool {
    count == 1
        && path.eq_ignore_ascii_case(exe)
        && args == format!("{} {}", nvidia_power::ARGUMENT, if on { "on" } else { "off" })
        && directory.is_empty()
        && detail == description(on)
}

/// Only a task that starts this very program, and switches the right way.
fn find(folder: &ITaskFolder, on: bool) -> Result<IRegisteredTask, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        let task = folder.GetTask(&name(on)).map_err(text)?;
        let definition = task.Definition().map_err(text)?;
        let info = definition.RegistrationInfo().map_err(text)?;
        let mut detail = BSTR::new();
        info.Description(&mut detail).map_err(text)?;
        let actions = definition.Actions().map_err(text)?;
        let mut count = 0;
        actions.Count(&mut count).map_err(text)?;
        if count != 1 {
            return Err("made for something else".into());
        }
        let exec: IExecAction = actions.get_Item(1).and_then(|a| a.cast()).map_err(text)?;
        let (mut path, mut args, mut directory) = (BSTR::new(), BSTR::new(), BSTR::new());
        exec.Path(&mut path).map_err(text)?;
        exec.Arguments(&mut args).map_err(text)?;
        exec.WorkingDirectory(&mut directory).map_err(text)?;
        if does(
            count,
            &path.to_string(),
            &args.to_string(),
            &directory.to_string(),
            &detail.to_string(),
            &exe.display().to_string(),
            on,
        ) {
            Ok(task)
        } else {
            Err("made for something else".into())
        }
    }
}

fn start(task: &IRegisteredTask) -> Result<u32, String> {
    // SAFETY: plain COM calls with values that outlive them.
    unsafe {
        let before = task.LastRunTime().unwrap_or_default();
        task.Run(&VARIANT::default()).map_err(text)?;
        let began = Instant::now();
        let mut ran = false;
        while began.elapsed() < TIME_LIMIT {
            thread::sleep(Duration::from_millis(100));
            let state = task.State().map_err(text)?;
            ran |= state == TASK_STATE_RUNNING;
            let done = ran || task.LastRunTime().unwrap_or_default() != before;
            if state == TASK_STATE_READY && done {
                let code = task.LastTaskResult().map_err(text)?;
                // Negative: Windows could not start the program.
                return u32::try_from(code).map_err(|_| "it did not start".into());
            }
            if !done && began.elapsed() > STARTS_WITHIN {
                // So that it cannot begin later, next to the other way.
                let _ = task.Stop(0);
                return Err("it did not start".into());
            }
        }
        // It runs, so the other way must not be tried as well.
        Ok(nvidia_power::UNFINISHED)
    }
}

fn program_files() -> Result<PathBuf, String> {
    // SAFETY: the text Windows made is copied, then freed.
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_ProgramFiles, KF_FLAG_DEFAULT, None);
        let path = path.map_err(text)?;
        let copy = path.to_string();
        CoTaskMemFree(Some(path.0.cast()));
        copy.map(PathBuf::from).map_err(|e| e.to_string())
    }
}

/// The user this program runs as, such as `S-1-5-21-…`.
fn user_sid() -> Result<String, String> {
    let mut token = HANDLE::default();
    // Aligned for the struct at its start, and more than the longest id needs.
    let mut buffer = [0u64; 32];
    let mut size = 0;
    let mut sid = PWSTR::null();
    // SAFETY: the sizes passed are real, the id points into `buffer`, and both the token and the text
    // are freed.
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).map_err(text)?;
        let read = GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            size_of_val(&buffer) as u32,
            &mut size,
        );
        let _ = CloseHandle(token);
        read.map_err(text)?;
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        ConvertSidToStringSidW(user.User.Sid, &mut sid).map_err(text)?;
        let copy = sid.to_string();
        LocalFree(Some(HLOCAL(sid.0.cast())));
        copy.map_err(|e| e.to_string())
    }
}

fn text(error: windows::core::Error) -> String {
    error.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_can_only_do_one_thing() {
        let xml = definition(r"C:\Program Files\A & B\app.exe", "S-1-5-21-1", false);
        assert!(xml.contains(r"<Command>C:\Program Files\A &amp; B\app.exe</Command>"));
        assert!(xml.contains("<Arguments>--nvidia off</Arguments>"));
        assert!(xml.contains("<DisallowStartIfOnBatteries>false<"));
        assert_eq!(xml.matches("<Exec>").count(), 1);
        let exe = r"C:\Program Files\A & B\app.exe";
        let detail = description(false);
        assert!(does(
            1,
            r"c:\program files\a & b\APP.exe",
            "--nvidia off",
            "",
            &detail,
            exe,
            false
        ));
        assert!(!does(2, exe, "--nvidia off", "", &detail, exe, false));
        assert!(!does(1, exe, "--nvidia off extra", "", &detail, exe, false));
        assert!(!does(1, exe, "--nvidia off", "C:\\", &detail, exe, false));
        assert!(!does(1, exe, "--nvidia off", "", "foreign task", exe, false));
        assert!(!does(1, exe, "--nvidia on", "", &detail, exe, false));
        assert!(!does(1, r"C:\Other\app.exe", "--nvidia off", "", &detail, exe, false));
    }

    #[test]
    fn a_test_program_makes_and_finds_no_task() {
        // Not in Program Files, so it is refused before Windows is asked.
        let made = with_folder(|folder| create(folder, true));
        assert_eq!(made, Err("only for this laptop, and only from Program Files".into()));
        assert!(!is_ready());
        assert!(user_sid().unwrap().starts_with("S-1-5-"));
    }
}
