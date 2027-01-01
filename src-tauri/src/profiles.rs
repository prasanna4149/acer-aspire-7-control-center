//! Named sets of choices, and the rules that pick one by charger and battery level.
//! Everything here is plain data and pure functions; `ipc::Control` does the sending.

use crate::{
    config::{ColourName, Config, Light, Zones},
    curve::{Curve, DEFAULT, SafeCurve},
    firmware::commands::{Brightness, FanMode, PowerMode},
};
use serde::{Deserialize, Serialize};

const MOST: usize = 10;
const LONGEST_NAME: usize = 24;
const LOW_PCT: std::ops::RangeInclusive<u8> = 10..=50;
/// Plugging in often reports twice within seconds, so a new source has to last this many checks.
const SETTLED: u8 = 3;

/// What a profile sets. A part never chosen is empty and is left alone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub name: String,
    pub power_mode: Option<PowerMode>,
    pub fan_mode: Option<FanMode>,
    /// Only with the custom fan mode.
    pub curve: Option<Curve>,
    pub light: ProfileLight,
    pub refresh_hz: Option<u32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileLight {
    pub colour: Option<ColourName>,
    pub zones: Option<Zones>,
    pub brightness: Option<Brightness>,
    pub breathing: Option<bool>,
}

impl Profile {
    /// The choices made in the app now, and the refresh rate of the screen.
    pub fn from_now(name: String, config: &Config, refresh_hz: Option<u32>) -> Self {
        let Light { colour, zones, brightness, breathing, .. } = config.light;
        let custom = config.fan_mode == Some(FanMode::Custom);
        Self {
            name,
            power_mode: config.power_mode,
            fan_mode: config.fan_mode,
            curve: custom.then(|| config.curve.unwrap_or(DEFAULT)),
            light: ProfileLight { colour, zones, brightness, breathing },
            refresh_hz,
        }
    }
}

/// Where the power comes from, as far as rules care.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Charger,
    Battery,
    /// On battery and below the chosen level.
    Low,
}

/// The name of the profile for each source. Empty does nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub charger: Option<String>,
    pub battery: Option<String>,
    pub low: Option<String>,
    pub low_pct: u8,
}

impl Default for Rules {
    fn default() -> Self {
        Self { charger: None, battery: None, low: None, low_pct: 20 }
    }
}

impl Rules {
    fn names_mut(&mut self) -> [&mut Option<String>; 3] {
        [&mut self.charger, &mut self.battery, &mut self.low]
    }

    fn name(&self, source: Source) -> Option<&str> {
        match source {
            Source::Charger => self.charger.as_deref(),
            Source::Battery => self.battery.as_deref(),
            Source::Low => self.low.as_deref(),
        }
    }

    fn uses(&self, name: &str) -> bool {
        [Source::Charger, Source::Battery, Source::Low]
            .into_iter()
            .any(|source| self.name(source) == Some(name))
    }

    /// Low battery lasts until the charger is back, so a level around the limit changes nothing.
    fn source(&self, plugged_in: bool, level_pct: u8, last: Option<Source>) -> Source {
        if plugged_in {
            Source::Charger
        } else if self.low.is_some() && (last == Some(Source::Low) || level_pct < self.low_pct) {
            Source::Low
        } else {
            Source::Battery
        }
    }
}

/// Decides when a rule acts: once, each time the source has changed and stays so. A change made
/// by hand therefore lasts until then.
pub struct Watch {
    rules: Rules,
    pub source: Option<Source>,
    next: Option<(Source, u8)>,
}

impl Watch {
    /// `source` is the one from before the app started.
    pub fn new(rules: Rules, source: Option<Source>) -> Self {
        Self { rules, source, next: None }
    }

    /// Called once a second. True when the rule for `self.source` is due.
    pub fn step(&mut self, rules: &Rules, plugged_in: bool, level_pct: u8) -> bool {
        let edited = *rules != self.rules;
        if edited || self.source.is_none() {
            // Editing a rule is no reason to switch. Start again from how things are.
            self.rules = rules.clone();
            self.source = Some(rules.source(plugged_in, level_pct, None));
            self.next = None;
            return false;
        }
        let now = rules.source(plugged_in, level_pct, self.source);
        if self.source == Some(now) {
            self.next = None;
            return false;
        }
        let seen = match self.next {
            Some((source, seen)) if source == now => seen + 1,
            _ => 1,
        };
        self.next = Some((now, seen));
        if seen < SETTLED {
            return false;
        }
        self.source = Some(now);
        self.next = None;
        true
    }
}

/// The profile a rule uses for this source.
pub fn ruled(config: &Config, source: Source) -> Option<&Profile> {
    find(config, config.rules.name(source)?)
}

/// True when a rule sets the refresh rate now, so that "follow the charger" keeps out of it.
pub fn rules_screen(config: &Config, plugged_in: bool) -> bool {
    let source = match (plugged_in, config.source) {
        (true, _) => Source::Charger,
        (false, Some(Source::Low)) => Source::Low,
        (false, _) => Source::Battery,
    };
    ruled(config, source).is_some_and(|profile| profile.refresh_hz.is_some())
}

