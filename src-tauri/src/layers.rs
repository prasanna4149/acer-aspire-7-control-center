//! What a rule sends, and how things go back when it ends. Each rule that passes lays its profile
//! over the settings in use; its layer remembers what was there before. A change made by hand
//! meanwhile counts as if it had been there before, so nothing puts it back.

use crate::{mouse, profiles::Profile};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// These have parts of their own.
const GROUPS: [&str; 2] = ["light", "mouse"];

/// The chosen parts of a profile, each under its name, like `fan_mode` or `light.colour`. Kept as
/// JSON, so that a new part of a profile needs no line here. The mouse is in it with its settings.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Parts(Map<String, Value>);

impl Parts {
    pub fn new(profile: &Profile, mouse: Option<&mouse::Settings>) -> Self {
        let mut whole = serde_json::to_value(profile).unwrap_or_default();
        whole["mouse"] = serde_json::to_value(mouse).unwrap_or_default();
        let mut parts = Map::new();
        for (name, value) in whole.as_object_mut().map(std::mem::take).unwrap_or_default() {
            match value {
                Value::Object(group) if GROUPS.contains(&name.as_str()) => {
                    // A colour or breathing without an effect means a still light, which is a choice too.
                    let still = ["colour", "breathing"]
                        .iter()
                        .any(|part| group.get(*part).is_some_and(|value| !value.is_null()));
                    let group = group
                        .into_iter()
                        .filter(|(part, value)| !value.is_null() || (still && part == "effect"));
                    parts.extend(group.map(|(part, value)| (format!("{name}.{part}"), value)));
                }
                Value::Null => {}
                _ if name == "name" => {}
                value => drop(parts.insert(name, value)),
            }
        }
        Self(parts)
    }

    fn group(&self, name: &str) -> Map<String, Value> {
        let own = |(key, value): (&String, &Value)| {
            Some((key.strip_prefix(name)?.strip_prefix('.')?.to_owned(), value.clone()))
        };
        self.0.iter().filter_map(own).collect()
    }

    /// As a profile without a name and without a mouse.
    pub fn profile(&self) -> Profile {
        let mut whole = self.0.clone();
        whole.retain(|name, _| !name.contains('.'));
        whole.insert("light".into(), self.group("light").into());
        serde_json::from_value(whole.into()).unwrap_or_default()
    }

    /// The settings for the mouse, when there is one among the parts. `now` fills up the rest.
    pub fn mouse(&self, now: &Parts) -> Option<mouse::Settings> {
        let wanted = self.group("mouse");
        if wanted.is_empty() {
            return None;
        }
        let mut whole = now.group("mouse");
        whole.extend(wanted);
        serde_json::from_value(whole.into()).ok()
    }

    pub fn has_mouse(&self) -> bool {
        self.0.keys().any(|name| name.starts_with("mouse."))
    }

