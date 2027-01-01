//! Mouse and keyboard settings of Windows. They hold for every mouse and keyboard, also the built-in ones.

use serde::{Deserialize, Serialize};
use std::ffi::c_void;
use windows::Win32::UI::{
    Input::KeyboardAndMouse::GetDoubleClickTime,
    WindowsAndMessaging::{
        GetSystemMetrics, SM_SWAPBUTTON, SPI_GETKEYBOARDDELAY, SPI_GETKEYBOARDSPEED, SPI_GETMOUSE,
        SPI_GETMOUSESPEED, SPI_GETWHEELSCROLLLINES, SPI_SETDOUBLECLICKTIME, SPI_SETKEYBOARDDELAY,
        SPI_SETKEYBOARDSPEED, SPI_SETMOUSE, SPI_SETMOUSEBUTTONSWAP, SPI_SETMOUSESPEED,
        SPI_SETWHEELSCROLLLINES, SPIF_SENDCHANGE, SPIF_UPDATEINIFILE,
        SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Input {
    /// 1 to 20.
    pub speed: u32,
    /// "Enhance pointer precision": fast moves go further.
    pub precision: bool,
    /// 1 to 100. Windows uses a huge number for "one screen at a time".
    pub scroll_lines: u32,
    pub double_click_ms: u32,
    /// The left and right button have changed places.
    pub swapped: bool,
    /// 0 to 3, about 250 to 1000 ms.
    pub repeat_delay: u32,
    /// 0 to 31, about 2 to 30 letters a second.
    pub repeat_rate: u32,
}

pub fn read() -> Result<Input, String> {
    let mut mouse = [0u32; 3];
    get(SPI_GETMOUSE, mouse.as_mut_ptr().cast())?;
    // SAFETY: both only answer with a number.
    let (double_click_ms, swapped) =
        unsafe { (GetDoubleClickTime(), GetSystemMetrics(SM_SWAPBUTTON) != 0) };
    Ok(Input {
        speed: number(SPI_GETMOUSESPEED)?,
        precision: mouse[2] != 0,
        scroll_lines: number(SPI_GETWHEELSCROLLLINES)?,
        double_click_ms,
        swapped,
        repeat_delay: number(SPI_GETKEYBOARDDELAY)?,
        repeat_rate: number(SPI_GETKEYBOARDSPEED)?,
    })
}

/// Sets what differs from now, and answers with what Windows then reports.
pub fn set(new: Input) -> Result<Input, String> {
    let now = read()?;
    // What another program has set to something unusual may stay.
    let good = (1..=20).contains(&new.speed)
        && new.repeat_delay <= 3
        && new.repeat_rate <= 31
        && (new.double_click_ms == now.double_click_ms
            || (200..=900).contains(&new.double_click_ms))
        && (new.scroll_lines == now.scroll_lines || (1..=100).contains(&new.scroll_lines));
    if !good {
        return Err("Windows does not have this value".into());
    }
    if new.speed != now.speed {
        // This one takes its number in place of the pointer.
        put(SPI_SETMOUSESPEED, 0, new.speed as usize as *mut c_void)?;
    }
    if new.precision != now.precision {
        // The values Windows itself uses for on and off.
        let mut mouse: [u32; 3] = if new.precision { [6, 10, 1] } else { [0, 0, 0] };
        put(SPI_SETMOUSE, 0, mouse.as_mut_ptr().cast())?;
    }
    for (action, old, new) in [
        (SPI_SETWHEELSCROLLLINES, now.scroll_lines, new.scroll_lines),
        (SPI_SETDOUBLECLICKTIME, now.double_click_ms, new.double_click_ms),
        (SPI_SETMOUSEBUTTONSWAP, now.swapped.into(), new.swapped.into()),
        (SPI_SETKEYBOARDDELAY, now.repeat_delay, new.repeat_delay),
        (SPI_SETKEYBOARDSPEED, now.repeat_rate, new.repeat_rate),
    ] {
        if old != new {
            put(action, new, std::ptr::null_mut())?;
        }
    }
    let after = read()?;
    if after == new { Ok(after) } else { Err("Windows did not keep the setting".into()) }
}

fn number(action: SYSTEM_PARAMETERS_INFO_ACTION) -> Result<u32, String> {
    let mut value = 0u32;
    get(action, (&raw mut value).cast())?;
    Ok(value)
}

fn get(action: SYSTEM_PARAMETERS_INFO_ACTION, to: *mut c_void) -> Result<(), String> {
    call(action, 0, to, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0))
}

/// Keeps the setting for the next start and tells the other programs.
fn put(action: SYSTEM_PARAMETERS_INFO_ACTION, value: u32, data: *mut c_void) -> Result<(), String> {
    call(action, value, data, SPIF_UPDATEINIFILE | SPIF_SENDCHANGE)
}

fn call(
    action: SYSTEM_PARAMETERS_INFO_ACTION,
    value: u32,
    data: *mut c_void,
    flags: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
) -> Result<(), String> {
    // SAFETY: each caller passes the kind of data its action asks for.
    unsafe { SystemParametersInfoW(action, value, Some(data), flags) }
        .map_err(|e| format!("Windows refused: {}", e.message()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_out_of_range_are_refused() {
        let now = read().unwrap();
        for bad in [
            Input { speed: 0, ..now },
            Input { speed: 21, ..now },
            Input { double_click_ms: 100, ..now },
            Input { repeat_delay: 4, ..now },
            Input { repeat_rate: 32, ..now },
            Input { scroll_lines: 101, ..now },
        ] {
            assert!(set(bad).is_err());
        }
        assert_eq!(read().unwrap(), now);
    }

    /// Changes each setting for a moment: `cargo test windows_settings -- --ignored`.
    #[test]
    #[ignore = "changes Windows settings for a moment"]
    fn windows_settings_change_and_go_back() {
        let now = read().unwrap();
        println!("now: {now:?}");
        let other = |n: u32, low: u32| if n > low { n - 1 } else { n + 1 };
        let changed = [
            Input { speed: other(now.speed, 1), ..now },
            Input { precision: !now.precision, ..now },
            Input { scroll_lines: other(now.scroll_lines, 1), ..now },
            Input { double_click_ms: other(now.double_click_ms, 200), ..now },
            Input { swapped: !now.swapped, ..now },
            Input { repeat_delay: other(now.repeat_delay, 0), ..now },
            Input { repeat_rate: other(now.repeat_rate, 0), ..now },
        ];
        let results = changed.map(|new| (set(new), set(now)));
        assert_eq!(read().unwrap(), now);
        for (change, back) in results {
            assert!(change.is_ok() && back.is_ok(), "{change:?} {back:?}");
        }
    }
}
