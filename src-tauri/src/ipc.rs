//! The only file the UI talks to. Types are mirrored in `src/lib/ipc.ts`.
//! Arguments are enums or are checked here, so the UI cannot send anything else.
//! With `CC_MOCK=1` nothing on the laptop or in Windows is changed.

pub mod application;
pub mod automatic;
pub mod devices;
pub mod help;
pub mod light;
pub mod overlay;
pub mod shortcuts;

use crate::{
    actions::{self, Why},
    config::{self, ChargeChoice, ChargeOnce, ColourName, Config, Light, Theme, Zones},
    curve::{self, Curve, SafeCurve},
    effects::Glow,
    firmware::{
        Error,
        commands::{Brightness, FanMode, PowerMode, Query, Read, Write, Zone},
        decode,
        queue::Queue,
    },
    gpu_switch::{Gate, Intent},
    health::{Day, Health},
    history::{History, Sample},
    live::{Latest, Live},
    os::{
        autostart, battery,
        boost::{self, Boost},
        camera, display, gpu_choice,
        links::Link,
        log, nvidia_power, old_app, power, process, radios,
        system::{self, System},
        touchpad,
    },
    panes::{self, Popup},
    profiles::{self, Profile},
    when::Rule,
};
use serde::{Deserialize, Serialize};
use std::{
    sync::{
        Arc, Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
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
    FullWhenHot,
    WelcomeSeen,
    TrayTemp,
    AskVersion,
}

/// Quick switches as a sample run keeps them, so that nothing in Windows changes.
#[derive(Clone, Copy)]
pub struct SampleSwitches {
    pub touchpad: bool,
    pub camera: bool,
    pub airplane: bool,
    /// Charger and battery level, when set with `sample_power`.
    pub power: Option<(bool, u8)>,
    pub screen_pct: u8,
    pub refresh_hz: u32,
}

impl Default for SampleSwitches {
    fn default() -> Self {
        Self {
            touchpad: true,
            camera: true,
            airplane: false,
            power: None,
            screen_pct: 80,
            refresh_hz: 60,
        }
    }
}

/// After a start or sleep the laptop may not answer at once.
const SETTLING: Duration = Duration::from_secs(30);

/// How long the button runs both fans at full speed.
const FULL_FOR: Duration = Duration::from_secs(60);

/// Both fans at full speed for a while. The chosen fan mode stays saved and comes back afterwards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Full {
    /// The user asked for it.
    Until(Instant),
    /// Until the laptop has cooled down.
    Hot,
}

/// `Full`, for the UI.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct FullNow {
    /// Empty while it lasts as long as the laptop is hot.
    left_s: Option<u64>,
}

/// What the commands and the live loop work with.
pub struct Control {
    pub application: application::Application,
    pub firmware: Queue,
    pub config: crate::config::Store,
    /// True with `CC_MOCK=1`.
    pub sample: bool,
    /// False on another laptop model: readings only.
    pub known: bool,
    /// The last start or wake-up. Readings may fail for a moment after it.
    awake_since: Mutex<Instant>,
    /// Set while the GPU is switched, so the live loop lets go of the NVIDIA driver.
    pub gpu_busy: Arc<AtomicBool>,
    pub gpu_gate: Gate,
    /// Set after a change, so the live loop reads the slow values again at once.
    pub changed: AtomicBool,
    /// The modes sent since the app started. The laptop reports neither.
    pub sent: Mutex<(Option<PowerMode>, Option<FanMode>)>,
    full: Mutex<Option<Full>>,
    pub sample_switches: Mutex<SampleSwitches>,
    /// For the moving light.
    pub glow: Glow,
    /// Held while modes, curve, light and key locks are sent, so that two changes do not mix.
    turn: Mutex<()>,
    /// Held while the GPU is switched. Not `turn`: Windows may wait a minute for an answer.
    gpu_turn: Arc<Mutex<()>>,
    /// The external mouse, for profiles. Empty in tests.
    pub mouse: OnceLock<devices::Port>,
    /// The hotter chip, as the live loop last read it.
    hottest: Mutex<Option<(Instant, u32, bool)>>,
}

impl Control {
    pub fn new(firmware: Queue, config: config::Store, sample: bool, known: bool) -> Self {
        Self {
            application: application::Application::open(&config, sample),
            firmware,
            config,
            sample,
            known,
            awake_since: Mutex::new(Instant::now()),
            gpu_busy: Default::default(),
            gpu_gate: Gate::default(),
            changed: Default::default(),
            sent: Default::default(),
            full: Default::default(),
            sample_switches: Default::default(),
            glow: Default::default(),
            turn: Default::default(),
            gpu_turn: Default::default(),
            mouse: Default::default(),
            hottest: Default::default(),
        }
    }

