//! The settings in the memory of the mouse: bytes in, typed values out, and back.

use super::{
    DPI, LIGHT_OFF, LIGHT_PRESS, Light, LightColour, POLLING, Rgb, Settings, Stage,
    macros::{self, Action, ENTRY, KEYS},
};

/// The part of the memory this app reads.
pub const SIZE: usize = 0x800;
pub type Memory = [u8; SIZE];
pub type Block = [u8; 8];

/// The bytes of the buttons, in the order of `Settings::buttons`. 0x0e belongs to no button.
const BUTTONS: [usize; 8] = [0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d, 0x0f, 0x10];
const ENTRIES: usize = 0xa1;
/// What the settings, buttons and entries fill.
pub const SETTINGS: std::ops::Range<usize> = 0..0x100;

const fn entry_at(button: usize) -> usize {
    ENTRIES + (BUTTONS[button] - BUTTONS[0]) * ENTRY
}

/// The only addresses a changed setting may touch. The first 8 bytes hold the USB identity.
pub fn may_change(address: usize) -> bool {
    change_mask(address) != 0
}

/// Bits whose meaning is known. Other bits must stay as the mouse reports them.
pub fn change_mask(address: usize) -> u8 {
    match address {
        0x08..=0x0d | 0x0f | 0x10 => 0x1f,
        0x13 | 0x19 => 0x3f,
        0x15..=0x17 | 0x1a..=0x1c | 0x1e | 0x20..=0x31 | 0x3e => 0xff,
        0x18 => 0x07,
        0x1d | 0x3f => 0x7f,
        0x33 => 0x80,
        0x3a => 0x30,
        at if (ENTRIES..entry_at(7) + ENTRY).contains(&at) || KEYS.contains(&at) => 0xff,
        _ => 0,
    }
}

/// The mouse is the one these addresses belong to.
pub fn is_known(memory: &[u8]) -> bool {
    memory.len() >= 8 && memory[0] == 0x5a && memory[2..8] == [0xa5, 0x40, 0x14, 0xfa, 0x30, 0x10]
}

/// The mouse has four button sets of its own. This app only uses the first.
fn uses_first_set(memory: &Memory) -> bool {
    memory[1] >> 5 & 3 == 0
}

/// Colours have 4 bits for each part and are stored inverted.
fn full(nibble: u8) -> u8 {
    (15 - (nibble & 15)) * 17
}
fn nibble(part: u8) -> u8 {
    15 - ((u16::from(part) + 8) / 17) as u8
}
pub fn nibbles(rgb: Rgb) -> Rgb {
    rgb.map(nibble)
}

/// The byte for mode and speed. The modes from 8 on have one more bit elsewhere.
pub fn mode_byte(mode: u8, speed: u8) -> u8 {
    0x80 | match mode {
        LIGHT_OFF => 7,
        LIGHT_PRESS => 0x18 | speed,
        _ => (mode & 7) << 4 | speed,
    }
}

pub fn decode(m: &Memory) -> Settings {
    let stage = |i: usize| {
        let low = m[0x15 + i / 2] >> (4 * (1 - i % 2)) & 15;
        let code = low | (m[0x13] >> i & 1) << 4;
        let at = 0x20 + 3 * i;
        Stage {
            on: m[0x19] >> i & 1 == 1,
            dpi: DPI.iter().find(|(c, _)| *c == code).map_or(0, |(_, dpi)| *dpi),
            colour: [full(m[at]), full(m[at + 1]), full(m[at + 2])],
        }
    };
    let colour = |i: usize| {
        let at = 0x20 + 3 * i;
        let parts = if i < 6 {
            [m[at] >> 4, m[at + 1] >> 4, m[at + 2] >> 4]
        } else {
            [m[0x3e] >> 4, m[0x3e], m[0x3f]]
        };
        LightColour { on: m[0x1d] >> i & 1 == 1, rgb: parts.map(full) }
    };
    let speed = m[0x1c] & 7;
    let mode = match m[0x1c] {
        _ if speed == 7 => LIGHT_OFF,
        byte if byte & 8 != 0 => LIGHT_PRESS,
        byte => byte >> 4 & 7 | (m[0x33] >> 7) << 3,
    };
    Settings {
        stages: std::array::from_fn(stage),
        stage: m[0x18] & 7,
        polling_hz: POLLING.iter().find(|(c, _)| *c == m[0x1e]).map_or(0, |(_, hz)| *hz),
        fire_ms: u16::from_le_bytes([m[0x1a], m[0x1b]]),
        light: Light {
            mode: mode.min(LIGHT_OFF),
            speed: speed.min(5),
            brightness: 7 - (m[0x3f] >> 4 & 7),
            direction: m[0x3a] >> 4 & 3,
            colours: std::array::from_fn(colour),
        },
        buttons: std::array::from_fn(|i| {
            macros::decode(m[BUTTONS[i]], &m[entry_at(i)..entry_at(i) + ENTRY], m)
        }),
    }
}

