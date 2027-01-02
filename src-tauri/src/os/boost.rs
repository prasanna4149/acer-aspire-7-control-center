//! Whether the processor may run above its base speed: "Processor performance boost mode" of the
//! Windows power plan in use, for the charger and the battery. No admin rights needed. The Windows
//! power modes of `power.rs` do not set it, so the two do not get in each other's way.

use crate::{config, firmware::commands::PowerMode};
use serde::{Deserialize, Serialize};
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree, WIN32_ERROR},
        System::{
            Power::{
                PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex,
                PowerSetActiveScheme, PowerWriteACValueIndex, PowerWriteDCValueIndex,
            },
            SystemServices::{GUID_PROCESSOR_PERF_BOOST_MODE, GUID_PROCESSOR_SETTINGS_SUBGROUP},
        },
    },
    core::GUID,
};

/// The uninstaller starts the app with this and "off": everything goes back to how it was.
pub const ARGUMENT: &str = "--boost";

const OFF: u32 = 0;
/// "Aggressive", what Windows uses on this laptop.
const USUAL: u32 = 2;

/// In which modes the processor may boost, as chosen on the Modes page.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Boost {
    pub quiet: bool,
    pub power_saving: bool,
    pub entertainment: bool,
    pub performance: bool,
    /// Never on battery, whatever the mode says.
    pub off_on_battery: bool,
}

impl Default for Boost {
    fn default() -> Self {
        Self {
            quiet: false,
            power_saving: false,
            entertainment: true,
            performance: true,
            off_on_battery: false,
        }
    }
}

/// What a power plan had before this app changed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Before {
    /// The id of the plan, in hexadecimal.
    plan: String,
    charger: u32,
    battery: u32,
}

impl Boost {
    /// The values for the charger and the battery. "On" is what the plan had before.
    fn values(&self, mode: PowerMode, before: &Before) -> (u32, u32) {
        let on = match mode {
            PowerMode::Quiet => self.quiet,
            PowerMode::PowerSaving => self.power_saving,
            PowerMode::Entertainment => self.entertainment,
            PowerMode::Performance => self.performance,
        };
        let value = |on, had| match (on, had) {
            (false, _) => OFF,
            (true, OFF) => USUAL,
            (true, had) => had,
        };
        (value(on, before.charger), value(on && !self.off_on_battery, before.battery))
    }
}

pub fn preflight() -> Result<(), String> {
    read(&active()?).map(drop)
}

/// Sets the plan in use and reads it back. What the plan had is saved first, so that it can go back.
pub fn set(config: &config::Store, mode: PowerMode) -> Result<(), String> {
    let plan = active()?;
    let id = format!("{:032x}", plan.to_u128());
    let now = read(&plan)?;
    let known = config.get().boost_before.into_iter().find(|b| b.plan == id);
    let before = match known {
        Some(before) => before,
        None => {
            let before = Before { plan: id, charger: now.0, battery: now.1 };
            config.update(|c| c.boost_before.push(before.clone()))?;
            before
        }
    };
    let wanted = config.get().boost.values(mode, &before);
    if now == wanted {
        return Ok(());
    }
    write(&plan, wanted)?;
    // Windows only looks at the new values when the plan is chosen again.
    // SAFETY: the GUID lives for the whole call.
    done(unsafe { PowerSetActiveScheme(None, Some(&plan)) })?;
    if read(&plan)? == wanted { Ok(()) } else { Err("Windows kept another boost setting".into()) }
}

/// What `--boost off` does, for the uninstaller.
pub fn helper(on: bool) -> i32 {
    if on {
        return 2;
    }
    let mut worked = true;
    for before in config::Store::open(false).get().boost_before {
        let Ok(plan) = u128::from_str_radix(&before.plan, 16) else { continue };
        worked &= write(&GUID::from_u128(plan), (before.charger, before.battery)).is_ok();
    }
    if let Ok(plan) = active() {
        // SAFETY: the GUID lives for the whole call.
        worked &= unsafe { PowerSetActiveScheme(None, Some(&plan)) }.is_ok();
    }
    i32::from(!worked)
}

