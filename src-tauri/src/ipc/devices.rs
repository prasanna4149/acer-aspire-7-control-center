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
};
use serde::Serialize;
use std::{path::PathBuf, sync::Mutex};
use tauri::State;

pub struct Desk {
    mouse: Link,
    /// Only in a sample run, where nothing in Windows or on USB changes.
    sample: Option<Mutex<Sample>>,
}

struct Sample {
    input: Input,
    mock: Mock,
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
            return Self { mouse, sample: None };
        }
        // Each sample run starts with the recorded mouse, so files of an earlier one do not fit.
        let folder = std::env::temp_dir().join("control-center-sample-mouse");
        let _ = std::fs::remove_dir_all(&folder);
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
        Self { mouse, sample: Some(Mutex::new(Sample { input, mock })) }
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
    control.config.update(|c| c.mouse_profiles = profiles)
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
