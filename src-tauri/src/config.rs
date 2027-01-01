//! The app's own settings, in `%APPDATA%\ControlCenter\config.json`.

use crate::{
    curve::Curve,
    firmware::commands::{Brightness, FanMode, PowerMode},
    mouse::{self, MouseProfile},
    os::{log, radios},
    profiles::{self, Profile, Rules, Source},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Dark,
    Light,
    Windows,
}

/// The colour choices on the Lighting page. The page holds what each one looks like.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColourName {
    Ember,
    Ocean,
    Violet,
    Rose,
    Amber,
    Mint,
    White,
    Tricolour,
    Custom,
}

/// Left, middle and right zone, each as red, green, blue.
pub type Zones = [[u8; 3]; 3];

/// The keyboard light as last set. The laptop cannot report it, so each part is empty until chosen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Light {
    pub colour: Option<ColourName>,
    pub zones: Option<Zones>,
    /// The last own colours, kept while a ready-made one is shown.
    pub custom: Option<Zones>,
    pub brightness: Option<Brightness>,
    pub breathing: Option<bool>,
    /// Seconds until the light goes off; 0 keeps it on.
    pub sleep_s: Option<u16>,
    /// Send the light again when the app starts.
    pub restore: bool,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            colour: None,
            zones: None,
            custom: None,
            brightness: None,
            breathing: None,
            sleep_s: None,
            restore: true,
        }
    }
}

/// The key locks as chosen here. Empty until chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyChoice {
    pub fn_lock: Option<bool>,
    pub win_lock: Option<bool>,
    pub swap: Option<bool>,
}

/// The charge limit as chosen here. `on: false` charges to 100%.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChargeChoice {
    pub on: bool,
    pub start: u8,
    pub stop: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub(crate) version: u32,
    pub theme: Option<Theme>,
    /// 60 Hz on battery, the fastest rate on the charger.
    pub match_charger: bool,
    // The last values sent. The laptop cannot report them, so they are not shown as its state.
    pub power_mode: Option<PowerMode>,
    pub fan_mode: Option<FanMode>,
    /// The fan curve chosen here. Checked each time before it is sent.
    pub curve: Option<Curve>,
    pub light: Light,
    pub keys: KeyChoice,
    pub charge: Option<ChargeChoice>,
    /// Closing the window leaves the app in the tray.
    pub keep_in_tray: bool,
    /// "Start with Windows", once the user has chosen. See `wants_autostart`.
    pub autostart: Option<bool>,
    pub restore_after_sleep: bool,
    pub notify_mode: bool,
    pub notify_locks: bool,
    pub warn_heat: bool,
    /// The old Control Center is closed whenever it appears.
    pub old_app_off: bool,
    pub welcome_seen: bool,
    pub profiles: Vec<Profile>,
    /// Settings for the external mouse, to put into it later.
    pub mouse_profiles: Vec<MouseProfile>,
    pub rules: Rules,
    /// The power source the rules last saw.
    pub source: Option<Source>,
    /// The radios airplane mode turned off, to turn the same ones on again.
    pub radios_off: Vec<radios::Kind>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            theme: None,
            match_charger: false,
            power_mode: None,
            fan_mode: None,
            curve: None,
            light: Light::default(),
            keys: KeyChoice::default(),
            charge: None,
            keep_in_tray: true,
            autostart: None,
            restore_after_sleep: true,
            notify_mode: true,
            notify_locks: true,
            warn_heat: true,
            old_app_off: false,
            welcome_seen: false,
            profiles: Vec::new(),
            mouse_profiles: Vec::new(),
            rules: Rules::default(),
            source: None,
            radios_off: Vec::new(),
        }
    }
}

impl Config {
    /// Without a choice: on when the old app is off, because then only this app answers the Fn keys.
    pub fn wants_autostart(&self) -> bool {
        self.autostart.unwrap_or(self.old_app_off)
    }
}

/// A settings backup is small; anything bigger is not one.
const BACKUP_LIMIT: usize = 1_000_000;

