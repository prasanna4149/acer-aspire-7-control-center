//! Moving light and named colours of the keyboard.

use super::{Control, ZONES, colour_writes, tell};
use crate::{
    config::{ColourName, Light, OwnColour, Zones},
    effects::Effect,
    firmware::commands::{Brightness, Write},
    profiles,
};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, State};

const MOST: usize = 12;

/// What starts an effect of the keyboard itself. Sent after the light is on, as it was tested.
pub fn built_in(light: &Light) -> Option<Write> {
    let effect = light.effect.and_then(Effect::built_in)?;
    (light.brightness != Some(Brightness::Off)).then_some(Write::BuiltIn(effect))
}

impl Control {
    fn effect(&self, effect: Option<Effect>) -> Result<(), String> {
        let _turn = self.turn();
        let now = self.config.light();
        let light = Light { effect, breathing: now.breathing.map(|_| false), ..now.clone() };
        if now.breathing == Some(true) {
            self.send(Write::Breathing(false))?;
        }
        // The chosen colours first: they end an effect of the keyboard, and the next one starts there.
        if let Some(zones) = light.zones {
            self.send_all(colour_writes(zones, light.brightness))?;
        } else if let (true, Some(_)) = (light.brightness != Some(Brightness::Off), effect) {
            self.send(Write::Backlight(true))?;
        }
        self.send_all(built_in(&light))?;
        self.glow.repaint();
        self.config.update(|c| c.light = light)
    }

    /// For the effects thread. Sends the zones that differ from `last`, unless another effect was
    /// chosen meanwhile.
    pub fn paint(&self, effect: Effect, zones: Zones, last: Option<Zones>) -> Result<(), String> {
        let _turn = self.turn();
        let light = self.config.light();
        if light.effect != Some(effect)
            || light.brightness == Some(Brightness::Off)
            || self.glow.held.load(Ordering::Relaxed)
        {
            return Ok(());
        }
        for (i, zone) in ZONES.into_iter().enumerate() {
            if last.is_none_or(|last| last[i] != zones[i]) {
                self.firmware.paint(zone, zones[i]).map_err(|e| e.to_string())?;
            }
        }
        if last.is_none() {
            self.send(Write::Backlight(true))?;
        }
        Ok(())
    }

    fn save_colour(&self, name: &str, zones: Zones) -> Result<(), String> {
        let name = usable(name)?;
        let own = self.config.light().own;
        if own.len() >= MOST && !own.iter().any(|one| one.name == name) {
            return Err(format!("{MOST} colours at most"));
        }
        self.config.update(|c| match c.light.own.iter_mut().find(|one| one.name == name) {
            Some(old) => old.zones = zones,
            None => c.light.own.push(OwnColour { name, zones }),
        })
    }
}

fn usable(name: &str) -> Result<String, String> {
    let name = name.trim();
    match name.chars().count() {
        0 => Err("the colour needs a name".into()),
        n if n > profiles::LONGEST_NAME => {
            Err(format!("the name can have {} letters at most", profiles::LONGEST_NAME))
        }
        _ => Ok(name.into()),
    }
}

/// For a backup.
pub fn check_own(own: &[OwnColour]) -> Result<(), String> {
    let fine = own.len() <= MOST
        && own.iter().enumerate().all(|(i, one)| {
            usable(&one.name).as_ref() == Ok(&one.name)
                && !own[..i].iter().any(|before| before.name == one.name)
        });
    fine.then_some(()).ok_or_else(|| "the own colours are not usable".into())
}

/// Choosing a colour ends an effect, unless the effect plays with that colour.
pub fn after_colour(light: &mut Light, name: ColourName, zones: Zones) {
    light.colour = Some(name);
    light.zones = Some(zones);
    light.effect = light.effect.filter(|effect| effect.uses_colours());
    if name == ColourName::Custom {
        light.custom = Some(zones);
    }
}

/// Nothing means a still light.
#[tauri::command(async)]
pub fn set_light_effect(
    app: AppHandle,
    control: State<'_, Control>,
    effect: Option<Effect>,
) -> Result<(), String> {
    tell(&app, control.effect(effect))
}

/// Adds an own colour, or changes the one with this name.
#[tauri::command(async)]
pub fn save_colour(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
    zones: Zones,
) -> Result<(), String> {
    tell(&app, control.save_colour(&name, zones))
}

