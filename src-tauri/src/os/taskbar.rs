//! How the Windows taskbar looks: what an icon next to the clock has to fit.

use windows::{
    Win32::{
        System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW},
        UI::{HiDpi::GetDpiForWindow, WindowsAndMessaging::FindWindowW},
    },
    core::{PCWSTR, w},
};

const THEME: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");

/// The taskbar has a colour of its own, apart from the one of programs. Without the value it is dark.
pub fn is_light() -> bool {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: the value is a number, and the size of the place for it is passed.
    let read = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            THEME,
            w!("SystemUsesLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut value).cast()),
            Some(&mut size),
        )
    };
    read.is_ok() && value == 1
}

/// Pixels of an icon at the display scale: 16 at 100%, 32 at 200%.
pub fn icon_size() -> u32 {
    // SAFETY: only asks. A taskbar that is not there has no scale.
    let dpi = unsafe {
        FindWindowW(w!("Shell_TrayWnd"), None).map_or(0, |taskbar| GetDpiForWindow(taskbar))
    };
    size_at(dpi)
}

fn size_at(dpi: u32) -> u32 {
    if dpi == 0 { 16 } else { (dpi * 16 / 96).clamp(16, 64) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_follows_the_display_scale() {
        let sizes = [0, 96, 120, 144, 168, 192].map(size_at);
        assert_eq!(sizes, [16, 16, 20, 24, 28, 32]);
    }
}
