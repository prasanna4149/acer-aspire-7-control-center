//! The only file the UI talks to. Types are mirrored in `src/lib/ipc.ts`.
//! Arguments are enums or are checked here, so the UI cannot send anything else.
//! With `CC_MOCK=1` nothing on the laptop or in Windows is changed.

use crate::{
    actions::{self, Why},
    config::{self, ChargeChoice, ColourName, Config, Light, Theme, Zones},
    firmware::{
        commands::{Brightness, FanMode, PowerMode, Query, Read, Write, Zone},
        decode,
        queue::Queue,
    },
    live::{Latest, Live},
    os::{
        autostart, battery, camera, display, nvidia_power, old_app, power, radios,
        system::{self, System},
        touchpad,
    },
    panes::{self, Popup},
};
use serde::Deserialize;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyLock {
    FnLock,
    WinLock,
    Swap,
}

/// The on/off settings of the app itself.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    KeepInTray,
    RestoreAfterSleep,
    NotifyMode,
    NotifyLocks,
    WarnHeat,
    WelcomeSeen,
}

/// Quick switches as a sample run keeps them, so that nothing in Windows changes.
#[derive(Clone, Copy)]
pub struct SampleSwitches {
    pub touchpad: bool,
    pub camera: bool,
    pub airplane: bool,
}

impl Default for SampleSwitches {
    fn default() -> Self {
        Self { touchpad: true, camera: true, airplane: false }
    }
}

/// What the commands and the live loop work with.
pub struct Control {
    pub firmware: Queue,
    pub config: crate::config::Store,
    /// True with `CC_MOCK=1`.
    pub sample: bool,
    /// Set while the GPU is switched, so the live loop lets go of the NVIDIA driver.
    pub gpu_busy: AtomicBool,
    /// Set after a change, so the live loop reads the slow values again at once.
    pub changed: AtomicBool,
    /// The modes sent since the app started. The laptop reports neither.
    pub sent: Mutex<(Option<PowerMode>, Option<FanMode>)>,
    pub sample_switches: Mutex<SampleSwitches>,
}

impl Control {
    pub fn new(firmware: Queue, config: config::Store, sample: bool) -> Self {
        Self {
            firmware,
            config,
            sample,
            gpu_busy: Default::default(),
            changed: Default::default(),
            sent: Default::default(),
            sample_switches: Default::default(),
        }
    }

    pub fn mark_changed(&self) {
        self.changed.store(true, Ordering::Relaxed);
    }

    pub fn sent(&self) -> (Option<PowerMode>, Option<FanMode>) {
        self.sent.lock().map(|sent| *sent).unwrap_or_default()
    }

    fn remember(&self, note: impl FnOnce(&mut (Option<PowerMode>, Option<FanMode>))) {
        if let Ok(mut sent) = self.sent.lock() {
            note(&mut sent);
        }
    }

    pub fn sample_switches(&self) -> SampleSwitches {
        self.sample_switches.lock().map(|s| *s).unwrap_or_default()
    }

    fn sample_switch(&self, change: impl FnOnce(&mut SampleSwitches)) -> Result<(), String> {
        change(&mut *self.sample_switches.lock().map_err(|_| "switches are locked")?);
        Ok(())
    }

    pub fn key_locks(&self) -> Result<decode::KeyLocks, String> {
        let block = self.firmware.query(Query::KeyLocks).map_err(|e| e.to_string())?;
        decode::key_locks(&block).ok_or_else(|| "this laptop has no key locks".into())
    }

    /// Changes one byte, sends all five back, and reads them again.
    fn set_key_lock(&self, lock: KeyLock, on: bool) -> Result<(), String> {
        let mut bytes = self.key_locks()?.raw;
        let (index, value) = match lock {
            KeyLock::FnLock => (0, if on { 1 } else { 2 }),
            // For the Windows key, 2 is locked.
            KeyLock::WinLock => (1, if on { 2 } else { 1 }),
            KeyLock::Swap => (2, if on { 1 } else { 2 }),
        };
        bytes[index] = value;
        self.send(Write::KeyLocks(bytes))?;
        self.changed.store(true, Ordering::Relaxed);
        if self.key_locks()?.raw != bytes {
            return Err("the laptop did not keep the key setting".into());
        }
        Ok(())
    }

    fn key_lock(&self, lock: KeyLock, on: bool) -> Result<(), String> {
        self.set_key_lock(lock, on)?;
        self.config.update(|c| {
            *match lock {
                KeyLock::FnLock => &mut c.keys.fn_lock,
                KeyLock::WinLock => &mut c.keys.win_lock,
                KeyLock::Swap => &mut c.keys.swap,
            } = Some(on);
        })
    }

    pub fn touchpad(&self) -> Option<bool> {
        if self.sample { Some(self.sample_switches().touchpad) } else { touchpad::is_on() }
    }

