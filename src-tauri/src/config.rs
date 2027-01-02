//! The app's own settings, in `%APPDATA%\ControlCenter\config.json`.

use crate::{
    curve::Curve,
    effects::Effect,
    firmware::commands::{Brightness, FanMode, PowerMode},
    ipc,
    layers::Past,
    mouse::{self, MouseProfile},
    news::News,
    os::{
        boost::{Before, Boost},
        log, radios,
    },
    overlay::Look,
    profiles::{self, Profile},
    shortcuts::{self, Shortcut},
    when::{self, Rule},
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

/// A colour the user gave a name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnColour {
    pub name: String,
    pub zones: Zones,
}

/// The keyboard light as last set. The laptop cannot report it, so each part is empty until chosen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Light {
    pub colour: Option<ColourName>,
    pub zones: Option<Zones>,
    /// The last own colours, kept while a ready-made one is shown.
    pub custom: Option<Zones>,
    pub own: Vec<OwnColour>,
    pub brightness: Option<Brightness>,
    pub breathing: Option<bool>,
    /// Instead of a still light. Never together with breathing.
    pub effect: Option<Effect>,
    /// Seconds until the light goes off; 0 keeps it on.
    pub sleep_s: Option<u16>,
    /// Send the light again when the app starts.
    pub restore: bool,
    /// What the owner saw in the zone check: the keyboard shows one colour only. Empty until checked.
    pub one_zone: Option<bool>,
}

impl Default for Light {
    fn default() -> Self {
        Self {
            colour: None,
            zones: None,
            custom: None,
            own: Vec::new(),
            brightness: None,
            breathing: None,
            effect: None,
            sleep_s: None,
            restore: true,
            one_zone: None,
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

impl ChargeChoice {
    /// The laptop's own steps are checked before it is sent.
    pub fn is_possible(&self) -> bool {
        !self.on || (self.start < self.stop && self.stop <= 100)
    }
}

/// The limit that waits while the battery charges to 100% once.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChargeOnce {
    pub start: u8,
    pub stop: u8,
    /// The charger was connected meanwhile, so unplugging it ends this.
    pub plugged: bool,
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
    pub charge_once: Option<ChargeOnce>,
    /// Closing the window leaves the app in the tray.
    pub keep_in_tray: bool,
    /// "Start with Windows", once the user has chosen. See `wants_autostart`.
    pub autostart: Option<bool>,
    pub restore_after_sleep: bool,
    pub notify_mode: bool,
    pub notify_locks: bool,
    pub warn_heat: bool,
    /// Both fans at full speed while the laptop is very hot.
    pub full_when_hot: bool,
    pub boost: Boost,
    /// To put the Windows power plans back when the app is removed.
    pub boost_before: Vec<Before>,
    /// This app has the fans at full speed for a while. Still set at a start, it ended too early to
    /// put them back.
    pub fans_full: bool,
    /// The old Control Center is closed whenever it appears.
    pub old_app_off: bool,
    /// Small readings above other windows.
    pub overlay: Look,
    pub welcome_seen: bool,
    pub profiles: Vec<Profile>,
    /// Settings for the external mouse, to put into it later.
    pub mouse_profiles: Vec<MouseProfile>,
    /// The first one that holds decides.
    #[serde(deserialize_with = "when::read")]
    pub rules: Vec<Rule>,
    /// What the rules last did. Empty until they have looked once.
    pub ruled: Option<Past>,
    /// The radios airplane mode turned off, to turn the same ones on again.
    pub radios_off: Vec<radios::Kind>,
    /// The user's own keyboard shortcuts.
    pub shortcuts: Vec<Shortcut>,
    /// The icon next to the clock shows the temperature.
    pub tray_temp: bool,
    /// "New version". Stays as it is when a backup is imported.
    pub news: News,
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
            charge_once: None,
            keep_in_tray: true,
            autostart: None,
            restore_after_sleep: true,
            notify_mode: true,
            notify_locks: true,
            warn_heat: true,
            full_when_hot: true,
            boost: Boost::default(),
            boost_before: Vec::new(),
            fans_full: false,
            old_app_off: false,
            overlay: Look::default(),
            welcome_seen: false,
            profiles: Vec::new(),
            mouse_profiles: Vec::new(),
            rules: Vec::new(),
            ruled: None,
            radios_off: Vec::new(),
            shortcuts: Vec::new(),
            tray_temp: false,
            news: News::default(),
        }
    }
}

