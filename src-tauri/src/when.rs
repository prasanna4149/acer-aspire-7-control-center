//! The list "When ... then <profile>": which rule holds now, and when that has changed for good.
//! Plain data and pure functions; `rules` looks at Windows, and `layers` works out what to send.

use serde::{Deserialize, Deserializer, Serialize};
use std::{
    collections::HashSet,
    time::{Duration, Instant},
};

pub const MOST: usize = 20;
/// Plugging in often reports twice within seconds, so a change has to last this many checks.
const SETTLED: u8 = 3;
/// A program that was not seen for this long has ended. A launcher may start it anew in between.
const GONE: Duration = Duration::from_secs(15);
/// This much cooler, and for as long, before "hot" ends.
const COOLER_C: u32 = 10;
/// A drop shorter than this does not end a hot time.
const DIP: Duration = Duration::from_secs(20);
/// Without a reading for longer, as in sleep, the time starts again.
const GAP: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum When {
    Charger,
    Battery,
    /// On battery and below this level, until the charger is back.
    Low {
        pct: u8,
    },
    /// A program runs: its path, or only its file name.
    Program {
        path: String,
    },
    /// Minutes since midnight. May go over midnight.
    Time {
        from: u16,
        to: u16,
    },
    /// Another screen is in use.
    Screen,
    /// The hottest chip, for some minutes.
    Hot {
        temp_c: u32,
        minutes: u32,
    },
}

impl When {
    /// True when the settings from before come back at its end. The charger and the battery are not
    /// like that: one of them always holds, and what they set stays.
    pub fn passes(&self) -> bool {
        !matches!(self, Self::Charger | Self::Battery | Self::Low { .. })
    }

    /// For the log: without the name of a program.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Charger => "charger",
            Self::Battery => "battery",
            Self::Low { .. } => "low battery",
            Self::Program { .. } => "a program",
            Self::Time { .. } => "time of day",
            Self::Screen => "external screen",
            Self::Hot { .. } => "hot",
        }
    }

    fn check(&self) -> Result<(), String> {
        let (good, text) = match self {
            Self::Charger | Self::Battery | Self::Screen => return Ok(()),
            Self::Low { pct } => ((10..=50).contains(pct), "the battery level has to be 10 to 50%"),
            Self::Program { path } => (
                (1..=1024).contains(&path.trim().len()) && !path.chars().any(char::is_control),
                "choose a program",
            ),
            Self::Time { from, to } => (
                *from < 1440 && *to < 1440 && from != to,
                "the two times have to be different times of the day",
            ),
            Self::Hot { temp_c, minutes } => (
                (60..=95).contains(temp_c) && (1..=30).contains(minutes),
                "hot goes from 60 to 95 °C, for 1 to 30 minutes",
            ),
        };
        if good { Ok(()) } else { Err(text.into()) }
    }
}

/// The first rule of the list that holds decides.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    /// Stays the same while the rule is moved or changed.
    pub id: u32,
    pub when: When,
    /// The name of a profile.
    pub profile: String,
}

pub fn check(rules: &[Rule]) -> Result<(), String> {
    if rules.len() > MOST {
        return Err(format!("{MOST} rules at most"));
    }
    for (i, rule) in rules.iter().enumerate() {
        rule.when.check()?;
        if rule.id == 0 {
            return Err("a rule has no number".into());
        }
        if rules[..i].iter().any(|other| other.id == rule.id) {
            return Err("two rules have the same number".into());
        }
    }
    Ok(())
}

/// The three fixed rows of version 0.4.0 and older.
#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Rows {
    charger: Option<String>,
    battery: Option<String>,
    low: Option<String>,
    low_pct: u8,
}

impl Default for Rows {
    fn default() -> Self {
        Self { charger: None, battery: None, low: None, low_pct: 20 }
    }
}

impl From<Rows> for Vec<Rule> {
    /// Low battery first, because it is a part of "on battery".
    fn from(rows: Rows) -> Self {
        [
            (When::Low { pct: rows.low_pct }, rows.low),
            (When::Charger, rows.charger),
            (When::Battery, rows.battery),
        ]
        .into_iter()
        .filter_map(|(when, profile)| Some((when, profile?)))
        .zip(1..)
        .map(|((when, profile), id)| Rule { id, when, profile })
        .collect()
    }
}

