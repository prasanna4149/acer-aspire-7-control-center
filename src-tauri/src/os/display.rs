//! The laptop's own screen: its size and refresh rate. Other screens are left alone.

use super::wide_text;
use serde::Serialize;
use windows::{
    Win32::{
        Devices::Display::{
            DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER,
            DISPLAYCONFIG_MODE_INFO,
            DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED as EMBEDDED,
            DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL as INTERNAL,
            DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS as LVDS,
            DISPLAYCONFIG_OUTPUT_TECHNOLOGY_OTHER as OTHER, DISPLAYCONFIG_PATH_INFO,
            DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_VIDEO_OUTPUT_TECHNOLOGY as Technology,
            DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS,
            QueryDisplayConfig,
        },
        Foundation::ERROR_SUCCESS,
        Graphics::Gdi::{
            CDS_UPDATEREGISTRY, ChangeDisplaySettingsExW, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
            DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH, ENUM_CURRENT_SETTINGS,
            ENUM_DISPLAY_SETTINGS_MODE, EnumDisplaySettingsW,
        },
    },
    core::HSTRING,
};

#[derive(Serialize)]
pub struct Display {
    width: u32,
    height: u32,
    refresh_hz: u32,
    /// The rates offered at this size, slowest first.
    pub rates: Vec<u32>,
}

/// The screens in use: how each is connected, and its name, such as `\\.\DISPLAY1`.
fn screens() -> Vec<(Technology, HSTRING)> {
    let (mut paths, mut modes) = (0, 0);
    // SAFETY: both are valid out pointers.
    if unsafe { GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes) }
        != ERROR_SUCCESS
    {
        return Vec::new();
    }
    let mut path = vec![DISPLAYCONFIG_PATH_INFO::default(); paths as usize];
    let mut mode = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
    // SAFETY: both lists are as long as the counts say.
    let answer = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut paths,
            path.as_mut_ptr(),
            &mut modes,
            mode.as_mut_ptr(),
            None,
        )
    };
    if answer != ERROR_SUCCESS {
        return Vec::new();
    }
    path.truncate(paths as usize);
    path.iter().filter_map(|p| Some((p.targetInfo.outputTechnology, name(p)?))).collect()
}

fn name(path: &DISPLAYCONFIG_PATH_INFO) -> Option<HSTRING> {
    let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
            adapterId: path.sourceInfo.adapterId,
            id: path.sourceInfo.id,
        },
        ..Default::default()
    };
    // SAFETY: the header has the type and the size of the whole struct.
    let answer = unsafe { DisplayConfigGetDeviceInfo(&mut source.header) };
    (answer == 0).then(|| HSTRING::from(wide_text(&source.viewGdiDeviceName)))
}

/// The built-in screen. A single one of an unclear kind is taken for it. `None` when it is off, as
/// with the lid closed.
fn own(screens: Vec<(Technology, HSTRING)>) -> Option<HSTRING> {
    let built_in = |kind| [INTERNAL, EMBEDDED, LVDS].contains(&kind);
    let single = screens.len() == 1;
    let mut fitting = screens
        .into_iter()
        .filter(|(kind, _)| built_in(*kind) || (single && *kind == OTHER))
        .map(|(_, name)| name);
    fitting.next()
}

/// `ENUM_CURRENT_SETTINGS` as the index asks for the mode in use.
fn mode(screen: &HSTRING, index: ENUM_DISPLAY_SETTINGS_MODE) -> Option<DEVMODEW> {
    let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: `mode` has its size set, and the name outlives the call.
    unsafe { EnumDisplaySettingsW(screen, index, &mut mode).as_bool().then_some(mode) }
}

/// Whether another screen is in use next to the laptop's own, or instead of it. `None` while all are off.
pub fn has_external() -> Option<bool> {
    external(screens())
}

fn external(screens: Vec<(Technology, HSTRING)>) -> Option<bool> {
    let count = screens.len();
    (count > 0).then(|| count > usize::from(own(screens).is_some()))
}

pub fn refresh_hz() -> Option<u32> {
    mode(&own(screens())?, ENUM_CURRENT_SETTINGS).map(|m| m.dmDisplayFrequency)
}

pub fn read() -> Option<Display> {
    read_screen(&own(screens())?)
}

