//! Looks once a second which rule of the list holds, and applies its profile, or puts back what was
//! there before. On a thread of its own, because Windows may ask for permission and the keys have to
//! keep working meanwhile.

use crate::{
    config::Config,
    firmware::commands::{FanMode, PowerMode},
    ipc::Control,
    layers::{New, Parts, Past},
    os::{display, log, process, programs},
    panes::{self, Popup},
    profiles,
    when::{Facts, Rule, Step, Watch, When},
};
use std::{
    collections::HashSet,
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::System::SystemInformation::GetLocalTime;

const INTERVAL: Duration = Duration::from_secs(1);
/// Programs and screens are looked at this often, and only for a rule that needs them.
const LOOK: Duration = Duration::from_secs(4);
/// Until a rule that failed is tried once more.
const PATIENCE: Duration = Duration::from_secs(30);

type Modes = (Option<PowerMode>, Option<FanMode>);

/// What did not work, and how everything was after that.
struct Again {
    parts: Parts,
    kind: &'static str,
    popup: Popup,
    at: Instant,
    config: Config,
    modes: Modes,
    refresh_hz: Option<u32>,
}

impl Again {
    /// Not after any other change: that was the user, or a newer rule.
    fn is_wanted(&self, config: &Config, modes: Modes, refresh_hz: Option<u32>) -> bool {
        self.config == *config && self.modes == modes && self.refresh_hz == refresh_hz
    }
}

/// What costs a little to find out.
#[derive(Default)]
struct Look {
    at: Option<Instant>,
    /// The programs looked for, so that a new rule does not wait.
    wanted: HashSet<String>,
    screen: Option<bool>,
    programs: HashSet<String>,
}

impl Look {
    fn refresh(&mut self, rules: &[Rule]) {
        let wanted = programs_of(rules);
        if self.wanted == wanted && self.at.is_some_and(|at| at.elapsed() < LOOK) {
            return;
        }
        self.at = Some(Instant::now());
        let screen = rules.iter().any(|rule| rule.when == When::Screen);
        self.screen = if screen { display::has_external() } else { None };
        self.programs = if wanted.is_empty() { HashSet::new() } else { programs::running(&wanted) };
        self.wanted = wanted;
    }
}

fn programs_of(rules: &[Rule]) -> HashSet<String> {
    let path = |rule: &Rule| match &rule.when {
        When::Program { path } => Some(path.to_lowercase()),
        _ => None,
    };
    rules.iter().filter_map(path).collect()
}

fn minute_of_day() -> u16 {
    // SAFETY: only answers with the time.
    let time = unsafe { GetLocalTime() };
    time.wHour * 60 + time.wMinute
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        if !control.known {
            return;
        }
        let config = control.config.get();
        let mut watch = Watch::new(config.rules, config.ruled.as_ref().map(|past| past.winner));
        let mut past = config.ruled.unwrap_or_default();
        let mut look = Look::default();
        let mut again: Option<Again> = None;
        let old_app_runs = || !control.sample && process::old_app_is_running();
        loop {
            thread::sleep(INTERVAL);
            let Some((plugged_in, level_pct)) = control.power_now() else { continue };
            let config = control.config.get();
            look.refresh(&config.rules);
            let facts = Facts {
                plugged_in,
                level_pct,
                minute: minute_of_day(),
                screen: look.screen,
                programs: look.programs.clone(),
                hottest: control.hottest(),
            };
            let (from, to) = match watch.step(&config.rules, &facts, Instant::now()) {
                Step::Turn { from, to } => (from, to),
                Step::Looked => {
                    past.look(watch.winner, |id| watch.holds(id));
                    save(&app, &past);
                    continue;
                }
                Step::Same => {
                    let due = |a: &mut Again| a.at.elapsed() >= PATIENCE && !old_app_runs();
                    if let Some(failed) = again.take_if(due)
                        && failed.is_wanted(&config, control.sent(), display::refresh_hz())
                    {
                        try_again(&app, &failed);
                        settle(&app, &mut past);
                    }
                    continue;
                }
            };
            // While the old app runs it would change everything back. The turn stays due until then.
            if old_app_runs() {
                watch.winner = from;
                continue;
            }
            again = None;
            let rule = config.rules.iter().find(|rule| Some(rule.id) == to);
            let new = rule.map(|rule| New {
                id: rule.id,
                passes: rule.when.passes(),
                profile: profiles::find(&config, &rule.profile)
                    .map(|profile| Parts::new(profile, control.mouse_of(profile).as_ref()))
                    .unwrap_or_default(),
            });
            // Only then: reading the mouse takes a second or two.
            let with_mouse =
                past.has_mouse() || new.as_ref().is_some_and(|n| n.profile.has_mouse());
            let now = control.parts_now(with_mouse);
            let Some(send) = past.turn(new, |id| watch.holds(id), &now) else {
                save(&app, &past);
                continue;
            };
            // Saved first, so that it also goes back after a crash in between.
            save(&app, &past);
            let kind = rule.map_or("no rule", |rule| rule.when.kind());
            let name = rule.map(|rule| rule.profile.clone()).filter(|_| !send.back);
            let mouse = send.parts.mouse(&now);
            let sent = control.apply_with(&send.parts.profile(), mouse.as_ref(), true, false);
            settle(&app, &mut past);
            let done = name.clone().map_or(Popup::Back, |name| Popup::Profile { name });
            let popup = match sent {
                Ok(()) => {
                    let what = if send.back { "settings from before" } else { "profile" };
                    log::line(format!("rule for {kind}: {what}, done"));
                    done
                }
                // Without the name, which is the user's own text.
                Err(text) => {
                    log::line(format!("rule for {kind} failed: {text}"));
                    again = Some(Again {
                        parts: send.parts,
                        kind,
                        popup: done,
                        at: Instant::now(),
                        config: control.config.get(),
                        modes: control.sent(),
                        refresh_hz: display::refresh_hz(),
                    });
                    Popup::Failed {
                        text: name.map_or(text.clone(), |name| format!("{name}: {text}")),
                    }
                }
            };
            panes::popup(&app, popup);
            let _ = app.emit("config:changed", ());
        }
    });
}

