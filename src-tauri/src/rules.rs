//! Watches the charger and the battery level, and applies the profile a rule names. On a thread of
//! its own, because Windows may ask for permission and the keys have to keep working meanwhile.

use crate::{
    config::Config,
    firmware::commands::{FanMode, PowerMode},
    ipc::Control,
    os::{log, process},
    panes::{self, Popup},
    profiles::{self, Source, Watch},
};
use std::{
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const INTERVAL: Duration = Duration::from_secs(1);
/// Until a rule that failed is tried once more.
const PATIENCE: Duration = Duration::from_secs(30);

type Modes = (Option<PowerMode>, Option<FanMode>);

/// A rule that failed, and how everything was after that.
struct Again {
    source: Source,
    at: Instant,
    config: Config,
    modes: Modes,
}

impl Again {
    /// Not after any other change: that was the user, or a newer rule.
    fn is_wanted(&self, config: &Config, modes: Modes) -> bool {
        self.config == *config && self.modes == modes
    }
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        if !control.known {
            return;
        }
        let config = control.config.get();
        let mut watch = Watch::new(config.rules, config.source);
        let mut again: Option<Again> = None;
        loop {
            thread::sleep(INTERVAL);
            let Some((plugged_in, level_pct)) = control.power_now() else { continue };
            let config = control.config.get();
            let before = watch.source;
            let due = watch.step(&config.rules, plugged_in, level_pct);
            // While the old app runs it would change everything back. The rule stays due until then.
            if due && !control.sample && process::old_app_is_running() {
                watch.source = before;
                continue;
            }
            if watch.source != config.source {
                // Not saved only means that the next start may act once more.
                let _ = control.config.update(|c| c.source = watch.source);
            }
            let second = again.take_if(|a| due || a.at.elapsed() >= PATIENCE);
            let second = second.filter(|a| !due && a.is_wanted(&config, control.sent()));
            if let Some(Again { source, .. }) = second {
                if control.sample || !process::old_app_is_running() {
                    try_again(&app, &config, source);
                }
                continue;
            }
            let Some(source) = watch.source.filter(|_| due) else { continue };
            let Some(profile) = profiles::ruled(&config, source) else { continue };
            let popup = match control.apply(profile, true) {
                Ok(()) => {
                    log::line(format!("rule for {source:?}: done"));
                    Popup::Profile { name: profile.name.clone() }
                }
                // Without the name, which is the user's own text.
                Err(text) => {
                    log::line(format!("rule for {source:?} failed: {text}"));
                    let (config, modes) = (control.config.get(), control.sent());
                    again = Some(Again { source, at: Instant::now(), config, modes });
                    Popup::Failed { text: format!("{}: {text}", profile.name) }
                }
            };
            panes::popup(&app, popup);
            let _ = app.emit("config:changed", ());
        }
    });
}

/// Without a question from Windows, and quiet when it fails again: the user was told already.
fn try_again(app: &AppHandle, config: &Config, source: Source) {
    let control = app.state::<Control>();
    let Some(profile) = profiles::ruled(config, source) else { return };
    match control.apply(profile, false) {
        Ok(()) => {
            log::line(format!("rule for {source:?}: done at the second try"));
            panes::popup(app, Popup::Profile { name: profile.name.clone() });
        }
        Err(text) => log::line(format!("rule for {source:?} failed again: {text}")),
    }
    let _ = app.emit("config:changed", ());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_rule_is_not_tried_again_after_another_change() {
        let config = Config::default();
        let modes = (Some(PowerMode::Quiet), None);
        let again =
            Again { source: Source::Battery, at: Instant::now(), config: config.clone(), modes };
        assert!(again.is_wanted(&config, modes));
        assert!(!again.is_wanted(&config, (Some(PowerMode::Performance), None)));
        let brighter = Config { warn_heat: false, ..config };
        assert!(!again.is_wanted(&brighter, modes));
    }
}
