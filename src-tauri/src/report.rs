//! "Problem report": facts about the laptop and the end of the log, as text to read first and then to
//! copy. The app sends it nowhere. Log entries are reduced to fixed summaries so old free text is
//! not included in a public report.

use crate::{
    config::{self, Config},
    os::{old_app, process, system::System},
};
use std::{fmt::Debug, fs, path::PathBuf};

const HIDDEN: &str = "<hidden>";
/// Fits in GitHub's field of 65,536 characters with room to spare.
const LINES: usize = 120;
/// A name this short is only hidden as a whole word, or "Al" would spoil every "also".
const SHORT_NAME: usize = 3;
/// A profile may be called "Quiet". The log's own words tell nobody anything.
const OWN_WORDS: [&str; 10] = [
    "quiet",
    "performance",
    "entertainment",
    "power",
    "saving",
    "automatic",
    "maximum",
    "custom",
    "battery",
    "charger",
];

/// Everything about one report. `log` is empty in a sample run.
pub struct Facts<'a> {
    pub system: &'a System,
    pub build: String,
    pub known: bool,
    pub config: &'a Config,
    pub log: String,
}

pub fn write(facts: &Facts, private: &[String]) -> String {
    let (system, config) = (facts.system, facts.config);
    let mut lines = vec![
        "Control Center problem report".into(),
        format!("App: {}", env!("CARGO_PKG_VERSION")),
        format!("Laptop: {} {}", system.maker, system.model),
        format!("Known model: {}", yes(facts.known)),
        format!("BIOS: {}", system.bios),
        format!("Windows: {} {}", system.windows, facts.build),
        format!("Processor: {}", system.cpu.name.trim()),
    ];
    lines.extend(
        system.graphics.iter().map(|g| format!("Graphics: {}, driver {}", g.name, g.driver)),
    );
    lines.push(format!("Old Control Center runs: {}", yes(process::old_app_is_running())));
    lines.push(format!("Old Control Center blocked: {}", yes(old_app::is_blocked())));
    lines.push(String::new());
    lines.extend(settings(config));
    lines.push(String::new());
    lines.push("Recent events (details omitted):".into());
    let log = tail(&facts.log);
    lines.extend(if log.is_empty() { vec!["(empty)".into()] } else { log });
    // A fence keeps the lines apart on GitHub, so nothing inside may end it.
    let lines = lines.into_iter().map(|line| clean(&line, private)).collect::<Vec<_>>();
    format!("```text\n{}\n```\n", lines.join("\n").replace('`', "'"))
}

/// The choices that change what the app does. Of what the user named, only how many there are.
fn settings(config: &Config) -> Vec<String> {
    let charge = match config.charge {
        Some(limit) if limit.on => format!("{} to {}%", limit.start, limit.stop),
        Some(_) => "off".into(),
        None => "not chosen".into(),
    };
    vec![
        format!("Power mode: {}", chosen(config.power_mode)),
        format!("Fan mode: {}", chosen(config.fan_mode)),
        format!("Full speed under way: {}", yes(config.fans_full)),
        format!("Full fans from 95 °C: {}", yes(config.full_when_hot)),
        format!("Warn above 90 °C: {}", yes(config.warn_heat)),
        format!(
            "Boost: Quiet {}, Power saving {}, Entertainment {}, Performance {}, off on battery {}",
            yes(config.boost.quiet),
            yes(config.boost.power_saving),
            yes(config.boost.entertainment),
            yes(config.boost.performance),
            yes(config.boost.off_on_battery)
        ),
        format!("Screen follows the charger: {}", yes(config.match_charger)),
        format!("Charge limit: {charge}, once to 100%: {}", yes(config.charge_once.is_some())),
        format!(
            "Light: {}, level {}",
            chosen(config.light.colour),
            chosen(config.light.brightness)
        ),
        format!("Restore settings: {}", yes(config.restore_after_sleep)),
        format!("Keep in tray: {}", yes(config.keep_in_tray)),
        format!("Start with Windows: {}", yes(config.wants_autostart())),
        format!("Old app off: {}", yes(config.old_app_off)),
        format!("Ask for new versions: {}", yes(config.news.on)),
        format!("Profiles: {}, rules: {}", config.profiles.len(), config.rules.len()),
        format!("Shortcuts: {}", config.shortcuts.len()),
        format!("Light effect: {}", chosen(config.light.effect)),
        format!("Readings over games: {}", yes(config.overlay.on)),
    ]
}

fn yes(on: bool) -> &'static str {
    if on { "yes" } else { "no" }
}

fn chosen(value: Option<impl Debug>) -> String {
    value.map_or("not chosen".into(), |value| format!("{value:?}"))
}

