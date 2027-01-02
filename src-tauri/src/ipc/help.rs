//! New versions, the problem report, and pages outside the app.

use super::Control;
use crate::{
    os::{links::Link, log, system},
    report,
};
use tauri::State;

/// The newer version GitHub told about, if there is one.
#[tauri::command]
pub fn get_new_version(control: State<'_, Control>) -> Option<String> {
    control.config.get().news.newer().map(|version| version.to_string())
}

#[tauri::command(async)]
pub fn open_link(link: Link) -> Result<(), String> {
    log::failed("opening a page", link.open())
}

/// The release page of that version. The app itself downloads nothing.
#[tauri::command(async)]
pub fn open_release(control: State<'_, Control>) -> Result<(), String> {
    let version = control.config.get().news.newer().ok_or("there is no newer version")?;
    log::failed("opening a page", Link::Release(version).open())
}

/// The text for a problem report. It is only shown; the user copies it.
#[tauri::command(async)]
pub fn get_report(control: State<'_, Control>) -> String {
    let config = control.config.get();
    let system = system::read();
    let facts = report::Facts {
        system: &system,
        build: system::windows_build(),
        known: control.known,
        config: &config,
        // A sample run writes none, and the real one is not about it.
        log: if control.sample { String::new() } else { report::read_log() },
    };
    report::write(&facts, &report::private_words(&config))
}
