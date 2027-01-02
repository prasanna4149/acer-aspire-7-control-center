use super::{cpu, devices, display, drives, memory, wide_text};
use serde::Serialize;
use windows::{
    Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
    core::{HSTRING, PCWSTR},
};

/// Facts that do not change while the app runs, apart from drive health.
#[derive(Serialize)]
pub struct System {
    pub maker: String,
    pub model: String,
    pub bios: String,
    pub windows: String,
    pub cpu: cpu::Cpu,
    pub graphics: Vec<devices::GraphicsChip>,
    memory: memory::Memory,
    drives: Vec<drives::Drive>,
    display: Option<display::Display>,
}

/// What the maker wrote into the laptop. `installer.nsh` looks at the same names.
fn bios_text(name: &str) -> String {
    registry_text(&HSTRING::from("HARDWARE\\DESCRIPTION\\System\\BIOS"), name).unwrap_or_default()
}

/// Every command was worked out on this model. Any other gets none.
pub fn is_this_laptop() -> bool {
    is_model(
        &bios_text("SystemManufacturer"),
        [&bios_text("SystemProductName"), &bios_text("BaseBoardProduct")],
    )
}

/// The product or the board name is enough, as one of them can be empty after a repair.
fn is_model(maker: &str, names: [&str; 2]) -> bool {
    let same = |text: &str, wanted| text.trim().eq_ignore_ascii_case(wanted);
    same(maker, "Acer") && names.into_iter().any(|name| same(name, "Aspire A715-79G"))
}

pub fn read() -> System {
    let text = bios_text;
    System {
        maker: text("SystemManufacturer"),
        model: text("SystemProductName"),
        bios: text("BIOSVersion"),
        windows: windows_name().unwrap_or_default(),
        cpu: cpu::info(),
        graphics: devices::graphics_chips(),
        memory: memory::info(),
        drives: drives::list(),
        display: display::read(),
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

/// Such as "26H2, build 26300".
pub fn windows_build() -> String {
    let key = HSTRING::from("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion");
    let text = |name| registry_text(&key, name).unwrap_or_default();
    format!("{}, build {}", text("DisplayVersion"), text("CurrentBuildNumber"))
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

#[cfg(test)]
mod tests {
    use super::is_model;

    #[test]
    fn only_this_model_gets_commands() {
        assert!(is_model("Acer", ["Aspire A715-79G", "Aspire A715-79G"]));
        assert!(is_model("ACER ", ["", "aspire a715-79g "]));
        assert!(!is_model("Acer", ["Aspire A715-76G", "Aspire A715-76G"]));
        assert!(!is_model("Acer", ["Aspire A715-79", ""]));
        assert!(!is_model("Other", ["Aspire A715-79G", ""]));
        assert!(!is_model("", ["", ""]));
    }
}
