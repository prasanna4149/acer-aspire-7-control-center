//! The external mouse (USB 30FA:1440). See docs/devices/external-mouse-and-keyboard.md.

pub mod link;
pub mod macros;
pub mod memory;
pub mod mock;
pub mod real;

use macros::Action;
use serde::{Deserialize, Serialize};

pub type Rgb = [u8; 3];

/// Every DPI value the mouse knows, in the order of its codes. Code 11 does not exist.
pub const DPI: [(u8, u16); 23] = [
    (1, 200),
    (2, 400),
    (3, 600),
    (4, 800),
    (5, 1000),
    (6, 1200),
    (7, 1400),
    (8, 1600),
    (9, 1800),
    (10, 2000),
    (12, 2400),
    (13, 3200),
    (14, 4000),
    (15, 4800),
    (16, 5600),
    (17, 6400),
    (18, 7200),
    (19, 8000),
    (20, 8800),
    (21, 9600),
    (22, 10400),
    (23, 11200),
    (24, 12800),
];
/// Reports per second and the code of each.
pub const POLLING: [(u8, u16); 4] = [(0, 1000), (1, 500), (3, 250), (7, 125)];
pub const LIGHT_OFF: u8 = 13;
/// Lights up when a button is pressed. Stored differently from the other modes.
pub const LIGHT_PRESS: u8 = 12;
const FIRE_MS: std::ops::RangeInclusive<u16> = 10..=300;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stage {
    pub on: bool,
    pub dpi: u16,
    pub colour: Rgb,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light {
    /// 0 to 13, see the table in the devices doc.
    pub mode: u8,
    /// 0 to 5.
    pub speed: u8,
    /// 0 to 7, 7 is full.
    pub brightness: u8,
    /// 0 clockwise, 1 the other way, 2 both, 3 wizard.
    pub direction: u8,
    pub colours: [LightColour; 7],
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct LightColour {
    /// Takes part in the modes that run through the colours.
    pub on: bool,
    pub rgb: Rgb,
}

/// Everything that is kept in the mouse.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    pub stages: [Stage; 6],
    /// The stage in use, 0 to 5.
    pub stage: u8,
    pub polling_hz: u16,
    /// Rapid fire, lower is faster. At 100 a click came every 208 ms.
    pub fire_ms: u16,
    pub light: Light,
    /// Left, wheel, right, back, forward, lower top, upper top, fire.
    pub buttons: [Action; 8],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MouseProfile {
    pub name: String,
    pub settings: Settings,
}

impl Light {
    pub fn check(&self) -> Result<(), String> {
        let good = self.mode <= LIGHT_OFF
            && self.speed <= 5
            && self.brightness <= 7
            && self.direction <= 3;
        if good { Ok(()) } else { Err("the mouse does not have this light setting".into()) }
    }
}

impl Settings {
    /// The rules a mouse setting has to follow before anything is sent.
    pub fn check(&self) -> Result<(), String> {
        if self.stages.iter().any(|s| !DPI.iter().any(|(_, dpi)| *dpi == s.dpi)) {
            return Err("the mouse does not have this DPI value".into());
        }
        if !self.stages.get(usize::from(self.stage)).is_some_and(|s| s.on) {
            return Err("the DPI stage in use has to be on".into());
        }
        if !POLLING.iter().any(|(_, hz)| *hz == self.polling_hz) {
            return Err("the mouse does not have this polling rate".into());
        }
        if !FIRE_MS.contains(&self.fire_ms) {
            return Err("rapid fire goes from 10 to 300 ms".into());
        }
        self.light.check()?;
        if !self.buttons.contains(&Action::LEFT) {
            return Err("one button has to stay the left click".into());
        }
        self.buttons.iter().try_for_each(Action::check)
    }
}

/// Names are unique and every profile could be saved to the mouse.
pub fn check_profiles(profiles: &[MouseProfile]) -> Result<(), String> {
    if profiles.len() > 10 {
        return Err("there is room for 10 mouse profiles".into());
    }
    for (i, p) in profiles.iter().enumerate() {
        let length = p.name.chars().count();
        if p.name.trim() != p.name || !(1..=24).contains(&length) {
            return Err("a profile name has 1 to 24 letters".into());
        }
        if profiles[..i].iter().any(|other| other.name.eq_ignore_ascii_case(&p.name)) {
            return Err(format!("there is already a mouse profile \"{}\"", p.name));
        }
        p.settings.check()?;
        macros::pack(&p.settings.buttons)?;
    }
    Ok(())
}