fn done(code: WIN32_ERROR) -> Result<(), String> {
    code.ok().map_err(|e| e.message())
}

fn active() -> Result<GUID, String> {
    let mut plan = std::ptr::null_mut();
    // SAFETY: Windows makes the GUID, and it is freed here after it was copied.
    unsafe {
        done(PowerGetActiveScheme(None, &mut plan))?;
        let id = *plan;
        LocalFree(Some(HLOCAL(plan.cast())));
        Ok(id)
    }
}

/// For the charger and the battery.
fn read(plan: &GUID) -> Result<(u32, u32), String> {
    let group = Some(&GUID_PROCESSOR_SETTINGS_SUBGROUP as *const GUID);
    let setting = Some(&GUID_PROCESSOR_PERF_BOOST_MODE as *const GUID);
    let (mut charger, mut battery) = (0, 0);
    // SAFETY: every pointer is valid for the whole call.
    unsafe {
        done(PowerReadACValueIndex(None, Some(plan), group, setting, &mut charger))?;
        done(WIN32_ERROR(PowerReadDCValueIndex(None, Some(plan), group, setting, &mut battery)))?;
    }
    Ok((charger, battery))
}

fn write(plan: &GUID, (charger, battery): (u32, u32)) -> Result<(), String> {
    let group = Some(&GUID_PROCESSOR_SETTINGS_SUBGROUP as *const GUID);
    let setting = Some(&GUID_PROCESSOR_PERF_BOOST_MODE as *const GUID);
    // SAFETY: every pointer is valid for the whole call.
    unsafe {
        done(PowerWriteACValueIndex(None, plan, group, setting, charger))?;
        done(WIN32_ERROR(PowerWriteDCValueIndex(None, plan, group, setting, battery)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mode_has_its_own_boost() {
        let before = Before { plan: String::new(), charger: 2, battery: 1 };
        let boost = Boost::default();
        assert_eq!(boost.values(PowerMode::Quiet, &before), (0, 0));
        assert_eq!(boost.values(PowerMode::PowerSaving, &before), (0, 0));
        assert_eq!(boost.values(PowerMode::Entertainment, &before), (2, 1));
        let careful = Boost { quiet: true, off_on_battery: true, ..boost };
        assert_eq!(careful.values(PowerMode::Quiet, &before), (2, 0));
        assert_eq!(careful.values(PowerMode::Performance, &before), (2, 0));
        // It was off before this app came: "on" still has to mean on.
        let off = Before { charger: 0, battery: 0, ..before };
        assert_eq!(boost.values(PowerMode::Performance, &off), (2, 2));
    }

    /// Switches boost off and on again, and puts it back:
    /// cargo test real_boost -- --ignored --nocapture
    #[test]
    #[ignore = "changes the Windows power plan for a moment"]
    fn real_boost() {
        struct Restore(GUID, (u32, u32));
        impl Drop for Restore {
            fn drop(&mut self) {
                let back = write(&self.0, self.1);
                // SAFETY: the GUID lives for the whole call.
                let _ = unsafe { PowerSetActiveScheme(None, Some(&self.0)) };
                println!("put back: {back:?}, now {:?}", read(&self.0));
            }
        }
        let plan = active().unwrap();
        let found = read(&plan).unwrap();
        println!("found {found:?}");
        let _restore = Restore(plan, found);
        let folder = crate::test_folder("boost");
        let config = config::Store::at(Some(folder.join("config.json")));
        set(&config, PowerMode::Quiet).unwrap();
        assert_eq!(read(&plan).unwrap(), (0, 0));
        set(&config, PowerMode::Performance).unwrap();
        assert_eq!(read(&plan).unwrap(), found);
        assert_eq!(config.get().boost_before.len(), 1);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
