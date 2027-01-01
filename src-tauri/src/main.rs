// No console window in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod firmware;
mod gpu;
mod ipc;
mod live;
mod os;

use firmware::{mock::Mock, queue::Queue, real::Real};

fn main() {
    let sample = std::env::var_os("CC_MOCK").is_some();
    let firmware = if sample { Queue::start(|| Ok(Mock)) } else { Queue::start(Real::load) };
    let result = tauri::Builder::default()
        .manage(live::Latest::default())
        .invoke_handler(tauri::generate_handler![ipc::get_live, ipc::get_system])
        .setup(move |app| {
            live::start(app.handle().clone(), firmware, sample);
            Ok(())
        })
        .run(tauri::generate_context!());
    if let Err(error) = result {
        eprintln!("Control Center could not start: {error}");
        std::process::exit(1);
    }
}