pub fn find<'a>(config: &'a Config, name: &str) -> Option<&'a Profile> {
    config.profiles.iter().find(|profile| profile.name == name)
}

/// The name as it is kept, or why it cannot be used. `except` is the profile being renamed.
pub fn usable_name(config: &Config, name: &str, except: Option<&str>) -> Result<String, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST_NAME {
        return Err(format!("a name needs 1 to {LONGEST_NAME} characters"));
    }
    if name.chars().any(char::is_control) {
        return Err("this name has characters that cannot be shown".into());
    }
    let taken = config
        .profiles
        .iter()
        .filter(|profile| Some(profile.name.as_str()) != except)
        .any(|profile| profile.name.to_lowercase() == name.to_lowercase());
    if taken {
        return Err(format!("there is already a profile named {name}"));
    }
    Ok(name.to_owned())
}

pub fn room_for_one_more(config: &Config) -> Result<(), String> {
    if config.profiles.len() < MOST { Ok(()) } else { Err(format!("{MOST} profiles at most")) }
}

/// Rules follow the new name.
pub fn rename(config: &mut Config, from: &str, to: &str) {
    for profile in config.profiles.iter_mut().filter(|p| p.name == from) {
        profile.name = to.to_owned();
    }
    for name in config.rules.names_mut().into_iter().flatten().filter(|name| *name == from) {
        *name = to.to_owned();
    }
}

pub fn can_delete(config: &Config, name: &str) -> Result<(), String> {
    if config.rules.uses(name) {
        return Err(format!("a rule uses {name}. Change the rule first"));
    }
    Ok(())
}

pub fn check_low_pct(low_pct: u8) -> Result<(), String> {
    if LOW_PCT.contains(&low_pct) {
        return Ok(());
    }
    Err(format!("the battery level has to be {} to {}%", LOW_PCT.start(), LOW_PCT.end()))
}

