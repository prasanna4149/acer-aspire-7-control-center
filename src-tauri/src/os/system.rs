use super::{cpu, devices, drives, memory, wide_text};
use serde::Serialize;
use windows::{
    Win32::{
        Graphics::Gdi::{
            DEVMODEW, ENUM_CURRENT_SETTINGS, ENUM_DISPLAY_SETTINGS_MODE, EnumDisplaySettingsW,
        },
        System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
    },
    core::{HSTRING, PCWSTR},
};

/// Facts that do not change while the app runs, apart from drive health.
#[derive(Serialize)]
pub struct System {
    maker: String,
    model: String,
    bios: String,
    windows: String,
    cpu: cpu::Cpu,
    graphics: Vec<devices::GraphicsChip>,
    memory: memory::Memory,
    drives: Vec<drives::Drive>,
    display: Option<Display>,
}

#[derive(Serialize)]
pub struct Display {
    width: u32,
    height: u32,
    refresh_hz: u32,
    max_refresh_hz: u32,
}

pub fn read() -> System {
    let bios = HSTRING::from("HARDWARE\\DESCRIPTION\\System\\BIOS");
    let text = |name| registry_text(&bios, name).unwrap_or_default();
    System {
        maker: text("SystemManufacturer"),
        model: text("SystemProductName"),
        bios: text("BIOSVersion"),
        windows: windows_name().unwrap_or_default(),
        cpu: cpu::info(),
        graphics: devices::graphics_chips(),
        memory: memory::info(),
        drives: drives::list(),
        display: display(),
    }
}

pub fn registry_text(key: &HSTRING, name: &str) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut size = size_of_val(&buffer) as u32;
    // SAFETY: `size` holds the real size of the buffer in bytes.
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key,
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .ok()
        .ok()?;
    }
    Some(wide_text(&buffer))
}

/// The registry still says "Windows 10" on Windows 11, so ask Windows for its own name.
fn windows_name() -> Option<String> {
    type Format = unsafe extern "system" fn(PCWSTR) -> *mut u16;
    // SAFETY: a system DLL and its known signature. The text is copied; it is read once per page
    // visit, so the few bytes Windows allocated for it are left alone.
    unsafe {
        let library = libloading::os::windows::Library::load_with_flags(
            "winbrand.dll",
            libloading::os::windows::LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
        .ok()?;
        let format = library.get::<Format>(b"BrandingFormatString\0").ok()?;
        let text = format(PCWSTR(HSTRING::from("%WINDOWS_LONG%").as_ptr()));
        if text.is_null() { None } else { PCWSTR(text).to_string().ok() }
    }
}

fn display() -> Option<Display> {
    let mode = |index| {
        let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
        // SAFETY: `mode` has its size set; no device name means the main display.
        unsafe { EnumDisplaySettingsW(PCWSTR::null(), index, &mut mode).as_bool().then_some(mode) }
    };
    let now = mode(ENUM_CURRENT_SETTINGS)?;
    let fastest = (0..)
        .map_while(|i| mode(ENUM_DISPLAY_SETTINGS_MODE(i)))
        .filter(|m| (m.dmPelsWidth, m.dmPelsHeight) == (now.dmPelsWidth, now.dmPelsHeight))
        .map(|m| m.dmDisplayFrequency)
        .max();
    Some(Display {
        width: now.dmPelsWidth,
        height: now.dmPelsHeight,
        refresh_hz: now.dmDisplayFrequency,
        max_refresh_hz: fastest.unwrap_or(now.dmDisplayFrequency),
    })
}
