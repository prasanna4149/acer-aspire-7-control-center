//! A question in a Windows box, for when no window of the app is open. It waits for the answer.

use windows::{
    Win32::UI::WindowsAndMessaging::{
        IDOK, MB_DEFBUTTON2, MB_ICONWARNING, MB_OKCANCEL, MB_SETFOREGROUND, MB_TOPMOST, MessageBoxW,
    },
    core::w,
};

/// The same warning as in the app. Cancel is chosen first.
pub fn gpu_off() -> bool {
    let style = MB_OKCANCEL | MB_DEFBUTTON2 | MB_ICONWARNING | MB_TOPMOST | MB_SETFOREGROUND;
    // SAFETY: the texts are constants.
    let answer = unsafe {
        MessageBoxW(
            None,
            w!(
                "Turn off the NVIDIA GPU?\n\nPrograms using it will close, so save your work first."
            ),
            w!("Control Center"),
            style,
        )
    };
    answer == IDOK
}