/// Reads the list, and turns the old rows into one.
pub fn read<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Rule>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        List(Vec<Rule>),
        Rows(Rows),
    }
    Ok(match Stored::deserialize(from)? {
        Stored::List(rules) => rules,
        Stored::Rows(rows) => rows.into(),
    })
}

/// How things are now.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub plugged_in: bool,
    pub level_pct: u8,
    /// Since midnight.
    pub minute: u16,
    /// `None` while all screens are off.
    pub screen: Option<bool>,
    /// The programs of the rules that run, in small letters.
    pub programs: HashSet<String>,
    /// The newest temperature, and when it was read.
    pub hottest: Option<(Instant, u32, bool)>,
}

/// What one rule needs to know of the past.
struct Memory {
    id: u32,
    when: When,
    on: bool,
    seen: Option<Instant>,
    heat: Heat,
}

impl Memory {
    fn check(&mut self, facts: &Facts, now: Instant) {
        self.on = match &self.when {
            When::Charger => facts.plugged_in,
            When::Battery => !facts.plugged_in,
            // Until the charger is back, so a level around the limit changes nothing.
            When::Low { pct } => !facts.plugged_in && (self.on || facts.level_pct < *pct),
            When::Program { path } => {
                if facts.programs.contains(&path.to_lowercase()) {
                    self.seen = Some(now);
                }
                self.seen.is_some_and(|at| now.duration_since(at) < GONE)
            }
            When::Time { from, to } if from < to => (*from..*to).contains(&facts.minute),
            When::Time { from, to } => facts.minute >= *from || facts.minute < *to,
            When::Screen => facts.screen.unwrap_or(self.on),
            When::Hot { temp_c, minutes } => {
                let long = Duration::from_secs(u64::from(*minutes) * 60);
                self.heat.check(facts.hottest, self.on, *temp_c, long)
            }
        };
    }
}

/// How long it has been hot, or cool again.
#[derive(Default)]
struct Heat {
    since: Option<Instant>,
    /// The last reading that counted.
    last: Option<Instant>,
    read: Option<Instant>,
}

impl Heat {
    fn check(
        &mut self,
        reading: Option<(Instant, u32, bool)>,
        on: bool,
        limit_c: u32,
        long: Duration,
    ) -> bool {
        let Some((at, temp_c, complete)) = reading else {
            self.since = None;
            return on;
        };
        if on && !complete {
            self.since = None;
            return on;
        }
        if Some(at) == self.read {
            return on;
        }
        if self.read.is_some_and(|read| at.duration_since(read) > GAP) {
            self.since = None;
        }
        self.read = Some(at);
        let counts = if on { temp_c + COOLER_C <= limit_c } else { temp_c >= limit_c };
        if counts {
            self.last = Some(at);
            let since = *self.since.get_or_insert(at);
            if at.duration_since(since) >= long {
                self.since = None;
                return !on;
            }
        } else if self.last.is_none_or(|last| at.duration_since(last) > DIP) {
            self.since = None;
        }
        on
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Same,
    /// The list was changed: only looked at, because that is no reason to switch.
    Looked,
    /// Another rule decides now, or none.
    Turn {
        from: Option<u32>,
        to: Option<u32>,
    },
}

/// Decides when a rule acts: once, each time another one holds and that stays so. A change made by
/// hand therefore lasts until then.
pub struct Watch {
    rules: Vec<Rule>,
    memory: Vec<Memory>,
    /// The rule that decides. Set it back to put a turn off.
    pub winner: Option<u32>,
    looked: bool,
    next: Option<(Option<u32>, u8)>,
}

impl Watch {
    /// `winner` is the one from before the app started, if it has ever looked.
    pub fn new(rules: Vec<Rule>, winner: Option<Option<u32>>) -> Self {
        let looked = winner.is_some();
        let winner = winner.flatten();
        let memory = rules.iter().map(|rule| remember(rule, winner == Some(rule.id))).collect();
        Self { rules, memory, winner, looked, next: None }
    }

