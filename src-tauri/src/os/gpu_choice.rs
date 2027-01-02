//! Which graphics chip Windows gives a program, the same list as in Settings > Display > Graphics.
//! One text for each program in the user's own registry, like `GpuPreference=1;`. It counts from the
//! next start of the program.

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
    read(path).ok().flatten().is_some_and(|text| choice(&text) == Some(INTEL))
}

/// Off leaves the choice to Windows again. Reads it back.
pub fn set_intel(path: &str, on: bool) -> Result<(), String> {
    if !can_choose(path) || !Path::new(path).is_file() {
        return Err("Windows has no such choice for this program".into());
    }
    let wanted = updated(read(path), on)?;
    write(path, &wanted)?;
    let after = read(path)?;
    let intel = after.as_deref().and_then(choice) == Some(INTEL);
    if intel == on { Ok(()) } else { Err("Windows did not keep the choice".into()) }
}

fn updated(before: Result<Option<String>, String>, intel: bool) -> Result<String, String> {
    Ok(with_choice(&before?.unwrap_or_default(), intel))
}

fn choice(text: &str) -> Option<&str> {
    text.split(';').find_map(|part| {
        let (name, value) = part.trim().split_once('=')?;
        name.trim().eq_ignore_ascii_case(NAME).then_some(value.trim())
    })
}

/// The other parts of the text belong to Windows and stay.
fn with_choice(text: &str, intel: bool) -> String {
    let others = text.split(';').map(str::trim).filter(|part| {
        !part.is_empty()
            && !part.split_once('=').is_some_and(|(name, _)| name.trim().eq_ignore_ascii_case(NAME))
    });
    let mut parts: Vec<_> = others.map(str::to_owned).collect();
    if intel {
        parts.push(format!("{NAME}={INTEL}"));
    }
    parts.into_iter().map(|part| part + ";").collect()
}

fn read(path: &str) -> Result<Option<String>, String> {
    let mut size = 0u32;
    let name = HSTRING::from(path);
    // SAFETY: the first call asks only for the required size.
    let answer = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, KEY, &name, RRF_RT_REG_SZ, None, None, Some(&mut size))
    };
    if answer == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if answer != ERROR_SUCCESS {
        return Err(format!("Windows could not read the graphics choice (error {})", answer.0));
    }
    if size > 65_536 || size % 2 != 0 {
        return Err("Windows returned an invalid graphics choice".into());
    }
    let mut buffer = vec![0u16; (size as usize / 2).max(1)];
    // SAFETY: the buffer has at least the size given to Windows.
    let answer = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            KEY,
            &name,
            RRF_RT_REG_SZ,
            None,
            Some(buffer.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if answer != ERROR_SUCCESS {
        return Err(format!("Windows could not read the graphics choice (error {})", answer.0));
    }
    if size % 2 != 0 || size as usize > buffer.len() * 2 {
        return Err("Windows returned an invalid graphics choice".into());
    }
    decode(&buffer[..size as usize / 2]).map(Some)
}

fn decode(buffer: &[u16]) -> Result<String, String> {
    let end = buffer.iter().position(|&unit| unit == 0).unwrap_or(buffer.len());
    if buffer[end..].iter().any(|&unit| unit != 0) {
        return Err("Windows returned an invalid graphics choice".into());
    }
    String::from_utf16(&buffer[..end])
        .map_err(|_| "Windows returned an invalid graphics choice".into())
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
        assert_eq!(
            with_choice("GpuPreferenceExtra=2;gpupreference=2;", true),
            "GpuPreferenceExtra=2;GpuPreference=1;"
        );
        assert_eq!(choice("gpupreference=1;"), Some("1"));
        assert_eq!(with_choice("GpuPreference=1;", false), "");
        assert_eq!((choice(both), choice("")), (Some("1"), None));
        let long = format!("Other={};GpuPreference=2;", "x".repeat(600));
        assert_eq!(updated(Ok(Some(long.clone())), true).unwrap(), with_choice(&long, true));
        assert_eq!(updated(Err("read failed".into()), true), Err("read failed".into()));
        assert_eq!(decode(&[65, 0]), Ok("A".into()));
        assert!(decode(&[65, 0, 66]).is_err());
        assert!(decode(&[0xd800, 0]).is_err());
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
        assert_eq!(read(&own.0).unwrap(), None);
        set_intel(&own.0, true).unwrap();
        assert!(is_intel(&own.0));
        set_intel(&own.0, false).unwrap();
        assert_eq!(read(&own.0).unwrap(), None);
    }
}
