//! The only file the UI talks to. Types are mirrored in `src/lib/ipc.ts`.
//! Arguments are enums or are checked here, so the UI cannot send anything else.
//! With `CC_MOCK=1` nothing on the laptop or in Windows is changed.

use crate::{
    config::{ColourName, Config, Light, Theme, Zones},
    firmware::{
        commands::{Brightness, FanMode, PowerMode, Query, Read, Write, Zone},
        decode,
        queue::Queue,
    },
    live::{Latest, Live},
    os::{
        battery, display, nvidia_power, power, process,
        system::{self, System},
    },
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use tauri::{AppHandle, Manager, State};

/// What the commands and the live loop work with.
pub struct Control {
    pub firmware: Queue,
    pub config: crate::config::Store,
    /// True with `CC_MOCK=1`.
    pub sample: bool,
    /// Set while the GPU is switched, so the live loop lets go of the NVIDIA driver.
    pub gpu_busy: AtomicBool,
    /// Set after the charge limit changed, so the live loop reads it again at once.
    pub limit_changed: AtomicBool,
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

    fn send_all(&self, writes: impl IntoIterator<Item = Write>) -> Result<(), String> {
        writes.into_iter().try_for_each(|write| self.send(write))
    }

    fn colour(&self, name: ColourName, zones: Zones) -> Result<(), String> {
        let light = self.config.get().light;
        self.send_all(colour_writes(zones, light.brightness))?;
        self.config.update(|c| {
            c.light.colour = Some(name);
            c.light.zones = Some(zones);
            if name == ColourName::Custom {
                c.light.custom = Some(zones);
            }
        })
    }

    fn brightness(&self, level: Brightness) -> Result<(), String> {
        self.send_all(brightness_writes(level))?;
        self.config.update(|c| c.light.brightness = Some(level))
    }

    fn breathing(&self, on: bool) -> Result<(), String> {
        self.send(Write::Breathing(on))?;
        // Without this the keyboard keeps the last shade of the effect.
        let light = self.config.get().light;
        if let (false, Some(zones)) = (on, light.zones) {
            self.send_all(colour_writes(zones, light.brightness))?;
        }
        self.config.update(|c| c.light.breathing = Some(on))
    }

    fn light_sleep(&self, seconds: u16) -> Result<(), String> {
        // The old app treats shorter times as a mistake.
        if (1..5).contains(&seconds) {
            return Err("the sleep timer needs at least 5 seconds".into());
        }
        self.send(Write::LightSleep((seconds > 0).then_some(seconds)))?;
        if let Some(level) = self.config.get().light.brightness {
            self.send_all(brightness_writes(level))?;
        }
        self.config.update(|c| c.light.sleep_s = Some(seconds))
    }

    fn light_restore(&self, on: bool) -> Result<(), String> {
        self.send(Write::BootColour(on))?;
        self.config.update(|c| c.light.restore = on)
    }

    fn query_charge_limit(&self) -> Result<decode::ChargeLimit, String> {
        let block = self.firmware.query(Query::ChargeLimit).map_err(|e| e.to_string())?;
        decode::charge_limit(&block).ok_or_else(|| "this laptop has no charge limit".into())
    }

    /// `None` charges to 100%. Only the laptop's own values are sent, and the result is read back.
    fn charge_limit(&self, limit: Option<(u8, u8)>) -> Result<decode::ChargeLimit, String> {
        let now = self.query_charge_limit()?;
        let (on, start, stop) = match limit {
            Some((start, stop)) => {
                if !now.starts.contains(&start) || !now.stops.contains(&stop) || start >= stop {
                    return Err(format!("{start} to {stop}% is not allowed"));
                }
                (true, start, stop)
            }
            // What the old app sends for a full charge.
            None => (false, 95, 100),
        };
        self.send(Write::ChargeLimit { on, start, stop })?;
        self.limit_changed.store(true, Ordering::Relaxed);
        let read = self.query_charge_limit()?;
        if read.on != on || (on && (read.start_pct, read.stop_pct) != (start, stop)) {
            return Err("the laptop did not keep the new charge limit".into());
        }
        Ok(read)
    }
}

const ZONES: [Zone; 3] = [Zone::Left, Zone::Middle, Zone::Right];

/// The colours, then "on" unless the light was turned off.
fn colour_writes(zones: Zones, level: Option<Brightness>) -> Vec<Write> {
    let mut writes: Vec<_> =
        ZONES.into_iter().zip(zones).map(|(zone, rgb)| Write::Colour(zone, rgb)).collect();
    if level != Some(Brightness::Off) {
        writes.push(Write::Backlight(true));
    }
    writes
}

fn brightness_writes(level: Brightness) -> [Write; 2] {
    [Write::Brightness(level), Write::Backlight(level != Brightness::Off)]
}

/// Everything chosen before, in the order the old app uses. Nothing chosen sends nothing.
fn restore_writes(light: &Light) -> Vec<Write> {
    let mut writes = Vec::new();
    if let Some(level) = light.brightness {
        writes.push(Write::Brightness(level));
    }
    if let Some(on) = light.breathing {
        writes.push(Write::Breathing(on));
    }
    if let Some(zones) = light.zones {
        writes.extend(colour_writes(zones, light.brightness));
    }
    // `colour_writes` sends "on" itself, never "off".
    match light.brightness {
        Some(Brightness::Off) => writes.push(Write::Backlight(false)),
        Some(_) if light.zones.is_none() => writes.push(Write::Backlight(true)),
        _ => {}
    }
    if let Some(seconds) = light.sleep_s {
        writes.push(Write::LightSleep((seconds > 0).then_some(seconds)));
    }
    writes
}

/// Once, when the app opens. Not while the old app runs: it would change it back.
pub fn restore_light(app: AppHandle) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        let light = control.config.get().light;
        if !light.restore || (!control.sample && process::old_app_is_running()) {
            return;
        }
        // Nothing to show it in: the next change reports a failing firmware.
        let _ = control.send_all(restore_writes(&light));
    });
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

