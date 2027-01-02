//! One native confirmation for the desktop, tray and keyboard actions.

use windows::{
    Win32::UI::WindowsAndMessaging::{
        IDOK, MB_DEFBUTTON2, MB_ICONWARNING, MB_OKCANCEL, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
    },
    core::{HSTRING, w},
};

/// Cancel is chosen first.
pub fn gpu_off(workload: &str) -> bool {
    let style = MB_OKCANCEL | MB_DEFBUTTON2 | MB_ICONWARNING | MB_TOPMOST | MB_SETFOREGROUND;
    // SAFETY: the text remains live for the synchronous call.
    let answer = unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(format!(
                "Turn off the NVIDIA GPU?\n\n{workload}\n\nPrograms may close and lose unsaved work. Save your work before continuing."
            )),
            w!("Control Center"),
            style,
        )
    };
    answer == IDOK
}
