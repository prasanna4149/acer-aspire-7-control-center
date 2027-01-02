//! Looks once a second which rule of the list holds, and applies its profile, or puts back what was
//! there before. On a thread of its own, because Windows may ask for permission and the keys have to
//! keep working meanwhile.

use crate::{
    config::Config,
    firmware::commands::{FanMode, PowerMode},
    gpu_switch::Intent,
    ipc::{Control, devices::Port},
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
    pending: Option<u64>,
    winner: Option<u32>,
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
        // The last try to give a mouse its old settings.
        let mut repaid: Option<Instant> = None;
        let old_app_runs = || !control.sample && process::old_app_is_running();
        loop {
            thread::sleep(INTERVAL);
            let Some((plugged_in, level_pct)) = control.power_now() else { continue };
            let config = control.config.get();
            if again.as_ref().is_some_and(|a| a.pending.is_some() && a.at.elapsed() >= PATIENCE) {
                look.at = None;
            }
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
                    again = None;
                    control.gpu_gate.clear();
                    past.look(watch.winner, |id| watch.holds(id));
                    let _ = save(&app, &past);
                    continue;
                }
                Step::Same => {
                    if let Some(port) = control.mouse.get().filter(|_| past.owes_mouse()) {
                        if !port.is_plugged() {
                            repaid = None;
                        } else if repaid.is_none_or(|at| at.elapsed() >= PATIENCE)
                            && !old_app_runs()
                        {
                            repaid = Some(Instant::now());
                            give_back_mouse(port, &mut past);
                            let _ = save(&app, &past);
                        }
                    }
                    if let Some(failed) = &again
                        && let Some(id) = failed.pending
                        && (!watch.still_wins(failed.winner, &facts)
                            || control.gpu_gate.pending().is_none_or(|p| p.id != id)
                            || config != failed.config
                            || control.sent() != failed.modes)
                    {
                        control.gpu_gate.cancel(id);
                        again = None;
                    }
                    let due = |a: &mut Again| a.at.elapsed() >= PATIENCE && !old_app_runs();
                    if let Some(mut failed) = again.take_if(due) {
                        if failed.is_wanted(&config, control.sent(), control.profile_rate())
                            && watch.still_wins(failed.winner, &facts)
                        {
                            try_again(&app, &failed);
                            if failed.pending.is_some_and(|id| {
                                control.gpu_gate.pending().is_some_and(|p| p.id == id)
                            }) {
                                failed.at = Instant::now();
                                again = Some(failed);
                            } else {
                                settle(&app, &mut past);
                            }
                        } else if let Some(id) = failed.pending {
                            control.gpu_gate.cancel(id);
                        }
                    }
                    continue;
                }
            };
            control.gpu_gate.clear();
            // While the old app runs it would change everything back. The turn stays due until then.
            if old_app_runs() {
                watch.winner = from;
                continue;
            }
            again = None;
            let rule = config.rules.iter().find(|rule| Some(rule.id) == to);
            let mut new = rule.map(|rule| New {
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
            let skipped_mouse = skip_mouse_without_snapshot(new.as_mut(), &now);
            if skipped_mouse {
                log::line("rule: mouse settings not changed because they could not be read");
            }
            let previous = past.clone();
            let Some(send) = past.turn(new, |id| watch.holds(id), &now) else {
                let _ = save(&app, &past);
                if skipped_mouse
                    && let Some(p) = rule.and_then(|r| profiles::find(&config, &r.profile))
                {
                    let skipped = profiles::Profile {
                        name: p.name.clone(),
                        mouse: p.mouse.clone(),
                        ..Default::default()
                    };
                    let _ = control.apply_with(&skipped, None, false, false);
                }
                continue;
            };
            // Saved first, so that it also goes back after a crash in between.
            if let Err(error) = prepare(&control.config, &mut past, previous) {
                watch.winner = from;
                log::line(format!("rule not applied: {error}"));
                panes::popup(
                    &app,
                    Popup::Failed { text: "Rule not applied: settings could not be saved".into() },
                );
                thread::sleep(PATIENCE);
                continue;
            }
            let _ = app.emit("config:changed", ());
            let kind = rule.map_or("no rule", |rule| rule.when.kind());
            let name = rule.map(|rule| rule.profile.clone()).filter(|_| !send.back);
            let mouse = mouse_for_rule(&send.parts, &now);
            let mut target = send.parts.profile();
            target.name = name.clone().unwrap_or_default();
            if skipped_mouse {
                target.mouse = rule
                    .and_then(|r| profiles::find(&config, &r.profile))
                    .and_then(|p| p.mouse.clone());
            }
            let sent = control.apply_with(&target, mouse.as_ref(), false, false);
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
                    let pending = control.gpu_gate.pending().map(|p| p.id);
                    // Keep process names out of the log. Never retry a refused or
                    // uncertain GPU-off request through the generic retry path.
                    if pending.is_none() {
                        log::line(format!("rule for {kind} failed: {text}"));
                    }
                    // Only the GPU deferral is known to have made no changes.
                    if pending.is_some() {
                        again = Some(Again {
                            pending,
                            winner: to,
                            parts: send.parts,
                            kind,
                            popup: done,
                            at: Instant::now(),
                            config: control.config.get(),
                            modes: control.sent(),
                            refresh_hz: control.profile_rate(),
                        });
                    }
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

fn skip_mouse_without_snapshot(new: Option<&mut New>, now: &Parts) -> bool {
    if !now.has_mouse()
        && let Some(new) = new.filter(|new| new.profile.has_mouse())
    {
        new.profile = std::mem::take(&mut new.profile).without_mouse();
        return true;
    }
    false
}

fn mouse_for_rule(wanted: &Parts, now: &Parts) -> Option<crate::mouse::Settings> {
    now.has_mouse().then(|| wanted.mouse(now)).flatten()
}

/// Settings that a rule could not put back, because the mouse was not there.
fn give_back_mouse(port: &Port, past: &mut Past) {
    let read = || port.read().map(|s| Parts::new(&profiles::Profile::default(), Some(&s)));
    let Some(now) = read() else { return };
    let Some(settings) = past.repay(&now).mouse(&now) else { return };
    if log::failed("the mouse from before a rule", port.put(&settings)).is_ok()
        && let Some(now) = read()
    {
        past.repay(&now);
    }
}

/// Notes how things are now, to see later what was changed by hand.
fn settle(app: &AppHandle, past: &mut Past) {
    let control = app.state::<Control>();
    let after = past.has_layers().then(|| control.parts_now(past.has_mouse()));
    past.note(after.unwrap_or_default());
    let _ = save(app, past);
}

/// A pending rule must reach disk before the rule changes any settings.
fn save(app: &AppHandle, past: &Past) -> Result<(), String> {
    let control = app.state::<Control>();
    save_to(&control.config, past)?;
    let _ = app.emit("config:changed", ());
    Ok(())
}

fn save_to(store: &crate::config::Store, past: &Past) -> Result<(), String> {
    store.update(|c| c.ruled = Some(past.clone()))
}

fn prepare(store: &crate::config::Store, past: &mut Past, previous: Past) -> Result<(), String> {
    if let Err(error) = save_to(store, past) {
        *past = previous;
        // Store::update keeps failed changes in memory; restore the old state there too.
        let _ = save_to(store, past);
        return Err(error);
    }
    Ok(())
}

/// Without a question from Windows, and quiet when it fails again: the user was told already.
fn try_again(app: &AppHandle, failed: &Again) {
    let (control, kind) = (app.state::<Control>(), failed.kind);
    // A GPU deferral happened before any profile component was applied.
    let mouse = failed
        .pending
        .filter(|_| failed.parts.has_mouse())
        .and_then(|_| mouse_for_rule(&failed.parts, &control.parts_now(true)));
    let intent = failed.pending.map_or(Intent::Rule, Intent::Retry);
    match control.apply_intent(&failed.parts.profile(), mouse.as_ref(), false, intent) {
        Ok(()) => {
            log::line(format!("rule for {kind}: done at the second try"));
            panes::popup(app, failed.popup.clone());
        }
        Err(_) if control.gpu_gate.pending().is_some() => control.mark_changed(),
        Err(text) => log::line(format!("rule for {kind} failed again: {text}")),
    }
    let _ = app.emit("config:changed", ());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_needs_a_mouse_snapshot_before_changing_it() {
        let mouse = crate::mouse::memory::decode(crate::mouse::mock::SAMPLE);
        let profile = profiles::Profile { screen_pct: Some(40), ..Default::default() };
        let parts = Parts::new(&profile, Some(&mouse));
        let mut new = New { id: 1, passes: true, profile: parts.clone() };
        assert!(skip_mouse_without_snapshot(Some(&mut new), &Parts::default()));
        assert!(!new.profile.has_mouse());
        assert_eq!(new.profile.profile().screen_pct, Some(40));
        new.profile = parts.clone();
        assert!(!skip_mouse_without_snapshot(Some(&mut new), &parts));
        assert!(new.profile.has_mouse());
        assert_eq!(mouse_for_rule(&parts, &Parts::default()), None);
        assert_eq!(mouse_for_rule(&parts, &parts), Some(mouse));
    }

    #[test]
    fn the_mouse_gets_its_settings_back_when_it_returns() {
        let desk = crate::ipc::devices::Desk::new(true);
        let port = desk.port(|| ());
        let mine = port.read().unwrap();
        let mut game = mine.clone();
        game.polling_hz = if mine.polling_hz == 500 { 1000 } else { 500 };
        let parts = |s: &crate::mouse::Settings| Parts::new(&profiles::Profile::default(), Some(s));
        let mut past = Past::default();
        let new = New { id: 1, passes: true, profile: parts(&game) };
        past.turn(Some(new), |_| true, &parts(&mine)).unwrap();
        port.put(&game).unwrap();
        past.note(parts(&game));
        desk.pull_cable();
        past.turn(None, |_| false, &Parts::default());
        past.note(Parts::default());
        give_back_mouse(&port, &mut past);
        assert!(past.owes_mouse());
        desk.plug_in();
        give_back_mouse(&port, &mut past);
        assert_eq!((port.read(), past.owes_mouse()), (Some(mine), false));
    }

    #[test]
    fn a_rule_is_not_ready_when_its_recovery_state_cannot_be_saved() {
        let store = crate::config::Store::at(None);
        let previous = Past::default();
        let mut past = previous.clone();
        past.look(Some(7), |_| true);
        assert!(prepare(&store, &mut past, previous.clone()).is_err());
        assert_eq!(past, previous);
        assert_eq!(store.get().ruled, Some(previous));
    }

    #[test]
    fn a_failed_rule_is_not_tried_again_after_another_change() {
        let config = Config::default();
        let modes = (Some(PowerMode::Quiet), None);
        let again = Again {
            pending: None,
            winner: None,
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
