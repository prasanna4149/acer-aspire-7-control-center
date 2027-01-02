//! The commands for the small readings above other windows.

use crate::overlay::{self, Look};
use tauri::AppHandle;

/// Reading is allowed on every laptop, so this is too.
#[tauri::command(async)]
pub fn set_overlay(app: AppHandle, look: Look) -> Result<(), String> {
    overlay::set(&app, |now| *now = look)
}

#[tauri::command(async)]
pub fn toggle_overlay(app: AppHandle) -> Result<(), String> {
    overlay::toggle(&app)
}