impl Config {
    /// Without a choice: on when the old app is off, because then only this app answers the Fn keys.
    pub fn wants_autostart(&self) -> bool {
        self.autostart.unwrap_or(self.old_app_off)
    }
}

/// Keep the old source, so the new rule watcher can notice a change while the app was closed.
fn read_settings(bytes: &[u8]) -> Option<Config> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let mut config: Config = serde_json::from_value(value.clone()).ok()?;
    if config.version > VERSION {
        return None;
    }
    if value.get("rules").is_some_and(serde_json::Value::is_object)
        && value.get("ruled").is_none()
        && let Some(source) = value.get("source").and_then(serde_json::Value::as_str)
    {
        let is_source = |when: &when::When| {
            matches!(
                (source, when),
                ("charger", when::When::Charger)
                    | ("battery", when::When::Battery)
                    | ("low", when::When::Low { .. })
            )
        };
        if matches!(source, "charger" | "battery" | "low") {
            let winner = config.rules.iter().find(|r| is_source(&r.when)).map(|r| r.id);
            let mut past = Past::default();
            past.look(winner, |_| false);
            config.ruled = Some(past);
        }
    }
    Some(config)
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
    let mut config: Config = serde_json::from_value(value).map_err(|_| refused())?;
    if config.light.sleep_s.is_some_and(|s| (1..5).contains(&s)) {
        return Err(refused());
    }
    if config.charge.is_some_and(|c| !c.is_possible()) {
        return Err(refused());
    }
    ipc::light::check_own(&config.light.own)?;
    config.overlay.check()?;
    profiles::check(&config)?;
    mouse::check_profiles(&config.mouse_profiles)?;
    config.shortcuts = shortcuts::from_backup(config.shortcuts)?;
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
    pub(crate) fn profile_journal(&self) -> Option<PathBuf> {
        self.path.as_ref().map(|p| p.with_extension("profile.json"))
    }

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
        let read = |p: &Path| read_settings(&fs::read(p).ok()?);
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
    /// a new `config.broken*.json`, and the settings in use take its place.
    pub fn settle(&self) -> Found {
        if let Some(path) = self.path.as_deref().filter(|p| p.is_file()) {
            if self.found == Found::Fine {
                let _ = fs::read(path).and_then(|bytes| replace(&good(path), &bytes));
            } else if preserve_bad(path).is_ok() {
                let _ = self.update(|_| ());
            }
        }
        self.found
    }

    pub fn get(&self) -> Config {
        self.value.lock().map(|c| c.clone()).unwrap_or_default()
    }

    /// Asked many times a second while an effect runs.
    pub fn light(&self) -> Light {
        self.value.lock().map(|c| c.light.clone()).unwrap_or_default()
    }

    /// After a failed save the change still holds until the app ends, because the laptop already has it.
    pub fn update(&self, change: impl FnOnce(&mut Config)) -> Result<(), String> {
        let mut config = self.value.lock().map_err(|_| "settings are locked")?;
        change(&mut config);
        self.save(&config)
    }

    /// For changes that must not take effect unless they can be saved, such as importing a backup.
    pub fn update_saved(&self, change: impl FnOnce(&mut Config)) -> Result<(), String> {
        let mut config = self.value.lock().map_err(|_| "settings are locked")?;
        let mut next = config.clone();
        change(&mut next);
        self.save(&next)?;
        *config = next;
        Ok(())
    }

    fn save(&self, config: &Config) -> Result<(), String> {
        let path = self.path.as_ref().ok_or("no folder for settings")?;
        let text = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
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

/// Never overwrite an earlier damaged file: it may still contain the only copy of some settings.
fn preserve_bad(path: &Path) -> io::Result<()> {
    let mut source = fs::File::open(path)?;
    for number in 0..10_000 {
        let suffix =
            if number == 0 { "broken.json".to_owned() } else { format!("broken-{number}.json") };
        let target = path.with_extension(suffix);
        let mut copy = match fs::OpenOptions::new().write(true).create_new(true).open(target) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        io::copy(&mut source, &mut copy)?;
        return copy.sync_all();
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "too many broken settings copies"))
}

