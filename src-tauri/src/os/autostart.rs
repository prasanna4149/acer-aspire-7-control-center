//! Start with Windows: one value in the user's own `Run` key, which starts the app in the tray.

use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
        System::Registry::{
            HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegGetValueW,
            RegSetKeyValueW,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

const KEY: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("ControlCenter");
/// Makes the app start without a window.
pub const ARGUMENT: &str = "--tray";

pub fn is_on() -> bool {
    // SAFETY: only asks whether the value exists.
    let answer =
        unsafe { RegGetValueW(HKEY_CURRENT_USER, KEY, NAME, RRF_RT_REG_SZ, None, None, None) };
    answer == ERROR_SUCCESS
}

pub fn set(on: bool) -> Result<(), String> {
    let answer = if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let command = HSTRING::from(format!("\"{}\" {ARGUMENT}", exe.display()));
        // Bytes, with the closing zero.
        let size = (command.len() as u32 + 1) * 2;
        // SAFETY: the text outlives the call and its size is passed.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                KEY,
                NAME,
                REG_SZ.0,
                Some(command.as_ptr().cast()),
                size,
            )
        }
    } else {
        // SAFETY: removes only our own value.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, NAME) }
    };
    if answer == ERROR_SUCCESS || (!on && answer == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!("Windows did not save the start-up entry (error {})", answer.0))
    }
}
