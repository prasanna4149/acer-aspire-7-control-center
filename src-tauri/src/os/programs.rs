//! The programs running now: for the rules, and to choose one of them for a rule.

use super::{process, wide_text};
use serde::Serialize;
use std::{collections::HashSet, mem::size_of_val, thread};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::{
            Controls::Dialogs::{
                GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR,
                OPENFILENAMEW,
            },
            WindowsAndMessaging::{
                EnumWindows, GWL_EXSTYLE, GetWindowLongPtrW, GetWindowTextW,
                GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
            },
        },
    },
    core::{BOOL, PWSTR, w},
};

/// Parts of Windows that always have a window. The second one stands for every app from the store.
const ALWAYS: [&str; 2] = ["explorer.exe", "applicationframehost.exe"];

#[derive(Serialize)]
pub struct Program {
    /// What a rule keeps: the path, or only the file name where the folder changes with each update.
    path: String,
    /// What the window says.
    title: String,
}

/// Which of these run, given and answered in small letters. One list of processes for all.
pub fn running(wanted: &HashSet<String>) -> HashSet<String> {
    let mut found = HashSet::new();
    process::find(|id, name| {
        let name = name.to_lowercase();
        let new = wanted.iter().filter(|w| !found.contains(*w) && is_it(w, &name, id));
        let new: Vec<_> = new.cloned().collect();
        found.extend(new);
        found.len() == wanted.len()
    });
    found
}

/// Only the file name counts where Windows does not tell the path, as with some protected games.
fn is_it(wanted: &str, name: &str, id: u32) -> bool {
    file_name(wanted) == name
        && (!wanted.contains('\\')
            || process::path_of(id).is_none_or(|path| path.to_lowercase() == wanted))
}

fn file_name(path: &str) -> &str {
    path.rsplit('\\').next().unwrap_or(path)
}

/// The folder of an app from the store has its version in the name.
fn lasting(path: String) -> String {
    let moves = path.to_lowercase().contains(r"\windowsapps\");
    if moves { file_name(&path).to_owned() } else { path }
}

/// Programs with a window, each once, without this one.
pub fn with_window() -> Vec<Program> {
    let mut windows: Vec<(u32, String)> = Vec::new();
    // SAFETY: the list outlives the call, and `note` is the only one to use it meanwhile.
    let _ = unsafe { EnumWindows(Some(note), LPARAM(&raw mut windows as isize)) };
    let mut programs: Vec<Program> = Vec::new();
    for (id, title) in windows.into_iter().filter(|(id, _)| *id != std::process::id()) {
        let Some(path) = process::path_of(id).or_else(|| process::name_of(id)) else { continue };
        let path = lasting(path);
        let known = ALWAYS.contains(&file_name(&path).to_lowercase().as_str())
            || programs.iter().any(|p| p.path.eq_ignore_ascii_case(&path));
        if !known {
            programs.push(Program { path, title });
        }
    }
    programs.sort_by_key(|p| file_name(&p.path).to_lowercase());
    programs
}

/// Keeps what the user can see: no tool windows, and none that Windows hides.
extern "system" fn note(window: HWND, list: LPARAM) -> BOOL {
    let mut title = [0u16; 128];
    let (mut id, mut hidden) = (0u32, 0u32);
    // SAFETY: `list` is the one of `with_window`, which waits for this. The sizes are the real ones.
    unsafe {
        if !IsWindowVisible(window).as_bool()
            || GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0
            || GetWindowTextW(window, &mut title) == 0
        {
            return true.into();
        }
        let size = size_of_val(&hidden) as u32;
        let _ = DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&raw mut hidden).cast(), size);
        GetWindowThreadProcessId(window, Some(&mut id));
        if hidden == 0 && id != 0 {
            (*(list.0 as *mut Vec<(u32, String)>)).push((id, wide_text(&title)));
        }
    }
    true.into()
}

/// Asks with the Windows dialog. `None` after Cancel. `owner` is the window that waits for it.
pub fn pick(owner: isize) -> Option<String> {
    // On a thread of its own: the dialog needs COM set up in its own way.
    let dialog = thread::spawn(move || {
        let mut path = [0u16; 1024];
        let mut ask = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: HWND(owner as *mut _),
            lpstrFilter: w!("*.exe\0*.exe\0"),
            lpstrFile: PWSTR(path.as_mut_ptr()),
            nMaxFile: path.len() as u32,
            Flags: OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
            ..Default::default()
        };
        // SAFETY: the texts outlive the call, and the buffer has the size given.
        let chosen = unsafe {
            let ready = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let chosen = GetOpenFileNameW(&mut ask).as_bool();
            if ready {
                CoUninitialize();
            }
            chosen
        };
        chosen.then(|| lasting(wide_text(&path)))
    });
    dialog.join().ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_this_very_program_by_path_and_by_name() {
        let path = std::env::current_exe().unwrap().display().to_string().to_lowercase();
        let name = file_name(&path).to_owned();
        let other = format!(r"c:\elsewhere\{name}");
        let wanted = HashSet::from([path.clone(), name.clone(), other, "no such.exe".into()]);
        let start = std::time::Instant::now();
        let found = running(&wanted);
        println!("one look: {:?}", start.elapsed());
        assert_eq!(found, HashSet::from([path, name]));
    }

    #[test]
    fn apps_from_the_store_are_known_by_name() {
        let store = r"C:\Program Files\WindowsApps\Game_1.2_x64\Game.exe";
        assert_eq!(lasting(store.into()), "Game.exe");
        assert_eq!(lasting(r"D:\Games\Game.exe".into()), r"D:\Games\Game.exe");
    }

    /// Only reads.
    #[test]
    fn programs_with_a_window_are_listed_once() {
        let list = with_window();
        let paths: HashSet<_> = list.iter().map(|p| p.path.to_lowercase()).collect();
        assert_eq!(paths.len(), list.len());
    }
}
