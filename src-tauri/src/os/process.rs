use super::wide_text;
use windows::Win32::{
    Foundation::CloseHandle,
    System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    },
    System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_TERMINATE,
        QueryFullProcessImageNameW, TerminateProcess,
    },
};
use windows::core::PWSTR;

/// The old app's helper. It re-applies its own settings while it runs.
const OLD_APP: &str = "FnKey.exe";
/// The mouse maker's program. Each brand has its own version number behind this.
const MOUSE_APP: &str = "gaming mouse";

/// It talks to the mouse in the same way as this app, and both at once can spoil the settings in it.
pub fn mouse_app_is_running() -> bool {
    find(|_, name| name.to_lowercase().starts_with(MOUSE_APP)).is_some()
}

pub fn old_app_is_running() -> bool {
    old_app().is_some()
}

/// For the "old app off" setting. It runs as the same user, so no admin rights are needed.
pub fn close_old_app() {
    let Some(id) = old_app() else { return };
    // SAFETY: the handle just opened is closed again.
    unsafe {
        if let Ok(process) = OpenProcess(PROCESS_TERMINATE, false, id) {
            let _ = TerminateProcess(process, 0);
            let _ = CloseHandle(process);
        }
    }
}

fn old_app() -> Option<u32> {
    find(|_, name| name.eq_ignore_ascii_case(OLD_APP)).map(|(id, _)| id)
}

/// The file name only. Works for every program.
pub fn name_of(id: u32) -> Option<String> {
    find(|other, _| other == id).map(|(_, name)| name)
}

/// The whole path. `None` for programs of the system or of another user.
pub fn path_of(id: u32) -> Option<String> {
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    // SAFETY: `length` is the real length of the buffer, and the handle is closed again.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
        let text = PWSTR(buffer.as_mut_ptr());
        let answer = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, text, &mut length);
        let _ = CloseHandle(process);
        answer.ok()?;
    }
    Some(wide_text(&buffer))
}

/// The first one that fits.
pub(super) fn find(mut wanted: impl FnMut(u32, &str) -> bool) -> Option<(u32, String)> {
    let mut entry =
        PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    // SAFETY: `entry` has its size set, and the snapshot is closed before returning.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut found = None;
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more && found.is_none() {
            let (id, name) = (entry.th32ProcessID, wide_text(&entry.szExeFile));
            if wanted(id, &name) {
                found = Some((id, name));
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        found
    }
}