/// Reads a backup made with Export. Anything unexpected refuses the whole file.
pub fn parse_backup(text: &str) -> Result<Config, String> {
    let refused = || "this is not a Control Center backup".to_owned();
    if text.len() > BACKUP_LIMIT {
        return Err(refused());
    }
    let value: serde_json::Value = serde_json::from_str(text).map_err(|_| refused())?;
    if value.get("version").and_then(serde_json::Value::as_u64) != Some(u64::from(VERSION)) {
        return Err(refused());
    }
    let config: Config = serde_json::from_value(value).map_err(|_| refused())?;
    if config.light.sleep_s.is_some_and(|s| (1..5).contains(&s)) {
        return Err(refused());
    }
    if config.charge.is_some_and(|c| c.on && (c.start >= c.stop || c.stop > 100)) {
        return Err(refused());
    }
    profiles::check(&config)?;
    mouse::check_profiles(&config.mouse_profiles)?;
    Ok(config)
}

/// What the settings file was like at the start.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Found {
    /// Read, or not there yet.
    Fine,
    /// It could not be read. The copy from the last good start is used.
    Copy,
    /// Neither could be read, so everything is as on the first day.
    Nothing,
}

pub struct Store {
    path: Option<PathBuf>,
    found: Found,
    value: Mutex<Config>,
}

impl Store {
    /// Where the settings and the log are.
    pub fn folder() -> Option<PathBuf> {
        Some(PathBuf::from(std::env::var_os("APPDATA")?).join("ControlCenter"))
    }

    /// Sample runs (`CC_MOCK=1`) have a file of their own, so nothing chosen there reaches the laptop.
    pub fn open(sample: bool) -> Self {
        let name = if sample { "config-sample.json" } else { "config.json" };
        Self::at(Self::folder().map(|f| f.join(name)))
    }

    /// Only reads, because a second copy of the app gets this far too. `settle` does the rest.
    pub(crate) fn at(path: Option<PathBuf>) -> Self {
        let read = |p: &Path| serde_json::from_slice::<Config>(&fs::read(p).ok()?).ok();
        let (found, value) = match path.as_deref() {
            Some(path) if path.is_file() => match (read(path), read(&good(path))) {
                (Some(value), _) => (Found::Fine, value),
                (None, Some(copy)) => (Found::Copy, copy),
                (None, None) => (Found::Nothing, Config::default()),
            },
            _ => (Found::Fine, Config::default()),
        };
        Self { path, found, value: Mutex::new(value) }
    }

    /// Keeps a copy of a file that could be read. One that could not is set aside as
    /// `config.broken.json`, and the settings in use take its place.
    pub fn settle(&self) -> Found {
        if let Some(path) = self.path.as_deref().filter(|p| p.is_file()) {
            if self.found == Found::Fine {
                let _ = fs::read(path).and_then(|bytes| replace(&good(path), &bytes));
            } else if fs::copy(path, path.with_extension("broken.json")).is_ok() {
                let _ = self.update(|_| ());
            }
        }
        self.found
    }

    pub fn get(&self) -> Config {
        self.value.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// After a failed save the change still holds until the app ends, because the laptop already has it.
    pub fn update(&self, change: impl FnOnce(&mut Config)) -> Result<(), String> {
        let mut config = self.value.lock().map_err(|_| "settings are locked")?;
        change(&mut config);
        let path = self.path.as_ref().ok_or("no folder for settings")?;
        let text = serde_json::to_vec_pretty(&*config).map_err(|e| e.to_string())?;
        path.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| replace(path, &text))
            .map_err(|e| format!("settings not saved: {e}"))
            .inspect_err(|text| log::line(text))
    }
}

/// The copy from the last good start.
fn good(path: &Path) -> PathBuf {
    path.with_extension("good.json")
}

