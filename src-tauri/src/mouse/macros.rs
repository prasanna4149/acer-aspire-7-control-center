//! What a mouse button can do, and how key sequences are kept in the mouse.
//!
//! Each button has an entry of 10 bytes that points at its keys. Keys are pairs of a time and a USB key
//! code: bit 7 of the time means pressed, the other bits are the wait after it in ms. Longer waits go on in
//! filler pairs of 127 ms. Two zeros end the list.

use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Where this app keeps its keys. Below it the mouse has data of its own that stays untouched.
pub const KEYS: Range<usize> = 0x460..0x800;
pub const ENTRY: usize = 10;
const MOST_PAIRS: usize = 127;
const STEP_MS: u16 = 127;
const PRESSED: u8 = 0x80;
const MODIFIERS: std::ops::RangeInclusive<u8> = 0xe0..=0xe7;
const KEY_CODES: std::ops::RangeInclusive<u8> = 0x04..=0xe7;

// Function codes, the low 5 bits of a button byte.
const TIMES: u8 = 0x0d;
const HELD: u8 = 0x0e;
const MEDIA: u8 = 0x0f;
/// Third byte of an entry that holds a shortcut.
const SHORTCUT: u8 = 0xb7;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Function {
    Off,
    Left,
    Middle,
    Right,
    Back,
    Forward,
    DpiLoop,
    Desktop,
    DoubleClick,
    Fire,
    DpiUp,
    DpiDown,
    LightLoop,
}

const FUNCTIONS: [(u8, Function); 13] = [
    (0x00, Function::Off),
    (0x01, Function::Left),
    (0x02, Function::Middle),
    (0x03, Function::Right),
    (0x04, Function::Back),
    (0x05, Function::Forward),
    (0x06, Function::DpiLoop),
    (0x07, Function::Desktop),
    (0x08, Function::DoubleClick),
    (0x09, Function::Fire),
    (0x0b, Function::DpiUp),
    (0x0c, Function::DpiDown),
    (0x15, Function::LightLoop),
];

/// The standard USB codes of media keys.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Media {
    VolumeUp,
    VolumeDown,
    Mute,
    PlayPause,
    Next,
    Previous,
    Stop,
    Player,
    Browser,
    Mail,
    Calculator,
    Files,
}