    pub fn set_touchpad(&self, on: bool) -> Result<(), String> {
        self.changed.store(true, Ordering::Relaxed);
        if self.sample { self.sample_switch(|s| s.touchpad = on) } else { touchpad::set(on) }
    }

    pub fn set_camera(&self, on: bool) -> Result<(), String> {
        self.changed.store(true, Ordering::Relaxed);
        if self.sample {
            return self.sample_switch(|s| s.camera = on);
        }
        if camera::is_on() == on {
            return Ok(());
        }
        self.send(Write::Camera(on))?;
        for _ in 0..30 {
            if camera::is_on() == on {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(100));
        }
        Err("the camera did not change".into())
    }

    fn set_airplane(&self, on: bool) -> Result<(), String> {
        self.changed.store(true, Ordering::Relaxed);
        if self.sample {
            return self.sample_switch(|s| s.airplane = on);
        }
        let changed = radios::set_airplane(on, &self.config.get().radios_off)?;
        if on && !changed.is_empty() {
            self.config.update(|c| c.radios_off = changed)?;
        }
        Ok(())
    }

    /// Puts the chosen settings back after a start, sleep or charger change. Never asks for
    /// admin rights, so the NVIDIA GPU is left as it is.
    pub fn reapply(&self, why: Why) -> Result<(), String> {
        let config = self.config.get();
        let mut result = Ok(());
        // Every step is tried, and the first failure is reported.
        let mut keep = |step: Result<(), String>| {
            if result.is_ok() {
                result = step;
            }
        };
        for write in actions::reapply_writes(&config, why) {
            let sent = self.send(write);
            if sent.is_ok() {
                match write {
                    Write::Power(mode) => {
                        self.remember(|s| s.0 = Some(mode));
                        if !self.sample {
                            keep(power::set(mode).map_err(|e| format!("Windows: {e}")));
                        }
                    }
                    Write::Fan(mode) => self.remember(|s| s.1 = Some(mode)),
                    _ => {}
                }
            }
            keep(sent);
        }
        if let (true, false, Some(plugged_in)) =
            (config.match_charger, self.sample, battery::plugged_in())
        {
            keep(display::match_charger(plugged_in));
        }
        if why != Why::Charger && (why == Why::Start || config.restore_after_sleep) {
            let chosen = [
                (KeyLock::FnLock, config.keys.fn_lock),
                (KeyLock::WinLock, config.keys.win_lock),
                (KeyLock::Swap, config.keys.swap),
            ];
            for (lock, on) in chosen {
                let Some(on) = on else { continue };
                let differs = self.key_locks().map(|now| match lock {
                    KeyLock::FnLock => now.fn_lock != on,
                    KeyLock::WinLock => now.win_lock != on,
                    KeyLock::Swap => now.swap != on,
                });
                if differs == Ok(true) {
                    keep(self.set_key_lock(lock, on));
                }
            }
            if let Some(choice) = config.charge {
                let differs = self.query_charge_limit().map(|now| {
                    now.on != choice.on
                        || (choice.on
                            && (now.start_pct, now.stop_pct) != (choice.start, choice.stop))
                });
                if differs == Ok(true) {
                    keep(
                        self.charge_limit(choice.on.then_some((choice.start, choice.stop)))
                            .map(drop),
                    );
                }
            }
        }
        result
    }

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
    pub fn power_mode(&self, mode: PowerMode) -> Result<Option<String>, String> {
        // First, so that a refused permission leaves the mode as it was.
        self.switch_gpu(mode != PowerMode::PowerSaving)?;
        self.send(Write::Power(mode))?;
        self.remember(|s| s.0 = Some(mode));
        self.config.update(|c| c.power_mode = Some(mode))?;
        if self.sample {
            return Ok(None);
        }
        Ok(power::set(mode).err().map(|e| format!("The laptop mode changed, but not Windows: {e}")))
    }

