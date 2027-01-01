// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod firmware;
mod gpu;
mod ipc;
mod live;
mod os;

use firmware::{mock::Mock, queue::Queue, real::Real};

fn main() {
    // The elevated copy that only switches the GPU.
    let mut arguments = std::env::args().skip(1);
    if arguments.next().as_deref() == Some(os::nvidia_power::ARGUMENT) {
        match arguments.next().as_deref() {
            Some("on") => std::process::exit(os::nvidia_power::helper(true)),
            Some("off") => std::process::exit(os::nvidia_power::helper(false)),
            _ => std::process::exit(2),
        }
    }
    let sample = std::env::var_os("CC_MOCK").is_some();
    let firmware =
        if sample { Queue::start(|| Ok(Mock::default())) } else { Queue::start(Real::load) };
    let result = tauri::Builder::default()
        .manage(live::Latest::default())
        .manage(ipc::Control {
            firmware,
            config: config::Store::open(sample),
            sample,
            gpu_busy: Default::default(),
            limit_changed: Default::default(),
        })
        .invoke_handler(tauri::generate_handler![
            ipc::get_live,
            ipc::get_system,
            ipc::get_config,
            ipc::set_theme,
            ipc::set_power_mode,
            ipc::turn_gpu_on,
            ipc::set_fan_mode,
            ipc::get_fan_curve,
            ipc::set_refresh_rate,
            ipc::set_match_charger,
            ipc::set_colour,
            ipc::set_brightness,
            ipc::set_breathing,
            ipc::set_light_sleep,
            ipc::set_light_restore,
            ipc::set_charge_limit,
        ])
        .setup(|app| {
            live::start(app.handle().clone());
            ipc::restore_light(app.handle().clone());
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("Control Center could not start: {error}");
        std::process::exit(1);
    }
}