/// Puts the settings into a copy of the memory. Only the parts that differ are touched, and in them only
/// the bits with a known meaning.
pub fn encode(old: &Memory, new: &Settings) -> Result<Memory, String> {
    new.check()?;
    let was = decode(old);
    let mut m = *old;
    for (i, stage) in new.stages.iter().enumerate() {
        let before = was.stages[i];
        if stage.dpi != before.dpi {
            let code = DPI.iter().find(|(_, dpi)| *dpi == stage.dpi).map_or(1, |(c, _)| *c);
            let shift = 4 * (1 - i % 2);
            set(&mut m[0x15 + i / 2], 15 << shift, code << shift);
            set(&mut m[0x13], 1 << i, code >> 4 << i);
        }
        set(&mut m[0x19], 1 << i, u8::from(stage.on) << i);
        if stage.colour != before.colour {
            for (part, value) in nibbles(stage.colour).into_iter().enumerate() {
                set(&mut m[0x20 + 3 * i + part], 0x0f, value);
            }
        }
    }
    set(&mut m[0x18], 7, new.stage);
    if new.polling_hz != was.polling_hz {
        m[0x1e] = POLLING.iter().find(|(_, hz)| *hz == new.polling_hz).map_or(0, |(c, _)| *c);
    }
    [m[0x1a], m[0x1b]] = new.fire_ms.to_le_bytes();
    encode_light(&mut m, &was.light, &new.light);
    if new.buttons != was.buttons {
        encode_buttons(&mut m, &was.buttons, &new.buttons)?;
    }
    Ok(m)
}

fn encode_light(m: &mut Memory, was: &Light, new: &Light) {
    if (new.mode, new.speed) != (was.mode, was.speed) {
        m[0x1c] = mode_byte(new.mode, new.speed);
        set(&mut m[0x33], 0x80, if (8..LIGHT_PRESS).contains(&new.mode) { 0x80 } else { 0 });
    }
    set(&mut m[0x3a], 0x30, new.direction << 4);
    set(&mut m[0x3f], 0x70, (7 - new.brightness) << 4);
    for (i, colour) in new.colours.iter().enumerate() {
        set(&mut m[0x1d], 1 << i, u8::from(colour.on) << i);
        if colour.rgb == was.colours[i].rgb {
            continue;
        }
        let [r, g, b] = nibbles(colour.rgb);
        if i < 6 {
            for (part, value) in [r, g, b].into_iter().enumerate() {
                set(&mut m[0x20 + 3 * i + part], 0xf0, value << 4);
            }
        } else {
            m[0x3e] = r << 4 | g;
            set(&mut m[0x3f], 0x0f, b);
        }
    }
}