    pub fn fan_mode(&self, mode: FanMode) -> Result<(), String> {
        self.send(Write::Fan(mode))?;
        self.remember(|s| s.1 = Some(mode));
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

    pub fn brightness(&self, level: Brightness) -> Result<(), String> {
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
        self.changed.store(true, Ordering::Relaxed);
        let read = self.query_charge_limit()?;
        if read.on != on || (on && (read.start_pct, read.stop_pct) != (start, stop)) {
            return Err("the laptop did not keep the new charge limit".into());
        }
        // Not saved is not a failure: the laptop itself keeps the limit.
        let _ = self.config.update(|c| c.charge = Some(ChargeChoice { on, start, stop }));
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
pub fn restore_writes(light: &Light) -> Vec<Write> {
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

#[tauri::command(async)]
pub fn set_key_lock(control: State<'_, Control>, lock: KeyLock, on: bool) -> Result<(), String> {
    control.key_lock(lock, on)
}

#[tauri::command(async)]
pub fn set_touchpad(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.set_touchpad(on)
}

#[tauri::command(async)]
pub fn set_camera(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.set_camera(on)
}

/// Opens the Windows page instead when the app may not switch the radios.
#[tauri::command(async)]
pub fn set_airplane(app: AppHandle, control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.set_airplane(on).inspect_err(|_| {
        let _ =
            std::process::Command::new("explorer").arg("ms-settings:network-airplanemode").spawn();
    })?;
    panes::popup(&app, Popup::Airplane { on });
    Ok(())
}

#[tauri::command(async)]
pub fn set_option(control: State<'_, Control>, option: Setting, on: bool) -> Result<(), String> {
    control.mark_changed();
    control.config.update(|c| {
        *match option {
            Setting::KeepInTray => &mut c.keep_in_tray,
            Setting::RestoreAfterSleep => &mut c.restore_after_sleep,
            Setting::NotifyMode => &mut c.notify_mode,
            Setting::NotifyLocks => &mut c.notify_locks,
            Setting::WarnHeat => &mut c.warn_heat,
            Setting::WelcomeSeen => &mut c.welcome_seen,
        } = on;
    })
}

#[tauri::command(async)]
pub fn set_autostart(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.mark_changed();
    if control.sample { Ok(()) } else { autostart::set(on) }
}

/// Windows asks for admin permission.
#[tauri::command(async)]
pub fn set_old_app(control: State<'_, Control>, off: bool) -> Result<(), String> {
    control.mark_changed();
    if !control.sample {
        old_app::set_blocked(off)?;
    }
    control.config.update(|c| c.old_app_off = off)
}

/// Saves the settings to the Downloads folder and answers with the file.
#[tauri::command(async)]
pub fn export_settings(app: AppHandle, control: State<'_, Control>) -> Result<String, String> {
    let folder = app.path().download_dir().map_err(|e| e.to_string())?;
    let path = folder.join("control-center-settings.json");
    let text = serde_json::to_vec_pretty(&control.config.get()).map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| format!("not saved: {e}"))?;
    Ok(path.display().to_string())
}

/// Takes the choices from a backup and applies them. What belongs to this computer stays.
#[tauri::command(async)]
pub fn import_settings(
    app: AppHandle,
    control: State<'_, Control>,
    text: String,
) -> Result<(), String> {
    let backup = config::parse_backup(&text)?;
    control.config.update(|c| {
        let (seen, old_app_off, radios_off) =
            (c.welcome_seen, c.old_app_off, std::mem::take(&mut c.radios_off));
        *c = backup;
        c.welcome_seen = seen;
        c.old_app_off = old_app_off;
        c.radios_off = radios_off;
    })?;
    app.state::<actions::Events>().send(actions::Event::Start);
    let _ = app.emit("config:changed", ());
    Ok(())
}

#[tauri::command(async)]
pub fn open_logs() -> Result<(), String> {
    let folder = std::env::var_os("APPDATA").ok_or("no settings folder")?;
    let folder = std::path::PathBuf::from(folder).join("ControlCenter");
    std::process::Command::new("explorer").arg(folder).spawn().map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_popup(latest: State<'_, panes::Popups>) -> Option<Popup> {
    latest.latest()
}

#[tauri::command(async)]
pub fn show_main(app: AppHandle) {
    panes::open_main(&app);
}

/// Only with `CC_MOCK=1`: acts as if a key was pressed, to check the popups. Code 0 stands for a
/// click on the tray icon.
#[tauri::command(async)]
pub fn sample_key(app: AppHandle, control: State<'_, Control>, code: u16) {
    match code {
        _ if !control.sample => {}
        0 => panes::toggle_flyout(&app),
        _ => app.state::<actions::Events>().send(actions::Event::Key(code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::mock::Mock;
    use std::sync::{Arc, Mutex};

    fn control() -> (Control, Arc<Mutex<Vec<Write>>>) {
        let mock = Mock::default();
        let written = mock.written.clone();
        // No folder: nothing is saved, which the light commands report.
        let control = Control::new(Queue::start(|| Ok(mock)), config::Store::at(None), true);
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
    fn a_key_lock_change_keeps_the_other_bytes() {
        let (control, written) = control();
        control.set_key_lock(KeyLock::WinLock, true).unwrap();
        assert_eq!(*written.lock().unwrap(), [Write::KeyLocks([2, 2, 2, 0, 0])]);
        control.set_key_lock(KeyLock::FnLock, true).unwrap();
        assert_eq!(written.lock().unwrap().last(), Some(&Write::KeyLocks([1, 2, 2, 0, 0])));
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