const MEDIA_KEYS: [(u16, Media); 12] = [
    (0x0e9, Media::VolumeUp),
    (0x0ea, Media::VolumeDown),
    (0x0e2, Media::Mute),
    (0x0cd, Media::PlayPause),
    (0x0b5, Media::Next),
    (0x0b6, Media::Previous),
    (0x0b7, Media::Stop),
    (0x183, Media::Player),
    (0x196, Media::Browser),
    (0x18a, Media::Mail),
    (0x192, Media::Calculator),
    (0x194, Media::Files),
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Step {
    /// USB keyboard code.
    pub key: u8,
    pub down: bool,
    /// Wait after this step.
    pub wait_ms: u16,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Action {
    Plain {
        function: Function,
    },
    Media {
        key: Media,
    },
    /// Ctrl, Shift, Alt, Windows, and one more key.
    Shortcut {
        ctrl: bool,
        shift: bool,
        alt: bool,
        win: bool,
        key: u8,
    },
    Macro {
        /// Plays again until the button is let go. Otherwise `times`.
        held: bool,
        times: u8,
        steps: Vec<Step>,
    },
    /// Something this app does not know. It can only stay as it is.
    Other {
        code: u8,
    },
}

impl Action {
    pub const LEFT: Self = Self::Plain { function: Function::Left };

    pub fn check(&self) -> Result<(), String> {
        match self {
            Self::Shortcut { key, .. } if !KEY_CODES.contains(key) || MODIFIERS.contains(key) => {
                Err("a shortcut needs a key that is not only Ctrl, Shift, Alt or Windows".into())
            }
            Self::Macro { times, steps, .. } => check_macro(*times, steps),
            _ => Ok(()),
        }
    }

    /// The function code, its entry with an empty address, and its keys.
    fn encode(&self) -> (u8, [u8; ENTRY], Vec<u8>) {
        let mut entry = [0; ENTRY];
        match self {
            Self::Plain { function } => {
                let code = FUNCTIONS.iter().find(|(_, f)| f == function).map_or(0, |(c, _)| *c);
                (code, entry, Vec::new())
            }
            Self::Media { key } => {
                let usage = MEDIA_KEYS.iter().find(|(_, k)| k == key).map_or(0, |(u, _)| *u);
                entry[1] = 0xff;
                entry[2..4].copy_from_slice(&usage.to_le_bytes());
                (MEDIA, entry, Vec::new())
            }
            Self::Shortcut { ctrl, shift, alt, win, key } => {
                let held =
                    [(*ctrl, 0xe0), (*shift, 0xe1), (*alt, 0xe2), (*win, 0xe3), (true, *key)];
                let mut keys = vec![1, 0];
                for (_, code) in held.iter().filter(|(on, _)| *on) {
                    keys.extend([PRESSED | 4, *code]);
                }
                entry[0] = PRESSED | (keys.len() / 2 - 1) as u8;
                entry[1] = 0xff;
                entry[2] = SHORTCUT;
                keys.extend([0, 0]);
                (HELD, entry, keys)
            }
            Self::Macro { held, times, steps } => {
                let mut keys = vec![if *held { 1 } else { *times }, 0];
                for step in steps {
                    let down = if step.down { PRESSED } else { 0 };
                    keys.extend([down | (step.wait_ms % STEP_MS) as u8, step.key]);
                    for _ in 0..step.wait_ms / STEP_MS {
                        keys.extend([STEP_MS as u8, 0]);
                    }
                }
                let pairs = (keys.len() / 2 - 1) as u8;
                entry[0] = if *held { PRESSED | pairs } else { pairs };
                entry[1] = 0xff;
                entry[7] = 0x0a;
                keys.extend([0, 0]);
                (if *held { HELD } else { TIMES }, entry, keys)
            }
            Self::Other { code } => (*code, entry, Vec::new()),
        }
    }
}

fn check_macro(times: u8, steps: &[Step]) -> Result<(), String> {
    if times == 0 || steps.is_empty() {
        return Err("a macro needs at least one key and plays at least once".into());
    }
    let pairs: usize = steps.iter().map(|s| 1 + usize::from(s.wait_ms / STEP_MS)).sum();
    if pairs > MOST_PAIRS {
        return Err("this macro is too long for the mouse".into());
    }
    // A key that stays down would keep typing after the macro.
    let mut down = Vec::new();
    for step in steps {
        if !KEY_CODES.contains(&step.key) {
            return Err("the macro has a key the mouse does not know".into());
        }
        match (step.down, down.iter().position(|k| *k == step.key)) {
            (true, None) => down.push(step.key),
            (false, Some(at)) => drop(down.remove(at)),
            _ => return Err("every key in a macro goes down and then up again".into()),
        }
    }
    if down.is_empty() { Ok(()) } else { Err("the macro leaves a key pressed".into()) }
}

/// The function code of a macro or shortcut.
pub fn has_keys(code: u8) -> bool {
    matches!(code & 0x1f, TIMES | HELD)
}

/// What a button does. `bytes` is the memory of the mouse.
pub fn decode(code: u8, entry: &[u8], bytes: &[u8]) -> Action {
    let code = code & 0x1f;
    if let Some((_, function)) = FUNCTIONS.iter().find(|(c, _)| *c == code) {
        return Action::Plain { function: *function };
    }
    let word = |at: usize| u16::from_le_bytes([entry[at], entry[at + 1]]);
    let known = match code {
        MEDIA => MEDIA_KEYS
            .iter()
            .find(|(usage, _)| *usage == word(2))
            .map(|(_, key)| Action::Media { key: *key }),
        TIMES | HELD => {
            let keys = bytes.get(usize::from(word(4))..);
            keys.and_then(steps).and_then(|(times, steps)| {
                let action = if entry[2] == SHORTCUT {
                    shortcut(&steps)?
                } else {
                    Action::Macro { held: code == HELD, times, steps }
                };
                action.check().is_ok().then_some(action)
            })
        }
        _ => None,
    };
    known.unwrap_or(Action::Other { code })
}

/// The repeat count and the steps.
fn steps(keys: &[u8]) -> Option<(u8, Vec<Step>)> {
    let (head, pairs) = keys.as_chunks::<2>().0.split_first()?;
    let mut steps: Vec<Step> = Vec::new();
    for [time, key] in pairs.iter().take(MOST_PAIRS + 1) {
        let wait_ms = u16::from(time & !PRESSED);
        match (*time, *key) {
            (0, 0) => return Some((head[0], steps)),
            (time, 0) if time & PRESSED == 0 => steps.last_mut()?.wait_ms += wait_ms,
            (time, key) => steps.push(Step { key, down: time & PRESSED != 0, wait_ms }),
        }
    }
    None
}

fn shortcut(steps: &[Step]) -> Option<Action> {
    let (last, held) = steps.split_last()?;
    let has = |code| held.iter().any(|s| s.key == code);
    let [ctrl, shift, alt, win] = [0xe0, 0xe1, 0xe2, 0xe3].map(has);
    Some(Action::Shortcut { ctrl, shift, alt, win, key: last.key })
}

/// Function code and entry of each button, and everything that goes to `KEYS`.
pub type Packed = (Vec<(u8, [u8; ENTRY])>, Vec<u8>);

pub fn pack(actions: &[Action]) -> Result<Packed, String> {
    let mut stored: Vec<(usize, Vec<u8>)> = Vec::new();
    let mut end = KEYS.start;
    let mut entries = Vec::new();
    for action in actions {
        let (code, mut entry, keys) = action.encode();
        // Two buttons with the same keys share them.
        let address = if let Some((at, _)) = stored.iter().find(|(_, k)| *k == keys) {
            *at
        } else {
            let at = end;
            if !keys.is_empty() {
                end += keys.len();
                stored.push((at, keys));
            }
            at
        };
        if entry[1] == 0xff {
            entry[4..6].copy_from_slice(&(address as u16).to_le_bytes());
        }
        entries.push((code, entry));
    }
    if end > KEYS.end {
        return Err("the macros together are too long for the mouse".into());
    }
    Ok((entries, stored.into_iter().flat_map(|(_, keys)| keys).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step(key: u8, down: bool, wait_ms: u16) -> Step {
        Step { key, down, wait_ms }
    }

    fn round(action: &Action) -> Action {
        let (entries, keys) = pack(std::slice::from_ref(action)).unwrap();
        let mut bytes = vec![0; KEYS.start];
        bytes.extend(keys);
        decode(0x20 | entries[0].0, &entries[0].1, &bytes)
    }

    #[test]
    fn keys_are_stored_as_the_mouse_expects() {
        // A down 110, A up 2232, B down 80, B up 20: bytes from a published reading of this mouse.
        let steps =
            vec![step(4, true, 110), step(4, false, 2232), step(5, true, 80), step(5, false, 20)];
        let (entries, keys) = pack(&[Action::Macro { held: false, times: 1, steps }]).unwrap();
        let mut expected = vec![1, 0, 0xee, 4, 0x49, 4];
        expected.extend([0x7f, 0].repeat(17));
        expected.extend([0xd0, 5, 0x14, 5, 0, 0]);
        assert_eq!(keys, expected);
        assert_eq!(entries, [(0x0d, [21, 0xff, 0, 0, 0x60, 0x04, 0, 0x0a, 0, 0])]);

        let copy = Action::Shortcut { ctrl: true, shift: false, alt: false, win: false, key: 6 };
        let media = Action::Media { key: Media::PlayPause };
        let (entries, keys) = pack(&[copy.clone(), media, copy]).unwrap();
        assert_eq!(keys, [1, 0, 0x84, 0xe0, 0x84, 6, 0, 0]);
        assert_eq!(entries[0], (0x0e, [0x82, 0xff, 0xb7, 0, 0x60, 0x04, 0, 0, 0, 0]));
        assert_eq!(entries[1], (0x0f, [0, 0xff, 0xcd, 0, 0x68, 0x04, 0, 0, 0, 0]));
        assert_eq!(entries[2], entries[0]);
    }

    #[test]
    fn every_action_reads_back_the_same() {
        for (_, function) in FUNCTIONS {
            let action = Action::Plain { function };
            assert_eq!(round(&action), action);
        }
        for (_, key) in MEDIA_KEYS {
            assert_eq!(round(&Action::Media { key }), Action::Media { key });
        }
        for held in [false, true] {
            let steps = vec![
                step(0xe1, true, 0),
                step(4, true, 500),
                step(4, false, 127),
                step(0xe1, false, 1),
            ];
            let action = Action::Macro { held, times: if held { 1 } else { 3 }, steps };
            assert_eq!(round(&action), action);
        }
        assert_eq!(decode(0x36, &[0; ENTRY], &[]), Action::Other { code: 0x16 });
        // An entry that points nowhere.
        assert_eq!(decode(0x2d, &[0xff; ENTRY], &[]), Action::Other { code: 0x0d });
    }

    #[test]
    fn bad_macros_are_refused() {
        let bad = [
            vec![],
            vec![step(4, true, 10)],
            vec![step(4, false, 10)],
            vec![step(4, true, 10), step(4, true, 10), step(4, false, 10)],
            vec![step(3, true, 10), step(3, false, 10)],
            vec![step(4, true, 17_000), step(4, false, 10)],
        ];
        for steps in bad {
            assert!(Action::Macro { held: false, times: 1, steps }.check().is_err());
        }
        let only_ctrl =
            Action::Shortcut { ctrl: true, shift: false, alt: false, win: false, key: 0xe0 };
        assert!(only_ctrl.check().is_err());
        // Each fits alone, all together do not.
        let long: Vec<Action> = (0..5)
            .map(|i| Action::Macro {
                held: false,
                times: 1,
                steps: vec![step(4 + i, true, 15_000), step(4 + i, false, 0)],
            })
            .collect();
        assert!(long.iter().all(|a| a.check().is_ok()) && pack(&long).is_err());
    }
}
