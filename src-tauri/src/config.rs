//! The app's own settings, in `%APPDATA%\ControlCenter\config.json`.

use crate::firmware::commands::{Brightness, FanMode, PowerMode};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Mutex};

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

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    version: u32,
    pub theme: Option<Theme>,
    /// 60 Hz on battery, the fastest rate on the charger.
    pub match_charger: bool,
    // The last values sent. The laptop cannot report them, so they are not shown as its state.
    pub power_mode: Option<PowerMode>,
    pub fan_mode: Option<FanMode>,
    pub light: Light,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            theme: None,
            match_charger: false,
            power_mode: None,
            fan_mode: None,
            light: Light::default(),
        }
    }
}

pub struct Store {
    path: Option<PathBuf>,
    value: Mutex<Config>,
}

impl Store {
    /// Sample runs (`CC_MOCK=1`) have a file of their own, so nothing chosen there reaches the laptop.
    pub fn open(sample: bool) -> Self {
        let folder = std::env::var_os("APPDATA").map(PathBuf::from);
        let name = if sample { "config-sample.json" } else { "config.json" };
        Self::at(folder.map(|f| f.join("ControlCenter").join(name)))
    }

    /// A missing or broken file gives the defaults.
    pub(crate) fn at(path: Option<PathBuf>) -> Self {
        let saved = path.as_ref().and_then(|p| fs::read(p).ok());
        let value = saved.and_then(|bytes| serde_json::from_slice(&bytes).ok());
        Self { path, value: Mutex::new(value.unwrap_or_default()) }
    }

    pub fn get(&self) -> Config {
        self.value.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn update(&self, change: impl FnOnce(&mut Config)) -> Result<(), String> {
        let mut config = self.value.lock().map_err(|_| "settings are locked")?;
        change(&mut config);
        let path = self.path.as_ref().ok_or("no folder for settings")?;
        let text = serde_json::to_vec_pretty(&*config).map_err(|e| e.to_string())?;
        // Written next to the file first, so a crash cannot leave half a file.
        let draft = path.with_extension("tmp");
        path.parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&draft, text))
            .and_then(|()| fs::rename(&draft, path))
            .map_err(|e| format!("settings not saved: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_and_loads_and_falls_back_to_defaults() {
        let folder = std::env::temp_dir().join(format!("cc-config-{}", std::process::id()));
        let path = folder.join("config.json");
        assert_eq!(Store::at(Some(path.clone())).get(), Config::default());

        Store::at(Some(path.clone())).update(|c| c.match_charger = true).unwrap();
        assert!(Store::at(Some(path.clone())).get().match_charger);

        // A file from before the keyboard light still loads.
        fs::write(&path, r#"{"version":1,"match_charger":true}"#).unwrap();
        let old = Store::at(Some(path.clone())).get();
        assert!(old.match_charger && old.light == Light::default());

        fs::write(&path, "not json").unwrap();
        assert_eq!(Store::at(Some(path)).get(), Config::default());
        fs::remove_dir_all(folder).unwrap();
    }
}