/// Only fixed summaries are copied: old logs may contain names that are no longer in the settings.
fn tail(log: &str) -> Vec<String> {
    let lines: Vec<_> = log.lines().filter(|line| !line.trim().is_empty()).collect();
    let from = lines.len().saturating_sub(LINES);
    lines[from..].iter().map(|line| event(line)).collect()
}

fn event(line: &str) -> String {
    let bytes = line.as_bytes();
    let stamp = bytes.get(..20).filter(|b| {
        b.iter().enumerate().all(|(i, ch)| match i {
            4 | 7 => *ch == b'-',
            10 | 19 => *ch == b' ',
            13 | 16 => *ch == b':',
            _ => ch.is_ascii_digit(),
        })
    });
    let text = if stamp.is_some() { &line[20..] } else { line };
    let summary = if text.starts_with("started:") {
        "App started"
    } else if text == "ended" {
        "App ended"
    } else if text.starts_with("crashed:") {
        "App crashed"
    } else if text == "woke up" {
        "Windows resumed"
    } else if text.starts_with("settings put back:") {
        "Settings restored"
    } else if text.starts_with("sent Power(") {
        "Power mode command sent"
    } else if text.starts_with("sent Fan(") || text.starts_with("sent FanCurve(") {
        "Fan command sent"
    } else if text.starts_with("sent ChargeLimit") {
        "Charging limit command sent"
    } else if text.starts_with("sent ") {
        "Firmware command sent"
    } else if text.contains("failed") || text.contains("cannot be read") {
        "An operation failed"
    } else if text.starts_with("rule for ") {
        "A rule changed settings"
    } else if text.starts_with("switching the NVIDIA GPU") || text.starts_with("the NVIDIA GPU is")
    {
        "GPU switch event"
    } else if text.starts_with("hot:") || text.starts_with("too hot,") {
        "Temperature warning"
    } else {
        "Other event"
    };
    stamp.map_or_else(
        || summary.to_owned(),
        |stamp| format!("{}{}", String::from_utf8_lossy(stamp), summary),
    )
}

/// This run's log, and the one before it in case this one has just begun.
pub fn read_log() -> String {
    let Some(folder) = config::Store::folder() else { return String::new() };
    let read = |name| fs::read(folder.join(name)).unwrap_or_default();
    String::from_utf8_lossy(&[read("app.old.log"), read("app.log")].concat()).into_owned()
}

/// What must not be in the text: names of the user, the computer and the home folder, and every name
/// the user gave something.
pub fn private_words(config: &Config) -> Vec<String> {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from);
    let home = home.and_then(|h| Some(h.file_name()?.to_string_lossy().into_owned()));
    let windows = ["USERNAME", "COMPUTERNAME", "USERDOMAIN"].map(|name| std::env::var(name).ok());
    words(config, windows.into_iter().flatten().chain(home))
}

fn words(config: &Config, others: impl IntoIterator<Item = String>) -> Vec<String> {
    let own = |name: &&String| !OWN_WORDS.contains(&name.trim().to_lowercase().as_str());
    let profiles = config.profiles.iter().map(|p| &p.name);
    let names = profiles
        .chain(config.mouse_profiles.iter().map(|p| &p.name))
        .chain(config.light.own.iter().map(|colour| &colour.name))
        .filter(own)
        .cloned();
    let shortcuts = config.shortcuts.iter().filter_map(|shortcut| match &shortcut.action {
        crate::shortcuts::Action::Open { target } => Some(target.clone()),
        crate::shortcuts::Action::Type { text } => Some(text.clone()),
        _ => None,
    });
    let programs = config.rules.iter().filter_map(|rule| match &rule.when {
        crate::when::When::Program { path } => Some(path.clone()),
        _ => None,
    });
    let mut words: Vec<_> = others
        .into_iter()
        .chain(names)
        .chain(shortcuts)
        .chain(programs)
        .map(|w| w.trim().to_owned())
        .collect();
    words.retain(|word| !word.is_empty());
    // The longest first: "Jo Doe" before "Jo".
    words.sort_by_key(|word| std::cmp::Reverse(word.chars().count()));
    words.dedup();
    words
}

/// One line without paths, private words, mail addresses and what looks like a serial number. It
/// rather takes out too much.
fn clean(line: &str, private: &[String]) -> String {
    let text = private.iter().fold(without_paths(line), |text, word| without_word(&text, word));
    without_numbers(&without_mail(&text))
}

