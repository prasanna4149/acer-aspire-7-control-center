//! Reads everything that changes, once a second, and sends it to the window.

use crate::{
    firmware::{
        commands::{Query, Read},
        decode,
        queue::Queue,
    },
    gpu,
    os::{battery, cpu, memory, process},
};
use serde::Serialize;
use std::{
    sync::Mutex,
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
    charge_stop_pct: Option<u8>,
    capabilities: Option<decode::Capabilities>,
    old_app_running: bool,
    /// True when the fan readings are recorded, not read from the laptop.
    sample: bool,
}

/// The newest reading, for a window that has just opened.
#[derive(Default)]
pub struct Latest(pub Mutex<Live>);

pub fn start(app: AppHandle, firmware: Queue, sample: bool) {
    thread::spawn(move || {
        let mut cpu = cpu::Monitor::new();
        let mut gpu = gpu::Monitor::new();
        let mut live = Live { sample, ..Default::default() };
        let mut skipped = 0u32;
        let mut round = 0u32;
        loop {
            let started = Instant::now();
            let Some(window) = app.get_webview_window("main") else { return };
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
            live.gpu = Some(gpu.poll());
            live.memory = memory::usage();
            live.battery = battery::read();
            if live.capabilities.is_none() {
                let reply = firmware.query(Query::Capabilities).ok();
                live.capabilities = reply.map(|block| decode::capabilities(&block));
            }
            if round.is_multiple_of(SLOW_ROUNDS) {
                let limit = firmware.query(Query::ChargeLimit).ok();
                live.charge_stop_pct = limit.and_then(|block| decode::charge_stop_pct(&block));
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
