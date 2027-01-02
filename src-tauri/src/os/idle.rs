//! How long nobody has used the keyboard or the mouse.

use std::time::Duration;
use windows::Win32::{
    System::SystemInformation::GetTickCount,
    UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
};

pub fn time() -> Duration {
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    // SAFETY: the size is set, and both calls only read.
    unsafe {
        if !GetLastInputInfo(&mut last).as_bool() {
            return Duration::ZERO;
        }
        // Both wrap around after 49 days.
        Duration::from_millis(GetTickCount().wrapping_sub(last.dwTime).into())
    }
}
