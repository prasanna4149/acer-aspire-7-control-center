use super::wide_text;
use windows::Win32::{
    Foundation::CloseHandle,
    System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    },
    System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess},
};

/// The old app's helper. It re-applies its own settings while it runs.
const OLD_APP: &str = "FnKey.exe";
/// The mouse maker's program. Each brand has its own version number behind this.
const MOUSE_APP: &str = "gaming mouse";

/// It talks to the mouse in the same way as this app, and both at once can spoil the settings in it.
pub fn mouse_app_is_running() -> bool {
    find(|name| name.to_lowercase().starts_with(MOUSE_APP)).is_some()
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
    find(|name| name.eq_ignore_ascii_case(OLD_APP))
}

fn find(wanted: impl Fn(&str) -> bool) -> Option<u32> {
    let mut entry =
        PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
    // SAFETY: `entry` has its size set, and the snapshot is closed before returning.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut found = None;
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more && found.is_none() {
            if wanted(&wide_text(&entry.szExeFile)) {
                found = Some(entry.th32ProcessID);
            }
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
        found
    }
}
