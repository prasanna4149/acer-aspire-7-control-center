//! Which graphics chip Windows gives a program, the same list as in Settings > Display > Graphics.
//! One text for each program in the user's own registry, like `GpuPreference=1;`. It counts from the
//! next start of the program.

use super::wide_text;
use std::path::Path;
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

const KEY: PCWSTR = w!(r"Software\Microsoft\DirectX\UserGpuPreferences");
const NAME: &str = "GpuPreference";
/// "Power saving", which is the Intel chip here.
const INTEL: &str = "1";

/// Windows knows apps from its store by another name, and its own programs are best left alone.
pub fn can_choose(path: &str) -> bool {
    let path = path.to_lowercase();
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    path.ends_with(".exe")
        && Path::new(&path).is_absolute()
        && !path.starts_with(&format!(r"{}\", windows.to_lowercase()))
        && !path.contains(r"\windowsapps\")
}

pub fn is_intel(path: &str) -> bool {
    read(path).is_some_and(|text| choice(&text) == Some(INTEL))
}

/// Off leaves the choice to Windows again. Reads it back.
pub fn set_intel(path: &str, on: bool) -> Result<(), String> {
    if !can_choose(path) || !Path::new(path).is_file() {
        return Err("Windows has no such choice for this program".into());
    }
    write(path, &with_choice(&read(path).unwrap_or_default(), on))?;
    if is_intel(path) == on { Ok(()) } else { Err("Windows did not keep the choice".into()) }
}

fn choice(text: &str) -> Option<&str> {
    text.split(';').find_map(|part| part.trim().strip_prefix(NAME)?.strip_prefix('='))
}

/// The other parts of the text belong to Windows and stay.
fn with_choice(text: &str, intel: bool) -> String {
    let others = text.split(';').map(str::trim).filter(|p| !p.is_empty() && !p.starts_with(NAME));
    let mut parts: Vec<_> = others.map(str::to_owned).collect();
    if intel {
        parts.push(format!("{NAME}={INTEL}"));
    }
    parts.into_iter().map(|part| part + ";").collect()
}

fn read(path: &str) -> Option<String> {
    let mut buffer = [0u16; 256];
    let mut size = size_of_val(&buffer) as u32;
    // SAFETY: `size` holds the real size of the buffer in bytes.
    let answer = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            &HSTRING::from(path),
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    (answer == ERROR_SUCCESS).then(|| wide_text(&buffer))
}

fn write(path: &str, text: &str) -> Result<(), String> {
    let name = HSTRING::from(path);
    let answer = if text.is_empty() {
        // SAFETY: removes only the value of this program.
        unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, KEY, &name) }
    } else {
        let text = HSTRING::from(text);
        // Bytes, with the closing zero.
        let size = (text.len() as u32 + 1) * 2;
        // SAFETY: the text outlives the call and its size is passed.
        unsafe {
            let data = Some(text.as_ptr().cast());
            RegSetKeyValueW(HKEY_CURRENT_USER, KEY, &name, REG_SZ.0, data, size)
        }
    };
    if answer == ERROR_SUCCESS || (text.is_empty() && answer == ERROR_FILE_NOT_FOUND) {
        Ok(())
    } else {
        Err(format!("Windows did not save the choice (error {})", answer.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_choice_in_the_text_changes() {
        assert_eq!(with_choice("", true), "GpuPreference=1;");
        assert_eq!(with_choice("GpuPreference=2;", true), "GpuPreference=1;");
        let both = "SwapEffectUpgradeEnable=1;GpuPreference=1;";
        assert_eq!(with_choice("SwapEffectUpgradeEnable=1;", true), both);
        assert_eq!(with_choice(both, false), "SwapEffectUpgradeEnable=1;");
        assert_eq!(with_choice("GpuPreference=1;", false), "");
        assert_eq!((choice(both), choice("")), (Some("1"), None));
    }

    #[test]
    fn programs_of_windows_and_its_store_are_left_alone() {
        assert!(can_choose(r"C:\Program Files\Browser\browser.exe"));
        assert!(!can_choose(r"C:\Windows\explorer.exe") && !can_choose("browser.exe"));
        assert!(!can_choose(r"C:\Program Files\WindowsApps\Some.App_1\app.exe"));
        assert!(set_intel(r"C:\not there\app.exe", true).is_err());
    }

    /// For this test program itself, and removed again:
    /// cargo test real_gpu_choice -- --ignored
    #[test]
    #[ignore = "changes a Windows setting for a moment"]
    fn real_gpu_choice() {
        struct Remove(String);
        impl Drop for Remove {
            fn drop(&mut self) {
                let _ = write(&self.0, "");
            }
        }
        let own = Remove(std::env::current_exe().unwrap().display().to_string());
        assert_eq!(read(&own.0), None);
        set_intel(&own.0, true).unwrap();
        assert!(is_intel(&own.0));
        set_intel(&own.0, false).unwrap();
        assert_eq!(read(&own.0), None);
    }
}
