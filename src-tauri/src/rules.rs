//! Watches the charger and the battery level, and applies the profile a rule names. On a thread of
//! its own, because Windows may ask for permission and the keys have to keep working meanwhile.

use crate::{
    ipc::Control,
    os::{log, process},
    panes::{self, Popup},
    profiles::{self, Watch},
};
use std::{thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager};

const INTERVAL: Duration = Duration::from_secs(1);

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        if !control.known {
            return;
        }
        let config = control.config.get();
        let mut watch = Watch::new(config.rules, config.source);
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
            let profile = watch.source.filter(|_| due).and_then(|s| profiles::ruled(&config, s));
            let Some(profile) = profile else { continue };
            let popup = match control.apply(profile) {
                Ok(()) => {
                    log::line(format!("rule for {:?}: done", watch.source));
                    Popup::Profile { name: profile.name.clone() }
                }
                // Without the name, which is the user's own text.
                Err(text) => {
                    log::line(format!("rule for {:?} failed: {text}", watch.source));
                    Popup::Failed { text: format!("{}: {text}", profile.name) }
                }
            };
            panes::popup(&app, popup);
            let _ = app.emit("config:changed", ());
        }
    });
}
