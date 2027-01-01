//! The icon next to the clock: a click opens the flyout, a right click the menu.

use crate::panes;
use std::thread;
use tauri::{
    App,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

const OPEN: &str = "open";
const EXIT: &str = "exit";

pub fn create(app: &App) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, OPEN, "Open Control Center", true, None::<&str>)?;
    let exit = MenuItem::with_id(app, EXIT, "Exit", true, None::<&str>)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip("Control Center")
        .menu(&Menu::with_items(app, &[&open, &exit])?)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            OPEN => {
                let app = app.clone();
                // Not from this event: creating a window here locks up Windows.
                thread::spawn(move || panes::open_main(&app));
            }
            EXIT => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle().clone();
                thread::spawn(move || panes::toggle_flyout(&app));
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
