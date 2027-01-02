// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod config;
mod curve;
mod firmware;
mod gpu;
mod heat;
mod history;
mod ipc;
mod live;
mod mouse;
mod os;
mod panes;
mod profiles;
mod rules;
mod tray;

use firmware::{mock::Mock, queue::Queue, real::Real};
use tauri::{Manager, RunEvent, WindowEvent};

fn main() {
    // The elevated copies, which each do one thing and end.
    let mut arguments = std::env::args().skip(1);
    let first = arguments.next();
    let helper: Option<fn(bool) -> i32> = match first.as_deref() {
        Some(os::nvidia_power::ARGUMENT) => Some(os::nvidia_power::helper),
        Some(os::gpu_task::ARGUMENT) => Some(os::gpu_task::helper),
        // "off" blocks the old app, so the helper gets "blocked".
        Some(os::old_app::ARGUMENT) => Some(|on| os::old_app::helper(!on)),
        _ => None,
    };
    if let Some(helper) = helper {
        match arguments.next().as_deref() {
            Some("on") => std::process::exit(helper(true)),
            Some("off") => std::process::exit(helper(false)),
            _ => std::process::exit(2),
        }
    }
    let crashed = first.as_deref() == Some(os::restart::ARGUMENT);
    let in_tray = crashed || first.as_deref() == Some(os::autostart::ARGUMENT);
    let sample = std::env::var_os("CC_MOCK");
    // `CC_MOCK=other` shows the app as on another laptop.
    let known = sample.as_ref().map_or_else(os::system::is_this_laptop, |kind| kind != "other");
    let sample = sample.is_some();
    let firmware = match (sample, known) {
        (true, true) => Queue::start(|| Ok(Mock::default())),
        (true, false) => Queue::watch_only(|| Ok(Mock::default())),
        (false, true) => Queue::start(Real::load),
        (false, false) => Queue::watch_only(Real::load),
    };
    let (events, inbox) = actions::channel_pair();
    let app = tauri::Builder::default()
        // First, so that a second copy stops before it does anything.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let app = app.clone();
            std::thread::spawn(move || panes::open_main(&app));
        }))
        .manage(live::Latest::default())
        .manage(history::History::default())
        .manage(panes::Popups::default())
        .manage(events)
        .manage(actions::Modes::default())
        .manage(ipc::Control::new(firmware, config::Store::open(sample), sample, known))
        .manage(ipc::devices::Desk::new(sample))
        .invoke_handler(tauri::generate_handler![
            ipc::get_live,
            ipc::get_history,
            ipc::get_system,
            ipc::get_config,
            ipc::get_popup,
            ipc::set_theme,
            ipc::set_power_mode,
            ipc::turn_gpu_on,
            ipc::set_fan_mode,
            ipc::set_fan_curve,
            ipc::get_fan_curve,
            ipc::set_refresh_rate,
            ipc::set_match_charger,
            ipc::save_profile,
            ipc::update_profile,
            ipc::rename_profile,
            ipc::delete_profile,
            ipc::apply_profile,
            ipc::set_rules,
            ipc::set_colour,
            ipc::set_brightness,
            ipc::set_breathing,
            ipc::set_light_sleep,
            ipc::set_light_restore,
            ipc::set_charge_limit,
            ipc::set_key_lock,
            ipc::set_touchpad,
            ipc::set_camera,
            ipc::set_airplane,
            ipc::set_option,
            ipc::set_autostart,
            ipc::set_old_app,
            ipc::export_settings,
            ipc::import_settings,
            ipc::open_logs,
            ipc::show_main,
            ipc::devices::get_plugged,
            ipc::devices::read_mouse,
            ipc::devices::back_up_mouse,
            ipc::devices::save_mouse,
            ipc::devices::undo_mouse,
            ipc::devices::restore_mouse,
            ipc::devices::preview_mouse_light,
            ipc::devices::set_mouse_profiles,
            ipc::devices::get_input,
            ipc::devices::set_input,
            ipc::devices::sample_cable,
            ipc::sample_key,
            ipc::sample_power,
        ])
        .setup(move |app| {
            let handle = app.handle().clone();
            // Here, because a second copy of the app ends before this.
            if let (false, Some(folder)) = (sample, config::Store::folder()) {
                os::log::start(&folder);
                os::log::catch_panics();
            }
            os::log::line(format!(
                "started: version {}, {}{}",
                env!("CARGO_PKG_VERSION"),
                if known { "this laptop" } else { "another laptop, only watching" },
                match (crashed, in_tray) {
                    (true, _) => ", again after a crash",
                    (_, true) => ", in the tray",
                    _ => "",
                },
            ));
            if !sample {
                let _ =
                    os::log::failed("asking for a start after a crash", os::restart::register());
            }
            tray::create(app)?;
            match handle.state::<ipc::Control>().config.settle() {
                config::Found::Fine => {}
                found => {
                    os::log::line(format!("the settings could not be read, used: {found:?}"));
                    let restored = found == config::Found::Copy;
                    panes::popup(&handle, panes::Popup::Settings { restored });
                }
            }
            if crashed {
                panes::popup(&handle, panes::Popup::Restarted);
            }
            if let Err(text) = handle.state::<ipc::Control>().keep_autostart() {
                panes::popup(&handle, panes::Popup::Failed { text });
            }
            actions::start(handle.clone(), inbox);
            // A sample run does not watch the laptop.
            let keys_ok = sample || {
                let keys = handle.clone();
                let woke = handle.clone();
                os::resume::watch(move || {
                    os::log::line("woke up");
                    woke.state::<ipc::Control>().settling();
                    woke.state::<actions::Events>().send(actions::Event::Woke);
                });
                os::key_events::watch(move |code| {
                    keys.state::<actions::Events>().send(actions::Event::Key(code));
                })
            };
            if !keys_ok {
                os::log::line("the keys cannot be watched");
            }
            live::start(handle.clone(), keys_ok);
            rules::start(handle.clone());
            handle.state::<actions::Events>().send(actions::Event::Start);
            if !in_tray {
                panes::open_main(&handle);
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            let app = window.app_handle();
            match (window.label(), event) {
                ("flyout", WindowEvent::Focused(false)) => {
                    let app = app.clone();
                    std::thread::spawn(move || panes::close_left_flyout(&app));
                }
                ("main", WindowEvent::Destroyed) => {
                    if app.state::<ipc::Control>().config.get().keep_in_tray {
                        let app = app.clone();
                        std::thread::spawn(move || app.state::<ipc::devices::Desk>().leave());
                    } else {
                        app.exit(0);
                    }
                }
                _ => {}
            }
        })
        .build(tauri::generate_context!());
    match app {
        // Without a code the last window closed; the app stays in the tray. "Exit" has one.
        Ok(app) => app.run(|app, event| match event {
            RunEvent::ExitRequested { code: None, api, .. } => api.prevent_exit(),
            // Also waits for a save that is under way.
            RunEvent::Exit => {
                app.state::<ipc::devices::Desk>().leave();
                os::log::line("ended");
            }
            _ => {}
        }),
        Err(error) => {
            eprintln!("Control Center could not start: {error}");
            std::process::exit(1);
        }
    }
}
