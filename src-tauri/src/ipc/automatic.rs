//! What profiles can have besides modes, light and refresh rate, and what the rules need to know.

use super::{Control, joined, tell};
use crate::{
    config::{ChargeChoice, ChargeOnce},
    firmware::commands::FanMode,
    layers::Parts,
    mouse,
    os::{
        brightness, display, log,
        programs::{self, Program},
    },
    profiles::{self, Extra, Extras, Profile},
};
use std::{sync::PoisonError, time::Instant};
use tauri::{AppHandle, State, WebviewWindow};

/// What is sent for a full charge.
const FULL: ChargeChoice = ChargeChoice { on: false, start: 95, stop: 100 };

impl Control {
    pub fn note_heat(&self, temp_c: Option<u32>) {
        if let Some(temp_c) = temp_c {
            *self.hottest.lock().unwrap_or_else(PoisonError::into_inner) =
                Some((Instant::now(), temp_c));
        }
    }

    pub fn hottest(&self) -> Option<(Instant, u32)> {
        *self.hottest.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn screen_pct(&self) -> Option<u8> {
        if self.sample { Some(self.sample_switches().screen_pct) } else { brightness::read() }
    }

    /// A limit that was never chosen here is read from the laptop.
    pub(super) fn extras_now(&self, config: &crate::config::Config) -> Extras {
        let read = || {
            let now = self.query_charge_limit().ok()?;
            let limit = ChargeChoice { on: true, start: now.start_pct, stop: now.stop_pct };
            Some(if now.on { limit } else { FULL })
        };
        let charge = config.charge.or_else(read);
        Extras { screen_pct: self.screen_pct(), boost: config.boost, charge }
    }

    /// Everything a profile could have, as it is now. What cannot be known is left out.
    pub fn parts_now(&self, with_mouse: bool) -> Parts {
        let config = self.config.get();
        let extras = self.extras_now(&config);
        let now = Profile::from_now(String::new(), &config, display::refresh_hz());
        let now = Profile {
            // As at the end of full speed: without a choice the laptop is on Automatic.
            fan_mode: now.fan_mode.or(Some(FanMode::Automatic)),
            // Also when another fan mode is on, because a profile replaces it.
            curve: Some(config.curve.unwrap_or(crate::curve::DEFAULT)),
            screen_pct: extras.screen_pct,
            boost: Some(extras.boost),
            charge: extras.charge,
            ..now
        };
        let mouse = self.mouse.get().filter(|_| with_mouse).and_then(|port| port.read());
        Parts::new(&now, mouse.as_ref())
    }

    /// The settings behind the name in the profile.
    pub fn mouse_of(&self, profile: &Profile) -> Option<mouse::Settings> {
        let name = profile.mouse.as_ref()?;
        let all = self.config.get().mouse_profiles;
        all.into_iter().find(|m| m.name == *name).map(|m| m.settings)
    }

    /// Without the GPU, these wait for nothing.
    pub(super) fn apply_extras(&self, profile: &Profile, by_hand: bool) -> Result<(), String> {
        let screen = match profile.screen_pct {
            Some(pct) if self.sample => self.sample_switch(|s| s.screen_pct = pct.min(100)),
            Some(pct) => brightness::set(pct).map_err(|e| format!("Screen brightness: {e}")),
            None => Ok(()),
        };
        let boost = match profile.boost {
            Some(boost) if boost != self.config.get().boost => {
                self.set_boost(boost).map_err(|e| format!("Boost: {e}"))
            }
            _ => Ok(()),
        };
        let charge = match profile.charge {
            Some(charge) => {
                self.apply_charge(charge, by_hand).map_err(|e| format!("Charging: {e}"))
            }
            None => Ok(()),
        };
        joined([screen.err(), boost.err(), charge.err()]).map_or(Ok(()), Err)
    }

    fn apply_charge(&self, choice: ChargeChoice, by_hand: bool) -> Result<(), String> {
        let _turn = self.turn();
        // "Once to 100%" was asked for by the user, so a rule only changes what comes after it.
        if let Some(once) = self.config.get().charge_once.filter(|_| !by_hand) {
            let (start, stop, plugged) = (choice.start, choice.stop, once.plugged);
            return self.config.update(|c| {
                c.charge = Some(choice);
                c.charge_once = choice.on.then_some(ChargeOnce { start, stop, plugged });
            });
        }
        let now = self.query_charge_limit()?;
        let same = now.on == choice.on
            && (!choice.on || (now.start_pct, now.stop_pct) == (choice.start, choice.stop));
        if same {
            return self.config.update(|c| (c.charge, c.charge_once) = (Some(choice), None));
        }
        self.charge_limit_locked(choice.on.then_some((choice.start, choice.stop))).map(drop)
    }

    /// Only said when the user is there: the other parts of a rule have worked.
    pub(super) fn apply_mouse(
        &self,
        settings: Option<&mouse::Settings>,
        by_hand: bool,
    ) -> Result<(), String> {
        let (Some(port), Some(settings)) = (self.mouse.get(), settings) else { return Ok(()) };
        let result = log::failed("the mouse of a profile", port.put(settings));
        if by_hand { result.map_err(|e| format!("Mouse: {e}")) } else { Ok(()) }
    }

    fn change_profile(&self, name: &str, change: impl FnOnce(&mut Profile)) -> Result<(), String> {
        profiles::find(&self.config.get(), name).ok_or("this profile is gone")?;
        self.config.update(|c| {
            if let Some(profile) = c.profiles.iter_mut().find(|p| p.name == name) {
                change(profile);
            }
        })
    }

    fn profile_part(&self, name: &str, part: Extra, on: bool) -> Result<(), String> {
        let now = on.then(|| self.extras_now(&self.config.get()));
        match (part, &now) {
            (Extra::Screen, Some(Extras { screen_pct: None, .. })) => {
                return Err("the screen brightness cannot be read".into());
            }
            (Extra::Charge, Some(Extras { charge: None, .. })) => {
                return Err("this laptop has no charge limit".into());
            }
            _ => {}
        }
        self.change_profile(name, |p| p.set_extra(part, now.as_ref()))
    }
}

/// Adds a part to a profile as it is in use now, or takes it out.
#[tauri::command(async)]
pub fn set_profile_part(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
    part: Extra,
    on: bool,
) -> Result<(), String> {
    control.mark_changed();
    tell(&app, control.profile_part(&name, part, on))
}

#[tauri::command(async)]
pub fn set_profile_mouse(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
    mouse: Option<String>,
) -> Result<(), String> {
    let known =
        |mouse: &String| control.config.get().mouse_profiles.iter().any(|m| m.name == *mouse);
    if !mouse.as_ref().is_none_or(known) {
        return Err("this mouse profile is gone".into());
    }
    tell(&app, control.change_profile(&name, |p| p.mouse = mouse))
}

/// The programs with a window now, to choose one for a rule.
#[tauri::command(async)]
pub fn get_programs() -> Vec<Program> {
    programs::with_window()
}

/// Asks for a program with the Windows dialog. Empty after Cancel.
#[tauri::command(async)]
pub fn pick_program(window: WebviewWindow) -> Option<String> {
    programs::pick(window.hwnd().map_or(0, |owner| owner.0 as isize))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config,
        firmware::{commands::Write, mock::Mock, queue::Queue},
        ipc::devices::Desk,
        mouse::MouseProfile,
        os::boost::Boost,
    };
    use std::sync::{Arc, Mutex};