fn encode_buttons(m: &mut Memory, was: &[Action; 8], new: &[Action; 8]) -> Result<(), String> {
    if !uses_first_set(m) {
        return Err("the mouse uses another of its own button sets".into());
    }
    let unknown = |a: &Action| matches!(a, Action::Other { .. });
    if (0..8).any(|i| unknown(&new[i]) && new[i] != was[i]) {
        return Err("this button function is not known, so it cannot be set".into());
    }
    // Its keys are in the area that is written again below.
    let hidden = |i: usize| {
        let at = entry_at(i) + 4;
        macros::has_keys(m[BUTTONS[i]])
            && KEYS.contains(&u16::from_le_bytes([m[at], m[at + 1]]).into())
    };
    if (0..8).any(|i| unknown(&new[i]) && hidden(i)) {
        return Err(
            "a button has a macro this app cannot read, so give it another function first".into()
        );
    }
    let (entries, keys) = macros::pack(new)?;
    for (i, (code, entry)) in entries.into_iter().enumerate() {
        if !unknown(&new[i]) {
            set(&mut m[BUTTONS[i]], 0x1f, code);
            m[entry_at(i)..entry_at(i) + ENTRY].copy_from_slice(&entry);
        }
    }
    // Keys of old macros do not stay behind: they can be read on any computer.
    let used = m[KEYS].iter().rposition(|b| !matches!(b, 0 | 0xff)).map_or(0, |at| at + 1);
    let area = &mut m[KEYS];
    if used > keys.len() {
        area[keys.len()..used].fill(0);
    }
    area[..keys.len()].copy_from_slice(&keys);
    Ok(())
}

fn set(byte: &mut u8, mask: u8, value: u8) {
    *byte = *byte & !mask | value & mask;
}