#[tauri::command(async)]
pub fn delete_colour(
    app: AppHandle,
    control: State<'_, Control>,
    name: String,
) -> Result<(), String> {
    tell(&app, control.config.update(|c| c.light.own.retain(|one| one.name != name)))
}

/// The answer to the zone check. Only saved: nothing is sent.
#[tauri::command(async)]
pub fn set_light_zones(
    app: AppHandle,
    control: State<'_, Control>,
    one: bool,
) -> Result<(), String> {
    tell(&app, control.config.update(|c| c.light.one_zone = Some(one)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::Store,
        firmware::{
            commands::{BuiltIn, Zone},
            mock::Mock,
            queue::Queue,
        },
    };
    use std::sync::{Arc, Mutex};

    const RED: [u8; 3] = [255, 0, 0];

    fn control() -> (Control, Arc<Mutex<Vec<Write>>>) {
        let mock = Mock::default();
        let written = mock.written.clone();
        (Control::new(Queue::start(|| Ok(mock)), Store::at(None), true, true), written)
    }

    #[test]
    fn an_effect_ends_breathing_and_the_colours_end_it() {
        let (control, written) = control();
        let _ = control.colour(ColourName::Ember, [RED; 3]);
        let _ = control.breathing(true);
        written.lock().unwrap().clear();
        let _ = control.effect(Some(Effect::Random));
        let red = |zone| Write::Colour(zone, RED);
        let still = [red(Zone::Left), red(Zone::Middle), red(Zone::Right), Write::Backlight(true)];
        let mut all = vec![Write::Breathing(false)];
        all.extend(still);
        all.push(Write::BuiltIn(BuiltIn::Random));
        assert_eq!(std::mem::take(&mut *written.lock().unwrap()), all);
        let light = control.config.light();
        assert_eq!((light.effect, light.breathing), (Some(Effect::Random), Some(false)));

        let _ = control.effect(None);
        assert_eq!(std::mem::take(&mut *written.lock().unwrap()), still);

        // Breathing ends an effect, a colour only one that has its own.
        for (effect, stays) in [(Effect::Wave, false), (Effect::Heartbeat, true)] {
            let _ = control.effect(Some(effect));
            let _ = control.colour(ColourName::Ember, [RED; 3]);
            assert_eq!(control.config.light().effect.is_some(), stays);
        }
        let _ = control.breathing(true);
        assert_eq!(control.config.light().effect, None);
    }

    #[test]
    fn a_dark_keyboard_stays_dark() {
        let (control, written) = control();
        let _ = control.brightness(Brightness::Off);
        written.lock().unwrap().clear();
        let _ = control.effect(Some(Effect::Random));
        assert!(written.lock().unwrap().is_empty());
        // It starts when the light comes on.
        let _ = control.brightness(Brightness::Two);
        assert_eq!(written.lock().unwrap().last(), Some(&Write::BuiltIn(BuiltIn::Random)));
    }

    #[test]
    fn a_pending_paint_does_not_turn_a_dark_keyboard_on() {
        let (control, written) = control();
        let _ = control.effect(Some(Effect::Wave));
        let _ = control.brightness(Brightness::Off);
        written.lock().unwrap().clear();
        control.paint(Effect::Wave, [RED; 3], None).unwrap();
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn own_colours_have_one_name_each() {
        let (control, _) = control();
        let _ = control.save_colour(" Desk ", [RED; 3]);
        let _ = control.save_colour("Desk", [[1, 2, 3]; 3]);
        let own = control.config.light().own;
        assert_eq!(own, [OwnColour { name: "Desk".into(), zones: [[1, 2, 3]; 3] }]);
        assert!(control.save_colour("  ", [RED; 3]).is_err());
        assert!(control.save_colour(&"x".repeat(25), [RED; 3]).is_err());
        for i in 1..MOST {
            let _ = control.save_colour(&i.to_string(), [RED; 3]);
        }
        assert!(control.save_colour("one more", [RED; 3]).unwrap_err().contains("at most"));
        assert!(check_own(&control.config.light().own).is_ok());
        assert!(check_own(&[own.clone(), own].concat()).is_err());
    }
}