/// A path may have spaces, so it ends only at a character that no file name can have.
fn without_paths(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let slash = |at: usize| matches!(chars.get(at), Some('\\' | '/'));
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let fresh = at == 0 || !chars[at - 1].is_alphanumeric();
        let drive = fresh
            && chars[at].is_ascii_alphabetic()
            && chars.get(at + 1) == Some(&':')
            && slash(at + 2);
        let network = chars[at] == '\\' && chars.get(at + 1) == Some(&'\\');
        if drive || network {
            out.push_str(HIDDEN);
            at += 2;
            while at < chars.len() && !matches!(chars[at], '"' | '<' | '>' | '|' | '?' | '*' | ':')
            {
                at += 1;
            }
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

/// In capitals or not.
fn without_word(text: &str, word: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let word: Vec<char> = word.chars().collect();
    let same = |a: &char, b: &char| a.to_lowercase().eq(b.to_lowercase());
    let inside =
        |at: Option<usize>| at.and_then(|at| chars.get(at)).is_some_and(|c| c.is_alphanumeric());
    let mut out = String::new();
    let mut at = 0;
    while at < chars.len() {
        let end = at + word.len();
        let here =
            chars.get(at..end).is_some_and(|part| part.iter().zip(&word).all(|(a, b)| same(a, b)));
        let whole = !inside(at.checked_sub(1)) && !inside(Some(end));
        if here && (whole || word.len() > SHORT_NAME) {
            out.push_str(HIDDEN);
            at = end;
        } else {
            out.push(chars[at]);
            at += 1;
        }
    }
    out
}

fn without_mail(text: &str) -> String {
    let hide = |word| if str::contains(word, '@') { HIDDEN } else { word };
    text.split(' ').map(hide).collect::<Vec<_>>().join(" ")
}

/// Long mixtures of letters and digits, and long numbers: serial numbers, device and user ids.
fn without_numbers(text: &str) -> String {
    let joins = |c: char| c.is_alphanumeric() || matches!(c, '-' | '_' | '&' | '#');
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let end = rest.find(|c| !joins(c)).unwrap_or(rest.len());
        let (run, after) = rest.split_at(end);
        out.push_str(if is_id(run) { HIDDEN } else { run });
        let next = after.find(joins).unwrap_or(after.len());
        out.push_str(&after[..next]);
        rest = &after[next..];
    }
    out
}

fn is_id(run: &str) -> bool {
    let digits = run.chars().filter(char::is_ascii_digit).count();
    let letters = run.chars().filter(|c| c.is_alphabetic()).count();
    // An error number of Windows, such as 0x80070005.
    let error = run.len() <= 10
        && run.strip_prefix("0x").is_some_and(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit()));
    !error && (digits >= 11 || (letters >= 1 && digits >= 2 && digits + letters >= 10))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{firmware::commands::PowerMode, mouse::MouseProfile, profiles::Profile};

    fn private() -> Vec<String> {
        ["Jo Doe", "DESKTOP-7Q2", "Al", "Straße"].map(str::to_owned).to_vec()
    }

    #[test]
    fn lines_the_app_writes_stay_as_they_are() {
        for line in [
            "2027-01-02 03:04:05 started: version 0.4.0, this laptop, in the tray",
            "2027-01-02 03:04:05 sent Power(PowerSaving)",
            "2027-01-02 03:04:05 sent KeyLocks([1, 1, 2, 0, 0])",
            "sent FanCurve(SafeCurve(Curve { cpu: [Point { temp_c: 60, duty_pct: 50 }] }))",
            "ChargeLimit { on: true, start: 70, stop: 80 } failed: command 121 returned -2147024891",
            "too hot, both fans at full speed: 95 °C",
            "asking for a new version failed: no connection (0x80072ee7)",
            "settings not saved: Access is denied. (os error 5)",
            r"crashed: panicked at src\ipc.rs:99:5: index out of bounds: the len is 3",
            "switching the NVIDIA GPU off",
            "the newest version is 0.10.0",
            "also, all is well at last",
        ] {
            assert_eq!(clean(line, &private()), line);
        }
    }

    #[test]
    fn paths_go_as_a_whole() {
        let cases = [
            (r"not saved: C:\Users\Jo Doe\AppData\a b.json", "not saved: <hidden>"),
            (r#"opening "D:\Games\My Game\x.exe" failed"#, r#"opening "<hidden>" failed"#),
            (r"panicked at C:\Users\x\.cargo\src\a.rs:12:5: no", "panicked at <hidden>:12:5: no"),
            (r"at c:/Users/x/a.rs:1", "at <hidden>:1"),
            (r"file:///C:/Users/x", "file:///<hidden>"),
            (r"from \\server\share\secret", "from <hidden>"),
            (r#"Os { path: "C:\\Users\\Jo Doe\\x" }"#, r#"Os { path: "<hidden>" }"#),
            ("see https://github.com/a", "see https://github.com/a"),
        ];
        for (line, wanted) in cases {
            assert_eq!(clean(line, &private()), wanted);
        }
        let long = clean(r"\\?\C:\Users\Secret\x", &[]);
        assert!(!long.contains("Secret") && !long.contains("Users"), "{long}");
    }

    #[test]
    fn names_go_in_any_case() {
        let cases = [
            ("for jo doe, and JO DOE's", "for <hidden>, and <hidden>'s"),
            (r"Users\Jo Doe\x", r"Users\<hidden>\x"),
            ("prefixJo Doesuffix", "prefix<hidden>suffix"),
            // A short one only as a whole word.
            ("Al also fell (al)", "<hidden> also fell (<hidden>)"),
            ("on desktop-7q2.", "on <hidden>."),
            ("STRAßE ist straße", "<hidden> ist <hidden>"),
            ("mail jo@example.com now", "mail <hidden> now"),
        ];
        for (line, wanted) in cases {
            assert_eq!(clean(line, &private()), wanted);
        }
    }

    #[test]
    fn serial_numbers_and_ids_go() {
        for secret in [
            "NHQSUSI00123400ABC7600",
            "12345678901",
            "S4EWNX0R123456",
            "1a2b3c4d5e",
            "S-1-5-21-1004336348-1177238915-682003330-1001",
            "5D052938-DA98-4B1B-A76C-774B04A1E887",
            "VEN_10DE&DEV_25AC&SUBSYS_17371025",
        ] {
            assert_eq!(clean(&format!("x ({secret}) y"), &[]), "x (<hidden>) y");
        }
        for fine in ["A715-79G", "1.14RA1", "32.0.15.7283", "2027-01-02", "0x80070005", "RTX 3050"]
        {
            assert_eq!(clean(fine, &[]), fine);
        }
    }

    #[test]
    fn the_log_uses_only_fixed_summaries() {
        let log = (0..500).map(|n| format!("line {n}\r\n\r\n")).collect::<String>();
        let lines = tail(&log);
        assert_eq!((lines.len(), lines[0].as_str()), (LINES, "Other event"));
        assert_eq!(lines.last().unwrap(), "Other event");
        let old = "2027-01-02 03:04:05 crashed: private message from a deleted profile";
        assert_eq!(tail(old), ["2027-01-02 03:04:05 App crashed"]);
        assert_eq!(
            event("2027-01-02 03:04:05 sent Power(Quiet)"),
            "2027-01-02 03:04:05 Power mode command sent"
        );
        assert!(!event("an old secret failed").contains("secret"));
        assert!(tail("").is_empty());
    }

    #[test]
    fn what_the_user_named_is_private() {
        let profile = |name: &str| Profile { name: name.into(), ..Default::default() };
        let config = Config {
            power_mode: Some(PowerMode::Quiet),
            profiles: vec![profile("Secret Work"), profile("Quiet")],
            ..Config::default()
        };
        let words = words(&config, ["Jo".into(), " ".into(), "Jo Doe".into()]);
        assert_eq!(words, ["Secret Work", "Jo Doe", "Jo"]);
        let text = settings(&config).join("\n");
        assert!(text.contains("Profiles: 2") && !text.contains("Secret"));
        assert!(text.contains("Power mode: Quiet") && text.contains("Fan mode: not chosen"));
    }

    #[test]
    fn colours_shortcut_text_and_programs_are_private_too() {
        use crate::{
            config::OwnColour,
            shortcuts::{Action, Keys, Shortcut},
            when::{Rule, When},
        };
        let mut config = Config::default();
        config.light.own.push(OwnColour { name: "Private colour".into(), zones: [[0; 3]; 3] });
        config.shortcuts.push(Shortcut {
            keys: Keys::default(),
            action: Action::Type { text: "Private words".into() },
            on: false,
        });
        config.rules.push(Rule {
            id: 1,
            when: When::Program { path: "SecretGame.exe".into() },
            profile: "A".into(),
        });
        let private = words(&config, []);
        let text = clean("Private colour Private words SecretGame.exe", &private);
        assert!(!text.contains("Private") && !text.contains("SecretGame"));
    }

    #[test]
    fn a_whole_report() {
        let system = crate::os::system::read();
        let config = Config { mouse_profiles: Vec::<MouseProfile>::new(), ..Config::default() };
        let log = "2027-01-02 03:04:05 Jo Doe ```\r\n".to_owned();
        let facts =
            Facts { system: &system, build: "26H2".into(), known: true, config: &config, log };
        let text = write(&facts, &private());
        assert!(text.starts_with("```text\nControl Center problem report\nApp: "));
        assert!(text.ends_with("2027-01-02 03:04:05 Other event\n```\n"), "{text}");
        for name in ["USERNAME", "COMPUTERNAME"] {
            let Ok(name) = std::env::var(name) else { continue };
            // A build machine may have a user called "user".
            if name.len() > 6 {
                assert!(!text.to_lowercase().contains(&name.to_lowercase()));
            }
        }
    }
}