/// Checks everything of this phase in a backup, so that an unsafe or broken one is refused.
pub fn check(config: &Config) -> Result<(), String> {
    let curves = config.profiles.iter().filter_map(|p| p.curve).chain(config.curve);
    for curve in curves {
        SafeCurve::new(curve)?;
    }
    if config.profiles.len() > MOST {
        return Err(format!("{MOST} profiles at most"));
    }
    for profile in &config.profiles {
        if usable_name(config, &profile.name, Some(&profile.name))? != profile.name {
            return Err("a profile name starts or ends with a space".into());
        }
        if config.profiles.iter().filter(|p| p.name == profile.name).count() > 1 {
            return Err(format!("two profiles are named {}", profile.name));
        }
    }
    check_low_pct(config.rules.low_pct)?;
    for source in [Source::Charger, Source::Battery, Source::Low] {
        if let Some(name) = config.rules.name(source).filter(|name| find(config, name).is_none()) {
            return Err(format!("a rule uses {name}, which is not there"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::Point;

    fn named(name: &str) -> Profile {
        Profile { name: name.into(), ..Default::default() }
    }

    fn with(names: &[&str]) -> Config {
        Config { profiles: names.iter().map(|name| named(name)).collect(), ..Default::default() }
    }

    fn rules() -> Rules {
        Rules {
            charger: Some("Desk".into()),
            battery: Some("Travel".into()),
            low: Some("Last".into()),
            low_pct: 20,
        }
    }

    /// Runs one check a second and returns what acted.
    fn run(watch: &mut Watch, rules: &Rules, seconds: &[(bool, u8)]) -> Vec<Source> {
        seconds
            .iter()
            .filter_map(
                |&(plugged_in, level)| {
                    if watch.step(rules, plugged_in, level) { watch.source } else { None }
                },
            )
            .collect()
    }

    #[test]
    fn a_new_profile_holds_only_what_was_chosen() {
        let mut config = Config::default();
        let empty = Profile::from_now("A".into(), &config, None);
        assert_eq!(empty, named("A"));
        config.fan_mode = Some(FanMode::Maximum);
        config.curve = Some(DEFAULT);
        assert_eq!(Profile::from_now("A".into(), &config, None).curve, None);
        config.fan_mode = Some(FanMode::Custom);
        config.curve = None;
        // So that it does not follow a curve chosen later.
        assert_eq!(Profile::from_now("A".into(), &config, None).curve, Some(DEFAULT));
    }

    #[test]
    fn names_are_trimmed_short_and_unique() {
        let config = with(&["Desk"]);
        assert_eq!(usable_name(&config, "  Game ", None), Ok("Game".into()));
        assert!(usable_name(&config, &"é".repeat(24), None).is_ok());
        for bad in ["", "   ", "desk", "DESK ", "a\nb", &"x".repeat(25)] {
            assert!(usable_name(&config, bad, None).is_err(), "{bad:?}");
        }
        // Renaming may change only the capitals.
        assert_eq!(usable_name(&config, "DESK", Some("Desk")), Ok("DESK".into()));
        assert!(room_for_one_more(&with(&["x"; 9])).is_ok());
        assert!(room_for_one_more(&with(&["x"; 10])).is_err());
    }

    #[test]
    fn rules_follow_a_rename_and_block_a_delete() {
        let mut config = Config { rules: rules(), ..with(&["Desk", "Travel", "Last", "Free"]) };
        rename(&mut config, "Desk", "Office");
        assert_eq!(config.rules.charger.as_deref(), Some("Office"));
        assert!(can_delete(&config, "Office").is_err());
        assert!(can_delete(&config, "Free").is_ok());
        assert_eq!(check(&config), Ok(()));
    }

    #[test]
    fn a_rule_acts_once_per_change_and_not_on_flapping() {
        let rules = rules();
        let mut watch = Watch::new(rules.clone(), Some(Source::Battery));
        // In, out, in again within seconds, then it stays.
        let flapping = [(true, 50), (false, 50), (true, 50), (true, 50)];
        assert!(run(&mut watch, &rules, &flapping).is_empty());
        assert_eq!(run(&mut watch, &rules, &[(true, 50); 9]), [Source::Charger]);
        // A short loss of power changes nothing.
        let blip = [(false, 50), (false, 50), (true, 50), (true, 50), (true, 50), (true, 50)];
        assert!(run(&mut watch, &rules, &blip).is_empty());
    }

    #[test]
    fn low_battery_acts_once_until_the_charger_is_back() {
        let rules = rules();
        let mut watch = Watch::new(rules.clone(), Some(Source::Battery));
        let falling: Vec<_> = (10..25).rev().map(|level| (false, level)).collect();
        assert_eq!(run(&mut watch, &rules, &falling), [Source::Low]);
        assert!(run(&mut watch, &rules, &[(false, 22); 5]).is_empty());
        assert_eq!(run(&mut watch, &rules, &[(true, 19); 5]), [Source::Charger]);
        // Unplugged while still low: one rule, not two.
        assert_eq!(run(&mut watch, &rules, &[(false, 19); 9]), [Source::Low]);
        // Put off, as while the old app runs: due again after the same wait.
        watch.source = Some(Source::Charger);
        assert_eq!(run(&mut watch, &rules, &[(false, 19); 9]), [Source::Low]);
        let without = Rules { low: None, ..rules };
        assert_eq!(without.source(false, 5, None), Source::Battery);
    }

    #[test]
    fn rules_act_at_start_only_when_the_source_changed_while_away() {
        let rules = rules();
        let mut same = Watch::new(rules.clone(), Some(Source::Charger));
        assert!(run(&mut same, &rules, &[(true, 50); 9]).is_empty());
        let mut other = Watch::new(rules.clone(), Some(Source::Charger));
        assert_eq!(run(&mut other, &rules, &[(false, 50); 9]), [Source::Battery]);
        // The first start, and every edit of a rule, only look.
        let mut first = Watch::new(rules.clone(), None);
        assert!(run(&mut first, &rules, &[(false, 50); 9]).is_empty());
        let edited = Rules { low_pct: 60, ..rules };
        assert!(run(&mut first, &edited, &[(false, 50); 9]).is_empty());
        assert_eq!(first.source, Some(Source::Low));
    }

    #[test]
    fn a_rule_with_a_screen_rate_takes_over_from_follow_the_charger() {
        let mut config = Config { rules: rules(), ..with(&["Desk", "Travel", "Last"]) };
        config.profiles[1].refresh_hz = Some(60);
        assert!(!rules_screen(&config, true) && rules_screen(&config, false));
        config.source = Some(Source::Low);
        assert!(!rules_screen(&config, false));
    }

    #[test]
    fn unsafe_or_broken_parts_are_refused() {
        let good = Config { rules: rules(), ..with(&["Desk", "Travel", "Last"]) };
        assert_eq!(check(&good), Ok(()));
        let slow = Point { temp_c: 80, duty_pct: 40 };
        let slow = Curve { cpu: [DEFAULT.cpu[0], slow], ..DEFAULT };
        let changes: [fn(&mut Config, Curve); 7] = [
            |c, slow| c.curve = Some(slow),
            |c, slow| c.profiles[2].curve = Some(slow),
            |c, _| c.profiles[1].name = "desk".into(),
            |c, _| c.profiles[1].name = "Desk".into(),
            |c, _| c.profiles[0].name = " Desk".into(),
            |c, _| c.rules.low_pct = 5,
            |c, _| c.rules.low = Some("Gone".into()),
        ];
        for (i, change) in changes.into_iter().enumerate() {
            let mut bad = good.clone();
            change(&mut bad, slow);
            assert!(check(&bad).is_err(), "case {i}");
        }
        assert!(check(&with(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"])).is_err());
    }
}
