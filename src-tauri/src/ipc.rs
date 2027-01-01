//! The only file the UI talks to. Types are mirrored in `src/lib/ipc.ts`.
//! Arguments are enums or are checked here, so the UI cannot send anything else.
//! With `CC_MOCK=1` nothing on the laptop or in Windows is changed.

use crate::{
    config::{Config, Theme},
    firmware::{
        commands::{FanMode, PowerMode, Query, Read, Write},
        decode,
        queue::Queue,
    },
    live::{Latest, Live},
    os::{
        battery, display, nvidia_power, power,
        system::{self, System},
    },
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use tauri::State;

/// What the commands and the live loop work with.
pub struct Control {
    pub firmware: Queue,
    pub config: crate::config::Store,
    /// True with `CC_MOCK=1`.
    pub sample: bool,
    /// Set while the GPU is switched, so the live loop lets go of the NVIDIA driver.
    pub gpu_busy: AtomicBool,
}

impl Control {
    fn send(&self, command: Write) -> Result<(), String> {
        self.firmware.write(command).map_err(|e| e.to_string())
    }

    /// Does nothing when the GPU already is as wanted. Windows asks for permission otherwise.
    fn switch_gpu(&self, on: bool) -> Result<(), String> {
        if self.sample || nvidia_power::is_off() != on {
            return Ok(());
        }
        if !on {
            let reply = self.firmware.query(Query::Capabilities).map_err(|e| e.to_string())?;
            if !decode::capabilities(&reply).nvidia_off {
                return Err("this laptop cannot switch the NVIDIA GPU off".into());
            }
        }
        self.gpu_busy.store(true, Ordering::Relaxed);
        // One round of the live loop, so that it has closed the driver.
        thread::sleep(Duration::from_millis(1500));
        let result = nvidia_power::request(on);
        self.gpu_busy.store(false, Ordering::Relaxed);
        result
    }

    /// An `Ok` text is a warning: the laptop mode changed, something after it did not.
    fn power_mode(&self, mode: PowerMode) -> Result<Option<String>, String> {
        // First, so that a refused permission leaves the mode as it was.
        self.switch_gpu(mode != PowerMode::PowerSaving)?;
        self.send(Write::Power(mode))?;
        self.config.update(|c| c.power_mode = Some(mode))?;
        if self.sample {
            return Ok(None);
        }
        Ok(power::set(mode).err().map(|e| format!("The laptop mode changed, but not Windows: {e}")))
    }

    fn fan_mode(&self, mode: FanMode) -> Result<(), String> {
        self.send(Write::Fan(mode))?;
        self.config.update(|c| c.fan_mode = Some(mode))
    }
}

#[tauri::command]
pub fn get_live(latest: State<'_, Latest>) -> Live {
    latest.0.lock().map(|live| live.clone()).unwrap_or_default()
}

/// Off the main thread: asking the drives can take a moment.
#[tauri::command(async)]
pub fn get_system() -> System {
    system::read()
}

#[tauri::command]
pub fn get_config(control: State<'_, Control>) -> Config {
    control.config.get()
}

#[tauri::command]
pub fn set_theme(control: State<'_, Control>, theme: Theme) -> Result<(), String> {
    control.config.update(|c| c.theme = Some(theme))
}

#[tauri::command(async)]
pub fn set_power_mode(
    control: State<'_, Control>,
    mode: PowerMode,
) -> Result<Option<String>, String> {
    control.power_mode(mode)
}

#[tauri::command(async)]
pub fn turn_gpu_on(control: State<'_, Control>) -> Result<(), String> {
    control.switch_gpu(true)
}

#[tauri::command(async)]
pub fn set_fan_mode(control: State<'_, Control>, mode: FanMode) -> Result<(), String> {
    control.fan_mode(mode)
}

#[tauri::command(async)]
pub fn get_fan_curve(control: State<'_, Control>) -> Result<decode::FanCurve, String> {
    let block = control.firmware.read(Read::FanCurve).map_err(|e| e.to_string())?;
    Ok(decode::fan_curve(&block))
}

#[tauri::command(async)]
pub fn set_refresh_rate(control: State<'_, Control>, hz: u32) -> Result<(), String> {
    if control.sample { Ok(()) } else { display::set_refresh_hz(hz) }
}

#[tauri::command(async)]
pub fn set_match_charger(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.config.update(|c| c.match_charger = on)?;
    match battery::plugged_in() {
        Some(plugged_in) if on && !control.sample => display::match_charger(plugged_in),
        _ => Ok(()),
    }
}
