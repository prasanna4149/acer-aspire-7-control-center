//! The three windows: main, the tray flyout and the popup. Each is made when needed and removed
//! afterwards, to keep memory low. Their settings are in `tauri.conf.json`.
//! Never call these from a window event or a plain command: creating a window there locks up Windows.

use crate::firmware::commands::{Brightness, FanMode, PowerMode};
use serde::Serialize;
use std::{
    sync::{Mutex, PoisonError},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, WebviewWindowBuilder};

const POPUP_SHOWN: Duration = Duration::from_millis(1500);
/// For one that nobody expects and that has more to read.
const WARNING_SHOWN: Duration = Duration::from_secs(6);
const POPUP_KEPT: Duration = Duration::from_secs(60);
/// A tray click that closed the flyout by taking its focus must not open it again.
const FLYOUT_CLICK: Duration = Duration::from_millis(400);
const FOCUS_SETTLES: Duration = Duration::from_millis(150);
/// Room left between a window and the edge of the screen.
const EDGE: i32 = 12;

/// What a popup says. The words are in the UI.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Popup {
    Mode {
        mode: PowerMode,
    },
    /// The mode key needs the NVIDIA GPU, which only the app can turn on.
    OpenApp,
    Light {
        level: Brightness,
    },
    Caps {
        on: bool,
    },
    Num {
        on: bool,
    },
    Touchpad {
        on: bool,
    },
    Camera {
        on: bool,
    },
    FnLock {
        on: bool,
    },
    Airplane {
        on: bool,
    },
    Scroll {
        on: bool,
    },
    Fan {
        mode: FanMode,
    },
    Charging {
        on: bool,
    },
    /// Both fans at full speed for a minute, or not any more.
    FullSpeed {
        on: bool,
    },
    Hot {
        temp_c: u32,
    },
    /// So hot that both fans run at full speed now.
    FansFull {
        temp_c: u32,
    },
    /// The temperatures cannot be read. `automatic`: an own fan curve was switched off for it.
    NoTemps {
        automatic: bool,
    },
    /// The settings could not be read. `restored`: the ones from the last good start are used.
    Settings {
        restored: bool,
    },
    /// Windows started the app again after a crash.
    Restarted,
    /// Power saving was put back after a start, but the NVIDIA GPU is on again.
    GpuOn,
    /// A rule applied this profile.
    Profile {
        name: String,
    },
    /// A rule ended, and the settings from before are back.
    Back,
    Failed {
        text: String,
    },
}

impl Popup {
    fn shown(&self) -> Duration {
        match self {
            Self::Hot { .. }
            | Self::FansFull { .. }
            | Self::NoTemps { .. }
            | Self::Settings { .. }
            | Self::Restarted
            | Self::GpuOn
            | Self::Failed { .. } => WARNING_SHOWN,
            _ => POPUP_SHOWN,
        }
    }
}

#[derive(Default)]
pub struct Popups {
    latest: Mutex<Option<Popup>>,
    /// Counts popups, so that only the newest one hides the window.
    count: Mutex<u64>,
    flyout_closed: Mutex<Option<Instant>>,
    /// Held while a popup is shown. Two threads making the window at once left one of them without
    /// it, and the other's popup stayed on the screen.
    showing: Mutex<()>,
}

impl Popups {
    pub fn latest(&self) -> Option<Popup> {
        self.latest.lock().ok().and_then(|p| p.clone())
    }

    pub fn flyout_closed(&self) {
        if let Ok(mut at) = self.flyout_closed.lock() {
            *at = Some(Instant::now());
        }
    }

    fn next(&self) -> u64 {
        self.count
            .lock()
            .map(|mut count| {
                *count += 1;
                *count
            })
            .unwrap_or_default()
    }

    fn is_newest(&self, number: u64) -> bool {
        self.count.lock().is_ok_and(|count| *count == number)
    }
}

/// The window with this label, made from its settings if it does not exist.
fn window(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    if let Some(window) = app.get_webview_window(label) {
        return Some(window);
    }
    let config = app.config().app.windows.iter().find(|w| w.label == label)?;
    WebviewWindowBuilder::from_config(app, config).ok()?.build().ok()
}

pub fn open_main(app: &AppHandle) {
    let Some(window) = window(app, "main") else { return };
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
}

/// Above the tray, at the bottom right of the screen.
pub fn toggle_flyout(app: &AppHandle) {
    if let Some(open) = app.get_webview_window("flyout") {
        let _ = open.destroy();
        return;
    }
    let just_closed = app
        .state::<Popups>()
        .flyout_closed
        .lock()
        .is_ok_and(|at| at.is_some_and(|at| at.elapsed() < FLYOUT_CLICK));
    if just_closed {
        return;
    }
    let Some(window) = window(app, "flyout") else { return };
    place(&window, |free, size| (free.0 - size.0 - EDGE, free.1 - size.1 - EDGE));
    let _ = window.show();
    let _ = window.set_focus();
}

/// Focus also leaves for a moment while it moves into the page, so this looks again first.
pub fn close_left_flyout(app: &AppHandle) {
    thread::sleep(FOCUS_SETTLES);
    let Some(window) = app.get_webview_window("flyout") else { return };
    if !window.is_focused().unwrap_or(false) {
        app.state::<Popups>().flyout_closed();
        let _ = window.destroy();
    }
}

/// `at` gets the free screen area's far corner and the window size, and answers with its place.
fn place(window: &WebviewWindow, at: impl Fn((i32, i32), (i32, i32)) -> (i32, i32)) {
    let (Ok(Some(screen)), Ok(size)) = (window.primary_monitor(), window.outer_size()) else {
        return;
    };
    let area = screen.work_area();
    let far = (area.position.x + area.size.width as i32, area.position.y + area.size.height as i32);
    let (x, y) = at(far, (size.width as i32, size.height as i32));
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

/// Shows a popup for a moment. It never takes the keyboard or the mouse.
pub fn popup(app: &AppHandle, popup: Popup) {
    let popups = app.state::<Popups>();
    let _one = popups.showing.lock().unwrap_or_else(PoisonError::into_inner);
    if let Ok(mut latest) = popups.latest.lock() {
        *latest = Some(popup.clone());
    }
    let number = popups.next();
    let shown = popup.shown();
    let Some(window) = window(app, "popup") else { return };
    // Bottom centre of the screen.
    place(&window, |far, size| {
        let left = window.primary_monitor().ok().flatten().map_or(0, |m| m.work_area().position.x);
        ((left + far.0 - size.0) / 2, far.1 - size.1 - 4 * EDGE)
    });
    let _ = window.set_ignore_cursor_events(true);
    let _ = window.show();
    // A window that was just made reads the text itself, with `get_popup`.
    let _ = app.emit_to("popup", "popup:show", popup);
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(shown);
        let newest = || app.state::<Popups>().is_newest(number);
        let find = || app.get_webview_window("popup");
        if let (true, Some(window)) = (newest(), find()) {
            let _ = window.hide();
        }
        thread::sleep(POPUP_KEPT);
        if let (true, Some(window)) = (newest(), find()) {
            let _ = window.destroy();
        }
    });
}