    /// Called once a second.
    pub fn step(&mut self, rules: &[Rule], facts: &Facts, now: Instant) -> Step {
        let edited = rules != self.rules || !self.looked;
        if edited {
            let mut old = std::mem::take(&mut self.memory);
            let mut kept = |rule: &Rule| {
                let at = old.iter().position(|m| m.id == rule.id && m.when == rule.when)?;
                Some(old.swap_remove(at))
            };
            self.memory =
                rules.iter().map(|r| kept(r).unwrap_or_else(|| remember(r, false))).collect();
            self.rules = rules.to_vec();
        }
        self.memory.iter_mut().for_each(|m| m.check(facts, now));
        let to = self.memory.iter().find(|m| m.on).map(|m| m.id);
        let from = self.winner;
        if edited {
            (self.looked, self.winner, self.next) = (true, to, None);
            return Step::Looked;
        }
        if to == from {
            self.next = None;
            return Step::Same;
        }
        let seen = match self.next {
            Some((next, seen)) if next == to => seen + 1,
            _ => 1,
        };
        self.next = Some((to, seen));
        if seen < SETTLED {
            return Step::Same;
        }
        (self.winner, self.next) = (to, None);
        Step::Turn { from, to }
    }

    /// A change that is still settling already invalidates a deferred action.
    pub fn still_wins(&self, winner: Option<u32>, facts: &Facts) -> bool {
        if self.next.is_some() || self.winner != winner {
            return false;
        }
        for entry in &self.memory {
            match &entry.when {
                When::Screen if facts.screen.is_none() => return false,
                When::Program { path }
                    if entry.on && !facts.programs.contains(&path.to_lowercase()) =>
                {
                    return false;
                }
                When::Hot { .. }
                    if facts.hottest.is_none_or(|(at, _, complete)| {
                        !complete || at.elapsed() > Duration::from_secs(15)
                    }) =>
                {
                    return false;
                }
                _ => {}
            }
            if Some(entry.id) == winner {
                return entry.on;
            }
        }
        winner.is_none()
    }

