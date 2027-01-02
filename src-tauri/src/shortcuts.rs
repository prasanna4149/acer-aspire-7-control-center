//! The user's own keyboard shortcuts: what each one is and which ones are allowed. Plain data and pure
//! functions; `os::hotkeys` asks Windows for the keys and `quick` does the work.

use crate::firmware::commands::{FanMode, PowerMode};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MOST: usize = 30;
const LONGEST_TEXT: usize = 200;
const LONGEST_TARGET: usize = 500;

/// Ctrl, Alt, Shift and Windows with one key, as a Windows virtual key code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Keys {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub key: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Action {
    Mode {
        mode: PowerMode,
    },
    NextMode,
    Fan {
        mode: FanMode,
    },
    FullSpeed,
    LightUp,
    LightDown,
    LightSwitch,
    Profile {
        name: String,
    },
    Window,
    /// Shows or hides the readings over games.
    Overlay,
    /// A program, file, folder or web address.
    Open {
        target: String,
    },
    /// Private: never in the log.
    Type {
        text: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shortcut {
    pub keys: Keys,
    pub action: Action,
    #[serde(default = "yes")]
    pub on: bool,
}

fn yes() -> bool {
    true
}

/// Why a shortcut is not taken. The words are in the UI.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// Ctrl, Alt or Windows is missing.
    Alone,
    /// This key cannot be part of a shortcut.
    Key,
    /// Windows itself needs it.
    Windows,
    /// Copy, save, undo and so on in every program.
    Programs,
    /// Another shortcut in the list has it.
    Listed,
    /// Windows or another program has it now.
    Taken,
    Many,
    Target,
    Missing,
    Text,
}

mod vk {
    pub const SPACE: u8 = 0x20;
    pub const END: u8 = 0x23;
    pub const HOME: u8 = 0x24;
    pub const LEFT: u8 = 0x25;
    pub const DOWN: u8 = 0x28;
    pub const INSERT: u8 = 0x2d;
    pub const DELETE: u8 = 0x2e;
    pub const PAD_0: u8 = 0x60;
    pub const PAD_9: u8 = 0x69;
    pub const F1: u8 = 0x70;
    pub const F4: u8 = 0x73;
    pub const F12: u8 = 0x7b;
    pub const F13: u8 = 0x7c;
    pub const F24: u8 = 0x87;
}

impl Keys {
    /// Letters, digits, the number pad, F keys, arrows and their neighbours, and signs. Not Esc, Tab, Enter
    /// and the lock keys.
    fn is_usable(self) -> bool {
        matches!(self.key, b'0'..=b'9' | b'A'..=b'Z' | 0x20..=0x28 | 0x2d | 0x2e
            | 0x60..=0x6b | 0x6d..=0x87 | 0xba..=0xc0 | 0xdb..=0xdf | 0xe2)
    }

    pub fn refusal(self) -> Option<Refusal> {
        let Self { ctrl, alt, shift, win, key } = self;
        let arrow = (vk::LEFT..=vk::DOWN).contains(&key);
        if !self.is_usable() {
            return Some(Refusal::Key);
        }
        if !(ctrl || alt || win) {
            return (!(vk::F13..=vk::F24).contains(&key)).then_some(Refusal::Alone);
        }
        // F12 belongs to the debugger: see RegisterHotKey in the Windows documentation.
        let windows = key == vk::F12
            || (ctrl && alt && key == vk::DELETE)
            || (alt && !win && (key == vk::F4 || key == vk::SPACE))
            // Alt with the number pad types a character by its number.
            || (alt && !ctrl && !win && (vk::PAD_0..=vk::PAD_9).contains(&key))
            || (win && windows_uses(ctrl, alt, key, arrow));
        if windows {
            return Some(Refusal::Windows);
        }
        let moves = arrow || [vk::HOME, vk::END, vk::INSERT, vk::DELETE].contains(&key);
        let common = b"ACFNOPRSTVWXYZ".contains(&key) || moves || key == vk::F4;
        // With Shift they select, or are the other half of the same command.
        if ctrl && !alt && !win && common {
            return Some(Refusal::Programs);
        }
        // Selecting text, and back and forward.
        (alt && !ctrl && !win && !shift && arrow).then_some(Refusal::Programs)
    }

    /// For `RegisterHotKey`: the modifiers, and the key.
    pub fn for_windows(self) -> (u32, u32) {
        let parts = [(self.alt, 1), (self.ctrl, 2), (self.shift, 4), (self.win, 8)];
        let modifiers = parts.into_iter().filter(|(on, _)| *on).map(|(_, bit)| bit).sum();
        (modifiers, u32::from(self.key))
    }

    /// From the second value of `WM_HOTKEY`, which holds both.
    pub fn from_message(value: u32) -> Self {
        let on = |bit| value & bit != 0;
        Self { alt: on(1), ctrl: on(2), shift: on(4), win: on(8), key: (value >> 16) as u8 }
    }
}