fn read_screen(screen: &HSTRING) -> Option<Display> {
    let now = mode(screen, ENUM_CURRENT_SETTINGS)?;
    let mut rates: Vec<u32> = (0..)
        .map_while(|i| mode(screen, ENUM_DISPLAY_SETTINGS_MODE(i)))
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
/// Does nothing while the laptop's own screen is off.
pub fn set_refresh_hz(hz: u32) -> Result<(), String> {
    let Some(screen) = own(screens()) else { return Ok(()) };
    let display = read_screen(&screen).ok_or("no screen found")?;
    if !display.rates.contains(&hz) {
        return Err(format!("the screen has no {hz} Hz mode"));
    }
    if display.refresh_hz == hz {
        return Ok(());
    }
    let mut wanted = mode(&screen, ENUM_CURRENT_SETTINGS).ok_or("no screen found")?;
    wanted.dmDisplayFrequency = hz;
    wanted.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;
    // SAFETY: `wanted` is the current mode with another rate.
    let result =
        unsafe { ChangeDisplaySettingsExW(&screen, Some(&wanted), None, CDS_UPDATEREGISTRY, None) };
    if result != DISP_CHANGE_SUCCESSFUL || refresh_hz() != Some(hz) {
        return Err(format!("Windows did not switch to {hz} Hz"));
    }
    Ok(())
}

/// The fastest rate on the charger, 60 Hz on battery. Without 60 Hz it is the slowest.
pub fn match_charger(plugged_in: bool) -> Result<(), String> {
    let Some(display) = read() else { return Ok(()) };
    set_refresh_hz(fitting_rate(&display.rates, plugged_in).ok_or("no refresh rates")?)
}

/// `rates` has the slowest first.
fn fitting_rate(rates: &[u32], plugged_in: bool) -> Option<u32> {
    let wanted = if plugged_in { rates.last() } else { rates.iter().find(|&&hz| hz == 60) };
    wanted.or(rates.first()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Devices::Display::DISPLAYCONFIG_OUTPUT_TECHNOLOGY_HDMI as HDMI;

    #[test]
    fn only_the_built_in_screen_is_used() {
        let list = |kinds: &[Technology]| {
            let named = |(i, kind): (usize, &Technology)| (*kind, HSTRING::from(i.to_string()));
            own(kinds.iter().enumerate().map(named).collect()).map(|name| name.to_string())
        };
        assert_eq!(list(&[INTERNAL]).as_deref(), Some("0"));
        assert_eq!(list(&[HDMI, EMBEDDED]).as_deref(), Some("1"));
        assert_eq!(list(&[OTHER]).as_deref(), Some("0"));
        // The lid is closed.
        assert_eq!(list(&[HDMI]), None);
        assert_eq!(list(&[HDMI, OTHER]), None);
        assert_eq!(list(&[]), None);
    }

    #[test]
    fn another_screen_counts_also_with_the_lid_closed() {
        let list = |kinds: &[Technology]| {
            external(kinds.iter().map(|kind| (*kind, HSTRING::new())).collect())
        };
        assert_eq!(list(&[INTERNAL]), Some(false));
        assert_eq!(list(&[OTHER]), Some(false));
        assert_eq!(list(&[HDMI, INTERNAL]), Some(true));
        assert_eq!(list(&[HDMI]), Some(true));
        assert_eq!(list(&[]), None);
    }

    #[test]
    fn on_battery_60_hz_or_the_slowest() {
        assert_eq!(fitting_rate(&[48, 60, 144], false), Some(60));
        assert_eq!(fitting_rate(&[48, 60, 144], true), Some(144));
        assert_eq!(fitting_rate(&[120, 144], false), Some(120));
        assert_eq!(fitting_rate(&[], true), None);
    }

    /// Only reads. Run by hand: cargo test real_screen -- --ignored --nocapture
    #[test]
    #[ignore = "needs the laptop"]
    fn real_screen_is_found() {
        let start = std::time::Instant::now();
        let found = screens();
        println!("{found:?} in {:?}", start.elapsed());
        let display = read().expect("the built-in screen");
        println!(
            "{} x {} at {} of {:?}",
            display.width, display.height, display.refresh_hz, display.rates
        );
        assert!(display.rates.contains(&display.refresh_hz));
    }
}