/// Notes how things are now, to see later what was changed by hand.
fn settle(app: &AppHandle, past: &mut Past) {
    let control = app.state::<Control>();
    let after = past.has_layers().then(|| control.parts_now(past.has_mouse()));
    past.note(after.unwrap_or_default());
    save(app, past);
}

/// Not saved only means that the next start may act once more.
fn save(app: &AppHandle, past: &Past) {
    let control = app.state::<Control>();
    if control.config.get().ruled.as_ref() != Some(past) {
        let _ = control.config.update(|c| c.ruled = Some(past.clone()));
        let _ = app.emit("config:changed", ());
    }
}

/// Without a question from Windows, and quiet when it fails again: the user was told already.
fn try_again(app: &AppHandle, failed: &Again) {
    let (control, kind) = (app.state::<Control>(), failed.kind);
    // The mouse is not among the failures, so it is not sent again.
    match control.apply_with(&failed.parts.profile(), None, false, false) {
        Ok(()) => {
            log::line(format!("rule for {kind}: done at the second try"));
            panes::popup(app, failed.popup.clone());
        }
        Err(text) => log::line(format!("rule for {kind} failed again: {text}")),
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
        let again = Again {
            parts: Parts::default(),
            kind: "battery",
            popup: Popup::Back,
            at: Instant::now(),
            config: config.clone(),
            modes,
            refresh_hz: Some(60),
        };
        assert!(again.is_wanted(&config, modes, Some(60)));
        assert!(!again.is_wanted(&config, modes, Some(144)));
        assert!(!again.is_wanted(&config, (Some(PowerMode::Performance), None), Some(60)));
        let brighter = Config { warn_heat: false, ..config };
        assert!(!again.is_wanted(&brighter, modes, Some(60)));
    }

    #[test]
    fn only_rules_with_a_program_are_looked_for() {
        let program = When::Program { path: r"C:\Games\Game.exe".into() };
        let rule = |id, when| Rule { id, when, profile: "A".into() };
        assert!(programs_of(&[rule(1, When::Charger)]).is_empty());
        let wanted = programs_of(&[rule(1, program), rule(2, When::Screen)]);
        assert_eq!(wanted, HashSet::from([r"c:\games\game.exe".to_owned()]));
    }
}