    /// Without a snapshot, a rule cannot safely put the mouse back afterwards.
    pub fn without_mouse(mut self) -> Self {
        self.0.retain(|name, _| !name.starts_with("mouse."));
        self
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn with(mut self, other: &Parts) -> Self {
        self.0.extend(other.0.clone());
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Layer {
    rule: u32,
    /// The rule that decided before this one.
    under: Option<u32>,
    before: Parts,
}

/// The rule that decides, and what it lies on. Saved, so that it also goes back after a restart.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Past {
    pub winner: Option<u32>,
    layers: Vec<Layer>,
    /// How things were after the last turn. What differs later was changed by hand.
    after: Parts,
    /// A turn saved before sending. Values it was about to set are not manual changes after a crash.
    pending: Option<Parts>,
    /// Mouse settings of an ended rule that could not go back, because the mouse was not there.
    owed: Parts,
    /// What the rule had set there. Anything else in the mouse was chosen later, and stays.
    owed_over: Parts,
}

/// The rule that decides from now on.
pub struct New {
    pub id: u32,
    pub passes: bool,
    pub profile: Parts,
}

#[derive(Debug, PartialEq)]
pub struct Send {
    pub parts: Parts,
    /// Only settings from before, and nothing of a profile.
    pub back: bool,
}

impl Past {
    /// True when the mouse has to be read for the next turn.
    pub fn has_mouse(&self) -> bool {
        self.owes_mouse() || self.layers.iter().any(|layer| layer.before.has_mouse())
    }

    pub fn owes_mouse(&self) -> bool {
        !self.owed.is_empty()
    }

    /// Takes a fresh reading of the mouse. Answers with what still has to go back. It stays owed
    /// until a later reading shows it, so that a failed write is tried again.
    pub fn repay(&mut self, now: &Parts) -> Parts {
        if !now.has_mouse() {
            return Parts::default();
        }
        let (over, after) = (&self.owed_over.0, &mut self.after.0);
        self.owed.0.retain(|name, before| {
            let current = now.0.get(name);
            if current == Some(before) {
                after.insert(name.clone(), before.clone());
                return false;
            }
            over.get(name).is_none_or(|set| current == Some(set))
        });
        self.owed_over.0.retain(|name, _| self.owed.0.contains_key(name));
        self.owed.clone()
    }

    pub fn has_layers(&self) -> bool {
        !self.layers.is_empty()
    }

    /// After the list was changed. What is not there any more, or does not hold, stays as it is.
    pub fn look(&mut self, winner: Option<u32>, holds: impl Fn(u32) -> bool) {
        self.winner = winner;
        self.layers.retain(|layer| holds(layer.rule));
    }

    /// Another rule decides, or none. Answers with what to send.
    pub fn turn(
        &mut self,
        new: Option<New>,
        holds: impl Fn(u32) -> bool,
        now: &Parts,
    ) -> Option<Send> {
        let due = self.repay(now);
        let set = self.after.clone().with(&self.pending.clone().unwrap_or_default());
        self.keep_changes(now);
        let to = new.as_ref().map(|new| new.id);
        let passes = new.as_ref().is_some_and(|new| new.passes);
        let (mut under, mut target) = (self.winner, None);
        self.winner = to;
        let mut resumed = false;
        while let Some(top) = self.layers.last() {
            // It goes on, or the new one lies on top of it.
            resumed |= Some(top.rule) == to;
            if resumed || (passes && holds(top.rule)) {
                break;
            }
            let Some(top) = self.layers.pop() else { break };
            (under, target) = (top.under, Some(top.before));
            // The one from before the ended rule decides again, so its profile is not sent anew.
            resumed = under == to;
            if resumed {
                break;
            }
        }
        let ended = target.is_some();
        let base = due.with(&target.unwrap_or_default());
        let mut parts = Parts(
            base.0
                .iter()
                .filter(|(name, value)| now.0.get(*name) != Some(value))
                .map(own)
                .collect(),
        );
        let new = new.filter(|_| !resumed);
        if let Some(new) = &new {
            if new.passes {
                let before = now.clone().with(&base);
                self.layers.push(Layer { rule: new.id, under, before });
            }
            parts = parts.with(&new.profile);
        }
        if let Some(new) = &new {
            // What a rule sets now is not owed any more.
            self.owed.0.retain(|name, _| !new.profile.0.contains_key(name));
        }
        if !now.has_mouse() {
            for (name, value) in base.0.iter().filter(|(name, _)| name.starts_with("mouse.")) {
                if new.as_ref().is_some_and(|new| new.profile.0.contains_key(name)) {
                    continue;
                }
                self.owed.0.entry(name.clone()).or_insert_with(|| value.clone());
                if let Some(set) = set.0.get(name) {
                    self.owed_over.0.insert(name.clone(), set.clone());
                }
            }
        }
        let back = ended && new.is_none();
        if parts.is_empty() {
            return None;
        }
        self.pending = Some(now.clone().with(&parts));
        Some(Send { parts, back })
    }

    pub fn note(&mut self, mut after: Parts) {
        // A mouse that is away keeps what it had.
        if self.has_mouse() && !after.has_mouse() {
            let mouse = self.after.0.iter().filter(|(name, _)| name.starts_with("mouse."));
            after.0.extend(mouse.map(own));
        }
        self.after = after;
        self.pending = None;
    }

    fn keep_changes(&mut self, now: &Parts) {
        let was = &self.after.0;
        let pending = self.pending.take();
        // Without an old value, or without a new one, nobody can tell.
        let changed = |(name, value): &(&String, &Value)| {
            was.get(*name).is_some_and(|w| w != *value)
                && pending.as_ref().is_none_or(|p| p.0.get(*name) != Some(*value))
        };
        let changed = Parts(now.0.iter().filter(changed).map(own).collect());
        for layer in &mut self.layers {
            layer.before.0.extend(changed.0.clone());
        }
    }
}

fn own((name, value): (&String, &Value)) -> (String, Value) {
    (name.clone(), value.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::ColourName,
        effects::Effect,
        firmware::commands::{FanMode, PowerMode},
        mouse::{memory, mock::SAMPLE},
        profiles::ProfileLight,
    };
    use PowerMode::{Entertainment, Performance, Quiet};

    fn parts(mode: PowerMode, hz: Option<u32>) -> Parts {
        let profile = Profile { power_mode: Some(mode), refresh_hz: hz, ..Profile::default() };
        Parts::new(&profile, None)
    }

    const NIGHT: u32 = 1;
    const GAME: u32 = 2;
    const DESK: u32 = 3;
    const TRAVEL: u32 = 4;

    struct Laptop {
        past: Past,
        now: Parts,
        holding: Vec<u32>,
    }

    impl Laptop {
        fn new(winner: Option<u32>) -> Self {
            let past = Past { winner, ..Past::default() };
            Self { past, now: parts(Quiet, Some(60)), holding: Vec::new() }
        }

        fn turn(&mut self, to: Option<(u32, Parts)>, holding: &[u32]) -> Option<bool> {
            self.holding = holding.to_vec();
            let new = to.map(|(id, profile)| New { id, passes: id < DESK, profile });
            let send = self.past.turn(new, |id| holding.contains(&id), &self.now);
            if let Some(send) = &send {
                self.now = self.now.clone().with(&send.parts);
            }
            self.past.note(self.now.clone());
            send.map(|send| send.back)
        }
    }

    #[test]
    fn a_moving_light_comes_back_after_a_still_one() {
        let light = |effect| {
            let light =
                ProfileLight { colour: Some(ColourName::Ember), effect, ..ProfileLight::default() };
            Parts::new(&Profile { light, ..Profile::default() }, None)
        };
        let mut laptop = Laptop::new(None);
        laptop.now = light(Some(Effect::Wave));
        laptop.turn(Some((GAME, light(None))), &[GAME]);
        assert_eq!(laptop.now.profile().light.effect, None);
        laptop.turn(None, &[]);
        assert_eq!(laptop.now.profile().light.effect, Some(Effect::Wave));
    }

    #[test]
    fn a_profile_survives_the_way_through_parts() {
        let light = ProfileLight { breathing: Some(true), ..ProfileLight::default() };
        let fan_mode = Some(FanMode::Maximum);
        let profile = Profile { light, fan_mode, screen_pct: Some(40), ..Profile::default() };
        let settings = memory::decode(SAMPLE);
        let parts = Parts::new(&profile, Some(&settings));
        assert_eq!(parts.profile(), profile);
        assert_eq!(parts.mouse(&Parts::default()), Some(settings));
        assert_eq!(Parts::new(&profile, None).mouse(&parts), None);
        let without = parts.clone().without_mouse();
        assert!(!without.has_mouse());
        assert_eq!(without.profile(), profile);
        assert!(Parts::new(&Profile::default(), None).is_empty());
    }

    #[test]
    fn after_a_game_everything_is_as_before() {
        let mut laptop = Laptop::new(None);
        let before = laptop.now.clone();
        assert_eq!(laptop.turn(Some((GAME, parts(Performance, Some(144)))), &[GAME]), Some(false));
        assert_eq!(laptop.now, parts(Performance, Some(144)));
        assert_eq!(laptop.turn(None, &[]), Some(true));
        assert_eq!(laptop.now, before);
        assert!(!laptop.past.has_layers());
    }

    #[test]
    fn a_change_by_hand_stays() {
        let mut laptop = Laptop::new(None);
        laptop.turn(Some((GAME, parts(Performance, Some(144)))), &[GAME]);
        laptop.now = laptop.now.clone().with(&parts(Entertainment, None));
        laptop.turn(None, &[]);
        assert_eq!(laptop.now, parts(Entertainment, Some(60)));
        // Everything was changed: nothing is sent.
        laptop.turn(Some((GAME, parts(Performance, None))), &[GAME]);
        laptop.now = parts(Entertainment, Some(144));
        assert_eq!(laptop.turn(None, &[]), None);
    }

    #[test]
    fn the_rule_from_before_is_not_sent_anew() {
        // Quiet was chosen by hand after the charger rule had acted.
        let mut laptop = Laptop::new(Some(DESK));
        laptop.turn(Some((GAME, parts(Performance, None))), &[GAME, DESK]);
        assert_eq!(laptop.turn(Some((DESK, parts(Entertainment, None))), &[DESK]), Some(true));
        assert_eq!(laptop.now, parts(Quiet, Some(60)));
        // Unplugged during the game: its profile comes, and the rest goes back.
        laptop.turn(Some((GAME, parts(Performance, Some(144)))), &[GAME, DESK]);
        laptop.turn(Some((TRAVEL, parts(Entertainment, None))), &[TRAVEL]);
        assert_eq!(laptop.now, parts(Entertainment, Some(60)));
        assert!(!laptop.past.has_layers());
    }

    #[test]
    fn rules_lie_on_each_other() {
        let mut laptop = Laptop::new(None);
        let night = || Some((NIGHT, parts(Entertainment, None)));
        let game = || Some((GAME, parts(Performance, Some(144))));
        laptop.turn(night(), &[NIGHT]);
        laptop.turn(game(), &[GAME, NIGHT]);
        laptop.turn(night(), &[NIGHT]);
        assert_eq!(laptop.now, parts(Entertainment, Some(60)));
        // The night ends first, which nobody notices until the game ends.
        laptop.turn(game(), &[GAME, NIGHT]);
        laptop.turn(None, &[]);
        assert_eq!(laptop.now, parts(Quiet, Some(60)));
        // By hand during the night, and then a game: the change is still there in the morning.
        laptop.turn(night(), &[NIGHT]);
        laptop.now = laptop.now.clone().with(&parts(Entertainment, Some(144)));
        laptop.turn(Some((GAME, parts(Performance, Some(60)))), &[GAME, NIGHT]);
        laptop.turn(None, &[]);
        assert_eq!(laptop.now, parts(Quiet, Some(144)));
    }

    #[test]
    fn a_crash_during_a_second_rule_does_not_make_its_change_manual() {
        let mut laptop = Laptop::new(None);
        let before = laptop.now.clone();
        laptop.turn(Some((NIGHT, parts(Entertainment, None))), &[NIGHT]);
        let next = New { id: GAME, passes: true, profile: parts(Performance, Some(144)) };
        let send = laptop.past.turn(Some(next), |_| true, &laptop.now).unwrap();
        // The app saved the pending turn, sent it, and crashed before noting the result.
        let saved = serde_json::to_string(&laptop.past).unwrap();
        let now = laptop.now.clone().with(&send.parts);
        let mut resumed: Past = serde_json::from_str(&saved).unwrap();
        let back = resumed.turn(None, |_| false, &now).unwrap();
        assert_eq!(now.clone().with(&back.parts), before);

        // A different value chosen by hand still survives.
        let mut resumed: Past = serde_json::from_str(&saved).unwrap();
        let changed = now.with(&parts(Performance, Some(120)));
        let back = resumed.turn(None, |_| false, &changed).unwrap();
        assert_eq!(changed.with(&back.parts), parts(Quiet, Some(120)));
    }

    #[test]
    fn a_lasting_rule_ends_what_lies_below() {
        let mut laptop = Laptop::new(None);
        laptop.turn(Some((NIGHT, parts(Entertainment, Some(144)))), &[NIGHT]);
        laptop.turn(Some((DESK, parts(Performance, None))), &[DESK, NIGHT]);
        assert_eq!(laptop.now, parts(Performance, Some(60)));
        // Then the night again, and back to what the charger rule had set.
        laptop.turn(Some((NIGHT, parts(Entertainment, Some(144)))), &[NIGHT]);
        laptop.turn(None, &[]);
        assert_eq!(laptop.now, parts(Performance, Some(60)));
    }

    #[test]
    fn a_removed_rule_leaves_things_as_they_are() {
        let mut laptop = Laptop::new(None);
        laptop.turn(Some((GAME, parts(Performance, None))), &[GAME]);
        laptop.past.look(None, |_| false);
        assert!(!laptop.past.has_layers());
        // What was never lying on anything sends its profile, and nothing comes back.
        assert_eq!(laptop.turn(Some((DESK, parts(Quiet, None))), &[DESK]), Some(false));
        assert_eq!(laptop.turn(None, &[]), None);
    }

    fn mouse_parts(settings: &mouse::Settings) -> Parts {
        Parts::new(&Profile::default(), Some(settings))
    }

    #[test]
    fn a_mouse_that_was_away_gets_its_settings_back() {
        let mine = memory::decode(SAMPLE);
        let mut game = mine.clone();
        game.polling_hz = if mine.polling_hz == 500 { 1000 } else { 500 };
        let mut laptop = Laptop::new(None);
        laptop.now = mouse_parts(&mine);
        laptop.turn(Some((GAME, mouse_parts(&game))), &[GAME]);
        // Unplugged before the game ends.
        laptop.now = Parts::default();
        laptop.turn(None, &[]);
        assert!(laptop.past.owes_mouse() && laptop.past.has_mouse());
        let saved = serde_json::to_string(&laptop.past).unwrap();
        let mut past: Past = serde_json::from_str(&saved).unwrap();
        // Still away: still owed.
        assert!(past.repay(&Parts::default()).is_empty() && past.owes_mouse());
        let back = mouse_parts(&game);
        assert_eq!(back.clone().with(&past.repay(&back)), mouse_parts(&mine));
        // Owed until it is seen in the mouse.
        assert!(past.owes_mouse());
        assert!(past.repay(&mouse_parts(&mine)).is_empty() && !past.owes_mouse());
    }

    #[test]
    fn a_later_choice_in_the_mouse_stays_and_a_new_rule_starts_from_the_old_one() {
        let mine = memory::decode(SAMPLE);
        let mut game = mine.clone();
        game.polling_hz = if mine.polling_hz == 500 { 1000 } else { 500 };
        let mut other = mine.clone();
        other.polling_hz = 125;
        let away = || {
            let mut laptop = Laptop::new(None);
            laptop.now = mouse_parts(&mine);
            laptop.turn(Some((GAME, mouse_parts(&game))), &[GAME]);
            laptop.now = Parts::default();
            laptop.turn(None, &[]);
            laptop
        };
        let mut laptop = away();
        assert!(laptop.past.repay(&mouse_parts(&other)).is_empty());
        assert!(!laptop.past.owes_mouse());
        // Plugged in again with the game's settings, and another rule starts at once.
        let mut laptop = away();
        laptop.now = mouse_parts(&game);
        laptop.turn(Some((NIGHT, parts(Entertainment, None))), &[NIGHT]);
        assert_eq!(laptop.now.mouse(&laptop.now), Some(mine.clone()));
        laptop.turn(None, &[]);
        assert_eq!(laptop.now.mouse(&laptop.now), Some(mine.clone()));
    }

    #[test]
    fn the_dpi_button_does_not_keep_the_game_settings_in_the_mouse() {
        let mine = memory::decode(SAMPLE);
        let mut game = mine.clone();
        game.polling_hz = if mine.polling_hz == 500 { 1000 } else { 500 };
        let mut laptop = Laptop::new(None);
        laptop.now = Parts::new(&Profile::default(), Some(&mine));
        let profile = Parts::new(&Profile::default(), Some(&game));
        laptop.turn(Some((GAME, profile)), &[GAME]);
        assert!(laptop.past.has_mouse());
        let mut pressed = game.clone();
        pressed.stage = (game.stage + 1) % 6;
        laptop.now = Parts::new(&Profile::default(), Some(&pressed));
        laptop.turn(None, &[]);
        let back = laptop.now.mouse(&Parts::default()).unwrap();
        assert_eq!((back.polling_hz, back.stage), (mine.polling_hz, pressed.stage));
    }
}