#[tauri::command(async)]
pub fn set_colour(
    control: State<'_, Control>,
    name: ColourName,
    zones: Zones,
) -> Result<(), String> {
    control.colour(name, zones)
}

#[tauri::command(async)]
pub fn set_brightness(control: State<'_, Control>, level: Brightness) -> Result<(), String> {
    control.brightness(level)
}

#[tauri::command(async)]
pub fn set_breathing(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.breathing(on)
}

#[tauri::command(async)]
pub fn set_light_sleep(control: State<'_, Control>, seconds: u16) -> Result<(), String> {
    control.light_sleep(seconds)
}

#[tauri::command(async)]
pub fn set_light_restore(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.light_restore(on)
}

#[tauri::command(async)]
pub fn set_charge_limit(
    control: State<'_, Control>,
    limit: Option<(u8, u8)>,
) -> Result<decode::ChargeLimit, String> {
    control.charge_limit(limit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::mock::Mock;
    use std::sync::{Arc, Mutex};

    fn control() -> (Control, Arc<Mutex<Vec<Write>>>) {
        let mock = Mock::default();
        let written = mock.written.clone();
        let control = Control {
            firmware: Queue::start(|| Ok(mock)),
            // No folder: nothing is saved, which the light commands report.
            config: crate::config::Store::at(None),
            sample: true,
            gpu_busy: Default::default(),
            limit_changed: Default::default(),
        };
        (control, written)
    }

    #[test]
    fn brightness_sends_no_colour() {
        let (control, written) = control();
        let _ = control.brightness(Brightness::Off);
        let off = [Write::Brightness(Brightness::Off), Write::Backlight(false)];
        assert_eq!(*written.lock().unwrap(), off);
    }

    #[test]
    fn a_short_sleep_time_is_refused() {
        let (control, written) = control();
        assert!(control.light_sleep(3).is_err());
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn colours_do_not_turn_on_a_light_that_is_off() {
        assert_eq!(colour_writes([[1, 2, 3]; 3], Some(Brightness::Off)).len(), 3);
        assert_eq!(colour_writes([[1, 2, 3]; 3], None).last(), Some(&Write::Backlight(true)));
        assert!(restore_writes(&Light::default()).is_empty());
        let off = Light {
            zones: Some([[1, 2, 3]; 3]),
            brightness: Some(Brightness::Off),
            ..Light::default()
        };
        assert_eq!(restore_writes(&off).last(), Some(&Write::Backlight(false)));
    }

    #[test]
    fn charge_limit_takes_only_allowed_values_and_reads_back() {
        let (control, written) = control();
        for refused in [(45, 80), (60, 75), (80, 70), (80, 80)] {
            assert!(control.charge_limit(Some(refused)).is_err(), "{refused:?}");
        }
        assert!(written.lock().unwrap().is_empty());
        let limit = control.charge_limit(Some((60, 90))).unwrap();
        assert_eq!((limit.on, limit.start_pct, limit.stop_pct), (true, 60, 90));
        assert!(!control.charge_limit(None).unwrap().on);
        assert_eq!(
            written.lock().unwrap().last(),
            Some(&Write::ChargeLimit { on: false, start: 95, stop: 100 })
        );
    }
}
