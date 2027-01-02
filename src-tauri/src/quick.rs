//! What the own shortcuts and the menu of the tray icon do, in the same way as the Fn keys and with the same
//! popups. Never call these from a menu event: they wait for the laptop.

use crate::{
    firmware::{
        Error,
        commands::{FanMode, PowerMode},
    },
    ipc::Control,
    os::{ask, log, nvidia_power, process, reach},
    panes::{self, Popup},
    profiles,
    shortcuts::{self, Action},
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
};
use tauri::{AppHandle, Emitter, Manager};

/// A mode or profile is being set, or a question about it is open. Another choice is ignored until then, as
/// in the window.
static CHOOSING: AtomicBool = AtomicBool::new(false);
static TYPING: AtomicBool = AtomicBool::new(false);

/// One at a time. `None` while another holds it.
struct Turn(&'static AtomicBool);

impl Turn {
    fn take(what: &'static AtomicBool) -> Option<Self> {
        (!what.swap(true, Ordering::AcqRel)).then(|| Self(what))
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// Why nothing can be changed now.
pub fn refusal(control: &Control) -> Option<String> {
    if !control.known {
        Some(Error::OtherLaptop.to_string())
    } else if !control.sample && process::old_app_is_running() {
        Some("the old Control Center is running and would change it back".into())
    } else {
        None
    }
}

/// Shows what happened and lets the window follow.
fn say(app: &AppHandle, popup: Option<Popup>) {
    app.state::<Control>().mark_changed();
    let _ = app.emit("config:changed", ());
    if let Some(popup) = popup {
        panes::popup(app, popup);
    }
}

fn failed(what: &str, text: String) -> Popup {
    log::line(format!("{what} failed: {text}"));
    Popup::Failed { text }
}

/// For the tray menu: nothing may be sent without this.
fn allowed(app: &AppHandle) -> bool {
    let why = refusal(&app.state::<Control>());
    let allowed = why.is_none();
    if let Some(text) = why {
        panes::popup(app, Popup::Failed { text });
    }
    allowed
}

/// True when this mode switches the NVIDIA GPU off and the user does not want that.
fn declines(control: &Control, mode: Option<PowerMode>) -> bool {
    let closes_programs =
        mode == Some(PowerMode::PowerSaving) && (control.sample || !nvidia_power::is_off());
    closes_programs && !ask::gpu_off()
}

/// From the tray. As on the Modes page: first the warning, and then Windows may ask for permission.
pub fn power_mode(app: &AppHandle, mode: PowerMode) {
    let control = app.state::<Control>();
    let Some(_turn) = Turn::take(&CHOOSING).filter(|_| allowed(app)) else { return };
    if declines(&control, Some(mode)) {
        return;
    }
    let popup = match control.power_mode(mode, true) {
        Ok(None) => control.config.get().notify_mode.then_some(Popup::Mode { mode }),
        // The laptop changed, something after it did not.
        Ok(Some(text)) | Err(text) => Some(failed("the mode from the tray", text)),
    };
    say(app, popup);
}

/// From the tray.
pub fn fan_mode(app: &AppHandle, mode: FanMode) {
    if !allowed(app) {
        return;
    }
    let popup = match app.state::<Control>().fan_mode(mode) {
        Ok(()) => Popup::Fan { mode },
        Err(text) => failed("the fans from the tray", text),
    };
    say(app, Some(popup));
}

/// For a minute, or back at once when it is on.
pub fn full_speed(app: &AppHandle) {
    if !allowed(app) {
        return;
    }
    let control = app.state::<Control>();
    let on = control.full().is_none();
    let popup = if on && control.sent().1 == Some(FanMode::Maximum) {
        // Nothing to add, as in the window.
        Popup::Fan { mode: FanMode::Maximum }
    } else {
        match if on { control.start_full(false) } else { control.end_full() } {
            Ok(()) => Popup::FullSpeed { on },
            Err(text) => failed("full speed", text),
        }
    };
    say(app, Some(popup));
}

/// From the tray (`asks`) with the same questions as in the window, from a key without any.
pub fn profile(app: &AppHandle, name: &str, asks: bool) {
    let control = app.state::<Control>();
    let Some(_turn) = Turn::take(&CHOOSING).filter(|_| allowed(app)) else { return };
    let config = control.config.get();
    let popup = match profiles::find(&config, name) {
        None => Popup::Failed { text: "this profile is gone".into() },
        Some(profile) => {
            if asks && declines(&control, profile.power_mode) {
                return;
            }
            match control.apply(profile, asks, true) {
                Ok(()) => Popup::Profile { name: name.to_owned() },
                // Without the name, which is the user's own text.
                Err(text) => failed("a profile", text),
            }
        }
    };
    say(app, Some(popup));
}

/// The ones that take a while, each on a thread of its own, so that the keys keep working.
pub fn slow(app: &AppHandle, action: &Action, key: u8) {
    let (app, action) = (app.clone(), action.clone());
    thread::spawn(move || {
        let sample = app.state::<Control>().sample;
        let result = match &action {
            Action::Profile { name } => return profile(&app, name, false),
            Action::Open { .. } | Action::Type { .. } if sample => return,
            Action::Open { target } => {
                log::line(format!("a shortcut opens {}", kind_of(target)));
                reach::open(target)
            }
            Action::Type { text } => {
                let Some(_turn) = Turn::take(&TYPING) else { return };
                reach::type_text(text, key)
            }
            _ => return,
        };
        // The messages hold neither the address nor the text.
        if let Err(text) = result {
            panes::popup(&app, failed("a shortcut", text));
        }
    });
}

fn kind_of(target: &str) -> &'static str {
    if shortcuts::is_web(target) { "a web address" } else { "a file or folder" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::Store,
        firmware::{mock::Mock, queue::Queue},
    };

    #[test]
    fn nothing_is_sent_to_another_laptop() {
        let control = |known| {
            Control::new(Queue::start(|| Ok(Mock::default())), Store::at(None), true, known)
        };
        assert!(refusal(&control(false)).is_some() && refusal(&control(true)).is_none());
    }

    #[test]
    fn a_second_choice_waits_for_nothing() {
        static BUSY: AtomicBool = AtomicBool::new(false);
        let first = Turn::take(&BUSY);
        assert!(first.is_some() && Turn::take(&BUSY).is_none());
        // The refused one must not end the first.
        assert!(Turn::take(&BUSY).is_none());
        drop(first);
        assert!(Turn::take(&BUSY).is_some());
    }

    #[test]
    fn the_log_gets_no_address() {
        assert_eq!(kind_of("https://example.com/private"), "a web address");
        assert_eq!(kind_of(r"C:\Users\somebody\diary.txt"), "a file or folder");
    }
}