/// The ones of Windows 11. Most others are refused by Windows when they are asked for.
fn windows_uses(ctrl: bool, alt: bool, key: u8, arrow: bool) -> bool {
    let digit = key.is_ascii_digit();
    match (ctrl, alt) {
        // Nearly every letter and sign, also with Shift.
        (false, false) => {
            arrow
                || digit
                || key.is_ascii_uppercase()
                || key >= 0xba
                || [vk::SPACE, vk::HOME, vk::F1, 0x6b, 0x6d].contains(&key)
        }
        (true, false) => {
            arrow || digit || key == vk::F4 || key == vk::SPACE || b"CDFMNOQSV".contains(&key)
        }
        (false, true) => arrow || digit || b"BDGHKR".contains(&key),
        // The Office key is all four together.
        (true, true) => key == vk::SPACE || b"DLNOPTWXY".contains(&key),
    }
}

impl Action {
    /// These do something outside the app, so one from a file has to be switched on by the user first.
    fn reaches_out(&self) -> bool {
        matches!(self, Self::Open { .. } | Self::Type { .. })
    }

    fn refusal(&self) -> Option<Refusal> {
        match self {
            Self::Open { target } => (!is_target(target)).then_some(Refusal::Target),
            Self::Type { text } => {
                let fits = !text.trim().is_empty() && text.encode_utf16().count() <= LONGEST_TEXT;
                (!fits || text.chars().any(char::is_control)).then_some(Refusal::Text)
            }
            _ => None,
        }
    }
}

pub fn is_web(target: &str) -> bool {
    let start = |scheme: &str| {
        target.get(..scheme.len()).is_some_and(|t| t.eq_ignore_ascii_case(scheme))
            && target.len() > scheme.len()
    };
    start("https://") || start("http://")
}

/// A full path on a drive or a web address. Nothing else: other addresses can start parts of Windows,
/// and a network path hands the sign-in to another computer.
fn is_target(target: &str) -> bool {
    let bytes = target.as_bytes();
    let path = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
        && !target.contains(['"', '<', '>', '|', '*', '?']);
    let web = is_web(target) && !target.contains([' ', '"']);
    target.len() <= LONGEST_TARGET
        && target.trim() == target
        && !target.chars().any(char::is_control)
        && (path || web)
}

/// "Copy as path" in File Explorer puts quotes around it.
fn tidy(action: Action) -> Action {
    match action {
        Action::Open { target } => {
            let target = target.trim().trim_matches('"').trim().to_owned();
            Action::Open { target }
        }
        other => other,
    }
}

/// A new one for the list, or why not.
pub fn usable(list: &[Shortcut], new: Shortcut) -> Result<Shortcut, Refusal> {
    let new = Shortcut { action: tidy(new.action), ..new };
    if list.len() >= MOST {
        return Err(Refusal::Many);
    }
    if let Some(why) = free_in(list, new.keys).or_else(|| new.action.refusal()) {
        return Err(why);
    }
    match &new.action {
        Action::Open { target } if !is_web(target) && !Path::new(target).exists() => {
            Err(Refusal::Missing)
        }
        _ => Ok(new),
    }
}

/// Why these keys cannot be added to the list.
pub fn free_in(list: &[Shortcut], keys: Keys) -> Option<Refusal> {
    keys.refusal().or_else(|| list.iter().any(|s| s.keys == keys).then_some(Refusal::Listed))
}

/// The list of a backup. What opens or types something is switched off: the file may come from someone else.
pub fn from_backup(list: Vec<Shortcut>) -> Result<Vec<Shortcut>, String> {
    let good = list.len() <= MOST
        && list
            .iter()
            .enumerate()
            .all(|(i, s)| free_in(&list[..i], s.keys).is_none() && s.action.refusal().is_none());
    if !good {
        return Err("a keyboard shortcut in this backup is not allowed".into());
    }
    let careful = |s: Shortcut| Shortcut { on: s.on && !s.action.reaches_out(), ..s };
    Ok(list.into_iter().map(careful).collect())
}

/// What to do for these keys.
pub fn find(list: &[Shortcut], keys: Keys) -> Option<&Action> {
    list.iter().find(|s| s.on && s.keys == keys).map(|s| &s.action)
}

pub fn wanted(list: &[Shortcut]) -> Vec<Keys> {
    list.iter().filter(|s| s.on).map(|s| s.keys).collect()
}

