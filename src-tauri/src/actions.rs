//! What the app does on its own: keys, waking up, and the charger. One thread, so that one
//! change happens at a time.

use crate::{
    config::Config,
    firmware::{
        Error,
        commands::{Brightness, FanMode, PowerMode, Write},
    },
    ipc::{self, Control},
    os::{battery, gpu_task, log, nvidia_power, process},
    overlay,
    panes::{self, Popup},
    quick,
    shortcuts::{self, Action, Keys},
};
use std::{
    sync::{
        Mutex, MutexGuard, PoisonError,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

/// Quick presses of Fn+3 are joined into one change.
const MODE_PAUSE: Duration = Duration::from_millis(600);
/// Time for the touchpad key to take effect before its state is read.
const TOUCHPAD_PAUSE: Duration = Duration::from_millis(200);
/// The firmware needs a moment after waking.
const WAKE_PAUSE: Duration = Duration::from_secs(3);
/// Between tries to switch the key reports on, as in the old app.
const KEYS_PAUSE: Duration = Duration::from_secs(2);

/// Codes the vendor service reports. See docs/hardware/keys-and-events.md.
mod key {
    pub const FN_LOCK: u16 = 37;
    pub const NEXT_MODE: u16 = 89;
    pub const TOUCHPAD: u16 = 93;
    pub const LIGHT_DOWN: u16 = 129;
    pub const LIGHT_UP: u16 = 130;
    pub const LIGHT_TOGGLE: [u16; 2] = [158, 159];
    pub const CONTROL_CENTER: u16 = 149;
    // The other keyboard light codes the old app answers to.
    pub const LIGHT_LOWER: u16 = 32;
    pub const LIGHT_HIGHER: u16 = 33;
    pub const LIGHT_SWITCH: u16 = 63;
    pub const LIGHT_CYCLE: u16 = 138;
    pub const FAN_CUSTOM: u16 = 107;
    pub const FAN_AUTOMATIC: u16 = 112;
    pub const FAN_MAXIMUM: u16 = 143;
    pub const SCROLL_OFF: u16 = 203;
    pub const SCROLL_ON: u16 = 204;
    pub const CHARGING: [u16; 2] = [240, 241];
    pub const NUM_OFF: u16 = 199;
    pub const NUM_ON: u16 = 200;
    pub const CAPS_OFF: u16 = 201;
    pub const CAPS_ON: u16 = 202;
    pub const CAMERA_OFF: u16 = 246;
    pub const CAMERA_ON: u16 = 247;
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Start,
    Woke,
    Charger,
    Key(u16),
    /// One of the user's own.
    Shortcut(Keys),
}

pub struct Events(pub Sender<Event>);

impl Events {
    pub fn send(&self, event: Event) {
        // The thread lives as long as the app.
        let _ = self.0.send(event);
    }
}

/// The modes chosen with Fn+3, sent one after the other on a thread of their own: switching the
/// NVIDIA GPU takes many seconds, and the other keys have to keep working.
#[derive(Default)]
pub struct Modes(Mutex<Turns>);

#[derive(Default)]
struct Turns {
    now: Option<PowerMode>,
    next: Option<PowerMode>,
    /// The last one that did not work, and the mode in use after that. The next press goes on from
    /// here, and not to it again.
    failed: Option<(PowerMode, Option<PowerMode>)>,
}

impl Modes {
    fn turns(&self) -> MutexGuard<'_, Turns> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Where the laptop will end up, while something is still to do, or what just failed. A failure
    /// no longer counts once another mode is in use.
    fn heading_for(&self, in_use: Option<PowerMode>) -> Option<PowerMode> {
        let mut turns = self.turns();
        let failed = turns.failed.take().filter(|(_, then)| *then == in_use).map(|(mode, _)| mode);
        turns.next.or(turns.now).or(failed)
    }

    /// True when a thread has to be started for it. Only the newest wish is kept.
    fn wish(&self, mode: PowerMode) -> bool {
        let mut turns = self.turns();
        if turns.now.is_none() {
            turns.now = Some(mode);
            return true;
        }
        turns.next = Some(mode);
        false
    }

    /// The next one to send, after one is done.
    fn done(&self, worked: bool, in_use: Option<PowerMode>) -> Option<PowerMode> {
        let mut turns = self.turns();
        turns.failed = turns.now.filter(|_| !worked).map(|mode| (mode, in_use));
        turns.now = turns.next.take();
        turns.now
    }
}

pub fn channel_pair() -> (Events, Receiver<Event>) {
    let (sender, inbox) = channel();
    (Events(sender), inbox)
}

pub fn start(app: AppHandle, inbox: Receiver<Event>) {
    thread::spawn(move || {
        let mut actions = Actions { app, mode: None, last_level: Brightness::Two };
        loop {
            let event = match actions.mode {
                Some((_, due)) => inbox.recv_timeout(due.saturating_duration_since(Instant::now())),
                None => inbox.recv().map_err(|_| RecvTimeoutError::Disconnected),
            };
            match event {
                Ok(event) => actions.handle(event),
                Err(RecvTimeoutError::Timeout) => actions.send_mode(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    });
}

struct Actions {
    app: AppHandle,
    /// The mode Fn+3 has reached, and when to send it.
    mode: Option<(PowerMode, Instant)>,
    /// What "light on" goes back to.
    last_level: Brightness,
}

impl Actions {
    fn handle(&mut self, event: Event) {
        match event {
            Event::Key(code) => self.key(code),
            Event::Start => {
                self.report_keys();
                self.reapply(Why::Start);
            }
            Event::Woke => {
                thread::sleep(WAKE_PAUSE);
                self.report_keys();
                self.reapply(Why::Woke);
            }
            Event::Charger => self.reapply(Why::Charger),
            Event::Shortcut(keys) => self.shortcut(keys),
        }
    }

    /// What a Fn key can do too goes the same way as from that key.
    fn shortcut(&mut self, keys: Keys) {
        let control = self.app.state::<Control>();
        let config = control.config.get();
        let Some(action) = shortcuts::find(&config.shortcuts, keys) else { return };
        if *action == Action::Window {
            return panes::open_main(&self.app);
        }
        // The app's own panel: nothing is sent to the laptop.
        if *action == Action::Overlay {
            if let Err(text) = overlay::toggle(&self.app) {
                panes::popup(&self.app, Popup::Failed { text });
            }
            return;
        }
        if let Some(text) = quick::refusal(&control) {
            return panes::popup(&self.app, Popup::Failed { text });
        }
        match action {
            Action::Mode { mode } => self.choose_mode(&config, *mode),
            Action::NextMode => self.key(key::NEXT_MODE),
            Action::Fan { mode } => self.key(match mode {
                FanMode::Automatic => key::FAN_AUTOMATIC,
                FanMode::Maximum => key::FAN_MAXIMUM,
                FanMode::Custom => key::FAN_CUSTOM,
            }),
            Action::LightUp => self.key(key::LIGHT_UP),
            Action::LightDown => self.key(key::LIGHT_DOWN),
            Action::LightSwitch => self.key(key::LIGHT_TOGGLE[0]),
            Action::FullSpeed => quick::full_speed(&self.app),
            Action::Window | Action::Overlay => {}
            Action::Profile { .. } | Action::Open { .. } | Action::Type { .. } => {
                quick::slow(&self.app, action, keys.key);
            }
        }
    }

    /// Sent like the one Fn+3 stops at, and never with a question from Windows.
    fn choose_mode(&mut self, config: &Config, mode: PowerMode) {
        let control = self.app.state::<Control>();
        let gpu_off = !control.sample && nvidia_power::is_off();
        let free = control.sample || gpu_task::is_ready();
        let popup = match needs_permission(mode, gpu_off, free) {
            false => {
                self.mode = Some((mode, Instant::now() + MODE_PAUSE));
                config.notify_mode.then_some(Popup::Mode { mode })
            }
            true if gpu_off => Some(Popup::OpenApp),
            true => Some(Popup::Failed {
                text: "Power saving needs permission from Windows. Choose it in the app".into(),
            }),
        };
        if let Some(popup) = popup {
            panes::popup(&self.app, popup);
        }
    }

    /// Without this the laptop reports no Fn or lock key after it was switched on.
    fn report_keys(&self) {
        let control = self.app.state::<Control>();
        if !control.known {
            return;
        }
        if let Err(error) = control.firmware.report_keys(KEYS_PAUSE) {
            panes::popup(&self.app, Popup::Failed { text: format!("Fn keys: {error}") });
        }
    }

    fn reapply(&self, why: Why) {
        let app = self.app.clone();
        thread::spawn(move || {
            let control = app.state::<Control>();
            // While the old app runs it would change everything back.
            if !control.sample && process::old_app_is_running() {
                return;
            }
            log::line(format!("settings put back: {why:?}"));
            if let Err(error) = log::failed("putting settings back", control.reapply(why)) {
                panes::popup(&app, Popup::Failed { text: error });
            }
            control.mark_changed();
            // A restart brings NVIDIA back. Switching it off can close programs, so only say so.
            if why == Why::Start
                && control.sent().0 == Some(PowerMode::PowerSaving)
                && !control.sample
                && !nvidia_power::is_off()
            {
                panes::popup(&app, Popup::GpuOn);
            }
        });
    }

    fn key(&mut self, code: u16) {
        let control = self.app.state::<Control>();
        // The old app answers the keys itself; doing it twice would go wrong.
        if !control.sample && process::old_app_is_running() {
            return;
        }
        let config = control.config.get();
        let locks = |popup| config.notify_locks.then_some(popup);
        let popup = match code {
            // Without this the popup would name a mode that is never sent.
            key::NEXT_MODE if !control.known => {
                Some(Popup::Failed { text: Error::OtherLaptop.to_string() })
            }
            key::NEXT_MODE => return self.next_mode(&config),
            key::CONTROL_CENTER => return panes::open_main(&self.app),
            key::CAPS_OFF | key::CAPS_ON => locks(Popup::Caps { on: code == key::CAPS_ON }),
            key::NUM_OFF | key::NUM_ON => locks(Popup::Num { on: code == key::NUM_ON }),
            // The key switches the touchpad itself; switching it here would undo that.
            key::TOUCHPAD => {
                thread::sleep(TOUCHPAD_PAUSE);
                control.touchpad().map(|on| Popup::Touchpad { on })
            }
            // The camera key only asks. The app has to switch the camera.
            key::CAMERA_OFF | key::CAMERA_ON => {
                let on = code == key::CAMERA_ON;
                Some(popup_or_failure(control.set_camera(on), Popup::Camera { on }))
            }
            key::FN_LOCK => control.key_locks().ok().map(|l| Popup::FnLock { on: l.fn_lock }),
            key::SCROLL_OFF | key::SCROLL_ON => locks(Popup::Scroll { on: code == key::SCROLL_ON }),
            key::FAN_AUTOMATIC | key::FAN_MAXIMUM | key::FAN_CUSTOM => {
                let mode = match code {
                    key::FAN_MAXIMUM => FanMode::Maximum,
                    key::FAN_CUSTOM => FanMode::Custom,
                    _ => FanMode::Automatic,
                };
                Some(popup_or_failure(control.fan_mode(mode), Popup::Fan { mode }))
            }
            // Read from Windows, so that the popup does not depend on which code means what.
            _ if key::CHARGING.contains(&code) => {
                battery::read().filter(|b| b.plugged_in).map(|b| Popup::Charging { on: b.charging })
            }
            _ if is_light_key(code) => {
                let now = config.light.brightness.unwrap_or(Brightness::Two);
                if now != Brightness::Off {
                    self.last_level = now;
                }
                let level = next_level(now, code, self.last_level);
                Some(popup_or_failure(control.brightness(level), Popup::Light { level }))
            }
            _ => None,
        };
        if let Some(popup) = popup {
            panes::popup(&self.app, popup);
        }
        control.mark_changed();
        let _ = self.app.emit("config:changed", ());
    }

    /// Shows the next mode at once and sends it when the presses stop.
    fn next_mode(&mut self, config: &Config) {
        let control = self.app.state::<Control>();
        let current = self.mode.map(|(mode, _)| mode);
        let in_use = control.sent().0;
        let current = current.or_else(|| self.app.state::<Modes>().heading_for(in_use));
        let current = current.or(in_use).or(config.power_mode);
        let gpu_off = !control.sample && nvidia_power::is_off();
        let free = control.sample || gpu_task::is_ready();
        let popup = match after(current, gpu_off, free) {
            Some(mode) => {
                self.mode = Some((mode, Instant::now() + MODE_PAUSE));
                config.notify_mode.then_some(Popup::Mode { mode })
            }
            None => Some(Popup::OpenApp),
        };
        if let Some(popup) = popup {
            panes::popup(&self.app, popup);
        }
    }

    fn send_mode(&mut self) {
        let Some((mode, _)) = self.mode.take() else { return };
        if !self.app.state::<Modes>().wish(mode) {
            return;
        }
        let app = self.app.clone();
        thread::spawn(move || {
            let (control, modes) = (app.state::<Control>(), app.state::<Modes>());
            let mut next = Some(mode);
            while let Some(mode) = next {
                let result = control.power_mode(mode, false);
                let worked = result.is_ok();
                if let Ok(Some(text)) | Err(text) = result {
                    log::line(format!("Fn+3 failed: {text}"));
                    panes::popup(&app, Popup::Failed { text });
                }
                control.mark_changed();
                let _ = app.emit("config:changed", ());
                next = modes.done(worked, control.sent().0);
            }
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Why {
    Start,
    Woke,
    Charger,
}

/// The firmware writes that put the chosen settings back. Nothing chosen sends nothing.
pub fn reapply_writes(config: &Config, why: Why) -> Vec<Write> {
    let mut writes = Vec::new();
    if why != Why::Start && !config.restore_after_sleep {
        return writes;
    }
    writes.extend(config.power_mode.map(Write::Power));
    writes.extend(config.fan_mode.map(Write::Fan));
    if why != Why::Start || config.light.restore {
        writes.extend(ipc::restore_writes(&config.light));
    }
    writes
}

fn popup_or_failure(result: Result<(), String>, popup: Popup) -> Popup {
    match result {
        Ok(()) => popup,
        Err(text) => Popup::Failed { text },
    }
}

/// The mode Fn+3 goes to, in the order of the Modes page. A key never asks for admin rights:
/// unless the GPU can be switched without (`free`), there is none with the NVIDIA GPU off, and Power
/// saving, which switches it off, is skipped.
fn after(current: Option<PowerMode>, gpu_off: bool, free: bool) -> Option<PowerMode> {
    use PowerMode::{Entertainment, Performance, PowerSaving, Quiet};
    if gpu_off && !free {
        return None;
    }
    Some(match current {
        Some(Quiet) if free => PowerSaving,
        Some(Quiet | PowerSaving) => Entertainment,
        Some(Entertainment) => Performance,
        Some(Performance) | None => Quiet,
    })
}

/// True when the mode switches the NVIDIA GPU and Windows would ask first.
fn needs_permission(mode: PowerMode, gpu_off: bool, free: bool) -> bool {
    !free && gpu_off != (mode == PowerMode::PowerSaving)
}

fn is_light_key(code: u16) -> bool {
    use key::*;
    [LIGHT_UP, LIGHT_DOWN, LIGHT_LOWER, LIGHT_HIGHER, LIGHT_SWITCH, LIGHT_CYCLE].contains(&code)
        || LIGHT_TOGGLE.contains(&code)
}

fn next_level(now: Brightness, code: u16, last: Brightness) -> Brightness {
    let step = |by: i8| {
        let level = (u8::from(now) as i8 + by).clamp(0, 4) as u8;
        Brightness::try_from(level).unwrap_or(now)
    };
    match code {
        key::LIGHT_UP | key::LIGHT_HIGHER => step(1),
        key::LIGHT_DOWN | key::LIGHT_LOWER => step(-1),
        key::LIGHT_CYCLE if now == Brightness::Four => Brightness::Off,
        key::LIGHT_CYCLE => step(1),
        _ if now == Brightness::Off => last,
        _ => Brightness::Off,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_key_never_needs_admin_rights() {
        use PowerMode::*;
        let round = |free| {
            let mut mode = None;
            [(); 5].map(|()| {
                mode = after(mode, false, free);
                mode.unwrap()
            })
        };
        assert_eq!(round(false), [Quiet, Entertainment, Performance, Quiet, Entertainment]);
        assert_eq!(round(true), [Quiet, PowerSaving, Entertainment, Performance, Quiet]);
        assert_eq!(after(Some(PowerSaving), true, false), None);
        assert_eq!(after(Some(PowerSaving), true, true), Some(Entertainment));
    }

    #[test]
    fn a_shortcut_for_a_mode_never_needs_admin_rights() {
        use PowerMode::*;
        assert!(!needs_permission(Quiet, false, false) && !needs_permission(Quiet, true, true));
        assert!(
            needs_permission(Quiet, true, false) && needs_permission(PowerSaving, false, false)
        );
        assert!(!needs_permission(PowerSaving, true, false));
    }

    #[test]
    fn only_the_newest_mode_waits_for_a_gpu_switch() {
        use PowerMode::*;
        let modes = Modes::default();
        assert!(modes.wish(PowerSaving));
        assert!(!modes.wish(Entertainment) && !modes.wish(Performance));
        assert_eq!(modes.heading_for(Some(Quiet)), Some(Performance));
        let done = |worked| modes.done(worked, Some(Quiet));
        assert_eq!((done(true), done(true)), (Some(Performance), None));
        assert!(modes.wish(PowerSaving));
        // A program holds the GPU: the next press goes past Power saving, once.
        assert_eq!(done(false), None);
        let heading = || modes.heading_for(Some(Quiet));
        assert_eq!((heading(), heading()), (Some(PowerSaving), None));
        // Another mode was chosen in the window since: the failure is forgotten.
        assert!(modes.wish(PowerSaving) && done(false).is_none());
        assert_eq!(modes.heading_for(Some(Performance)), None);
    }

    #[test]
    fn light_keys_stop_at_the_ends_and_toggle_back() {
        use Brightness::{Four, Off, Three};
        assert_eq!(next_level(Four, key::LIGHT_UP, Off), Four);
        assert_eq!(next_level(Off, key::LIGHT_DOWN, Off), Off);
        assert_eq!(next_level(Three, 158, Three), Off);
        assert_eq!(next_level(Off, 159, Three), Three);
        assert_eq!(next_level(Four, 138, Three), Off);
        assert_eq!(next_level(Three, 63, Three), Off);
    }

    #[test]
    fn only_chosen_settings_are_sent_again() {
        let mut config = Config::default();
        assert!(reapply_writes(&config, Why::Start).is_empty());
        config.power_mode = Some(PowerMode::Quiet);
        config.fan_mode = Some(FanMode::Automatic);
        config.light.brightness = Some(Brightness::One);
        config.light.restore = false;
        let both = [Write::Power(PowerMode::Quiet), Write::Fan(FanMode::Automatic)];
        assert_eq!(reapply_writes(&config, Why::Start), both);
        assert!(reapply_writes(&config, Why::Woke).len() > both.len());
        config.restore_after_sleep = false;
        assert!(reapply_writes(&config, Why::Woke).is_empty());
    }
}