/// The blocks that differ, highest first, so that keys are there before a button points at them.
pub fn changes(old: &Memory, new: &Memory) -> Vec<(u16, Block)> {
    let (old, new) = (old.as_chunks::<8>().0, new.as_chunks::<8>().0);
    let differ = (0..new.len()).rev().filter(|&i| old[i] != new[i]);
    differ.map(|i| (i as u16 * 8, new[i])).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mouse::{macros::Function, mock::SAMPLE};

    #[test]
    fn a_macro_that_cannot_be_read_is_not_overwritten() {
        let mut m = *SAMPLE;
        // The back button plays keys in our area, but they have no end.
        m[BUTTONS[3]] = 0x0d;
        m[entry_at(3)..entry_at(3) + 6].copy_from_slice(&[9, 0xff, 0, 0, 0x60, 0x04]);
        m[0x460..0x464].copy_from_slice(&[1, 0, 0x81, 4]);
        let mut new = decode(&m);
        assert!(matches!(new.buttons[3], Action::Other { .. }));
        new.buttons[4] = Action::Plain { function: Function::Off };
        assert!(encode(&m, &new).is_err());
        new.buttons[3] = Action::Plain { function: Function::Back };
        assert!(encode(&m, &new).is_ok());
    }

    /// The addresses that differ.
    fn touched(change: impl FnOnce(&mut Settings)) -> Vec<usize> {
        let mut settings = decode(SAMPLE);
        change(&mut settings);
        let new = encode(SAMPLE, &settings).unwrap();
        assert_eq!(decode(&new), settings);
        (0..SIZE).filter(|&i| new[i] != SAMPLE[i]).collect()
    }

    #[test]
    fn the_real_mouse_reads_as_expected() {
        let s = decode(SAMPLE);
        assert!(is_known(SAMPLE));
        assert_eq!(s.stages.map(|s| s.dpi), [1400, 1800, 8800, 4000, 5600, 8000]);
        assert!(s.stages.iter().all(|s| s.on));
        assert_eq!((s.stage, s.polling_hz, s.fire_ms), (3, 1000, 17));
        assert_eq!(s.stages[0].colour, [255, 255, 0]);
        assert_eq!((s.light.mode, s.light.speed, s.light.brightness), (1, 3, 7));
        use Function::*;
        let plain = [Left, Middle, Right, Back, Forward, LightLoop, DpiLoop, Fire];
        assert_eq!(s.buttons, plain.map(|function| Action::Plain { function }));
        assert_eq!(s.check(), Ok(()));
    }

    #[test]
    fn the_same_settings_change_nothing() {
        assert_eq!(encode(SAMPLE, &decode(SAMPLE)).unwrap(), *SAMPLE);
    }

    #[test]
    fn a_setting_only_changes_its_own_bytes() {
        assert_eq!(touched(|s| s.polling_hz = 125), [0x1e]);
        assert_eq!(touched(|s| s.stages[0].dpi = 12800), [0x13, 0x15]);
        assert_eq!(touched(|s| s.stages[5].dpi = 400), [0x13, 0x17]);
        assert_eq!(touched(|s| s.stages[5].on = false), [0x19]);
        assert_eq!(touched(|s| s.stage = 0), [0x18]);
        assert_eq!(touched(|s| s.stages[0].colour = [0, 0, 255]), [0x20, 0x21, 0x22]);
        assert_eq!(touched(|s| s.fire_ms = 300), [0x1a, 0x1b]);
        assert_eq!(touched(|s| s.light.mode = 2), [0x1c]);
        // Mode 9 is mode 1 with the extra bit.
        assert_eq!(touched(|s| s.light.mode = 9), [0x33]);
        assert_eq!(touched(|s| s.light.brightness = 2), [0x3f]);
        assert_eq!(touched(|s| s.light.direction = 2), [0x3a]);
        assert_eq!(touched(|s| s.light.colours[2].on = false), [0x1d]);
        for (function, at) in [(Function::DoubleClick, 3), (Function::Off, 7)] {
            let set = |s: &mut Settings| s.buttons[at] = Action::Plain { function };
            assert_eq!(touched(set), [BUTTONS[at]]);
        }
        for mode in 0..=LIGHT_OFF {
            touched(|s| {
                s.light.mode = mode;
                s.light.speed = if mode == LIGHT_OFF { 5 } else { 2 };
            });
        }
    }

    #[test]
    fn only_allowed_bytes_ever_change() {
        let steps =
            [(4, true), (4, false)].map(|(key, down)| macros::Step { key, down, wait_ms: 20 });
        let macro_action = Action::Macro { held: true, times: 1, steps: steps.to_vec() };
        let all = touched(|s| {
            s.stages = s.stages.map(|_| Stage { on: true, dpi: 200, colour: [17, 102, 204] });
            s.light = Light { mode: 11, speed: 0, brightness: 0, direction: 3, ..s.light };
            s.light.colours = [LightColour { on: false, rgb: [0, 136, 34] }; 7];
            (s.stage, s.polling_hz, s.fire_ms) = (5, 250, 300);
            s.buttons[1..].fill(macro_action);
        });
        assert!(all.iter().all(|&a| may_change(a)), "{all:x?}");
        assert!(!(0..8).any(may_change));
    }

    #[test]
    fn old_keys_are_wiped() {
        let key = |key| {
            let steps = [(key, true), (key, false)];
            steps.map(|(key, down)| macros::Step { key, down, wait_ms: 300 }).to_vec()
        };
        let mut settings = decode(SAMPLE);
        settings.buttons[4] = Action::Macro { held: false, times: 2, steps: key(4) };
        let with = encode(SAMPLE, &settings).unwrap();
        settings.buttons[4] = Action::Plain { function: Function::Forward };
        let without = encode(&with, &settings).unwrap();
        assert!(without[KEYS].iter().all(|b| matches!(b, 0 | 0xff)));
        assert_eq!(without[..0x400], SAMPLE[..0x400]);
    }

    #[test]
    fn unsafe_settings_are_refused() {
        let refuse = |change: fn(&mut Settings)| {
            let mut settings = decode(SAMPLE);
            change(&mut settings);
            assert!(encode(SAMPLE, &settings).is_err());
        };
        refuse(|s| s.buttons[0] = Action::Plain { function: Function::Right });
        refuse(|s| s.stages[3].on = false);
        refuse(|s| s.stages[0].dpi = 300);
        refuse(|s| s.stage = 6);
        refuse(|s| s.polling_hz = 2000);
        refuse(|s| s.fire_ms = 5);
        refuse(|s| s.light.mode = 14);
        refuse(|s| s.buttons[3] = Action::Other { code: 0x16 });
    }
}