/// A profile got another name.
pub fn rename_profile(list: &mut [Shortcut], from: &str, to: &str) {
    for shortcut in list {
        if let Action::Profile { name } = &mut shortcut.action
            && name == from
        {
            *name = to.to_owned();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "ca" stands for Ctrl and Alt, and so on.
    fn keys(modifiers: &str, key: u8) -> Keys {
        let has = |c| modifiers.contains(c);
        Keys { ctrl: has('c'), alt: has('a'), shift: has('s'), win: has('w'), key }
    }

    fn shortcut(key: u8, action: Action) -> Shortcut {
        Shortcut { keys: keys("ca", key), action, on: true }
    }

    fn open(target: &str) -> Action {
        Action::Open { target: target.into() }
    }

    #[test]
    fn needs_a_modifier_and_leaves_windows_its_own() {
        let good = [
            keys("ca", b'Q'),
            keys("cs", b'1'),
            keys("a", b'1'),
            keys("", vk::F13),
            keys("s", vk::F24),
            keys("c", vk::F1),
            keys("w", 0x22),
            keys("wca", b'1'),
        ];
        for keys in good {
            assert_eq!(keys.refusal(), None, "{keys:?}");
        }
        use Refusal::*;
        let bad = [
            ("", b'Q', Alone),
            ("s", b'Q', Alone),
            ("", vk::F1, Alone),
            ("ca", 0x1b, Key),
            ("ca", 0x09, Key),
            ("ca", 0x11, Key),
            ("ca", 0, Key),
            ("ca", vk::DELETE, Windows),
            ("a", vk::F4, Windows),
            ("a", vk::PAD_0, Windows),
            ("w", b'L', Windows),
            ("ws", b'S', Windows),
            ("wc", b'D', Windows),
            ("wa", b'G', Windows),
            ("wcas", b'W', Windows),
            ("ca", vk::F12, Windows),
            ("c", b'C', Programs),
            ("cs", b'Z', Programs),
            ("cs", vk::LEFT, Programs),
            ("a", vk::LEFT, Programs),
        ];
        for (modifiers, key, why) in bad {
            assert_eq!(keys(modifiers, key).refusal(), Some(why), "{modifiers} {key}");
        }
    }

    #[test]
    fn windows_gets_and_gives_the_same_keys() {
        for modifiers in ["", "c", "as", "wcas"] {
            let keys = keys(modifiers, b'K');
            let (bits, key) = keys.for_windows();
            assert_eq!(Keys::from_message(key << 16 | bits), keys);
        }
        assert_eq!(keys("ca", b'K').for_windows(), (3, 75));
    }

    #[test]
    fn opens_only_full_paths_and_web_addresses() {
        for good in [r"C:\Games\game.exe", "D:/a b", "https://example.com/a?b=c", "HTTP://x"] {
            assert!(is_target(good), "{good}");
        }
        let long = format!("C:\\{}", "a".repeat(LONGEST_TARGET));
        let bad = [
            "",
            "cmd.exe",
            "cmd /c dir",
            r"\\server\share",
            r"C:\a.exe|b",
            "C:",
            "https://",
            "https://a b",
            "file:///C:/a",
            "ms-settings:privacy",
            "javascript:alert(1)",
            "shell:startup",
            "https://a\nb",
            "é://",
            &long,
        ];
        for target in bad {
            assert!(!is_target(target), "{target:.40}");
        }
    }

    #[test]
    fn a_new_one_is_tidied_and_checked() {
        let here = std::env::current_exe().unwrap().display().to_string();
        let quoted = usable(&[], shortcut(b'Q', open(&format!(" \"{here}\" "))));
        assert_eq!(quoted, Ok(shortcut(b'Q', open(&here))));
        let gone = usable(&[], shortcut(b'Q', open(r"C:\no such folder here\x.exe")));
        assert_eq!(gone, Err(Refusal::Missing));
        let list = [shortcut(b'Q', Action::Window)];
        let same = usable(&list, shortcut(b'Q', Action::NextMode));
        assert_eq!(same, Err(Refusal::Listed));
        let text = |text: &str| usable(&[], shortcut(b'Q', Action::Type { text: text.into() }));
        assert!(text("name@example.com").is_ok() && text(&"a".repeat(LONGEST_TEXT)).is_ok());
        for bad in ["", "  ", "two\nlines", "tab\t", &"a".repeat(LONGEST_TEXT + 1)] {
            assert_eq!(text(bad), Err(Refusal::Text));
        }
        let full: Vec<_> = (0..MOST as u8).map(|i| shortcut(vk::F13 + i, Action::Window)).collect();
        assert_eq!(usable(&full, list[0].clone()), Err(Refusal::Many));
    }

    #[test]
    fn a_backup_cannot_open_or_type_anything_by_itself() {
        let text = Action::Type { text: "hello".into() };
        let list = vec![
            shortcut(b'A', open(r"C:\Windows\System32\cmd.exe")),
            shortcut(b'B', text),
            shortcut(b'C', Action::NextMode),
        ];
        let read = from_backup(list.clone()).unwrap();
        assert_eq!(read.iter().map(|s| s.on).collect::<Vec<_>>(), [false, false, true]);
        assert_eq!(wanted(&read), [list[2].keys]);
        assert_eq!((find(&read, list[0].keys), find(&read, list[1].keys)), (None, None));
        let twice = vec![list[2].clone(), list[2].clone()];
        let bad = vec![shortcut(b'A', open("shell:startup"))];
        let alone = vec![Shortcut { keys: keys("", b'A'), ..list[2].clone() }];
        for list in [twice, bad, alone] {
            assert!(from_backup(list).is_err());
        }
    }

    #[test]
    fn follows_a_renamed_profile() {
        let mut list = [shortcut(b'A', Action::Profile { name: "Night".into() })];
        rename_profile(&mut list, "Night", "Late");
        assert_eq!(list[0].action, Action::Profile { name: "Late".into() });
    }
}
