//! Windows starts the app again after a crash, also after one inside the vendor DLL. Not within the
//! first minute of a run, so it cannot go round in circles.

use windows::{
    Win32::System::Recovery::{RESTART_NO_PATCH, RESTART_NO_REBOOT, RegisterApplicationRestart},
    core::HSTRING,
};

/// The app starts in the tray and says what happened.
pub const ARGUMENT: &str = "--restarted";

/// After a restart of Windows or an update the app starts in its own ways.
pub fn register() -> Result<(), String> {
    // SAFETY: the text lives through the call, which copies it.
    unsafe {
        RegisterApplicationRestart(&HSTRING::from(ARGUMENT), RESTART_NO_PATCH | RESTART_NO_REBOOT)
    }
    .map_err(|e| e.to_string())
}
