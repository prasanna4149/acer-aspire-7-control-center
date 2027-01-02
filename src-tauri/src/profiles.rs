//! Named sets of choices. Which one a rule picks is in `when`.
//! Everything here is plain data and pure functions; `ipc::Control` does the sending.

use crate::{
    config::{ChargeChoice, ColourName, Config, Light, Zones},
    curve::{Curve, DEFAULT, SafeCurve},
    effects::Effect,
    firmware::commands::{Brightness, FanMode, PowerMode},
    os::boost::Boost,
    when::{self, Rule, When},
};
use serde::{Deserialize, Serialize};

const MOST: usize = 10;
pub const LONGEST_NAME: usize = 24;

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
    // These are only in it when they were added on the Modes page.
    /// The laptop's own screen.
    pub screen_pct: Option<u8>,
    pub boost: Option<Boost>,
    pub charge: Option<ChargeChoice>,
    /// The name of a profile for the external mouse.
    pub mouse: Option<String>,
}

/// What can be added to a profile. The mouse is chosen by name instead.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Extra {
    Screen,
    Boost,
    Charge,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProfileLight {
    pub colour: Option<ColourName>,
    pub zones: Option<Zones>,
    pub brightness: Option<Brightness>,
    pub breathing: Option<bool>,
    /// Empty with a colour means a still light.
    pub effect: Option<Effect>,
}

impl Profile {
    /// The choices made in the app now, and the refresh rate of the screen.
    pub fn from_now(name: String, config: &Config, refresh_hz: Option<u32>) -> Self {
        let Light { colour, zones, brightness, breathing, effect, .. } = config.light;
        let custom = config.fan_mode == Some(FanMode::Custom);
        Self {
            name,
            power_mode: config.power_mode,
            fan_mode: config.fan_mode,
            curve: custom.then(|| config.curve.unwrap_or(DEFAULT)),
            light: ProfileLight { colour, zones, brightness, breathing, effect },
            refresh_hz,
            ..Self::default()
        }
    }

    /// Adds a part as it is in use now, or takes it out.
    pub fn set_extra(&mut self, extra: Extra, now: Option<&Extras>) {
        match extra {
            Extra::Screen => self.screen_pct = now.and_then(|now| now.screen_pct),
            Extra::Boost => self.boost = now.map(|now| now.boost),
            Extra::Charge => self.charge = now.and_then(|now| now.charge),
        }
    }

    /// The same parts as in `old`, with what is in use now. Nobody can tell the mouse profile.
    pub fn with_extras_of(mut self, old: &Self, now: &Extras) -> Self {
        self.screen_pct = old.screen_pct.and(now.screen_pct.or(old.screen_pct));
        self.boost = old.boost.and(Some(now.boost));
        self.charge = old.charge.and(now.charge.or(old.charge));
        self.mouse.clone_from(&old.mouse);
        self
    }

    fn check(&self, config: &Config) -> Result<(), String> {
        if self.screen_pct.is_some_and(|pct| pct > 100) {
            return Err("the screen brightness goes up to 100%".into());
        }
        if self.charge.is_some_and(|c| !c.is_possible()) {
            return Err("a profile has a charge limit that is not possible".into());
        }
        let gone = |name: &&String| !config.mouse_profiles.iter().any(|m| m.name == **name);
        match self.mouse.as_ref().filter(gone) {
            Some(name) => Err(format!("a profile uses the mouse profile {name}, which is gone")),
            None => Ok(()),
        }
    }
}

/// How the parts that can be added are now.
#[derive(Clone, Copy, Debug)]
pub struct Extras {
    pub screen_pct: Option<u8>,
    pub boost: Boost,
    pub charge: Option<ChargeChoice>,
}

/// True when a rule sets the refresh rate now, so that "follow the charger" keeps out of it.
/// The charger may have changed just now, before the rules noticed.
pub fn rules_screen(config: &Config, plugged_in: bool) -> bool {
    let winner = config.ruled.as_ref().and_then(|past| past.winner);
    let holds = |rule: &&Rule| match rule.when {
        When::Charger => plugged_in,
        When::Battery => !plugged_in,
        When::Low { .. } => !plugged_in && winner == Some(rule.id),
        _ => winner == Some(rule.id),
    };
    let rule = config.rules.iter().find(holds);
    rule.and_then(|rule| find(config, &rule.profile)).is_some_and(|p| p.refresh_hz.is_some())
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
    for rule in config.rules.iter_mut().filter(|rule| rule.profile == from) {
        rule.profile = to.to_owned();
    }
}

