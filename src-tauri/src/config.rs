//! The app's own settings, in `%APPDATA%\ControlCenter\config.json`.

use crate::firmware::commands::{FanMode, PowerMode};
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
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            theme: None,
            match_charger: false,
            power_mode: None,
            fan_mode: None,
        }
    }
}

pub struct Store {
    path: Option<PathBuf>,
    value: Mutex<Config>,
}

impl Store {
    pub fn open() -> Self {
        let folder = std::env::var_os("APPDATA").map(PathBuf::from);
        Self::at(folder.map(|f| f.join("ControlCenter").join("config.json")))
    }

    /// A missing or broken file gives the defaults.
    fn at(path: Option<PathBuf>) -> Self {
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

        fs::write(&path, "not json").unwrap();
        assert_eq!(Store::at(Some(path)).get(), Config::default());
        fs::remove_dir_all(folder).unwrap();
    }
}