/// Written next to the file first and forced to the disk, so that neither a crash nor a power cut
/// can leave half a file.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let draft = path.with_extension("tmp");
    let mut file = fs::File::create(&draft)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&draft, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_largest_mouse_profiles_fit_in_a_backup() {
        use crate::mouse::{
            macros::{Action, Step},
            memory,
            mock::SAMPLE,
        };
        let mut settings = memory::decode(SAMPLE);
        // As many steps as fit in the mouse: 3 long macros and a short one, each different.
        for (button, pairs) in [(3, 63), (4, 63), (5, 63), (6, 38)] {
            let press = |down| Step { key: 0xa0 + button as u8, down, wait_ms: 126 };
            let steps = [press(true), press(false)].repeat(pairs);
            settings.buttons[button] = Action::Macro { held: false, times: 255, steps };
        }
        let profile = |i| MouseProfile { name: format!("{i:0>24}"), settings: settings.clone() };
        let config = Config { mouse_profiles: (0..10).map(profile).collect(), ..Config::default() };
        let text = serde_json::to_string_pretty(&config).unwrap();
        println!("{} bytes", text.len());
        assert_eq!(parse_backup(&text), Ok(config));
    }

    #[test]
    fn starts_with_windows_when_nothing_else_answers_the_keys() {
        let wants = |autostart, old_app_off| {
            Config { autostart, old_app_off, ..Config::default() }.wants_autostart()
        };
        assert!(wants(None, true) && !wants(None, false));
        assert!(wants(Some(true), false) && !wants(Some(false), true));
    }

    #[test]
    fn only_a_real_backup_is_imported() {
        let good = serde_json::to_string(&Config::default()).unwrap();
        assert_eq!(parse_backup(&good), Ok(Config::default()));
        let big = format!("{good}{}", " ".repeat(BACKUP_LIMIT));
        let bad = [
            "{}",
            "[]",
            "not json",
            r#"{"version":2}"#,
            r#"{"version":1,"power_mode":"turbo"}"#,
            r#"{"version":1,"light":{"sleep_s":3}}"#,
            r#"{"version":1,"light":{"brightness":9}}"#,
            r#"{"version":1,"charge":{"on":true,"start":80,"stop":70}}"#,
            // Too slow when hot, in the curve itself and inside a profile.
            r#"{"version":1,"curve":{"cpu":[{"temp_c":60,"duty_pct":30},{"temp_c":80,"duty_pct":40}],"gpu":[{"temp_c":60,"duty_pct":58},{"temp_c":80,"duty_pct":66}]}}"#,
            r#"{"version":1,"profiles":[{"name":"A","curve":{"cpu":[{"temp_c":60,"duty_pct":50},{"temp_c":80,"duty_pct":66}],"gpu":[{"temp_c":60,"duty_pct":58},{"temp_c":80,"duty_pct":59}]}}]}"#,
            r#"{"version":1,"rules":{"charger":"Gone"}}"#,
            &big,
        ];
        for text in bad {
            assert!(parse_backup(text).is_err(), "{:.60}", text);
        }
    }

    #[test]
    fn saves_and_loads_and_falls_back_to_the_last_good_settings() {
        let folder = std::env::temp_dir().join(format!("cc-config-{}", std::process::id()));
        let path = folder.join("config.json");
        assert_eq!(Store::at(Some(path.clone())).get(), Config::default());

        Store::at(Some(path.clone())).update(|c| c.match_charger = true).unwrap();
        assert!(Store::at(Some(path.clone())).get().match_charger);

        // A file from before the keyboard light still loads.
        fs::write(&path, r#"{"version":1,"match_charger":true}"#).unwrap();
        let old = Store::at(Some(path.clone())).get();
        assert!(old.match_charger && old.light == Light::default());

        // Broken before there is a good copy.
        fs::write(&path, "not json").unwrap();
        let store = Store::at(Some(path.clone()));
        assert_eq!((store.get(), store.settle()), (Config::default(), Found::Nothing));
        assert_eq!(fs::read(folder.join("config.broken.json")).unwrap(), b"not json");

        // The next start can read it again, and keeps a copy.
        let store = Store::at(Some(path.clone()));
        store.update(|c| c.match_charger = true).unwrap();
        assert_eq!(Store::at(Some(path.clone())).settle(), Found::Fine);

        // Empty after a power cut, or from a newer version: the copy is used and saved.
        for broken in ["", r#"{"version":1,"theme":"sepia"}"#] {
            fs::write(&path, broken).unwrap();
            let store = Store::at(Some(path.clone()));
            assert!(store.get().match_charger);
            assert_eq!(store.settle(), Found::Copy);
            assert_eq!(fs::read(folder.join("config.broken.json")).unwrap(), broken.as_bytes());
            let again = Store::at(Some(path.clone()));
            assert!(again.get().match_charger && again.settle() == Found::Fine);
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