pub fn can_delete(config: &Config, name: &str) -> Result<(), String> {
    if config.rules.iter().any(|rule| rule.profile == name) {
        return Err(format!("a rule uses {name}. Change the rule first"));
    }
    Ok(())
}

/// After mouse profiles were removed or renamed.
pub fn forget_gone_mice(config: &mut Config) {
    let mice = &config.mouse_profiles;
    for profile in &mut config.profiles {
        profile.mouse.take_if(|name| !mice.iter().any(|m| m.name == *name));
    }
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
        profile.check(config)?;
    }
    when::check(&config.rules)?;
    match config.rules.iter().find(|rule| find(config, &rule.profile).is_none()) {
        Some(rule) => Err(format!("a rule uses {}, which is not there", rule.profile)),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{curve::Point, layers::Past};

    fn named(name: &str) -> Profile {
        Profile { name: name.into(), ..Default::default() }
    }

    fn with(names: &[&str]) -> Config {
        Config { profiles: names.iter().map(|name| named(name)).collect(), ..Default::default() }
    }

    fn decided_by(rule: u32) -> Past {
        let mut past = Past::default();
        past.look(Some(rule), |_| true);
        past
    }

    fn rules() -> Vec<Rule> {
        [(When::Low { pct: 20 }, "Last"), (When::Charger, "Desk"), (When::Battery, "Travel")]
            .into_iter()
            .zip(1..)
            .map(|((when, name), id)| Rule { id, when, profile: name.into() })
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
    fn only_added_parts_are_saved_again() {
        let charge = Some(ChargeChoice { on: true, start: 60, stop: 80 });
        let boost = Boost { quiet: true, ..Boost::default() };
        let now = Extras { screen_pct: Some(70), boost, charge };
        assert_eq!(named("A").with_extras_of(&named("A"), &now), named("A"));
        let mut old = Profile { mouse: Some("Game".into()), ..named("A") };
        old.set_extra(Extra::Screen, Some(&now));
        old.set_extra(Extra::Charge, Some(&now));
        // The screen cannot be read: the old value stays.
        let later = Extras { screen_pct: None, charge: None, ..now };
        assert_eq!(named("A").with_extras_of(&old, &later), old);
        old.set_extra(Extra::Screen, None);
        assert_eq!((old.screen_pct, old.charge), (None, charge));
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
        assert_eq!(config.rules[1].profile, "Office");
        assert!(can_delete(&config, "Office").is_err());
        assert!(can_delete(&config, "Free").is_ok());
        assert_eq!(check(&config), Ok(()));
    }

    #[test]
    fn a_rule_with_a_screen_rate_takes_over_from_follow_the_charger() {
        let mut config = Config { rules: rules(), ..with(&["Desk", "Travel", "Last"]) };
        config.profiles[1].refresh_hz = Some(60);
        assert!(!rules_screen(&config, true) && rules_screen(&config, false));
        config.ruled = Some(decided_by(1));
        assert!(!rules_screen(&config, false));
        // A game without a rate of its own comes first, so the charger decides.
        config.rules.insert(0, Rule { id: 9, when: When::Screen, profile: "Desk".into() });
        config.ruled = Some(decided_by(9));
        assert!(!rules_screen(&config, false));
    }

    #[test]
    fn unsafe_or_broken_parts_are_refused() {
        let good = Config { rules: rules(), ..with(&["Desk", "Travel", "Last"]) };
        assert_eq!(check(&good), Ok(()));
        let slow = Point { temp_c: 80, duty_pct: 40 };
        let slow = Curve { cpu: [DEFAULT.cpu[0], slow], ..DEFAULT };
        let changes: [fn(&mut Config, Curve); 11] = [
            |c, slow| c.curve = Some(slow),
            |c, slow| c.profiles[2].curve = Some(slow),
            |c, _| c.profiles[1].name = "desk".into(),
            |c, _| c.profiles[1].name = "Desk".into(),
            |c, _| c.profiles[0].name = " Desk".into(),
            |c, _| c.rules[0].when = When::Low { pct: 5 },
            |c, _| c.rules[0].profile = "Gone".into(),
            |c, _| c.rules[0].id = 2,
            |c, _| c.profiles[0].screen_pct = Some(101),
            |c, _| c.profiles[0].charge = Some(ChargeChoice { on: true, start: 80, stop: 70 }),
            |c, _| c.profiles[0].mouse = Some("Gone".into()),
        ];
        for (i, change) in changes.into_iter().enumerate() {
            let mut bad = good.clone();
            change(&mut bad, slow);
            assert!(check(&bad).is_err(), "case {i}");
        }
        assert!(check(&with(&["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k"])).is_err());
    }
}
