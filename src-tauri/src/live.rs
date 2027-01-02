//! Reads everything that changes, every 2 seconds, and sends it to the window.

use crate::{
    actions::{Event, Events},
    config::Zones,
    firmware::{
        Block, Error,
        commands::{FanMode, PowerMode, Query, Read},
        decode,
    },
    gpu,
    health::Health,
    heat,
    history::{History, Sample},
    ipc::{Control, Full, FullNow},
    os::{autostart, battery, camera, cpu, log, memory, old_app, process, radios},
    overlay::{Overlay, Values},
    panes::{self, Popup},
    tray::Tray,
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
/// In the tray with the small readings on the screen.
const OVERLAY_ROUNDS: u32 = 3;
/// After full speed could not be switched on.
const RESCUE_PAUSE: Duration = Duration::from_secs(60);
/// The charger has to be gone this many slow rounds: it often reports twice within seconds.
const UNPLUGGED: u32 = 2;
/// This many readings in a row, so that the line does not come and go.
const HELD_READS: u32 = 3;

#[derive(Clone, Default, Serialize)]
pub struct Live {
    profile_result: Option<crate::ipc::application::Report>,
    firmware: crate::firmware::queue::Health,
    /// Milliseconds since epoch, before any slow queries or UI delivery.
    sampled_at: u64,
    /// Absent for transport errors and empty payloads.
    fans: Option<decode::Readings>,
    fans_error: Option<String>,
    cpu: Option<cpu::CpuLoad>,
    gpu: Option<gpu::Gpu>,
    memory: Option<memory::Usage>,
    battery: Option<battery::Battery>,
    /// Until it is empty, or until charging stops. Empty until a few readings were made.
    battery_min: Option<u32>,
    charge_limit: Option<decode::ChargeLimit>,
    capabilities: Option<decode::Capabilities>,
    /// The NVIDIA GPU is being switched off or on, or Windows is asking about it.
    gpu_switching: bool,
    gpu_pending: Option<crate::gpu_switch::Pending>,
    old_app_running: bool,
    old_app_notice: Option<&'static str>,
    /// False on another laptop model: this app only watches it.
    known_laptop: bool,
    refresh_hz: Option<u32>,
    /// Only while a profile has it.
    screen_pct: Option<u8>,
    /// The modes sent since the app started.
    power_mode: Option<PowerMode>,
    fan_mode: Option<FanMode>,
    /// What a light that follows something shows now.
    light_now: Option<Zones>,
    /// Both fans run at full speed for a while; `fan_mode` comes back afterwards.
    full: Option<FullNow>,
    /// Quiet holds the processor at about 15 W.
    cpu_held: bool,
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

struct Sensors {
    fans: Option<decode::Readings>,
    transport_error: Option<String>,
    sampled_at: u64,
    complete: bool,
}

impl Sensors {
    fn read(reply: Result<Block, Error>, rests: bool) -> Self {
        let transport_error = reply.as_ref().err().map(ToString::to_string);
        let fans = reply.ok().and_then(|block| {
            let mut fans = decode::sensors(&block);
            if rests {
                fans.gpu.temp_c = None;
            }
            // A header alone cannot establish that either fan stopped.
            let evidence =
                fans.hottest().is_some() || [2, 3, 4, 5, 16, 19].iter().any(|&i| block[i] != 0);
            evidence.then_some(fans)
        });
        let complete = fans
            .as_ref()
            .is_some_and(|f| f.cpu.temp_c.is_some() && (rests || f.gpu.temp_c.is_some()));
        Self { fans, transport_error, complete, sampled_at: crate::history::now() }
    }

    fn hottest(&self) -> Option<u32> {
        self.fans.as_ref().and_then(decode::Readings::hottest)
    }

    fn for_rescue(&self, on: bool) -> Option<u32> {
        if on && !self.complete { None } else { self.hottest() }
    }
}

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
        let mut utility = process::UtilityWatch::default();
        let mut blind = heat::Blind::default();
        let mut rescue = heat::Rescue::default();
        let mut last_read = Instant::now();
        let mut held = 0u32;
        let mut time_left = battery::TimeLeft::default();
        let mut unplugged = 0u32;
        let mut skipped = 0u32;
        let mut round = 0u32;
        let mut slow_due = true;
        // Slow values are due when the window is next looked at.
        let mut stale = true;
        loop {
            let started = Instant::now();
            let config = control.config.get();
            let overlay = config.overlay;
            app.state::<Tray>().look(&config, &control);
            // A curve of the user's own is always watched, whatever the setting says.
            let own_curve = control.sent().1 == Some(FanMode::Custom);
            let rescues = known_laptop && config.full_when_hot;
            if let Err(text) = log::failed("putting the fans back", control.end_full_when_due()) {
                panes::popup(&app, Popup::Failed { text });
            }
            let full = control.full();
            let warns = config.warn_heat || own_curve;
            let watch_heat = warns || rescues || full.is_some();
            // At full speed an own curve cannot be too slow.
            let own_curve = own_curve && full.is_none();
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
            let gpu_busy = control.gpu_busy.load(Ordering::Acquire);
            if gpu_busy {
                gpu.release();
                control.gpu_gate.released();
            }
            let slow = round.is_multiple_of(SLOW_ROUNDS);
            round = round.wrapping_add(1);
            slow_due |= slow;
            if slow {
                let status = utility.poll(known_laptop && config.old_app_off && !sample);
                live.old_app_running = status.running;
                live.old_app_notice = status.notice;
            }
            let old_app = live.old_app_running && !sample;
            control.glow.held.store(old_app, Ordering::Relaxed);
            if slow {
                note_health(&app);
                unplugged = if control.charge_once_is_over() { unplugged + 1 } else { 0 };
                if unplugged >= UNPLUGGED && known_laptop && !old_app {
                    // Tried again in the next slow round if it fails.
                    let back = control.charge_once(false);
                    if log::failed("putting the charging limit back", back).is_ok() {
                        log::line("the charging limit is back");
                    }
                    let _ = app.emit("config:changed", ());
                }
            }
            let mut read_fans = |rests| {
                let sample = Sensors::read(firmware.read(Read::Sensors), rests);
                // A pause longer than the slowest poll plus the queue timeout breaks a hold.
                if last_read.elapsed() > Duration::from_secs(15) {
                    heat.interrupt();
                    rescue.interrupt();
                }
                last_read = Instant::now();
                let hottest = sample.hottest();
                control.note_heat(hottest, sample.complete);
                control.glow.heat(hottest.map(|t| t as i32));
                if warns {
                    warn(&app, &mut heat, hottest);
                }
                if !old_app {
                    cool_down(&app, &mut rescue, rescues, &sample);
                }
                if blind.check(sample.complete, control.is_settled(), own_curve) {
                    say_blind(&app);
                }
                sample
            };
            let main = app.get_webview_window("main");
            let flyout = app.get_webview_window("flyout").is_some();
            let watched =
                flyout || main.as_ref().is_some_and(|w| !w.is_minimized().unwrap_or(false));
            if !watched {
                // Nobody is looking: let go of the NVIDIA driver and read almost nothing.
                let asks_gpu = overlay.asks_gpu() && !gpu_busy;
                if !asks_gpu {
                    gpu.release();
                }
                time_left = Default::default();
                stale = true;
                let pause = match watch_heat {
                    _ if overlay.on => OVERLAY_ROUNDS,
                    true => TRAY_ROUNDS,
                    false => CHART_ROUNDS,
                };
                // At once after it was switched on.
                let now = overlay.on && control.changed.swap(false, Ordering::Relaxed);
                if now || round.is_multiple_of(pause) {
                    let cpu = cpu.as_mut().and_then(cpu::Monitor::poll);
                    // Without the programs on it: nothing here asks about a running game.
                    let gpu = asks_gpu.then(|| gpu.poll(false));
                    let rests = gpu.as_ref().map_or_else(gpu::Gpu::is_resting, gpu::Gpu::rests);
                    let sensors = read_fans(rests);
                    if overlay.on {
                        let values =
                            Values::new(sensors.fans.as_ref(), cpu.as_ref(), gpu.as_ref(), rests);
                        app.state::<Overlay>().show(values);
                    }
                    remember(&app, sensors.sampled_at, sensors.fans.as_ref(), cpu, gpu.as_ref());
                }
                thread::sleep(INTERVAL);
                continue;
            }
            // Not every round, and fewer behind other windows, where nobody looks closely.
            let behind = !flyout && main.is_some_and(|w| !w.is_focused().unwrap_or(true));
            let every = if behind { BEHIND_ROUNDS } else { FRONT_ROUNDS };
            let changed = control.changed.swap(false, Ordering::Relaxed);
            // Every second while the page counts down.
            let counts = matches!(full, Some(Full::Until(_)));
            if skipped + 1 < every && !changed && !stale && !counts {
                skipped += 1;
                thread::sleep(INTERVAL);
                continue;
            }
            skipped = 0;
            live.cpu = cpu.as_mut().and_then(cpu::Monitor::poll);
            if stale {
                // The overlay may have read it without the programs on it.
                gpu.release();
            }
            live.gpu = Some(if gpu_busy { gpu::Gpu::Unknown } else { gpu.poll(true) });
            let resting = if gpu_busy {
                gpu::Gpu::is_resting()
            } else {
                live.gpu.as_ref().is_some_and(gpu::Gpu::rests)
            };
            let sample_now = read_fans(resting);
            let health = firmware.health();
            if live.firmware.generation != health.generation
                || live.firmware.connected != health.connected
            {
                live.capabilities = None;
                slow_due = true;
            }
            live.firmware = health;
            live.sampled_at = sample_now.sampled_at;
            live.fans = sample_now.fans;
            live.fans_error = sample_now.transport_error;
            if overlay.on {
                let (fans, cpu, gpu) = (live.fans.as_ref(), live.cpu.as_ref(), live.gpu.as_ref());
                app.state::<Overlay>().show(Values::new(fans, cpu, gpu, resting));
            }
            remember(
                &app,
                live.sampled_at,
                live.fans.as_ref(),
                live.cpu.clone(),
                live.gpu.as_ref(),
            );
            live.gpu_switching = control.gpu_busy.load(Ordering::Acquire);
            live.gpu_pending = control.gpu_gate.pending();
            live.profile_result = control.application.latest();
            live.memory = memory::usage();
            live.battery = battery::read();
            let stop = live.charge_limit.as_ref().filter(|l| l.on).map_or(100, |l| l.stop_pct);
            live.battery_min = time_left.check(live.battery.as_ref(), stop);
            live.refresh_hz = control.profile_rate();
            (live.power_mode, live.fan_mode) = control.sent();
            live.light_now = control.glow.shown();
            live.full = control.full_now();
            let slow = live.cpu.as_ref().is_some_and(cpu::CpuLoad::is_held_in_quiet);
            held = if slow && live.power_mode == Some(PowerMode::Quiet) { held + 1 } else { 0 };
            live.cpu_held = held >= HELD_READS;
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
                let shown = config.profiles.iter().any(|p| p.screen_pct.is_some());
                live.screen_pct = if shown { control.screen_pct() } else { None };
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

/// Once a day, also in the tray.
fn note_health(app: &AppHandle) {
    let health = app.state::<Health>();
    if !health.is_due() {
        return;
    }
    if let Some((full, design)) = battery::read().and_then(|b| b.full_mwh.zip(b.design_mwh)) {
        health.note(full, design);
    }
}

/// Keeps a reading for the charts.
fn remember(
    app: &AppHandle,
    sampled_at: u64,
    fans: Option<&decode::Readings>,
    cpu: Option<cpu::CpuLoad>,
    gpu: Option<&gpu::Gpu>,
) {
    let cpu_temp = fans.and_then(|f| f.cpu.temp_c);
    let gpu_temp = fans.and_then(|f| f.gpu.temp_c);
    app.state::<Tray>().temps(cpu_temp.map(Into::into), gpu_temp.map(Into::into));
    app.state::<History>().add_at(
        sampled_at,
        Sample {
            cpu_temp,
            gpu_temp,
            cpu_load: cpu.as_ref().map(|c| c.load_pct),
            gpu_load: gpu.and_then(gpu::Gpu::load_pct),
            cpu_watts: cpu.and_then(|c| c.power_w),
            gpu_watts: gpu.and_then(gpu::Gpu::power_w),
            cpu_fan: fans.map(|f| f.cpu.fan_rpm),
            gpu_fan: fans.map(|f| f.gpu.fan_rpm),
            ..Sample::default()
        },
    );
}

/// Without temperatures nobody can see if an own fan curve is enough, so the laptop takes over.
fn say_blind(app: &AppHandle) {
    let control = app.state::<Control>();
    log::line("a required temperature is unavailable");
    if !control.known {
        return;
    }
    // At full speed the fans stay as they are. `Blind` asks again once that is over.
    let popup = fallback(&control);
    control.mark_changed();
    let _ = app.emit("config:changed", ());
    panes::popup(app, popup);
}

fn fallback(control: &Control) -> Popup {
    match control.fallback_fans() {
        Ok(automatic) => Popup::NoTemps { automatic },
        Err(text) => Popup::Failed { text: format!("Missing temperature. Automatic fans: {text}") },
    }
}

/// Both fans at full speed from 95 °C, until the laptop is below 80 °C again.
fn cool_down(app: &AppHandle, rescue: &mut heat::Rescue, wanted: bool, sample: &Sensors) {
    let control = app.state::<Control>();
    let now = Instant::now();
    let on = control.full() == Some(Full::Hot);
    // Maximum was chosen: there is nothing to add.
    if !on && (!wanted || control.sent().1 == Some(FanMode::Maximum)) {
        rescue.ended();
        return;
    }
    let temp_c = sample.for_rescue(on);
    let turn = if wanted {
        rescue.check(temp_c, on, now)
    } else {
        // Switched off in the settings. A try that failed waits for the next one.
        (!rescue.rests(now)).then_some(heat::Turn::End)
    };
    let (result, popup) = match turn {
        None => return,
        Some(heat::Turn::Start) => {
            let temp_c = temp_c.unwrap_or_default();
            log::line(format!("too hot, both fans at full speed: {temp_c} °C"));
            (control.start_full(true), Some(Popup::FansFull { temp_c }))
        }
        Some(heat::Turn::End) => {
            log::line("cool again, the fans go back");
            let result = control.end_full();
            if result.is_ok() {
                rescue.ended();
            }
            (result, None)
        }
    };
    let popup = match result {
        Ok(()) => popup,
        Err(text) => {
            rescue.rest(RESCUE_PAUSE, now);
            log::line(&text);
            Some(Popup::Failed { text: format!("Fans: {text}") })
        }
    };
    if let Some(popup) = popup {
        panes::popup(app, popup);
    }
}

fn warn(app: &AppHandle, heat: &mut heat::Watch, temp: Option<u32>) {
    let Some(temp_c) = temp else {
        heat.interrupt();
        return;
    };
    if heat.check(temp_c, Instant::now()) {
        log::line(format!("hot: {temp_c} °C"));
        panes::popup(app, Popup::Hot { temp_c });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::{commands::Write, mock::Mock, queue::Queue};

    #[test]
    fn watched_and_tray_count_empty_replies_and_retry_after_rejection() {
        for interval in [FRONT_ROUNDS, TRAY_ROUNDS] {
            let mut blind = heat::Blind::default();
            let mock = Mock::default();
            mock.reject_auto_once.store(true, Ordering::Relaxed);
            let written = mock.written.clone();
            let path = crate::test_folder(&format!("blind-{interval}")).join("config.json");
            let control = Control::new(
                Queue::start(|| Ok(mock)),
                crate::config::Store::at(Some(path)),
                true,
                true,
            );
            control.fan_mode(FanMode::Custom).unwrap();
            let mut attempts = 0;
            for round in 1..=30 * interval {
                if !round.is_multiple_of(interval) {
                    continue;
                }
                let n = round / interval;
                let mut block = [0; 256];
                if n == 10 {
                    block[18] = 60;
                }
                let reply = if n <= 5 { Err(Error::Timeout) } else { Ok(block) };
                let sample = Sensors::read(reply, true);
                assert_eq!(sample.transport_error.is_some(), n <= 5);
                assert_eq!(sample.fans.is_some(), n == 10);
                if blind.check(sample.complete, n > 5, control.sent().1 == Some(FanMode::Custom)) {
                    attempts += 1;
                    let popup = fallback(&control);
                    match n {
                        15 => assert!(
                            matches!(popup, Popup::Failed {text} if text.contains("returned -1"))
                        ),
                        30 => assert!(matches!(popup, Popup::NoTemps { automatic: true })),
                        _ => panic!("unexpected fallback at {n}"),
                    }
                }
            }
            assert_eq!(attempts, 2);
            assert_eq!(control.sent().1, Some(FanMode::Automatic));
            assert_eq!(
                *written.lock().unwrap(),
                [Write::Fan(FanMode::Custom), Write::Fan(FanMode::Automatic)]
            );
        }
    }

    #[test]
    fn an_unknown_model_never_receives_fallback_writes() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let control = Control::new(
            Queue::watch_only(|| Ok(mock)),
            crate::config::Store::at(None),
            true,
            false,
        );
        assert!(matches!(fallback(&control), Popup::NoTemps { automatic: false }));
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn partial_heat_can_start_rescue_but_cannot_end_it() {
        let mut block = [0; 256];
        block[18] = 98;
        block[21] = 255;
        let sample = Sensors::read(Ok(block), false);
        let mut rescue = heat::Rescue::default();
        let start = Instant::now();
        assert_eq!(sample.hottest(), Some(98));
        assert!(!sample.complete);
        assert_eq!(rescue.check(sample.hottest(), false, start), None);
        assert_eq!(
            rescue.check(sample.hottest(), false, start + Duration::from_secs(5)),
            Some(heat::Turn::Start)
        );
        block[18] = 0;
        block[21] = 45;
        let partial = Sensors::read(Ok(block), false);
        assert_eq!(partial.hottest(), Some(45));
        for s in [6, 70] {
            assert_eq!(
                rescue.check(partial.for_rescue(true), true, start + Duration::from_secs(s)),
                None
            );
        }
        block[18] = 61;
        block[21] = 100;
        let asleep = Sensors::read(Ok(block), true);
        assert!(asleep.complete);
        assert_eq!(asleep.hottest(), Some(61));
        let fans = asleep.fans.unwrap();
        assert_eq!(fans.gpu.temp_c, None);
        assert_eq!(fans.cpu.fan_rpm, 0);
    }
}