    fn control() -> (Control, Arc<Mutex<Vec<Write>>>) {
        let mock = Mock::default();
        let written = mock.written.clone();
        // No folder: nothing is saved, which the changes report.
        let control = Control::new(Queue::start(|| Ok(mock)), config::Store::at(None), true, true);
        (control, written)
    }

    fn charge(on: bool, start: u8, stop: u8) -> ChargeChoice {
        ChargeChoice { on, start, stop }
    }

    #[test]
    fn a_profile_with_every_extra_goes_there_and_back() {
        let (control, written) = control();
        let desk = Desk::new(true);
        assert!(control.mouse.set(desk.port(|| ())).is_ok());
        let before = control.parts_now(true);
        let mut settings = before.mouse(&before).unwrap();
        settings.polling_hz = if settings.polling_hz == 500 { 1000 } else { 500 };
        let _ = control.config.update(|c| {
            c.mouse_profiles = vec![MouseProfile { name: "M".into(), settings: settings.clone() }];
        });
        let boost = Boost { performance: false, ..Boost::default() };
        let profile = Profile {
            name: "Game".into(),
            screen_pct: Some(35),
            boost: Some(boost),
            charge: Some(charge(true, 60, 80)),
            mouse: Some("M".into()),
            ..Profile::default()
        };
        let _ = control.apply(&profile, false, true);
        let now = control.parts_now(true);
        assert_eq!(now.mouse(&now), Some(settings));
        assert_eq!((control.screen_pct(), control.config.get().boost), (Some(35), boost));
        // Nothing else was sent.
        let limit = |on, start, stop| Write::ChargeLimit { on, start, stop };
        assert_eq!(*written.lock().unwrap(), [limit(true, 60, 80)]);
        // The same again sends nothing.
        let _ = control.apply(&profile, false, false);
        assert_eq!(written.lock().unwrap().len(), 1);

        let _ = control.apply_with(&before.profile(), before.mouse(&now).as_ref(), false, false);
        assert_eq!(control.parts_now(true).mouse(&now), before.mouse(&now));
        assert_eq!(
            (control.screen_pct(), control.config.get().boost),
            (Some(80), Boost::default())
        );
        assert!(written.lock().unwrap().contains(&limit(true, 70, 80)));
    }

