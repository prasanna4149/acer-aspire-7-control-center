//! The touchpad. Windows reports whether it is on but ignores that field when a program sets it,
//! so it is switched with the shortcut Windows itself has for it, Ctrl+Win+F24, as the old app does.

use std::{thread, time::Duration};
use windows::Win32::UI::{
    Input::KeyboardAndMouse::{
        GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT,
        KEYEVENTF_KEYUP, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_F24, VK_LWIN, VK_MENU, VK_RWIN,
        VK_SHIFT,
    },
    WindowsAndMessaging::{
        SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    },
};

/// `SPI_GETTOUCHPADPARAMETERS`, newer than the Rust bindings.
const GET_PARAMETERS: SYSTEM_PARAMETERS_INFO_ACTION = SYSTEM_PARAMETERS_INFO_ACTION(0xae);
const SHORTCUT: [VIRTUAL_KEY; 3] = [VK_CONTROL, VK_LWIN, VK_F24];
/// Bits of `TOUCHPAD_PARAMETERS_V1`, the fourth 32-bit value.
const PRESENT: u32 = 1;
const ENABLED: u32 = 1 << 3;

/// `None` on a Windows that does not say, or without a touchpad.
pub fn is_on() -> Option<bool> {
    let mut data = [0u32; 32];
    // The version asked for.
    data[0] = 1;
    // SAFETY: the buffer is larger than the structure, and its size is passed.
    unsafe {
        SystemParametersInfoW(
            GET_PARAMETERS,
            64,
            Some(data.as_mut_ptr().cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .ok()?;
    }
    (data[3] & PRESENT != 0).then_some(data[3] & ENABLED != 0)
}

pub fn set(on: bool) -> Result<(), String> {
    let now = is_on().ok_or("Windows does not report a touchpad")?;
    if now == on {
        return Ok(());
    }
    press_shortcut()?;
    // Windows takes a moment.
    for _ in 0..10 {
        thread::sleep(Duration::from_millis(100));
        if is_on() == Some(on) {
            return Ok(());
        }
    }
    Err("Windows did not switch the touchpad".into())
}

/// All presses and releases go in one call, so no other input can come between them.
fn press_shortcut() -> Result<(), String> {
    let held = |key: VIRTUAL_KEY| {
        // SAFETY: only asks whether a key is down.
        unsafe { GetAsyncKeyState(i32::from(key.0)) < 0 }
    };
    if [VK_CONTROL, VK_LWIN, VK_RWIN, VK_MENU, VK_SHIFT].into_iter().any(held) {
        return Err("let go of Ctrl, Windows, Alt and Shift, then try again".into());
    }
    let key = |vk: VIRTUAL_KEY, flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: flags, ..Default::default() } },
    };
    let down = SHORTCUT.map(|vk| key(vk, KEYBD_EVENT_FLAGS(0)));
    let up: [INPUT; 3] = [2, 1, 0].map(|i| key(SHORTCUT[i], KEYEVENTF_KEYUP));
    let all = [down, up].concat();
    // SAFETY: the array and the size of one entry are passed.
    let sent = unsafe { SendInput(&all, size_of::<INPUT>() as i32) };
    if sent as usize == all.len() {
        return Ok(());
    }
    // Never leave a key down.
    // SAFETY: as above.
    unsafe { SendInput(&up, size_of::<INPUT>() as i32) };
    Err("Windows did not accept the touchpad shortcut".into())
}