    fn turn(&self) -> MutexGuard<'_, ()> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn settling(&self) {
        *self.awake_since.lock().unwrap_or_else(PoisonError::into_inner) = Instant::now();
    }

    pub fn is_settled(&self) -> bool {
        self.awake_since.lock().unwrap_or_else(PoisonError::into_inner).elapsed() > SETTLING
    }

    /// Charger connected, and the battery level in percent.
    pub fn power_now(&self) -> Option<(bool, u8)> {
        self.sample_switches().power.or_else(battery::now)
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
        let _turn = self.turn();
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

    /// Puts a lost start-up entry back: removing the app, or an update from 0.2.0 or older, deletes it.
    /// A development build never registers itself.
    pub fn keep_autostart(&self) -> Result<(), String> {
        let wanted = self.config.get().wants_autostart();
        if self.sample || cfg!(debug_assertions) || !wanted || autostart::is_on() {
            return Ok(());
        }
        autostart::set(true)
    }

    fn set_airplane(&self, on: bool) -> Result<(), String> {
        self.changed.store(true, Ordering::Relaxed);
        if self.sample {
            return self.sample_switch(|s| s.airplane = on);
        }
        let changed = radios::set_airplane(on, &self.config.get().radios_off)?;
        match (on, changed.is_empty()) {
            // Already on: what it turned off before still counts.
            (true, true) => Ok(()),
            (true, false) => self.config.update(|c| c.radios_off = changed),
            // They are on again, so the next time starts afresh.
            (false, _) => self.config.update(|c| c.radios_off.clear()),
        }
    }

    /// Puts the chosen settings back after a start, sleep or charger change. Never asks for
    /// admin rights, so the NVIDIA GPU is left as it is.
    pub fn reapply(&self, why: Why) -> Result<(), String> {
        self.reapply_with(why, || {
            if self.sample { Ok(None) } else { nvidia_power::SwitchGuard::take().map(Some) }
        })
    }

    fn reapply_with<G>(
        &self,
        why: Why,
        take_helper: impl FnOnce() -> Result<G, String>,
    ) -> Result<(), String> {
        // The GPU switch uses the same lock order: GPU first, then firmware settings.
        let gpu = self.gpu_turn.lock().unwrap_or_else(PoisonError::into_inner);
        // The old app may have started while this restore waited for the GPU.
        if !self.sample && process::old_app_is_running() {
            return Ok(());
        }
        // An elevated helper from an earlier app process can still be switching the GPU.
        // Hold its cross-process lock through the firmware writes, not just while checking it.
        let helper = take_helper()?;
        let turn = self.turn();
        let config = self.config.get();
        let mut result = Ok(());
        // Every step is tried, and the first failure is reported.
        let mut keep = |step: Result<(), String>| {
            if result.is_ok() {
                result = step;
            }
        };
        let recovery = self.application.latest().filter(|r| why == Why::Start && r.interrupted());
        let writes = if self.known { actions::reapply_writes(&config, why) } else { Vec::new() };
        if why != Why::Start || config.light.restore {
            self.glow.repaint();
        }
        for write in writes {
            if recovery.as_ref().is_some_and(|r| r.hold_write(write))
                && !(matches!(write, Write::Fan(_)) && config.fans_full)
            {
                continue;
            }
            let sent = match write {
                Write::Fan(mode) => self.follow_fans(Some(mode), config.curve),
                _ => self.send(write),
            };
            if let (Write::Power(mode), true) = (write, sent.is_ok()) {
                self.remember(|s| s.0 = Some(mode));
                if !self.sample {
                    keep(power::set(mode).map_err(|e| format!("Windows: {e}")));
                    keep(boost::set(&self.config, mode).map_err(|e| format!("Boost: {e}")));
                }
            }
            keep(sent);
        }
        if self.known && config.fan_mode.is_none() {
            if self.full().is_some() {
                // The laptop may have forgotten it.
                keep(self.follow_fans(None, None));
            } else if config.fans_full {
                // The app ended before it could put the fans back.
                keep(self.send_fans(FanMode::Automatic, None));
            }
        }
        drop(turn);
        drop(helper);
        drop(gpu);
        if let (true, false, Some(plugged_in)) =
            (config.match_charger, self.sample, battery::plugged_in())
        {
            // A rule with a screen rate decides instead.
            if !profiles::rules_screen(&config, plugged_in) {
                keep(display::match_charger(plugged_in));
            }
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
            let _turn = self.turn();
            let current = self.config.get();
            let full = ChargeChoice { on: false, start: 95, stop: 100 };
            let choice = if current.charge_once.is_some() {
                match self.query_charge_limit() {
                    Ok(now) if now.on => {
                        // A restore may have worked just before a crash or a failed save. Never
                        // turn the limit off again when the laptop already has a limit.
                        keep(self.config.update(|c| {
                            c.charge_once = None;
                            c.charge = Some(ChargeChoice {
                                on: true,
                                start: now.start_pct,
                                stop: now.stop_pct,
                            });
                        }));
                        None
                    }
                    Ok(_) => Some(full),
                    Err(error) => {
                        // A failed read is not evidence that the limit is still off.
                        keep(Err(error));
                        None
                    }
                }
            } else if recovery.as_ref().is_some_and(application::Report::hold_charge) {
                None
            } else {
                current.charge
            };
            if let Some(choice) = choice {
                let differs = self.query_charge_limit().map(|now| {
                    now.on != choice.on
                        || (choice.on
                            && (now.start_pct, now.stop_pct) != (choice.start, choice.stop))
                });
                if differs == Ok(true) {
                    keep(
                        self.send_limit_locked(choice.on.then_some((choice.start, choice.stop)))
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

    /// Does nothing when the GPU already is as wanted. Without the tasks of
    /// `gpu_task` Windows has to ask for permission, which `may_ask` allows. Keep the answer until the
    /// mode is sent, so that the next change cannot overtake this one.
    fn switch_gpu(
        &self,
        on: bool,
        may_ask: bool,
        intent: Intent,
    ) -> Result<MutexGuard<'_, ()>, String> {
        if !self.known {
            return Err(Error::OtherLaptop.to_string());
        }
        let as_wanted = || self.sample || nvidia_power::is_off() != on;
        // First, also when the GPU looks right: a switch under way may be about to change that, and the
        // mode chosen last has to win.
        let one = self.gpu_turn.lock().unwrap_or_else(PoisonError::into_inner);
        if !self.sample {
            // A helper may outlive a timed-out request or even the previous app process.
            drop(nvidia_power::SwitchGuard::take()?);
        }
        if matches!(intent, Intent::Manual) {
            self.gpu_gate.clear();
        }
        if as_wanted() {
            if let Intent::Retry(id) = intent
                && !self.gpu_gate.cancel(id)
            {
                return Err("GPU request expired or cancelled".into());
            }
            return Ok(one);
        }
        if !on {
            let reply = self.firmware.query(Query::Capabilities).map_err(|e| e.to_string())?;
            if !decode::capabilities(&reply).nvidia_off {
                return Err("this laptop cannot switch the NVIDIA GPU off".into());
            }
        }
        let released = self.gpu_gate.wait(Duration::from_secs(5), || {
            self.gpu_busy.store(true, Ordering::Release);
            self.mark_changed();
        });
        let ready = released.and_then(|_| {
            if on {
                return Ok(());
            }
            if !self.firmware.health().connected {
                return Err(Error::Disconnected.to_string());
            }
            self.gpu_gate.authorize(intent, crate::gpu::workload, crate::os::ask::gpu_off)
        });
        if let Err(error) = ready {
            self.gpu_busy.store(false, Ordering::Release);
            self.mark_changed();
            return Err(error);
        }
        let way = if on { "on" } else { "off" };
        log::line(format!("switching the NVIDIA GPU {way}"));
        let result = log::failed("the switch", nvidia_power::request(on, may_ask));
        if result.is_ok() {
            log::line(format!("the NVIDIA GPU is {way}"));
        }
        if result.is_err() && nvidia_power::SwitchGuard::take().is_err() {
            let (turn, busy) = (self.gpu_turn.clone(), self.gpu_busy.clone());
            if thread::Builder::new()
                .spawn(move || {
                    wait_for_gpu(turn, busy, || nvidia_power::SwitchGuard::take().is_ok());
                })
                .is_err()
                && nvidia_power::SwitchGuard::take().is_ok()
            {
                self.gpu_busy.store(false, Ordering::Release);
            }
        } else {
            self.gpu_busy.store(false, Ordering::Release);
        }
        self.mark_changed();
        result.map(|()| one)
    }

    /// An `Ok` text is a warning: the laptop mode changed, something after it did not.
    pub fn power_mode(&self, mode: PowerMode, may_ask: bool) -> Result<Option<String>, String> {
        // First, so that a refused permission leaves the mode as it was.
        let _gpu = self.switch_gpu(mode != PowerMode::PowerSaving, may_ask, Intent::Manual)?;
        let _turn = self.turn();
        let result = self.send_mode(mode);
        // The laptop may have put its own curve back.
        let fans = match result {
            Ok(_) => self.follow_fans(self.sent().1, self.config.get().curve),
            Err(_) => Ok(()),
        };
        Ok(joined([result?, fans.err()]))
    }

    fn send_mode(&self, mode: PowerMode) -> Result<Option<String>, String> {
        self.send(Write::Power(mode))?;
        self.remember(|s| s.0 = Some(mode));
        let saved = self.config.update(|c| c.power_mode = Some(mode));
        let windows = if self.sample { Ok(()) } else { power::set(mode) };
        let windows = windows.map_err(|e| format!("The laptop mode changed, but not Windows: {e}"));
        let boost = if self.sample { Ok(()) } else { boost::set(&self.config, mode) };
        let boost = boost.map_err(|e| format!("The boost setting did not change: {e}"));
        Ok(joined([windows.and(saved).err(), boost.err()]))
    }

    /// Saved first. Before a mode was sent there is nothing to change yet.
    fn set_boost(&self, chosen: Boost) -> Result<(), String> {
        if !self.known {
            return Err(Error::OtherLaptop.to_string());
        }
        let _turn = self.turn();
        self.config.update(|c| c.boost = chosen)?;
        match self.sent().0 {
            Some(mode) if !self.sample => boost::set(&self.config, mode),
            _ => Ok(()),
        }
    }

    pub fn full(&self) -> Option<Full> {
        *self.full.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn full_now(&self) -> Option<FullNow> {
        Some(FullNow {
            left_s: match self.full()? {
                Full::Until(end) => {
                    let left = end.saturating_duration_since(Instant::now());
                    Some(left.as_millis().div_ceil(1000) as u64)
                }
                Full::Hot => None,
            },
        })
    }

    fn note_full(&self, full: Option<Full>) {
        *self.full.lock().unwrap_or_else(PoisonError::into_inner) = full;
        if self.config.get().fans_full != full.is_some() {
            self.mark_changed();
            // Not saved is written down by `update`. The fans come first.
            let _ = self.config.update(|c| c.fans_full = full.is_some());
        }
    }

    /// Both fans at full speed, for a minute or, with `hot`, until `end_full`.
    pub fn start_full(&self, hot: bool) -> Result<(), String> {
        if !self.sample && process::old_app_is_running() {
            return Err("the old Control Center is running and sets the fans itself".into());
        }
        let _turn = self.turn();
        let before = self.full();
        if before == Some(Full::Hot) {
            return Ok(());
        }
        if !hot && before.is_none() {
            let recorded = self.config.get().fans_full;
            if let Err(error) = self.config.update(|c| c.fans_full = true) {
                let _ = self.config.update(|c| c.fans_full = recorded);
                return Err(error);
            }
        }
        // Noted first, so that a crash in between cannot leave the fans like this.
        self.note_full(Some(if hot { Full::Hot } else { Full::Until(Instant::now() + FULL_FOR) }));
        self.mark_changed();
        match self.firmware.write(Write::Fan(FanMode::Maximum)) {
            Ok(()) => Ok(()),
            Err(error) => {
                // An already-started command may still finish, so it must still be put back.
                if error != Error::Unfinished {
                    self.note_full(before);
                }
                Err(error.to_string())
            }
        }
    }

    /// Back to the chosen fan mode, or to Automatic without one.
    pub fn end_full(&self) -> Result<(), String> {
        let _turn = self.turn();
        if self.full().is_none() {
            return Ok(());
        }
        let config = self.config.get();
        let mode = self.sent().1.or(config.fan_mode).unwrap_or(FanMode::Automatic);
        self.mark_changed();
        self.send_fans(mode, config.curve)
    }

    /// After one that failed, the next try is a minute later.
    pub fn end_full_when_due(&self) -> Result<(), String> {
        match self.full() {
            Some(Full::Until(end)) if end <= Instant::now() => self.end_full().inspect_err(|_| {
                if self.full().is_some() {
                    self.note_full(Some(Full::Until(Instant::now() + FULL_FOR)));
                }
            }),
            _ => Ok(()),
        }
    }

    /// For changes that are not about the fans: full speed goes on, and the choice waits for its end.
    fn follow_fans(&self, chosen: Option<FanMode>, curve: Option<Curve>) -> Result<(), String> {
        if self.full().is_none() {
            return chosen.map_or(Ok(()), |mode| self.send_fans(mode, curve));
        }
        self.send(Write::Fan(FanMode::Maximum))?;
        if chosen.is_some() {
            self.remember(|s| s.1 = chosen);
        }
        Ok(())
    }

    pub fn fan_mode(&self, mode: FanMode) -> Result<(), String> {
        let _turn = self.turn();
        self.send_fans(mode, self.config.get().curve)?;
        self.config.update(|c| c.fan_mode = Some(mode))
    }

    /// Check again under the write lock so a concurrent choice or rescue wins.
    pub fn fallback_fans(&self) -> Result<bool, String> {
        let _turn = self.turn();
        if !self.known || self.full().is_some() || self.sent().1 != Some(FanMode::Custom) {
            return Ok(false);
        }
        self.send_fans(FanMode::Automatic, None)?;
        self.config
            .update(|c| c.fan_mode = Some(FanMode::Automatic))
            .map_err(|why| format!("Automatic was sent but could not be saved. {why}"))?;
        Ok(true)
    }

    /// Checks and sends a curve, and turns on the mode that follows it.
    fn fan_curve(&self, curve: Curve) -> Result<(), String> {
        SafeCurve::new(curve)?;
        let _turn = self.turn();
        self.send_fans(FanMode::Custom, Some(curve))?;
        self.config.update(|c| {
            c.curve = Some(curve);
            c.fan_mode = Some(FanMode::Custom);
        })
    }

    /// Ends full speed, and then Custom gets its curve first. If the laptop does not take it, the fans go to Automatic.
    fn send_fans(&self, mode: FanMode, curve: Option<Curve>) -> Result<(), String> {
        let curve = curve.filter(|_| mode == FanMode::Custom);
        if let Err(why) = curve.map_or(Ok(()), |curve| self.send_curve(curve)) {
            let safe = self.send(Write::Fan(FanMode::Automatic));
            if let Err(also) = safe {
                return Err(format!("{why}. Automatic fans failed too: {also}"));
            }
            self.note_full(None);
            self.remember(|s| s.1 = Some(FanMode::Automatic));
            let _ = self.config.update(|c| c.fan_mode = Some(FanMode::Automatic));
            return Err(format!("{why}. The fans are on Automatic now"));
        }
        self.send(Write::Fan(mode))?;
        self.note_full(None);
        self.remember(|s| s.1 = Some(mode));
        Ok(())
    }

    fn send_curve(&self, curve: Curve) -> Result<(), String> {
        let curve = SafeCurve::new(curve)?;
        let read = || self.firmware.read(Read::FanCurve).map_err(|e| e.to_string());
        if !curve::is_known(&read()?) {
            return Err("the laptop has another kind of fan curve".into());
        }
        self.send(Write::FanCurve(curve))?;
        if curve.is_in(&read()?) {
            Ok(())
        } else {
            Err("the laptop did not keep the fan curve".into())
        }
    }

    fn apply_light(&self, profile: &Profile) -> Result<(), String> {
        let parts = profile.light;
        if parts == Default::default() {
            return Ok(());
        }
        let _turn = self.turn();
        let now = self.config.get().light;
        // Parts the profile leaves alone are sent as they are, because the others depend on them.
        let (colour, zones) = (parts.colour.or(now.colour), parts.zones.or(now.zones));
        // A profile without an effect means a still light, unless it has no colour either.
        let colour_set = parts.colour.is_some() || parts.breathing == Some(true);
        let mut light = Light {
            colour,
            zones,
            brightness: parts.brightness.or(now.brightness),
            breathing: parts.breathing.or(now.breathing),
            effect: if colour_set { parts.effect } else { parts.effect.or(now.effect) },
            custom: if colour == Some(ColourName::Custom) { zones } else { now.custom },
            ..now
        };
        if light.effect.is_some() {
            light.breathing = light.breathing.map(|_| false);
        }
        self.send_all(restore_writes(&Light { sleep_s: None, ..light.clone() }))?;
        self.glow.repaint();
        self.config.update(|c| c.light = light)
    }

    /// Changes one profile to the choices in use now, or adds it.
    fn keep_as(&self, name: String) -> Result<(), String> {
        let config = self.config.get();
        let mut profile = Profile::from_now(name, &config, self.profile_rate());
        if let Some(old) = profiles::find(&config, &profile.name) {
            profile = profile.with_extras_of(old, &self.extras_now(&config));
        }
        self.config.update(|c| match c.profiles.iter_mut().find(|p| p.name == profile.name) {
            Some(old) => *old = profile,
            None => c.profiles.push(profile),
        })
    }

    fn send_all(&self, writes: impl IntoIterator<Item = Write>) -> Result<(), String> {
        writes.into_iter().try_for_each(|write| self.send(write))
    }

    fn colour(&self, name: ColourName, zones: Zones) -> Result<(), String> {
        let _turn = self.turn();
        let light = self.config.get().light;
        self.send_all(colour_writes(zones, light.brightness))?;
        self.glow.repaint();
        self.config.update(|c| light::after_colour(&mut c.light, name, zones))
    }

    pub fn brightness(&self, level: Brightness) -> Result<(), String> {
        let _turn = self.turn();
        self.send_all(brightness_writes(level))?;
        let light = Light { brightness: Some(level), ..self.config.light() };
        self.send_all(light::built_in(&light))?;
        self.glow.repaint();
        self.config.update(|c| c.light.brightness = Some(level))
    }

    fn breathing(&self, on: bool) -> Result<(), String> {
        let _turn = self.turn();
        let light = self.config.light();
        let still = || light.zones.map(|zones| colour_writes(zones, light.brightness));
        if light.effect.is_some() {
            self.send_all(still().unwrap_or_default())?;
        }
        self.send(Write::Breathing(on))?;
        // Without this the keyboard keeps the last shade of the effect.
        if !on {
            self.send_all(still().unwrap_or_default())?;
        }
        self.config.update(|c| {
            c.light.breathing = Some(on);
            c.light.effect = None;
        })
    }

    fn light_sleep(&self, seconds: u16) -> Result<(), String> {
        // The old app treats shorter times as a mistake.
        if (1..5).contains(&seconds) {
            return Err("the sleep timer needs at least 5 seconds".into());
        }
        let _turn = self.turn();
        self.send(Write::LightSleep((seconds > 0).then_some(seconds)))?;
        if let Some(level) = self.config.get().light.brightness {
            self.send_all(brightness_writes(level))?;
        }
        self.send_all(light::built_in(&self.config.light()))?;
        self.config.update(|c| c.light.sleep_s = Some(seconds))
    }

    fn light_restore(&self, on: bool) -> Result<(), String> {
        let _turn = self.turn();
        self.send(Write::BootColour(on))?;
        self.config.update(|c| c.light.restore = on)
    }

    fn query_charge_limit(&self) -> Result<decode::ChargeLimit, String> {
        let block = self.firmware.query(Query::ChargeLimit).map_err(|e| e.to_string())?;
        decode::charge_limit(&block).ok_or_else(|| "this laptop has no charge limit".into())
    }

    fn charge_limit(&self, limit: Option<(u8, u8)>) -> Result<decode::ChargeLimit, String> {
        let _turn = self.turn();
        self.charge_limit_locked(limit)
    }

    fn charge_limit_locked(&self, limit: Option<(u8, u8)>) -> Result<decode::ChargeLimit, String> {
        let read = self.send_limit_locked(limit)?;
        // What the laptop does not report while it is off is what the old app sends.
        let (start, stop) = limit.unwrap_or((95, 100));
        // Not saved is not a failure: the laptop itself keeps the limit.
        let _ = self.config.update(|c| {
            c.charge = Some(ChargeChoice { on: limit.is_some(), start, stop });
            c.charge_once = None;
        });
        Ok(read)
    }

    /// To 100% until the charger is unplugged, or back to the limit now. The chosen limit stays saved.
    pub fn charge_once(&self, on: bool) -> Result<(), String> {
        let _turn = self.turn();
        let once = self.config.get().charge_once;
        self.mark_changed();
        match (on, once) {
            (true, None) => {
                let now = self.query_charge_limit()?;
                if !now.on {
                    return Err("the battery already charges to 100%".into());
                }
                let plugged = self.power_now().is_some_and(|(plugged, _)| plugged);
                let once = ChargeOnce { start: now.start_pct, stop: now.stop_pct, plugged };
                // Noted first, so that the limit comes back also after a crash.
                if let Err(error) = self.config.update(|c| c.charge_once = Some(once)) {
                    let _ = self.config.update(|c| c.charge_once = None);
                    return Err(error);
                }
                // An error can mean a write has started and may still finish. Keep the recovery
                // state until the original limit is confirmed again.
                self.send_limit_locked(None).map(drop)
            }
            (false, Some(once)) => {
                self.send_limit_locked(Some((once.start, once.stop)))?;
                self.config.update(|c| c.charge_once = None)
            }
            _ => Ok(()),
        }
    }

    /// True when the charger was connected and is not any more.
    pub fn charge_once_is_over(&self) -> bool {
        let _turn = self.turn();
        let Some(once) = self.config.get().charge_once else { return false };
        match self.power_now() {
            Some((true, _)) if !once.plugged => {
                let _ = self.config.update(|c| {
                    c.charge_once = c.charge_once.map(|o| ChargeOnce { plugged: true, ..o });
                });
                false
            }
            Some((false, _)) => once.plugged,
            _ => false,
        }
    }

    /// `None` charges to 100%. Only the laptop's own values are sent, and the result is read back.
    fn send_limit_locked(&self, limit: Option<(u8, u8)>) -> Result<decode::ChargeLimit, String> {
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
        Ok(read)
    }
}

/// Keep modes waiting and NVIDIA polling paused until a possibly unfinished helper has ended.
fn wait_for_gpu(turn: Arc<Mutex<()>>, busy: Arc<AtomicBool>, mut free: impl FnMut() -> bool) {
    let _turn = turn.lock().unwrap_or_else(PoisonError::into_inner);
    while !free() {
        thread::sleep(Duration::from_millis(250));
    }
    busy.store(false, Ordering::Release);
}

/// All the messages there are, as one.
fn joined(texts: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let texts: Vec<_> = texts.into_iter().flatten().collect();
    (!texts.is_empty()).then(|| texts.join(". "))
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
    writes.extend(light::built_in(light));
    if let Some(seconds) = light.sleep_s {
        writes.push(Write::LightSleep((seconds > 0).then_some(seconds)));
    }
    writes
}

/// Lets the other window show the change too, also after one that only partly worked.
fn tell(app: &AppHandle, result: Result<(), String>) -> Result<(), String> {
    let _ = app.emit("config:changed", ());
    result
}

#[tauri::command]
pub fn get_live(latest: State<'_, Latest>) -> Live {
    latest.0.lock().map(|live| live.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn get_history(history: State<'_, History>) -> Vec<Sample> {
    history.all()
}

/// The last day, or up to the last 7.
#[tauri::command(async)]
pub fn get_days(history: State<'_, History>, days: u32) -> Vec<Sample> {
    history.days(days)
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
    control.power_mode(mode, true)
}

#[tauri::command(async)]
pub fn cancel_gpu_switch(control: State<'_, Control>, id: u64) -> Result<(), String> {
    if !control.gpu_gate.cancel(id) {
        return Err("That request is no longer pending.".into());
    }
    control.mark_changed();
    Ok(())
}

#[tauri::command(async)]
pub fn turn_gpu_on(control: State<'_, Control>) -> Result<(), String> {
    control.switch_gpu(true, true, Intent::Manual).map(drop)
}

#[tauri::command(async)]
pub fn set_fan_mode(control: State<'_, Control>, mode: FanMode) -> Result<(), String> {
    control.fan_mode(mode)
}

/// Both fans at full speed for a minute, or back to the chosen mode.
#[tauri::command(async)]
pub fn set_full_speed(app: AppHandle, control: State<'_, Control>, on: bool) -> Result<(), String> {
    tell(&app, if on { control.start_full(false) } else { control.end_full() })
}

#[tauri::command(async)]
pub fn set_boost(control: State<'_, Control>, boost: Boost) -> Result<(), String> {
    log::failed("boost", control.set_boost(boost))
}

#[tauri::command(async)]
pub fn set_fan_curve(
    app: AppHandle,
    control: State<'_, Control>,
    curve: Curve,
) -> Result<(), String> {
    control.mark_changed();
    tell(&app, control.fan_curve(curve))
}

/// The curve that is in the laptop now.
#[tauri::command(async)]
pub fn get_fan_curve(control: State<'_, Control>) -> Result<Curve, String> {
    let table = control.firmware.read(Read::FanCurve).map_err(|e| e.to_string())?;
    Ok(curve::stored(&table))
}

#[tauri::command(async)]
pub fn save_profile(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
) -> Result<(), String> {
    let config = control.config.get();
    profiles::room_for_one_more(&config)?;
    tell(&app, control.keep_as(profiles::usable_name(&config, &name, None)?))
}

#[tauri::command(async)]
pub fn update_profile(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
) -> Result<(), String> {
    profiles::find(&control.config.get(), &name).ok_or("this profile is gone")?;
    tell(&app, control.keep_as(name))
}

#[tauri::command(async)]
pub fn rename_profile(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
    to: String,
) -> Result<(), String> {
    let to = profiles::usable_name(&control.config.get(), &to, Some(&name))?;
    let renamed = control.config.update(|c| {
        profiles::rename(c, &name, &to);
        crate::shortcuts::rename_profile(&mut c.shortcuts, &name, &to);
    });
    tell(&app, renamed)
}

#[tauri::command(async)]
pub fn delete_profile(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
) -> Result<(), String> {
    profiles::can_delete(&control.config.get(), &name)?;
    tell(&app, control.config.update(|c| c.profiles.retain(|p| p.name != name)))
}

#[tauri::command(async)]
pub fn apply_profile(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
) -> Result<application::Report, String> {
    let config = control.config.get();
    let profile = profiles::find(&config, &name).ok_or("this profile is gone")?;
    let result =
        control.run_profile(profile, control.mouse_of(profile).as_ref(), true, Intent::Manual);
    let _ = app.emit("config:changed", ());
    result
}

#[tauri::command(async)]
pub fn dismiss_profile_result(control: State<'_, Control>, id: u64) -> Result<(), String> {
    control.application.dismiss(id)?;
    control.mark_changed();
    Ok(())
}

#[tauri::command(async)]
pub fn retry_profile(
    app: AppHandle,
    control: State<'_, Control>,
    id: u64,
) -> Result<application::Report, String> {
    let result = control.retry_profile(id);
    let _ = app.emit("config:changed", ());
    result
}

#[tauri::command(async)]
pub fn set_rules(control: State<'_, Control>, rules: Vec<Rule>) -> Result<(), String> {
    let mut config = control.config.get();
    config.rules = rules.clone();
    profiles::check(&config)?;
    control.config.update(|c| c.rules = rules)
}

#[tauri::command(async)]
pub fn set_refresh_rate(control: State<'_, Control>, hz: u32) -> Result<(), String> {
    log::failed("refresh rate", control.set_rate(hz))
}

#[tauri::command(async)]
pub fn set_match_charger(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.config.update(|c| c.match_charger = on)?;
    match battery::plugged_in() {
        // A rule with a screen rate decides instead.
        Some(plugged_in)
            if on
                && !control.sample
                && !profiles::rules_screen(&control.config.get(), plugged_in) =>
        {
            display::match_charger(plugged_in)
        }
        _ => Ok(()),
    }
}

#[tauri::command(async)]
pub fn set_colour(
    app: AppHandle,
    control: State<'_, Control>,
    name: ColourName,
    zones: Zones,
) -> Result<(), String> {
    tell(&app, control.colour(name, zones))
}

#[tauri::command(async)]
pub fn set_brightness(
    app: AppHandle,
    control: State<'_, Control>,
    level: Brightness,
) -> Result<(), String> {
    tell(&app, control.brightness(level))
}

#[tauri::command(async)]
pub fn set_breathing(app: AppHandle, control: State<'_, Control>, on: bool) -> Result<(), String> {
    tell(&app, control.breathing(on))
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
    app: AppHandle,
    control: State<'_, Control>,
    limit: Option<(u8, u8)>,
) -> Result<decode::ChargeLimit, String> {
    // It may have ended "once to 100%".
    control.charge_limit(limit).inspect(|_| drop(app.emit("config:changed", ())))
}

#[tauri::command(async)]
pub fn set_charge_once(
    app: AppHandle,
    control: State<'_, Control>,
    on: bool,
) -> Result<(), String> {
    let result = control.charge_once(on);
    // Again, now that the laptop has the new limit.
    control.mark_changed();
    tell(&app, result)
}

/// What the battery held, one a day.
#[tauri::command]
pub fn get_battery_days(health: State<'_, Health>) -> Vec<Day> {
    health.all()
}

/// The chip for a program from its next start on: Intel, or whatever Windows thinks.
#[tauri::command(async)]
pub fn set_gpu_choice(
    control: State<'_, Control>,
    path: String,
    intel: bool,
) -> Result<(), String> {
    if control.sample {
        return Ok(());
    }
    log::failed("the graphics chip of a program", gpu_choice::set_intel(&path, intel))
}

#[tauri::command(async)]
pub fn set_key_lock(control: State<'_, Control>, lock: KeyLock, on: bool) -> Result<(), String> {
    control.key_lock(lock, on)
}

#[tauri::command(async)]
pub fn set_touchpad(control: State<'_, Control>, on: bool) -> Result<(), String> {
    log::failed("touchpad", control.set_touchpad(on))
}

#[tauri::command(async)]
pub fn set_camera(control: State<'_, Control>, on: bool) -> Result<(), String> {
    log::failed("camera", control.set_camera(on))
}

/// Opens the Windows page instead when the app may not switch the radios.
#[tauri::command(async)]
pub fn set_airplane(app: AppHandle, control: State<'_, Control>, on: bool) -> Result<(), String> {
    log::failed("airplane mode", control.set_airplane(on)).inspect_err(|_| {
        let _ = Link::Airplane.open();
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
            Setting::FullWhenHot => &mut c.full_when_hot,
            Setting::WelcomeSeen => &mut c.welcome_seen,
            Setting::TrayTemp => &mut c.tray_temp,
            Setting::AskVersion => &mut c.news.on,
        } = on;
    })
}

#[tauri::command(async)]
pub fn set_autostart(control: State<'_, Control>, on: bool) -> Result<(), String> {
    control.mark_changed();
    if !control.sample {
        autostart::set(on)?;
    }
    control.config.update(|c| c.autostart = Some(on))
}

/// Windows asks for admin permission.
#[tauri::command(async)]
pub fn set_old_app(control: State<'_, Control>, off: bool) -> Result<(), String> {
    control.mark_changed();
    if off && !control.known {
        return Err("this app cannot replace the old one on another laptop model".into());
    }
    if !control.sample {
        log::failed("switching the old app off or on", old_app::set_blocked(off))?;
    }
    control.config.update(|c| c.old_app_off = off)?;
    control.keep_autostart()
}

/// Saves the settings to the Downloads folder and answers with the file.
#[tauri::command(async)]
pub fn export_settings(app: AppHandle, control: State<'_, Control>) -> Result<String, String> {
    let folder = app.path().download_dir().map_err(|e| e.to_string())?;
    let path = export_to(&folder, &control.config.get())?;
    Ok(path.display().to_string())
}

fn export_to(folder: &std::path::Path, config: &Config) -> Result<std::path::PathBuf, String> {
    use std::io::Write;
    let text = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
    for number in 0..10_000 {
        let name = if number == 0 {
            "control-center-settings.json".to_owned()
        } else {
            format!("control-center-settings-{number}.json")
        };
        let path = folder.join(name);
        let mut file = match std::fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(format!("not saved: {error}")),
        };
        file.write_all(&text)
            .and_then(|()| file.sync_all())
            .map_err(|e| format!("not saved: {e}"))?;
        return Ok(path);
    }
    Err("not saved: too many settings backups".into())
}

/// Takes the choices from a backup and applies them. What belongs to this computer stays.
#[tauri::command(async)]
pub fn import_settings(
    app: AppHandle,
    control: State<'_, Control>,
    text: String,
) -> Result<(), String> {
    let backup = config::parse_backup(&text)?;
    control.config.update_saved(|c| {
        let (seen, autostart, old_app_off, radios_off) =
            (c.welcome_seen, c.autostart, c.old_app_off, std::mem::take(&mut c.radios_off));
        let (fans_full, boost_before) = (c.fans_full, std::mem::take(&mut c.boost_before));
        let news = c.news;
        // Without a limit in the backup the one that waits still has to come back.
        let charge_once = c.charge_once.filter(|_| backup.charge.is_none());
        *c = backup;
        c.charge_once = charge_once;
        c.fans_full = fans_full;
        c.boost_before = boost_before;
        c.welcome_seen = seen;
        // A file from someone else does not switch on a question to the internet.
        c.news = news;
        c.autostart = autostart;
        c.old_app_off = old_app_off;
        c.radios_off = radios_off;
        // The rules look at this computer again.
        c.ruled = None;
    })?;
    shortcuts::take(&app);
    app.state::<actions::Events>().send(actions::Event::Start);
    crate::overlay::apply(&app);
    let _ = app.emit("config:changed", ());
    Ok(())
}

#[tauri::command(async)]
pub fn open_logs() -> Result<(), String> {
    let folder = config::Store::folder().ok_or("no settings folder")?;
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

/// Only with `CC_MOCK=1`: acts as if the charger and battery were like this, to check the rules.
#[tauri::command]
pub fn sample_power(
    control: State<'_, Control>,
    plugged_in: bool,
    level_pct: u8,
) -> Result<(), String> {
    if control.sample {
        control.sample_switch(|s| s.power = Some((plugged_in, level_pct)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::{Firmware, mock::Mock};
    use std::sync::{Arc, Mutex};

    fn control() -> (Control, Arc<Mutex<Vec<Write>>>) {
        let mock = Mock::default();
        let written = mock.written.clone();
        // No folder: nothing is saved, which the light commands report.
        let control = Control::new(Queue::start(|| Ok(mock)), config::Store::at(None), true, true);
        (control, written)
    }

    const STRONG: Curve = Curve { cpu: [point(60, 70), point(80, 90)], ..curve::DEFAULT };

    const fn point(temp_c: u8, duty_pct: u8) -> curve::Point {
        curve::Point { temp_c, duty_pct }
    }

    #[test]
    fn a_curve_is_sent_before_custom_and_after_every_mode_change() {
        let (control, written) = control();
        let _ = control.fan_curve(STRONG);
        let strong = Write::FanCurve(SafeCurve::new(STRONG).unwrap());
        let custom = [strong, Write::Fan(FanMode::Custom)];
        assert_eq!(*written.lock().unwrap(), custom);
        written.lock().unwrap().clear();
        let _ = control.power_mode(PowerMode::Quiet, true);
        let after = [Write::Power(PowerMode::Quiet), custom[0], custom[1]];
        assert_eq!(*written.lock().unwrap(), after);
        written.lock().unwrap().clear();
        control.reapply(Why::Woke).unwrap();
        assert_eq!(*written.lock().unwrap(), after);
    }

    #[test]
    fn fallback_respects_full_speed_and_newer_choices() {
        let (control, written) = control();
        let _ = control.fan_curve(STRONG);
        control.start_full(true).unwrap();
        written.lock().unwrap().clear();
        assert_eq!(control.fallback_fans(), Ok(false));
        assert!(written.lock().unwrap().is_empty());
        control.end_full().unwrap();
        let _ = control.fan_mode(FanMode::Maximum);
        written.lock().unwrap().clear();
        assert_eq!(control.fallback_fans(), Ok(false));
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn full_speed_goes_back_to_the_choice() {
        let folder = crate::test_folder("full-speed");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let control = Control::new(Queue::start(|| Ok(mock)), store, true, true);
        let take = || std::mem::take(&mut *written.lock().unwrap());
        let fan = Write::Fan;
        // Nothing chosen: Automatic.
        control.start_full(false).unwrap();
        assert!(control.config.get().fans_full);
        control.end_full_when_due().unwrap();
        assert_eq!(take(), [fan(FanMode::Maximum)]);
        control.end_full().unwrap();
        control.end_full().unwrap();
        assert_eq!(take(), [fan(FanMode::Automatic)]);
        assert!(!control.config.get().fans_full && control.config.get().fan_mode.is_none());

        // An own curve, and a power mode in between, which makes the laptop forget the fans.
        let _ = control.fan_curve(STRONG);
        take();
        control.start_full(true).unwrap();
        let _ = control.power_mode(PowerMode::Quiet, true);
        control.reapply(Why::Woke).unwrap();
        let (quiet, full) = (Write::Power(PowerMode::Quiet), fan(FanMode::Maximum));
        assert_eq!(take(), [full, quiet, full, quiet, full]);
        assert_eq!(control.sent().1, Some(FanMode::Custom));
        control.end_full().unwrap();
        let strong = Write::FanCurve(SafeCurve::new(STRONG).unwrap());
        assert_eq!(take(), [strong, fan(FanMode::Custom)]);

        // When the minute is over.
        control.start_full(false).unwrap();
        *control.full.lock().unwrap() = Some(Full::Until(Instant::now()));
        control.end_full_when_due().unwrap();
        assert_eq!(control.full(), None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn manual_full_speed_needs_saved_recovery() {
        let (control, written) = control();
        assert!(control.start_full(false).is_err());
        assert!(control.full().is_none() && !control.config.get().fans_full);
        assert!(written.lock().unwrap().is_empty());
        // Cooling still takes precedence when the settings folder is unavailable.
        control.start_full(true).unwrap();
        assert_eq!(*written.lock().unwrap(), [Write::Fan(FanMode::Maximum)]);
    }

    #[test]
    fn an_unfinished_full_speed_write_still_gets_put_back() {
        struct Unfinished(Mock);
        impl crate::firmware::Firmware for Unfinished {
            fn read(&self, command: Read) -> Result<crate::firmware::Block, Error> {
                self.0.read(command)
            }
            fn query(&self, command: Query) -> Result<crate::firmware::Block, Error> {
                self.0.query(command)
            }
            fn write(&self, command: Write) -> Result<(), Error> {
                self.0.write(command)?;
                if command == Write::Fan(FanMode::Maximum) {
                    Err(Error::Unfinished)
                } else {
                    Ok(())
                }
            }
            fn report_keys(&self) -> Result<(), Error> {
                self.0.report_keys()
            }
        }
        let folder = crate::test_folder("full-uncertain");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let control = Control::new(Queue::start(|| Ok(Unfinished(mock))), store, true, true);
        assert!(control.start_full(false).is_err());
        assert!(control.full().is_some() && control.config.get().fans_full);
        control.end_full().unwrap();
        assert_eq!(
            *written.lock().unwrap(),
            [Write::Fan(FanMode::Maximum), Write::Fan(FanMode::Automatic)]
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_an_explicit_fan_choice_ends_thermal_rescue() {
        let (control, written) = control();
        control.start_full(true).unwrap();
        // The button does not make a minute out of it.
        control.start_full(false).unwrap();
        assert_eq!(control.full(), Some(Full::Hot));
        let mode = Some(FanMode::Automatic);
        let profile = Profile { name: "Home".into(), fan_mode: mode, ..Default::default() };
        let _ = control.apply(&profile, false, false);
        assert_eq!((control.full(), control.sent().1), (Some(Full::Hot), mode));
        let _ = control.apply(&profile, true, true);
        assert_eq!(control.full(), Some(Full::Hot));
        control.start_full(true).unwrap();
        let _ = control.fan_mode(FanMode::Automatic);
        assert_eq!((control.full(), control.config.get().fans_full), (None, false));
        assert_eq!(written.lock().unwrap().last(), Some(&Write::Fan(FanMode::Automatic)));
    }

    #[test]
    fn after_a_crash_the_fans_are_put_back() {
        for (chosen, sent) in
            [(None, FanMode::Automatic), (Some(FanMode::Maximum), FanMode::Maximum)]
        {
            let (control, written) = control();
            let _ = control.config.update(|c| (c.fans_full, c.fan_mode) = (true, chosen));
            control.reapply(Why::Start).unwrap();
            assert_eq!(*written.lock().unwrap(), [Write::Fan(sent)]);
            assert!(!control.config.get().fans_full);
        }
    }

    #[test]
    fn charging_to_full_once_gives_the_limit_back() {
        let folder = crate::test_folder("charge-once");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let control = Control::new(Queue::start(|| Ok(mock)), store, true, true);
        let power = |plugged| control.sample_switch(|s| s.power = Some((plugged, 60))).unwrap();
        let limit = |on, start, stop| Write::ChargeLimit { on, start, stop };
        control.charge_limit(Some((60, 80))).unwrap();
        // Chosen before the charger is connected: it waits for that.
        power(false);
        control.charge_once(true).unwrap();
        control.charge_once(true).unwrap();
        assert!(!control.charge_once_is_over());
        power(true);
        assert!(!control.charge_once_is_over());
        // After a restart it goes on, and the chosen limit is still known.
        control.reapply(Why::Start).unwrap();
        assert_eq!(control.config.get().charge.map(|c| (c.on, c.stop)), Some((true, 80)));
        power(false);
        assert!(control.charge_once_is_over());
        control.charge_once(false).unwrap();
        assert_eq!(control.config.get().charge_once, None);
        let sent = [limit(true, 60, 80), limit(false, 95, 100), limit(true, 60, 80)];
        assert_eq!(*written.lock().unwrap(), sent);

        // A limit chosen by hand ends it, and without a limit there is nothing to do.
        control.charge_once(true).unwrap();
        control.charge_limit(None).unwrap();
        assert_eq!(control.config.get().charge_once, None);
        assert!(control.charge_once(true).is_err());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn charging_to_full_needs_a_saved_limit_first() {
        let (control, written) = control();
        assert!(control.charge_once(true).is_err());
        assert!(written.lock().unwrap().is_empty());
        assert_eq!(control.config.get().charge_once, None);
    }

    #[test]
    fn charging_once_waits_before_reading_or_saving_its_limit() {
        let folder = crate::test_folder("charge-lock");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let control = Control::new(Queue::start(|| Ok(mock)), store, true, true);
        let turn = control.turn();
        thread::scope(|scope| {
            let task = scope.spawn(|| control.charge_once(true));
            thread::sleep(Duration::from_millis(100));
            assert!(written.lock().unwrap().is_empty());
            assert!(control.config.get().charge_once.is_none());
            drop(turn);
            task.join().unwrap().unwrap();
        });
        assert!(control.config.get().charge_once.is_some());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_restored_limit_is_not_turned_off_again_after_a_crash() {
        let folder = crate::test_folder("charge-restart");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let control = Control::new(Queue::start(|| Ok(mock)), store, true, true);
        control
            .config
            .update(|c| c.charge_once = Some(ChargeOnce { start: 70, stop: 80, plugged: true }))
            .unwrap();
        control.reapply(Why::Start).unwrap();
        assert!(written.lock().unwrap().is_empty());
        assert_eq!(control.config.get().charge_once, None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_failed_charge_read_never_turns_a_restored_limit_off() {
        struct FailsFirstChargeRead(Mock, std::sync::atomic::AtomicBool);
        impl Firmware for FailsFirstChargeRead {
            fn read(&self, command: Read) -> Result<crate::firmware::Block, Error> {
                self.0.read(command)
            }
            fn query(&self, command: Query) -> Result<crate::firmware::Block, Error> {
                if matches!(command, Query::ChargeLimit) && self.1.swap(false, Ordering::Relaxed) {
                    Err(Error::Timeout)
                } else {
                    self.0.query(command)
                }
            }
            fn write(&self, command: Write) -> Result<(), Error> {
                self.0.write(command)
            }
            fn report_keys(&self) -> Result<(), Error> {
                self.0.report_keys()
            }
        }
        let folder = crate::test_folder("charge-read-failure");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let firmware = FailsFirstChargeRead(mock, std::sync::atomic::AtomicBool::new(true));
        let control = Control::new(Queue::start(|| Ok(firmware)), store, true, true);
        control
            .config
            .update(|c| {
                c.charge_once = Some(ChargeOnce { start: 70, stop: 80, plugged: true });
            })
            .unwrap();
        assert!(control.reapply(Why::Start).is_err());
        assert!(written.lock().unwrap().is_empty());
        assert!(control.config.get().charge_once.is_some());
        control.reapply(Why::Start).unwrap();
        assert!(written.lock().unwrap().is_empty());
        assert!(control.config.get().charge_once.is_none());
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_mode_waits_for_a_gpu_switch_under_way() {
        let (control, written) = control();
        let switching = control.gpu_turn.lock().unwrap();
        thread::scope(|scope| {
            let later = scope.spawn(|| control.power_mode(PowerMode::Quiet, false));
            thread::sleep(Duration::from_millis(100));
            assert!(written.lock().unwrap().is_empty());
            drop(switching);
            assert!(later.join().unwrap().is_ok());
        });
        assert_eq!(*written.lock().unwrap(), [Write::Power(PowerMode::Quiet)]);
    }

    #[test]
    fn restoring_a_power_mode_waits_for_a_gpu_switch() {
        let (control, written) = control();
        let _ = control.config.update(|c| c.power_mode = Some(PowerMode::Quiet));
        let switching = control.gpu_turn.lock().unwrap();
        thread::scope(|scope| {
            let later = scope.spawn(|| control.reapply(Why::Start));
            thread::sleep(Duration::from_millis(100));
            assert!(written.lock().unwrap().is_empty());
            drop(switching);
            later.join().unwrap().unwrap();
        });
        assert_eq!(*written.lock().unwrap(), [Write::Power(PowerMode::Quiet)]);
    }

    #[test]
    fn restoring_does_not_write_when_an_earlier_gpu_helper_is_busy() {
        let (control, written) = control();
        let _ = control.config.update(|c| c.power_mode = Some(PowerMode::Quiet));
        let result = control.reapply_with(Why::Start, || Err::<(), _>("GPU busy".into()));
        assert_eq!(result, Err("GPU busy".into()));
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn an_unfinished_gpu_helper_keeps_modes_and_polling_waiting() {
        let turn = Arc::new(Mutex::new(()));
        let busy = Arc::new(AtomicBool::new(true));
        let finished = Arc::new(AtomicBool::new(false));
        let (started, waiting) = std::sync::mpsc::channel();
        let (own_turn, own_busy, own_finished) = (turn.clone(), busy.clone(), finished.clone());
        let worker = thread::spawn(move || {
            wait_for_gpu(own_turn, own_busy, || {
                let _ = started.send(());
                own_finished.load(Ordering::Relaxed)
            });
        });
        waiting.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(turn.try_lock().is_err());
        assert!(busy.load(Ordering::Relaxed));
        finished.store(true, Ordering::Relaxed);
        worker.join().unwrap();
        assert!(!busy.load(Ordering::Relaxed));
        assert!(turn.try_lock().is_ok());
    }

    #[test]
    fn another_laptop_gets_nothing_by_itself() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let firmware = Queue::watch_only(|| Ok(mock));
        let control = Control::new(firmware, config::Store::at(None), true, false);
        let _ = control.config.update(|c| {
            c.power_mode = Some(PowerMode::Quiet);
            c.keys.fn_lock = Some(true);
            c.charge = Some(ChargeChoice { on: true, start: 60, stop: 80 });
        });
        assert_eq!(control.reapply(Why::Start), Ok(()));
        assert!(control.power_mode(PowerMode::Quiet, true).is_err());
        assert!(control.fan_mode(FanMode::Maximum).is_err());
        assert!(control.start_full(true).is_err() && control.full().is_none());
        assert!(control.set_boost(Boost::default()).is_err());
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn an_unsafe_curve_is_never_sent() {
        let (control, written) = control();
        let slow = Curve { gpu: [point(60, 30), point(80, 40)], ..curve::DEFAULT };
        assert!(control.fan_curve(slow).is_err());
        assert!(written.lock().unwrap().is_empty());
        // Put into the settings file by hand: Automatic instead.
        let _ = control.config.update(|c| c.curve = Some(slow));
        assert!(control.fan_mode(FanMode::Custom).is_err());
        assert_eq!(*written.lock().unwrap(), [Write::Fan(FanMode::Automatic)]);
        assert_eq!(control.sent().1, Some(FanMode::Automatic));
    }

    #[test]
    fn a_curve_the_laptop_does_not_keep_ends_in_automatic() {
        let mut mock = Mock::default();
        mock.drops_curve = true;
        let written = mock.written.clone();
        let control = Control::new(Queue::start(|| Ok(mock)), config::Store::at(None), true, true);
        assert!(control.fan_curve(STRONG).is_err());
        assert_eq!(written.lock().unwrap().last(), Some(&Write::Fan(FanMode::Automatic)));
        let config = control.config.get();
        assert_eq!((config.fan_mode, config.curve), (Some(FanMode::Automatic), None));
    }

    #[test]
    fn a_mode_change_reports_every_failure() {
        let mut mock = Mock::default();
        mock.drops_curve = true;
        // No folder for settings, and the curve is not kept.
        let control = Control::new(Queue::start(|| Ok(mock)), config::Store::at(None), true, true);
        let _ = control.config.update(|c| c.curve = Some(STRONG));
        control.remember(|s| s.1 = Some(FanMode::Custom));
        let text = control.power_mode(PowerMode::Quiet, true).unwrap().unwrap();
        assert!(text.contains("settings") && text.contains("Automatic"), "{text}");
    }

    #[test]
    fn a_profile_sends_only_its_own_parts() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let path = crate::test_folder("profile-parts").join("config.json");
        let control =
            Control::new(Queue::start(|| Ok(mock)), config::Store::at(Some(path)), true, true);
        let mut profile = Profile { name: "A".into(), ..Profile::default() };
        control.apply(&profile, true, true).unwrap();
        assert!(written.lock().unwrap().is_empty());
        profile.power_mode = Some(PowerMode::Performance);
        profile.fan_mode = Some(FanMode::Custom);
        profile.curve = Some(STRONG);
        profile.light.brightness = Some(Brightness::Two);
        control.apply(&profile, true, true).unwrap();
        let all = [
            Write::Brightness(Brightness::Two),
            Write::Backlight(true),
            Write::Power(PowerMode::Performance),
            Write::FanCurve(SafeCurve::new(STRONG).unwrap()),
            Write::Fan(FanMode::Custom),
        ];
        assert_eq!(*written.lock().unwrap(), all);
        let now = control.config.get();
        assert_eq!(Profile::from_now("A".into(), &now, None), profile);
    }

    #[test]
    fn a_screen_only_profile_does_not_resend_the_fans() {
        let (control, written) = control();
        control.remember(|sent| sent.1 = Some(FanMode::Maximum));
        let profile = Profile { screen_pct: Some(40), ..Profile::default() };
        control.apply(&profile, false, true).unwrap();
        assert_eq!(control.screen_pct(), Some(40));
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn an_export_never_overwrites_an_existing_backup() {
        let folder = crate::test_folder("export");
        let old = folder.join("control-center-settings.json");
        std::fs::write(&old, b"older backup").unwrap();
        let path = export_to(&folder, &Config::default()).unwrap();
        assert_eq!(path.file_name().unwrap(), "control-center-settings-1.json");
        assert_eq!(std::fs::read(old).unwrap(), b"older backup");
        assert_eq!(
            config::parse_backup(&std::fs::read_to_string(path).unwrap()),
            Ok(Config::default())
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_refused_gpu_switch_does_not_resend_an_unselected_fan() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let control = Control::new(Queue::start(|| Ok(mock)), config::Store::at(None), true, false);
        control.remember(|sent| sent.1 = Some(FanMode::Maximum));
        let profile = Profile { power_mode: Some(PowerMode::Quiet), ..Profile::default() };
        assert!(control.apply(&profile, false, false).is_err());
        assert!(written.lock().unwrap().is_empty());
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

    /// Full load in Quiet and in Performance, 35 s each, and then Performance again. Needs the
    /// charger, and `InsydeDCHU.dll` next to the test program. Run by hand:
    /// cargo test real_processor_limits -- --ignored --nocapture
    #[test]
    #[ignore = "needs the laptop"]
    fn real_processor_limits() {
        use crate::{firmware::real::Real, os::cpu};
        struct Restore<'a>(&'a Queue, &'a AtomicBool);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.1.store(true, Ordering::Relaxed);
                let sent = self.0.write(Write::Power(PowerMode::Performance));
                println!("Performance again: {sent:?}, {:?}", power::set(PowerMode::Performance));
            }
        }
        assert_eq!(battery::plugged_in(), Some(true), "connect the charger");
        assert!(system::is_this_laptop());
        let (firmware, stop) = (Queue::start(Real::load), AtomicBool::new(false));
        thread::scope(|scope| {
            let _restore = Restore(&firmware, &stop);
            for _ in 0..thread::available_parallelism().unwrap().get() {
                scope.spawn(|| {
                    let mut n = 1u64;
                    while !stop.load(Ordering::Relaxed) {
                        for _ in 0..10_000 {
                            n = std::hint::black_box(
                                n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1),
                            );
                        }
                    }
                });
            }
            let mut monitor = cpu::Monitor::new().unwrap();
            for mode in [PowerMode::Quiet, PowerMode::Performance] {
                firmware.write(Write::Power(mode)).unwrap();
                power::set(mode).unwrap();
                for second in (5..=35).step_by(5) {
                    thread::sleep(Duration::from_secs(5));
                    let fans = decode::sensors(&firmware.read(Read::Sensors).unwrap());
                    fans.cpu.temp_c.expect("missing CPU temperature");
                    let hottest = fans.hottest().unwrap();
                    println!("{mode:?} {second} s: {hottest} C, {:?}", monitor.poll());
                    assert!(hottest < 90, "too hot");
                }
            }
        });
    }

    /// Step 1 of docs/product/cooling.md: ten minutes of processor load in each fan mode, in Performance.
    /// The app has to be closed. `CC_FANS` picks modes, for example `custom`.
    /// cargo test --release cooling_measurement -- --ignored --nocapture
    #[test]
    #[ignore = "needs the laptop, changes the fans, loads the processor for a long time"]
    fn cooling_measurement() {
        use crate::{
            config::Config,
            curve::{Curve, Point, SafeCurve},
            firmware::real::Real,
            os::cpu,
        };
        const STEP_S: u64 = 10;
        // `CC_LOAD_S` shortens a run. Rest and cooling are a third of it.
        let load_s: u64 = std::env::var("CC_LOAD_S").map_or(600, |s| s.parse().unwrap());
        let cool_s = (load_s / 3).min(180);
        struct Restore<'a>(&'a Queue, &'a AtomicBool, Config);
        impl Drop for Restore<'_> {
            fn drop(&mut self) {
                self.1.store(true, Ordering::Relaxed);
                let saved = &self.2;
                let curve = SafeCurve::new(saved.curve.unwrap_or(crate::curve::DEFAULT))
                    .map(|c| self.0.write(Write::FanCurve(c)));
                let fans = self.0.write(Write::Fan(saved.fan_mode.unwrap_or(FanMode::Automatic)));
                let mode = saved.power_mode.unwrap_or(PowerMode::Performance);
                let sent = (self.0.write(Write::Power(mode)), power::set(mode));
                println!("put back: curve {curve:?}, fans {fans:?}, power {sent:?}");
            }
        }
        assert_eq!(battery::plugged_in(), Some(true), "connect the charger");
        assert!(system::is_this_laptop());
        let path = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap());
        let text = std::fs::read_to_string(path.join("ControlCenter/config.json")).unwrap();
        let saved: Config = serde_json::from_str(&text).unwrap();
        let fan = |a, b, c, d| [Point { temp_c: a, duty_pct: b }, Point { temp_c: c, duty_pct: d }];
        let cooler = Curve { cpu: fan(55, 55, 75, 90), gpu: fan(55, 60, 75, 90) };
        let cooler = SafeCurve::new(cooler).unwrap();
        let wanted = std::env::var("CC_FANS").unwrap_or("automatic,custom,maximum".into());
        let firmware = Queue::start(Real::load);
        let stop = AtomicBool::new(false);
        let _restore = Restore(&firmware, &stop, saved);
        firmware.write(Write::Power(PowerMode::Performance)).unwrap();
        power::set(PowerMode::Performance).unwrap();
        firmware.write(Write::FanCurve(cooler)).unwrap();
        let mut monitor = cpu::Monitor::new().unwrap();
        let mut sample = |phase: &str, second: u64| {
            thread::sleep(Duration::from_secs(STEP_S));
            let fans = decode::sensors(&firmware.read(Read::Sensors).unwrap());
            println!("{phase},{second},{fans:?},{:?}", monitor.poll());
            fans.cpu.temp_c.expect("missing CPU temperature");
            fans.hottest().unwrap()
        };
        // `CC_FANS=restore` only puts the saved settings back, after a run that was cut off.
        let rest_s = if wanted == "restore" { 0 } else { cool_s.min(120) };
        for second in (STEP_S..=rest_s).step_by(STEP_S as usize) {
            sample("rest", second);
        }
        for name in wanted.split(',').filter(|&name| name != "restore") {
            let mode = match name {
                "automatic" => FanMode::Automatic,
                "custom" => FanMode::Custom,
                "maximum" => FanMode::Maximum,
                _ => panic!("no fan mode {name}"),
            };
            firmware.write(Write::Fan(mode)).unwrap();
            stop.store(false, Ordering::Relaxed);
            thread::scope(|scope| {
                // Stops the load also when a sample fails.
                struct Stop<'a>(&'a AtomicBool);
                impl Drop for Stop<'_> {
                    fn drop(&mut self) {
                        self.0.store(true, Ordering::Relaxed);
                    }
                }
                let _stop = Stop(&stop);
                for _ in 0..thread::available_parallelism().unwrap().get() {
                    scope.spawn(|| {
                        let mut n = 1u64;
                        while !stop.load(Ordering::Relaxed) {
                            n = std::hint::black_box(
                                n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1),
                            );
                        }
                    });
                }
                let mut hot = 0;
                for second in (STEP_S..=load_s).step_by(STEP_S as usize) {
                    hot = if sample(name, second) >= 99 { hot + 1 } else { 0 };
                    if hot == 3 {
                        println!("{name}: stopped, too hot");
                        break;
                    }
                }
            });
            firmware.write(Write::Fan(FanMode::Maximum)).unwrap();
            for second in (STEP_S..=cool_s).step_by(STEP_S as usize) {
                sample("cooling", second);
            }
        }
    }
}
