//! The only file the UI talks to. Types are mirrored in `src/lib/ipc.ts`.

use crate::{
    live::{Latest, Live},
    os::system::{self, System},
};
use tauri::State;

#[tauri::command]
pub fn get_live(latest: State<'_, Latest>) -> Live {
    latest.0.lock().map(|live| live.clone()).unwrap_or_default()
}

/// Off the main thread: asking the drives can take a moment.
#[tauri::command(async)]
pub fn get_system() -> System {
    system::read()
}
