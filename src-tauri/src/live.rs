//! Reads everything that changes, once a second, and sends it to the window.

use crate::{
    firmware::{
        commands::{Query, Read},
        decode,
    },
    gpu,
    ipc::Control,
    os::{battery, cpu, display, memory, process},
};
use serde::Serialize;
use std::{
    sync::{Mutex, atomic::Ordering},
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const INTERVAL: Duration = Duration::from_secs(1);
/// Things that rarely change are read every this many rounds.
const SLOW_ROUNDS: u32 = 10;
/// Behind other windows only every third round reads: one sensor read keeps a core busy for about 55 ms.
const BEHIND_ROUNDS: u32 = 3;

#[derive(Clone, Default, Serialize)]
pub struct Live {
    /// Temperatures and fans. `None` when the firmware gave no answer.
    fans: Option<decode::Readings>,
    fans_error: Option<String>,
    cpu: Option<cpu::CpuLoad>,
    gpu: Option<gpu::Gpu>,
    memory: Option<memory::Usage>,
    battery: Option<battery::Battery>,
    charge_limit: Option<decode::ChargeLimit>,
    capabilities: Option<decode::Capabilities>,
    old_app_running: bool,
    refresh_hz: Option<u32>,
    /// True when the fan readings are recorded, not read from the laptop.
    sample: bool,
}

/// The newest reading, for a window that has just opened.
#[derive(Default)]
pub struct Latest(pub Mutex<Live>);

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        let (firmware, sample) = (&control.firmware, control.sample);
        let mut plugged_in = None;
        let mut cpu = cpu::Monitor::new();
        let mut gpu = gpu::Monitor::new();
        let mut live = Live { sample, ..Default::default() };
        let mut skipped = 0u32;
        let mut round = 0u32;
        loop {
            let started = Instant::now();
            let Some(window) = app.get_webview_window("main") else { return };
            // The refresh rate follows the charger even when nobody is looking.
            let charger = battery::plugged_in();
            if charger != plugged_in && control.config.get().match_charger && !sample {
                // Shown by the refresh rate on the Modes page if it did not work.
                let _ = charger.map(display::match_charger);
            }
            plugged_in = charger;
            let gpu_busy = control.gpu_busy.load(Ordering::Relaxed);
            if gpu_busy {
                gpu.release();
            }
            // Nobody is looking, or not closely: skip the work.
            let minimized = window.is_minimized().unwrap_or(false);
            let behind = !window.is_focused().unwrap_or(true) && skipped + 1 < BEHIND_ROUNDS;
            if round > 0 && (minimized || behind) {
                skipped += 1;
                thread::sleep(INTERVAL);
                continue;
            }
            skipped = 0;
            let fans = firmware.read(Read::Sensors);
            live.fans_error = fans.as_ref().err().map(ToString::to_string);
            live.fans = fans.ok().map(|block| decode::sensors(&block));
            live.cpu = cpu.as_mut().and_then(cpu::Monitor::poll);
            live.gpu = Some(if gpu_busy { gpu::Gpu::Unknown } else { gpu.poll() });
            live.memory = memory::usage();
            live.battery = battery::read();
            live.refresh_hz = display::refresh_hz();
            if live.capabilities.is_none() {
                let reply = firmware.query(Query::Capabilities).ok();
                live.capabilities = reply.map(|block| decode::capabilities(&block));
            }
            // Read again at once after a change, so that an older reading does not undo the screen.
            let limit_changed = control.limit_changed.swap(false, Ordering::Relaxed);
            if limit_changed || round.is_multiple_of(SLOW_ROUNDS) {
                let limit = firmware.query(Query::ChargeLimit).ok();
                live.charge_limit = limit.and_then(|block| decode::charge_limit(&block));
            }
            if round.is_multiple_of(SLOW_ROUNDS) {
                live.old_app_running = process::old_app_is_running();
            }
            if let Ok(mut latest) = app.state::<Latest>().0.lock() {
                *latest = live.clone();
            }
            round = round.wrapping_add(1);
            // Fails only while the window is closing.
            let _ = app.emit("live:changed", &live);
            thread::sleep(INTERVAL.saturating_sub(started.elapsed()));
        }
    });
}
