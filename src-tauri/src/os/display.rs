//! The main screen: its size and refresh rate.

use serde::Serialize;
use windows::{
    Win32::Graphics::Gdi::{
        CDS_UPDATEREGISTRY, ChangeDisplaySettingsExW, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
        DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH, ENUM_CURRENT_SETTINGS,
        ENUM_DISPLAY_SETTINGS_MODE, EnumDisplaySettingsW,
    },
    core::PCWSTR,
};

#[derive(Serialize)]
pub struct Display {
    width: u32,
    height: u32,
    refresh_hz: u32,
    /// The rates offered at this size, slowest first.
    rates: Vec<u32>,
}

/// `None` as the index asks for the mode in use.
fn mode(index: ENUM_DISPLAY_SETTINGS_MODE) -> Option<DEVMODEW> {
    let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: `mode` has its size set; no device name means the main display.
    unsafe { EnumDisplaySettingsW(PCWSTR::null(), index, &mut mode).as_bool().then_some(mode) }
}

pub fn refresh_hz() -> Option<u32> {
    mode(ENUM_CURRENT_SETTINGS).map(|m| m.dmDisplayFrequency)
}

pub fn read() -> Option<Display> {
    let now = mode(ENUM_CURRENT_SETTINGS)?;
    let mut rates: Vec<u32> = (0..)
        .map_while(|i| mode(ENUM_DISPLAY_SETTINGS_MODE(i)))
        .filter(|m| (m.dmPelsWidth, m.dmPelsHeight) == (now.dmPelsWidth, now.dmPelsHeight))
        .map(|m| m.dmDisplayFrequency)
        .collect();
    rates.sort_unstable();
    rates.dedup();
    Some(Display {
        width: now.dmPelsWidth,
        height: now.dmPelsHeight,
        refresh_hz: now.dmDisplayFrequency,
        rates,
    })
}

/// Only a rate the screen reports is accepted. Windows remembers it, as its own settings do.
pub fn set_refresh_hz(hz: u32) -> Result<(), String> {
    let display = read().ok_or("no screen found")?;
    if !display.rates.contains(&hz) {
        return Err(format!("the screen has no {hz} Hz mode"));
    }
    if display.refresh_hz == hz {
        return Ok(());
    }
    let mut wanted = mode(ENUM_CURRENT_SETTINGS).ok_or("no screen found")?;
    wanted.dmDisplayFrequency = hz;
    wanted.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;
    // SAFETY: `wanted` is the current mode with another rate.
    let result = unsafe {
        ChangeDisplaySettingsExW(PCWSTR::null(), Some(&wanted), None, CDS_UPDATEREGISTRY, None)
    };
    if result != DISP_CHANGE_SUCCESSFUL || refresh_hz() != Some(hz) {
        return Err(format!("Windows did not switch to {hz} Hz"));
    }
    Ok(())
}

/// The fastest rate on the charger, 60 Hz on battery.
pub fn match_charger(plugged_in: bool) -> Result<(), String> {
    let display = read().ok_or("no screen found")?;
    let fastest = display.rates.last().copied().ok_or("no refresh rates")?;
    set_refresh_hz(if plugged_in { fastest } else { 60 })
}