    pub fn holds(&self, id: u32) -> bool {
        self.memory.iter().any(|m| m.id == id && m.on)
    }
}

fn remember(rule: &Rule, on: bool) -> Memory {
    Memory { id: rule.id, when: rule.when.clone(), on, seen: None, heat: Heat::default() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(id: u32, when: When) -> Rule {
        Rule { id, when, profile: format!("P{id}") }
    }

    fn power() -> Vec<Rule> {
        vec![rule(1, When::Low { pct: 20 }), rule(2, When::Charger), rule(3, When::Battery)]
    }

    fn at(plugged_in: bool, level_pct: u8) -> Facts {
        Facts { plugged_in, level_pct, ..Facts::default() }
    }

    struct Run {
        watch: Watch,
        rules: Vec<Rule>,
        now: Instant,
    }

    impl Run {
        fn new(rules: Vec<Rule>, winner: Option<Option<u32>>) -> Self {
            Self { watch: Watch::new(rules.clone(), winner), rules, now: Instant::now() }
        }

        /// One check a second, and who decides after each turn.
        fn go(&mut self, seconds: impl IntoIterator<Item = Facts>) -> Vec<Option<u32>> {
            let mut turns = Vec::new();
            for facts in seconds {
                self.now += Duration::from_secs(1);
                if let Step::Turn { to, .. } = self.watch.step(&self.rules, &facts, self.now) {
                    turns.push(to);
                }
            }
            turns
        }

        /// The same for some seconds.
        fn stay(&mut self, facts: &Facts, seconds: usize) -> Vec<Option<u32>> {
            self.go(vec![facts.clone(); seconds])
        }

        /// One temperature every 5 seconds, as in the tray.
        fn heat(&mut self, temp_c: u32, seconds: usize) -> Vec<Option<u32>> {
            (0..seconds / 5)
                .flat_map(|_| {
                    let hottest = Some((self.now, temp_c, true));
                    self.stay(&Facts { hottest, ..Facts::default() }, 5)
                })
                .collect()
        }
    }

    #[test]
    fn a_rule_acts_once_per_change_and_not_on_flapping() {
        let mut run = Run::new(power(), Some(Some(3)));
        // In, out, in again within seconds, then it stays.
        let flapping = [(true, 50), (false, 50), (true, 50), (true, 50)];
        assert!(run.go(flapping.map(|(p, l)| at(p, l))).is_empty());
        assert_eq!(run.stay(&at(true, 50), 9), [Some(2)]);
        // A short loss of power changes nothing.
        assert!(run.stay(&at(false, 50), 2).is_empty());
        assert!(run.stay(&at(true, 50), 9).is_empty());
    }

    #[test]
    fn low_battery_acts_once_until_the_charger_is_back() {
        let mut run = Run::new(power(), Some(Some(3)));
        assert_eq!(run.go((10..25).rev().map(|level| at(false, level))), [Some(1)]);
        assert!(run.stay(&at(false, 22), 5).is_empty());
        assert_eq!(run.stay(&at(true, 19), 5), [Some(2)]);
        // Unplugged while still low: one rule, not two.
        assert_eq!(run.stay(&at(false, 19), 9), [Some(1)]);
        // Put off, as while the old app runs: due again after the same wait.
        run.watch.winner = Some(2);
        assert_eq!(run.stay(&at(false, 19), 9), [Some(1)]);
        // Still low after a start of the app.
        let mut again = Run::new(power(), Some(Some(1)));
        assert!(again.stay(&at(false, 22), 9).is_empty());
    }

    #[test]
    fn rules_act_at_start_only_when_something_changed_while_away() {
        assert!(Run::new(power(), Some(Some(2))).stay(&at(true, 50), 9).is_empty());
        assert_eq!(Run::new(power(), Some(Some(2))).stay(&at(false, 50), 9), [Some(3)]);
        // The first start, and every change of the list, only look.
        let mut run = Run::new(power(), None);
        assert!(run.stay(&at(false, 40), 9).is_empty());
        run.rules[0].when = When::Low { pct: 50 };
        assert!(run.stay(&at(false, 40), 9).is_empty());
        assert_eq!(run.watch.winner, Some(1));
        run.rules.swap(0, 2);
        assert!(run.stay(&at(false, 40), 9).is_empty());
        assert_eq!(run.watch.winner, Some(3));
    }

    #[test]
    fn the_first_rule_that_holds_wins() {
        let program = |path: &str| When::Program { path: path.into() };
        let mut run = Run::new(
            vec![
                rule(7, program(r"C:\Game.exe")),
                rule(8, program("vlc.exe")),
                rule(2, When::Charger),
            ],
            Some(Some(2)),
        );
        let with = |names: &[&str]| Facts {
            programs: names.iter().map(|n| n.to_string()).collect(),
            ..at(true, 50)
        };
        assert_eq!(run.stay(&with(&["vlc.exe"]), 9), [Some(8)]);
        assert_eq!(run.stay(&with(&["vlc.exe", r"c:\game.exe"]), 9), [Some(7)]);
        assert!(run.stay(&with(&[r"c:\game.exe"]), 60).is_empty());
        // A launcher that starts the game anew.
        assert!(run.stay(&with(&[]), 12).is_empty());
        assert!(run.stay(&with(&[r"c:\game.exe"]), 9).is_empty());
        assert_eq!(run.stay(&with(&[]), 30), [Some(2)]);
    }

    #[test]
    fn a_time_may_go_over_midnight() {
        let mut night = Run::new(vec![rule(1, When::Time { from: 22 * 60, to: 7 * 60 })], None);
        let time = |minute| Facts { minute, ..Facts::default() };
        night.stay(&time(21 * 60 + 59), 1);
        assert_eq!(night.stay(&time(22 * 60), 5), [Some(1)]);
        assert!(night.stay(&time(0), 5).is_empty());
        assert!(night.stay(&time(7 * 60 - 1), 5).is_empty());
        assert_eq!(night.stay(&time(7 * 60), 5), [None]);
        let mut day = Run::new(vec![rule(1, When::Time { from: 540, to: 1020 })], None);
        day.stay(&time(0), 1);
        assert_eq!(day.stay(&time(540), 5), [Some(1)]);
        assert_eq!(day.stay(&time(1020), 5), [None]);
    }

    #[test]
    fn screens_that_sleep_change_nothing() {
        let mut run = Run::new(vec![rule(1, When::Screen)], None);
        let screen = |screen| Facts { screen, ..Facts::default() };
        run.stay(&screen(Some(false)), 1);
        assert_eq!(run.stay(&screen(Some(true)), 5), [Some(1)]);
        assert!(run.stay(&screen(None), 50).is_empty());
        assert_eq!(run.stay(&screen(Some(false)), 5), [None]);
    }

    #[test]
    fn an_expiring_rule_cannot_retry_during_debounce() {
        let list = vec![rule(7, When::Battery)];
        let mut watch = Watch::new(list.clone(), None);
        let mut facts = Facts::default();
        watch.step(&list, &facts, Instant::now());
        assert!(watch.still_wins(Some(7), &facts));
        facts.plugged_in = true;
        watch.step(&list, &facts, Instant::now());
        assert!(!watch.still_wins(Some(7), &facts));
    }

    #[test]
    fn missing_channels_interrupt_cooling_but_allow_hot_rules() {
        let mut heat = Heat::default();
        let start = Instant::now();
        let mut check = |s, t, complete, on| {
            heat.check(
                Some((start + Duration::from_secs(s), t, complete)),
                on,
                85,
                Duration::from_secs(10),
            )
        };
        assert!(!check(0, 97, false, false));
        assert!(check(10, 97, false, false));
        assert!(check(11, 60, true, true));
        assert!(check(21, 60, false, true));
        assert!(check(22, 60, true, true));
        assert!(!check(32, 60, true, true));
    }

    #[test]
    fn hot_needs_minutes_and_ends_when_it_stays_cool() {
        let mut run = Run::new(vec![rule(1, When::Hot { temp_c: 85, minutes: 3 })], None);
        run.stay(&Facts::default(), 1);
        assert!(run.heat(88, 150).is_empty());
        // A short drop counts as hot, a longer one does not.
        assert!(run.heat(80, 15).is_empty());
        assert_eq!(run.heat(86, 40), [Some(1)]);
        // A little cooler is not enough.
        assert!(run.heat(78, 600).is_empty());
        assert!(run.heat(70, 120).is_empty());
        assert!(run.heat(78, 30).is_empty());
        assert!(run.heat(70, 170).is_empty());
        assert_eq!(run.heat(70, 30), [None]);
        // Sleep in between: it starts again.
        assert!(run.heat(90, 120).is_empty());
        run.now += Duration::from_secs(3600);
        assert!(run.heat(90, 170).is_empty());
        // No new reading, no change.
        assert!(
            run.stay(&Facts { hottest: Some((run.now, 90, true)), ..Facts::default() }, 99)
                .is_empty()
        );
    }

    #[test]
    fn old_rows_become_a_list() {
        #[derive(Deserialize)]
        struct File(#[serde(deserialize_with = "read")] Vec<Rule>);
        let read = |text: &str| serde_json::from_str::<File>(text).map(|file| file.0);
        let old = r#"{"charger":"P2","battery":"P3","low":"P1","low_pct":20}"#;
        assert_eq!(read(old).unwrap(), power());
        let some = read(r#"{"charger":null,"battery":"B","low":null,"low_pct":35}"#).unwrap();
        assert_eq!(some, [Rule { id: 1, when: When::Battery, profile: "B".into() }]);
        assert!(read("{}").unwrap().is_empty());
        let new = serde_json::to_string(&power()).unwrap();
        assert_eq!(read(&new).unwrap(), power());
        assert!(read(r#"[{"id":1,"when":{"kind":"moon"},"profile":"A"}]"#).is_err());
    }

    #[test]
    fn rules_outside_their_limits_are_refused() {
        let good = [
            When::Low { pct: 10 },
            When::Time { from: 0, to: 1439 },
            When::Hot { temp_c: 95, minutes: 30 },
            When::Program { path: "a.exe".into() },
        ];
        let bad = [
            When::Low { pct: 5 },
            When::Time { from: 60, to: 60 },
            When::Time { from: 60, to: 1440 },
            When::Hot { temp_c: 30, minutes: 5 },
            When::Hot { temp_c: 80, minutes: 0 },
            When::Program { path: " ".into() },
            When::Program { path: "a\nb".into() },
        ];
        assert!(good.into_iter().all(|when| check(&[rule(1, when)]).is_ok()));
        assert!(bad.into_iter().all(|when| check(&[rule(1, when)]).is_err()));
        assert!(check(&[rule(1, When::Charger), rule(1, When::Battery)]).is_err());
    }
}
