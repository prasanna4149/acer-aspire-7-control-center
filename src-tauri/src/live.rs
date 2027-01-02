//! Reads everything that changes, every 2 seconds, and sends it to the window.

use crate::{
    actions::{Event, Events},
    firmware::{
        commands::{FanMode, Query, Read},
        decode,
    },
    gpu, heat,
    history::{History, Sample},
    ipc::Control,
    os::{autostart, battery, camera, cpu, display, log, memory, old_app, process, radios},
    panes::{self, Popup},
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
/// With a window in front every second round reads: one sensor read keeps a core busy for about 55 ms,
/// and each new reading draws the page again.
const FRONT_ROUNDS: u32 = 2;
/// Behind other windows, only every third.
const BEHIND_ROUNDS: u32 = 3;
/// In the tray, temperatures are read this often when a warning may be due, and otherwise only for
/// the charts.
const TRAY_ROUNDS: u32 = 5;
const CHART_ROUNDS: u32 = 10;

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
    /// The NVIDIA GPU is being switched off or on, or Windows is asking about it.
    gpu_switching: bool,
    old_app_running: bool,
    /// False on another laptop model: this app only watches it.
    known_laptop: bool,
    refresh_hz: Option<u32>,
    /// The modes sent since the app started.
    power_mode: Option<crate::firmware::commands::PowerMode>,
    fan_mode: Option<FanMode>,
    key_locks: Option<decode::KeyLocks>,
    touchpad: Option<bool>,
    camera: Option<bool>,
    airplane: Option<bool>,
    /// False when the keys cannot be watched or the vendor service does not report them.
    keys_ok: bool,
    old_app_blocked: bool,
    autostart: bool,
    /// True when the fan readings are recorded, not read from the laptop.
    sample: bool,
}

/// The newest reading, for a window that has just opened.
#[derive(Default)]
pub struct Latest(pub Mutex<Live>);

