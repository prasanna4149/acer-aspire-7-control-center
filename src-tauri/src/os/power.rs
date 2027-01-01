//! The Windows power mode, the slider in Settings > Power. No admin rights needed.

use crate::firmware::commands::PowerMode;
use libloading::os::windows::{LOAD_LIBRARY_SEARCH_SYSTEM32, Library};
use windows::core::GUID;

type Set = unsafe extern "system" fn(GUID) -> u32;
type Get = unsafe extern "system" fn(*mut GUID) -> u32;

const EFFICIENCY: GUID = GUID::from_u128(0x961cc777_2547_4f9d_8174_7d86181b8a7a);
const BALANCED: GUID = GUID::from_u128(0);
const BEST_PERFORMANCE: GUID = GUID::from_u128(0xded574b5_45a0_4f42_8737_46345c09c238);

/// The Windows power mode that goes with each of the laptop's modes.
fn overlay(mode: PowerMode) -> GUID {
    match mode {
        PowerMode::Quiet | PowerMode::PowerSaving => EFFICIENCY,
        PowerMode::Entertainment => BALANCED,
        PowerMode::Performance => BEST_PERFORMANCE,
    }
}

/// Sets it and reads it back.
pub fn set(mode: PowerMode) -> Result<(), String> {
    let wanted = overlay(mode);
    let now = apply(wanted).map_err(|e| e.to_string())?;
    if now == wanted { Ok(()) } else { Err("Windows kept another power mode".into()) }
}

fn apply(wanted: GUID) -> Result<GUID, libloading::Error> {
    // SAFETY: a system DLL and the known signatures of these two exports.
    unsafe {
        let library = Library::load_with_flags("powrprof.dll", LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let set = library.get::<Set>(b"PowerSetActiveOverlayScheme\0")?;
        let get = library.get::<Get>(b"PowerGetActualOverlayScheme\0")?;
        // A failure shows up in the read-back.
        set(wanted);
        let mut now = GUID::from_u128(u128::MAX);
        get(&mut now);
        Ok(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mode_has_a_windows_power_mode() {
        assert_eq!(overlay(PowerMode::Quiet), EFFICIENCY);
        assert_eq!(overlay(PowerMode::PowerSaving), EFFICIENCY);
        assert_eq!(overlay(PowerMode::Entertainment), BALANCED);
        assert_eq!(overlay(PowerMode::Performance), BEST_PERFORMANCE);
    }
}
