//! "New version": one question a day to GitHub, only when switched on in Settings. The answer is not
//! trusted: three numbers are taken from it and nothing else. Nothing is ever downloaded or installed.

use crate::{
    ipc::Control,
    os::{
        https::{self, Failed},
        links::REPOSITORY,
        log,
    },
};
use serde::{Deserialize, Serialize};
use std::{
    fmt, thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter, Manager};

const DAY_S: u64 = 24 * 60 * 60;
/// Without a connection nothing was asked, so it is tried again sooner.
const AGAIN_S: u64 = 60 * 60;
/// Never together with the start of the app or of Windows.
const AFTER_START: Duration = Duration::from_secs(3 * 60);
const INTERVAL: Duration = Duration::from_secs(60);
/// An answer with long release notes is about 150 KB.
const LIMIT: usize = 1024 * 1024;

/// Compared number by number, so that 0.10 comes after 0.9.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Version(u16, u16, u16);

impl Version {
    /// Exactly `1.2.3`, as the release workflow makes them.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| {
            let plain = part.bytes().all(|b| b.is_ascii_digit())
                && !(part.len() > 1 && part.starts_with('0'));
            part.parse().ok().filter(|_| plain)
        });
        let version = Self(parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(version)
    }

    fn of_this_app() -> Option<Self> {
        Self::parse(env!("CARGO_PKG_VERSION"))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// Kept in the settings, so that a restart does not ask again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct News {
    pub on: bool,
    /// The last question, in seconds since 1970.
    pub asked: Option<u64>,
    pub newest: Option<Version>,
}

impl News {
    /// A time in the future means that the clock was wrong then or is now.
    fn is_due(&self, now: u64) -> bool {
        self.on && self.asked.is_none_or(|asked| asked > now || now - asked >= DAY_S)
    }

    /// The version to tell about.
    pub fn newer(&self) -> Option<Version> {
        self.newer_than(Version::of_this_app()?)
    }

    fn newer_than(&self, mine: Version) -> Option<Version> {
        self.newest.filter(|&newest| self.on && newest > mine)
    }
}

/// The version in GitHub's answer. It names no drafts and no pre-releases; both are refused here too.
fn read(answer: &[u8]) -> Result<Version, &'static str> {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
        draft: bool,
        prerelease: bool,
    }
    let release: Release = serde_json::from_slice(answer).map_err(|_| "not a release")?;
    if release.draft || release.prerelease {
        return Err("not a finished release");
    }
    release.tag_name.strip_prefix('v').and_then(Version::parse).ok_or("not a version number")
}

fn ask() -> Result<Vec<u8>, Failed> {
    let path = format!("/repos/{REPOSITORY}/releases/latest");
    https::get("api.github.com", &path, "application/vnd.github+json", LIMIT)
}

/// Asks if it is time to. True when there is something new to show.
fn check(control: &Control, now: u64, ask: impl FnOnce() -> Result<Vec<u8>, Failed>) -> bool {
    if !control.config.get().news.is_due(now) {
        return false;
    }
    // Written down first. If that is not possible the next start would ask again, so nothing is asked.
    if control.config.update(|c| c.news.asked = Some(now)).is_err() {
        return false;
    }
    let newest = match ask() {
        Ok(answer) => read(&answer).map_err(str::to_owned),
        Err(Failed::NotSent(why)) => {
            let again = now.saturating_sub(DAY_S - AGAIN_S);
            let _ = control.config.update(|c| c.news.asked = Some(again));
            Err(why)
        }
        Err(Failed::Answer(why)) => Err(why),
    };
    let Ok(newest) = log::failed("asking for a new version", newest) else { return false };
    log::line(format!("the newest version is {newest}"));
    control.config.update(|c| c.news.newest = Some(newest)).is_ok()
}