pub fn start(app: AppHandle, keys_ok: bool) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        let (firmware, sample) = (&control.firmware, control.sample);
        let mut plugged_in = battery::plugged_in();
        let mut cpu = cpu::Monitor::new();
        let mut gpu = gpu::Monitor::new();
        let mut heat = heat::Watch::default();
        let known_laptop = control.known;
        let mut live = Live { sample, keys_ok, known_laptop, ..Default::default() };
        let mut blind = heat::Blind::default();
        let mut skipped = 0u32;
        let mut round = 0u32;
        let mut slow_due = true;
        // Slow values are due when the window is next looked at.
        let mut stale = true;
        loop {
            let started = Instant::now();
            let config = control.config.get();
            // A curve of the user's own is always watched, whatever the setting says.
            let own_curve = control.sent().1 == Some(FanMode::Custom);
            let watch_heat = config.warn_heat || own_curve;
            // The refresh rate and the chosen settings follow the charger even without a window.
            let charger = battery::plugged_in();
            if charger != plugged_in {
                log::line(match charger {
                    Some(true) => "charger connected",
                    Some(false) => "on battery",
                    None => "charger unknown",
                });
                app.state::<Events>().send(Event::Charger);
                plugged_in = charger;
            }
            let gpu_busy = control.gpu_busy.load(Ordering::Relaxed);
            if gpu_busy {
                gpu.release();
            }
            let slow = round.is_multiple_of(SLOW_ROUNDS);
            round = round.wrapping_add(1);
            slow_due |= slow;
            if slow {
                live.old_app_running = process::old_app_is_running();
                if live.old_app_running && config.old_app_off && !sample {
                    process::close_old_app();
                }
            }
            let main = app.get_webview_window("main");
            let flyout = app.get_webview_window("flyout").is_some();
            let watched =
                flyout || main.as_ref().is_some_and(|w| !w.is_minimized().unwrap_or(false));
            let read_fans = || {
                let fans = firmware.read(Read::Sensors);
                (
                    fans.as_ref().err().map(ToString::to_string),
                    fans.ok().map(|b| decode::sensors(&b)),
                )
            };
            if !watched {
                // Nobody is looking: let go of the NVIDIA driver and read almost nothing.
                gpu.release();
                stale = true;
                let pause = if watch_heat { TRAY_ROUNDS } else { CHART_ROUNDS };
                if round.is_multiple_of(pause) {
                    let fans = read_fans().1;
                    if watch_heat {
                        warn(&app, &mut heat, fans.as_ref());
                    }
                    let cpu = cpu.as_mut().and_then(cpu::Monitor::poll);
                    remember(&app, fans.as_ref(), gpu::Gpu::is_resting(), cpu, None);
                    if blind.check(fans.is_some(), control.is_settled(), own_curve) {
                        say_blind(&app);
                    }
                }
                thread::sleep(INTERVAL);
                continue;
            }
            // Not every round, and fewer behind other windows, where nobody looks closely.
            let behind = !flyout && main.is_some_and(|w| !w.is_focused().unwrap_or(true));
            let every = if behind { BEHIND_ROUNDS } else { FRONT_ROUNDS };
            let changed = control.changed.swap(false, Ordering::Relaxed);
            if skipped + 1 < every && !changed && !stale {
                skipped += 1;
                thread::sleep(INTERVAL);
                continue;
            }
            skipped = 0;
            (live.fans_error, live.fans) = read_fans();
            if watch_heat {
                warn(&app, &mut heat, live.fans.as_ref());
            }
            if blind.check(live.fans.is_some(), control.is_settled(), own_curve) {
                say_blind(&app);
            }
            live.cpu = cpu.as_mut().and_then(cpu::Monitor::poll);
            live.gpu = Some(if gpu_busy { gpu::Gpu::Unknown } else { gpu.poll() });
            let resting = matches!(live.gpu, Some(gpu::Gpu::Asleep | gpu::Gpu::Off));
            let gpu_load = live.gpu.as_ref().and_then(gpu::Gpu::load_pct);
            remember(&app, live.fans.as_ref(), resting, live.cpu.clone(), gpu_load);
            live.gpu_switching = gpu_busy;
            live.memory = memory::usage();
            live.battery = battery::read();
            live.refresh_hz = display::refresh_hz();
            (live.power_mode, live.fan_mode) = control.sent();
            live.touchpad = control.touchpad();
            if live.capabilities.is_none() {
                let reply = firmware.query(Query::Capabilities).ok();
                live.capabilities = reply.map(|block| decode::capabilities(&block));
            }
            // Read again at once after a change, so that an older reading does not undo the screen.
            if changed || stale || slow_due {
                slow_due = false;
                let limit = firmware.query(Query::ChargeLimit).ok();
                live.charge_limit = limit.and_then(|block| decode::charge_limit(&block));
                live.key_locks = control.key_locks().ok();
                let switches = control.sample_switches();
                live.camera =
                    known_laptop.then(|| if sample { switches.camera } else { camera::is_on() });
                live.airplane = if sample { Some(switches.airplane) } else { radios::airplane() };
                live.autostart = !sample && autostart::is_on();
                live.old_app_blocked =
                    if sample { config.old_app_off } else { old_app::is_blocked() };
            }
            stale = false;
            if let Ok(mut latest) = app.state::<Latest>().0.lock() {
                *latest = live.clone();
            }
            // Fails only while a window is closing.
            let _ = app.emit("live:changed", &live);
            thread::sleep(INTERVAL.saturating_sub(started.elapsed()));
        }
    });
}

/// Keeps a reading for the charts.
fn remember(
    app: &AppHandle,
    fans: Option<&decode::Readings>,
    gpu_rests: bool,
    cpu: Option<cpu::CpuLoad>,
    gpu_load: Option<u32>,
) {
    app.state::<History>().add(Sample {
        cpu_temp: fans.map(|f| f.cpu.temp_c),
        gpu_temp: fans.filter(|_| !gpu_rests).map(|f| f.gpu.temp_c),
        cpu_load: cpu.map(|c| c.load_pct),
        gpu_load,
        ..Sample::default()
    });
}

/// Without temperatures nobody can see if an own fan curve is enough, so the laptop takes over.
fn say_blind(app: &AppHandle) {
    let control = app.state::<Control>();
    log::line("the temperatures cannot be read");
    if !control.known {
        return;
    }
    let popup = if control.sent().1 != Some(FanMode::Custom) {
        Popup::NoTemps { automatic: false }
    } else {
        match control.fan_mode(FanMode::Automatic) {
            Ok(()) => Popup::NoTemps { automatic: true },
            Err(text) => Popup::Failed { text: format!("No temperatures, and Automatic: {text}") },
        }
    };
    control.mark_changed();
    let _ = app.emit("config:changed", ());
    panes::popup(app, popup);
}

fn warn(app: &AppHandle, heat: &mut heat::Watch, fans: Option<&decode::Readings>) {
    let Some(temp_c) = fans.map(decode::Readings::hottest) else { return };
    if heat.check(temp_c, Instant::now()) {
        log::line(format!("hot: {temp_c} °C"));
        panes::popup(app, Popup::Hot { temp_c });
    }
}