/// Written next to the file first and forced to the disk, so that neither a crash nor a power cut
/// can leave half a file.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    for number in 0..10_000 {
        let draft = path.with_extension(format!("tmp-{number}"));
        let mut file = match fs::OpenOptions::new().write(true).create_new(true).open(&draft) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };
        let result = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        let result = result.and_then(|()| fs::rename(&draft, path));
        if result.is_err() {
            // Only remove the draft created by this call.
            let _ = fs::remove_file(&draft);
        }
        return result;
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "too many settings drafts"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::when::When;

    #[test]
    fn saving_preserves_existing_drafts() {
        let folder = crate::test_folder("settings-drafts");
        let path = folder.join("config.json");
        let old = path.with_extension("tmp");
        let occupied = path.with_extension("tmp-0");
        fs::write(&old, b"old draft").unwrap();
        fs::write(&occupied, b"another draft").unwrap();
        replace(&path, b"saved").unwrap();
        assert_eq!(fs::read(&old).unwrap(), b"old draft");
        assert_eq!(fs::read(&occupied).unwrap(), b"another draft");
        assert_eq!(fs::read(&path).unwrap(), b"saved");
        replace(&path, b"saved again").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"saved again");
        assert_eq!(fs::read(&occupied).unwrap(), b"another draft");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_change_that_requires_a_save_does_not_take_effect_if_saving_fails() {
        let store = Store::at(None);
        assert!(store.update_saved(|config| config.match_charger = true).is_err());
        assert!(!store.get().match_charger);
        let folder = crate::test_folder("saved-change");
        let path = folder.join("config.json");
        let store = Store::at(Some(path.clone()));
        store.update_saved(|config| config.match_charger = true).unwrap();
        assert!(store.get().match_charger);
        assert!(Store::at(Some(path)).get().match_charger);
        fs::remove_dir_all(folder).unwrap();
    }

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
            r#"{"version":1,"rules":{"chagrer":"Desk"}}"#,
            r#"{"version":1,"overlay":{"temp":false,"load":false,"watts":false,"fans":false}}"#,
            // Without Ctrl, Alt or Windows, and an address that starts a part of Windows.
            r#"{"version":1,"shortcuts":[{"keys":{"ctrl":false,"alt":false,"shift":false,"win":false,"key":65},"action":{"kind":"window"}}]}"#,
            r#"{"version":1,"shortcuts":[{"keys":{"ctrl":true,"alt":true,"shift":false,"win":false,"key":65},"action":{"kind":"open","target":"shell:startup"}}]}"#,
            r#"{"version":1,"rules":[{"id":1,"when":{"kind":"charger"},"profile":"Gone"}]}"#,
            r#"{"version":1,"profiles":[{"name":"A"}],"rules":[{"id":0,"when":{"kind":"charger"},"profile":"A"}]}"#,
            &big,
        ];
        for text in bad {
            assert!(parse_backup(text).is_err(), "{:.60}", text);
        }
    }

    #[test]
    fn a_backup_opens_nothing_by_itself() {
        let text = r#"{"version":1,"shortcuts":[
            {"keys":{"ctrl":true,"alt":true,"shift":false,"win":false,"key":65},"action":{"kind":"open","target":"C:\\a.exe"},"on":true},
            {"keys":{"ctrl":true,"alt":true,"shift":false,"win":false,"key":66},"action":{"kind":"mode","mode":"quiet"}}]}"#;
        let on = parse_backup(text).unwrap().shortcuts.iter().map(|s| s.on).collect::<Vec<_>>();
        assert_eq!(on, [false, true]);
    }

    #[test]
    fn a_backup_from_0_4_keeps_its_rules() {
        let old = r#"{"version":1,"profiles":[{"name":"A","power_mode":"quiet"},{"name":"B"}],
            "rules":{"charger":"A","battery":null,"low":"B","low_pct":35},"source":"battery"}"#;
        let config = parse_backup(old).unwrap();
        let rules: Vec<_> = config.rules.iter().map(|r| (&r.when, r.profile.as_str())).collect();
        assert_eq!(rules, [(&When::Low { pct: 35 }, "B"), (&When::Charger, "A")]);
        // And once more, as it is saved now.
        assert_eq!(parse_backup(&serde_json::to_string(&config).unwrap()), Ok(config));
    }

    #[test]
    fn old_settings_keep_the_source_for_the_first_rule_check() {
        use crate::when::{Facts, Step, Watch};
        use std::time::{Duration, Instant};
        let old = br#"{"version":1,"rules":{"charger":"A","battery":"B"},"source":"charger"}"#;
        let config = read_settings(old).unwrap();
        let past = config.ruled.unwrap();
        assert_eq!(past.winner, Some(1));
        let mut watch = Watch::new(config.rules.clone(), Some(past.winner));
        let now = Instant::now();
        let facts = Facts { plugged_in: false, level_pct: 80, ..Facts::default() };
        for second in 0..2 {
            assert_eq!(
                watch.step(&config.rules, &facts, now + Duration::from_secs(second)),
                Step::Same
            );
        }
        assert_eq!(
            watch.step(&config.rules, &facts, now + Duration::from_secs(2)),
            Step::Turn { from: Some(1), to: Some(2) }
        );
        let missing = br#"{"version":1,"rules":{"charger":"A"},"source":"battery"}"#;
        assert_eq!(read_settings(missing).unwrap().ruled.unwrap().winner, None);
    }

    #[test]
    fn saves_and_loads_and_falls_back_to_the_last_good_settings() {
        let folder = crate::test_folder("config");
        let path = folder.join("config.json");
        assert_eq!(Store::at(Some(path.clone())).get(), Config::default());

        Store::at(Some(path.clone())).update(|c| c.match_charger = true).unwrap();
        assert!(Store::at(Some(path.clone())).get().match_charger);

        // A file from before the keyboard light still loads.
        fs::write(&path, r#"{"version":1,"match_charger":true}"#).unwrap();
        let old = Store::at(Some(path.clone())).get();
        assert!(old.match_charger && old.light == Light::default());
        assert_eq!(old.overlay, Look::default());
        assert!(old.shortcuts.is_empty() && !old.tray_temp);
        assert!(old.full_when_hot && old.boost == Boost::default() && !old.fans_full);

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
        for (index, broken) in
            ["", r#"{"version":1,"theme":"sepia"}"#, r#"{"version":2}"#].into_iter().enumerate()
        {
            fs::write(&path, broken).unwrap();
            let store = Store::at(Some(path.clone()));
            assert!(store.get().match_charger);
            assert_eq!(store.settle(), Found::Copy);
            assert_eq!(
                fs::read(folder.join(format!("config.broken-{}.json", index + 1))).unwrap(),
                broken.as_bytes()
            );
            assert_eq!(fs::read(folder.join("config.broken.json")).unwrap(), b"not json");
            let again = Store::at(Some(path.clone()));
            assert!(again.get().match_charger && again.settle() == Found::Fine);
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
