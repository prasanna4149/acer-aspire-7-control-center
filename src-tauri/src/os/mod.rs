//! Windows itself: readings, and the settings in `power` and `display`. Admin rights are asked only through `elevate`.

pub mod ask;
pub mod autostart;
pub mod battery;
pub mod boost;
pub mod brightness;
pub mod camera;
pub mod cpu;
pub mod devices;
pub mod display;
pub mod drives;
pub mod elevate;
pub mod gpu_choice;
pub mod gpu_task;
pub mod hotkeys;
pub mod https;
pub mod idle;
pub mod key_events;
pub mod links;
pub mod log;
pub mod memory;
pub mod nvidia_power;
pub mod old_app;
pub mod overlay_window;
pub mod pointer;
pub mod power;
pub mod process;
pub mod programs;
pub mod radios;
pub mod reach;
pub mod restart;
pub mod resume;
pub mod screen;
pub mod sound;
pub mod system;
pub mod taskbar;
pub mod touchpad;

use std::{fs::File, os::windows::io::AsRawHandle};
use windows::Win32::{Foundation::HANDLE, System::IO::DeviceIoControl};

/// Sends a query to a device and returns the number of bytes it answered with.
fn ioctl(device: &File, code: u32, input: &[u8], output: &mut [u8]) -> Option<usize> {
    let mut returned = 0;
    // SAFETY: both pointers come from live slices and their real lengths are passed.
    unsafe {
        DeviceIoControl(
            HANDLE(device.as_raw_handle()),
            code,
            Some(input.as_ptr().cast()),
            input.len() as u32,
            Some(output.as_mut_ptr().cast()),
            output.len() as u32,
            Some(&mut returned),
            None,
        )
        .ok()?;
    }
    Some(returned as usize)
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// Text up to the first zero.
fn wide_text(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end]).trim().to_owned()
}