pub fn start(app: AppHandle) {
    if app.state::<Control>().sample {
        return;
    }
    thread::spawn(move || {
        thread::sleep(AFTER_START);
        loop {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
            if check(&app.state::<Control>(), now, ask) {
                let _ = app.emit("config:changed", ());
            }
            thread::sleep(INTERVAL);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::{Config, Store},
        firmware::{mock::Mock, queue::Queue},
    };

    /// Shortened from the form GitHub describes for "Get the latest release".
    const ANSWER: &str = r#"{"url":"https://api.github.com/repos/o/r/releases/1",
        "html_url":"https://example.com/bad","id":1,"tag_name":"v0.10.0","name":"Control Center 0.10.0",
        "draft":false,"prerelease":false,"assets":[{"name":"setup.exe"}],"body":"**New**"}"#;
    const DAY: u64 = 1_800_000_000;

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(version("0.10.0") > version("0.9.9"));
        assert!(version("1.0.0") > version("0.99.99"));
        assert!(version("0.4.10") > version("0.4.9"));
        assert_eq!(version("0.4.0").to_string(), "0.4.0");
        assert!(Version::of_this_app().is_some());
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.3-beta",
            "v1.2.3",
            "1.2.x",
            "1..3",
            "+1.2.3",
            "01.2.3",
            " 1.2.3",
            "1.2.70000",
        ] {
            assert_eq!(Version::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn only_a_finished_release_counts() {
        assert_eq!(read(ANSWER.as_bytes()), Ok(version("0.10.0")));
        for (from, to) in [
            (r#""draft":false"#, r#""draft":true"#),
            (r#""prerelease":false"#, r#""prerelease":true"#),
            (r#""draft":false,"#, ""),
            ("v0.10.0", "v0.10.0-rc1"),
            ("v0.10.0", "../../../evil"),
            (r#""v0.10.0""#, "10"),
        ] {
            assert!(read(ANSWER.replace(from, to).as_bytes()).is_err(), "{to}");
        }
        for bad in [&b""[..], b"[]", b"<html>", b"\xff\xfe", br#"{"message":"Not Found"}"#] {
            assert!(read(bad).is_err());
        }
    }

    #[test]
    fn nothing_is_asked_until_it_is_switched_on_and_then_once_a_day() {
        let folder = std::env::temp_dir().join(format!("cc-news-{}", std::process::id()));
        let path = folder.join("config.json");
        let open = || {
            let store = Store::at(Some(path.clone()));
            Control::new(Queue::start(|| Ok(Mock::default())), store, true, true)
        };
        let good = || Ok(ANSWER.as_bytes().to_vec());
        let never = || -> Result<Vec<u8>, Failed> { panic!("asked too early") };

        let control = open();
        assert!(!check(&control, DAY, never));
        control.config.update(|c| c.news.on = true).unwrap();
        assert!(check(&control, DAY, good));
        assert!(!check(&control, DAY + DAY_S - 1, never));
        // Also after a restart.
        let control = open();
        assert!(!check(&control, DAY + 60, never));
        assert_eq!(control.config.get().news.newest, Some(version("0.10.0")));

        // A bad answer costs the day, and what was known stays.
        let next = DAY + DAY_S;
        assert!(!check(&control, next, || Ok(b"<html>".to_vec())));
        assert!(!check(&control, next + AGAIN_S, never));
        assert_eq!(control.config.get().news.newest, Some(version("0.10.0")));

        // Without a connection an hour is enough.
        let next = next + DAY_S;
        assert!(!check(&control, next, || Err(Failed::NotSent("offline".into()))));
        assert!(!check(&control, next + AGAIN_S - 1, never));
        assert!(check(&control, next + AGAIN_S, good));
        // The clock was a year ahead.
        assert!(check(&control, DAY, good));
        std::fs::remove_dir_all(folder).unwrap();
        // It could not be written down.
        let control =
            Control::new(Queue::start(|| Ok(Mock::default())), Store::at(None), true, true);
        let _ = control.config.update(|c| c.news.on = true);
        assert!(!check(&control, DAY, never));
    }

    #[test]
    fn only_a_newer_version_is_told() {
        let news = |on| News { on, asked: Some(DAY), newest: Some(version("0.10.0")) };
        assert_eq!(news(true).newer_than(version("0.9.0")), Some(version("0.10.0")));
        assert_eq!(news(true).newer_than(version("0.10.0")), None);
        assert_eq!(news(true).newer_than(version("0.11.0")), None);
        assert_eq!(news(false).newer_than(version("0.9.0")), None);
        assert_eq!(News::default().newer(), None);
    }

    #[test]
    fn older_settings_have_it_off() {
        let old: Config = serde_json::from_str(r#"{"version":1}"#).unwrap();
        assert_eq!(old.news, News::default());
        assert!(!old.news.on);
        let broken = r#"{"version":1,"news":{"newest":"https://example.com"}}"#;
        assert!(serde_json::from_str::<Config>(broken).is_err());
    }
}
