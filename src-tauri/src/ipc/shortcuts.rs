//! The commands for the user's own keyboard shortcuts.

use super::{Control, tell};
use crate::{
    actions::{Event, Events},
    os::{hotkeys::Hotkeys, log},
    shortcuts::{self, Keys, Refusal, Shortcut},
};
use tauri::{AppHandle, Manager, State};

/// A sample run asks Windows for no keys.
pub fn start(app: &AppHandle) {
    let hotkeys = if app.state::<Control>().sample {
        Hotkeys::default()
    } else {
        let app = app.clone();
        Hotkeys::start(move |keys| app.state::<Events>().send(Event::Shortcut(keys)))
    };
    app.manage(hotkeys);
    take(app);
}

/// Asks Windows for the shortcuts as they are in the settings now.
pub fn take(app: &AppHandle) {
    let wanted = shortcuts::wanted(&app.state::<Control>().config.get().shortcuts);
    let taken = app.state::<Hotkeys>().set(wanted).len();
    if taken > 0 {
        log::line(format!("own shortcuts that others have: {taken}"));
    }
}

/// The ones that Windows or another program has. Asks for them again first.
#[tauri::command(async)]
pub fn get_taken_shortcuts(hotkeys: State<'_, Hotkeys>) -> Vec<Keys> {
    hotkeys.taken()
}

/// While new keys are recorded: the page would not get the ones that are in use.
/// Ends by itself after half a minute.
#[tauri::command(async)]
pub fn rest_shortcuts(hotkeys: State<'_, Hotkeys>, on: bool) -> Result<(), String> {
    hotkeys.rest(on).then_some(()).ok_or_else(|| "the shortcut thread did not answer".into())
}

/// Why these keys cannot be used, or nothing.
#[tauri::command(async)]
pub fn check_shortcut_keys(
    control: State<'_, Control>,
    hotkeys: State<'_, Hotkeys>,
    keys: Keys,
) -> Option<Refusal> {
    shortcuts::free_in(&control.config.get().shortcuts, keys)
        .or_else(|| (!hotkeys.is_free(keys)).then_some(Refusal::Taken))
}

/// Answers with the reason when it is not taken.
#[tauri::command(async)]
pub fn add_shortcut(
    app: AppHandle,
    control: State<'_, Control>,
    hotkeys: State<'_, Hotkeys>,
    shortcut: Shortcut,
) -> Result<Option<Refusal>, String> {
    let new = match shortcuts::usable(&control.config.get().shortcuts, shortcut) {
        Ok(new) if hotkeys.is_free(new.keys) => new,
        Ok(_) => return Ok(Some(Refusal::Taken)),
        Err(why) => return Ok(Some(why)),
    };
    change(&app, |list| list.push(new)).map(|()| None)
}

#[tauri::command(async)]
pub fn remove_shortcut(app: AppHandle, keys: Keys) -> Result<(), String> {
    change(&app, |list| list.retain(|s| s.keys != keys))
}

/// One from a backup that opens or types something is off until the user has looked at it.
#[tauri::command(async)]
pub fn switch_shortcut(app: AppHandle, keys: Keys, on: bool) -> Result<(), String> {
    change(&app, |list| {
        for shortcut in list.iter_mut().filter(|s| s.keys == keys) {
            shortcut.on = on;
        }
    })
}

/// Also taken from Windows when saving failed: the change holds until the app ends.
fn change(app: &AppHandle, work: impl FnOnce(&mut Vec<Shortcut>)) -> Result<(), String> {
    let result = app.state::<Control>().config.update(|c| work(&mut c.shortcuts));
    take(app);
    tell(app, result)
}