    #[test]
    fn a_rule_lets_the_battery_charge_to_full_once() {
        let folder = crate::test_folder("rule-charge-once");
        let mock = Mock::default();
        let written = mock.written.clone();
        let store = config::Store::at(Some(folder.join("config.json")));
        let control = Control::new(Queue::start(|| Ok(mock)), store, true, true);
        control.charge_once(true).unwrap();
        let profile = |limit| Profile { charge: Some(limit), ..Profile::default() };
        let _ = control.apply(&profile(charge(true, 50, 60)), false, false);
        let once = control.config.get().charge_once.unwrap();
        assert_eq!((once.start, once.stop, written.lock().unwrap().len()), (50, 60, 1));
        control.charge_once(false).unwrap();
        let last = Write::ChargeLimit { on: true, start: 50, stop: 60 };
        assert_eq!(written.lock().unwrap().last(), Some(&last));
        // By hand it ends that.
        control.charge_once(true).unwrap();
        let _ = control.apply(&profile(charge(true, 70, 80)), false, true);
        assert_eq!(control.config.get().charge_once, None);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_mouse_that_is_not_there_is_no_failure() {
        let (control, _) = control();
        let desk = Desk::new(true);
        let _ = control.mouse.set(desk.port(|| ()));
        let settings = control.mouse.get().unwrap().read().unwrap();
        desk.pull_cable();
        assert_eq!(control.apply_mouse(Some(&settings), true), Ok(()));
        assert_eq!(control.mouse.get().unwrap().read(), None);
    }

    #[test]
    fn an_added_part_is_what_is_in_use() {
        let (control, _) = control();
        let _ = control
            .config
            .update(|c| c.profiles = vec![Profile { name: "A".into(), ..Default::default() }]);
        for part in [Extra::Screen, Extra::Boost, Extra::Charge] {
            let _ = control.profile_part("A", part, true);
        }
        let profile = control.config.get().profiles.remove(0);
        // Never chosen here: read from the laptop.
        assert_eq!((profile.screen_pct, profile.charge), (Some(80), Some(charge(true, 70, 80))));
        assert!(profile.boost.is_some());
        let _ = control.profile_part("A", Extra::Boost, false);
        assert_eq!(control.config.get().profiles[0].boost, None);
        assert!(control.profile_part("B", Extra::Boost, true).is_err());
    }
}
