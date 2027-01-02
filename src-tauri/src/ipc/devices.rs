//! The commands of the Devices page: the external mouse, and the mouse and keyboard settings of Windows.

use super::Control;
use crate::{
    mouse::{
        self, Light, MouseProfile, Settings, Stage,
        link::{Link, Status, Wire},
        mock::Mock,
        real::{self, Usb},
    },
    os::{
        pointer::{self, Input},
        process,
    },
    profiles::forget_gone_mice,
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};
use tauri::State;

/// The way to the mouse for profiles and rules. All go through the one `Link`.
pub struct Port {
    link: Arc<Link>,
    plugged_in: Box<dyn Fn() -> bool + Send + Sync>,
    /// The Devices page shows what was in the mouse before.
    changed: Box<dyn Fn() + Send + Sync>,
}

impl Port {
    /// Quick: only looks at the list of devices.
    pub fn is_plugged(&self) -> bool {
        (self.plugged_in)()
    }

    /// `None` without the mouse, or when it does not answer.
    pub fn read(&self) -> Option<Settings> {
        if !(self.plugged_in)() {
            return None;
        }
        self.link.read().ok().map(|status| status.settings)
    }

    /// Does nothing without the mouse, or when it has these settings already.
    pub fn put(&self, settings: &Settings) -> Result<(), String> {
        if !(self.plugged_in)() {
            return Ok(());
        }
        settings.check()?;
        // Does nothing when there is a backup already.
        self.link.back_up()?;
        let now = self.link.read()?.settings;
        if now == *settings {
            return Ok(());
        }
        let saved = self.link.save(settings, &now).map(drop);
        (self.changed)();
        saved
    }
}

pub struct Desk {
    mouse: Arc<Link>,
    /// Only in a sample run, where nothing in Windows or on USB changes.
    sample: Option<Mutex<Sample>>,
}

struct Sample {
    input: Input,
    mock: Mock,
}

fn sample_folder() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir()
        .join(format!("control-center-sample-mouse-{}-{nonce}-{sequence}", std::process::id()))
}

#[derive(Serialize)]
pub struct Plugged {
    mouse: bool,
    keyboard: bool,
    /// The mouse maker's program is running.
    other_program: bool,
}

impl Desk {
    pub fn new(sample: bool) -> Self {
        if !sample {
            let folder = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_default();
            let open = || Usb::open().map(|usb| Box::new(usb) as Box<dyn Wire>);
            let folder = folder.join("ControlCenter");
            let mouse = Link::new(Box::new(open), folder, process::mouse_app_is_running);
            return Self { mouse: Arc::new(mouse), sample: None };
        }
        // Each sample run starts with the recorded mouse, so files of an earlier one do not fit.
        let folder = sample_folder();
        let mock = Mock::default();
        let copy = mock.clone();
        let mouse = Link::new(Box::new(move || Ok(Box::new(copy.open()))), folder, || false);
        let input = Input {
            speed: 10,
            precision: false,
            scroll_lines: 3,
            double_click_ms: 500,
            swapped: false,
            repeat_delay: 1,
            repeat_rate: 31,
        };
        Self { mouse: Arc::new(mouse), sample: Some(Mutex::new(Sample { input, mock })) }
    }

    pub fn port(&self, changed: impl Fn() + Send + Sync + 'static) -> Port {
        let mock = self.sample(|s| s.mock.clone());
        let plugged_in = move || match &mock {
            Some(mock) => mock.plugged_in(),
            None => real::plugged_in().0,
        };
        let (link, plugged_in) = (self.mouse.clone(), Box::new(plugged_in));
        Port { link, plugged_in, changed: Box::new(changed) }
    }

    #[cfg(test)]
    pub fn plug_in(&self) {
        self.sample(|s| s.mock.pull_after(None));
    }

    #[cfg(test)]
    pub fn pull_cable(&self) {
        self.sample(|s| s.mock.pull_after(Some(0)));
    }

    /// Ends a light preview that the page did not end itself.
    pub fn leave(&self) {
        self.mouse.leave();
    }

    fn sample<T>(&self, work: impl FnOnce(&mut Sample) -> T) -> Option<T> {
        Some(work(&mut *self.sample.as_ref()?.lock().ok()?))
    }
}

/// Quick: only looks at the list of devices.
#[tauri::command(async)]
pub fn get_plugged(desk: State<'_, Desk>) -> Plugged {
    let (mouse, keyboard) =
        desk.sample(|s| (s.mock.plugged_in(), true)).unwrap_or_else(real::plugged_in);
    let other_program = desk.sample(|_| false).unwrap_or_else(process::mouse_app_is_running);
    Plugged { mouse, keyboard, other_program }
}

#[tauri::command(async)]
pub fn read_mouse(desk: State<'_, Desk>) -> Result<Status, String> {
    desk.mouse.read()
}

#[tauri::command(async)]
pub fn back_up_mouse(desk: State<'_, Desk>) -> Result<(), String> {
    desk.mouse.back_up()
}

#[tauri::command(async)]
pub fn save_mouse(
    desk: State<'_, Desk>,
    settings: Settings,
    shown: Settings,
) -> Result<Status, String> {
    desk.mouse.save(&settings, &shown)
}

#[tauri::command(async)]
pub fn undo_mouse(desk: State<'_, Desk>) -> Result<Status, String> {
    desk.mouse.undo()
}

#[tauri::command(async)]
pub fn restore_mouse(desk: State<'_, Desk>) -> Result<Status, String> {
    desk.mouse.restore()
}

/// Shows a light on the mouse without keeping it. Nothing goes back to the kept light.
#[tauri::command(async)]
pub fn preview_mouse_light(
    desk: State<'_, Desk>,
    light: Option<Light>,
    stages: [Stage; 6],
) -> Result<(), String> {
    match light {
        Some(light) => desk.mouse.preview(&light, &stages),
        None => desk.mouse.end_preview(),
    }
}

/// Only kept in the app: using one is a normal save to the mouse.
#[tauri::command(async)]
pub fn set_mouse_profiles(
    control: State<'_, Control>,
    profiles: Vec<MouseProfile>,
) -> Result<(), String> {
    mouse::check_profiles(&profiles)?;
    control.config.update(|c| {
        c.mouse_profiles = profiles;
        forget_gone_mice(c);
    })
}

#[tauri::command(async)]
pub fn get_input(desk: State<'_, Desk>) -> Result<Input, String> {
    desk.sample(|s| Ok(s.input)).unwrap_or_else(pointer::read)
}

#[tauri::command(async)]
pub fn set_input(desk: State<'_, Desk>, input: Input) -> Result<Input, String> {
    desk.sample(|s| {
        s.input = input;
        Ok(input)
    })
    .unwrap_or_else(|| pointer::set(input))
}

/// Only with `CC_MOCK=1`: pulls the cable of the pretend mouse, now or after some stored blocks, or plugs
/// it in again.
#[tauri::command]
pub fn sample_cable(desk: State<'_, Desk>, pulled_after: Option<usize>) {
    desk.sample(|s| s.mock.pull_after(pulled_after));
}

#[cfg(test)]
mod tests {
    #[test]
    fn sample_mouse_folders_are_distinct() {
        assert_ne!(super::sample_folder(), super::sample_folder());
    }
}
