//! NVIDIA readings. Asking the driver keeps the GPU awake, so its power state is checked first,
//! and an idle GPU is left alone for a while so that it can fall asleep.

use crate::os::{devices, gpu_choice, nvidia_power, process};
use nvml_wrapper::{
    Device, Nvml,
    bitmasks::device::ThrottleReasons,
    enum_wrappers::device::{Clock, TemperatureSensor},
    error::NvmlError,
};
use serde::Serialize;
use std::time::{Duration, Instant};

/// A little less than the 2 s between two looks of `live.rs`, so that none is missed.
const INTERVAL: Duration = Duration::from_millis(1500);
const IDLE_READS: u32 = 5;
const REST: Duration = Duration::from_secs(30);

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Gpu {
    Asleep,
    /// Switched off by Power Saving.
    Off,
    Awake(Readings),
    /// The driver gave no answer.
    Unknown,
}

impl Gpu {
    /// Without asking the driver, which would wake the GPU up.
    pub fn is_resting() -> bool {
        nvidia_power::is_off() || !devices::nvidia_is_awake()
    }

    /// As the last look found it.
    pub fn rests(&self) -> bool {
        matches!(self, Self::Asleep | Self::Off)
    }

    pub fn load_pct(&self) -> Option<u32> {
        if let Self::Awake(now) = self { Some(now.load_pct) } else { None }
    }

    pub fn power_w(&self) -> Option<f32> {
        if let Self::Awake(now) = self { Some(now.power_w) } else { None }
    }
}

/// Why the GPU runs slower than it could.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Slow {
    Heat,
    Power,
}

/// With little to do a low clock is no problem.
const BUSY_PCT: u32 = 50;

/// Heat first, because the user can do something about it. Other reasons say nothing useful.
fn why_slow(load_pct: u32, reasons: ThrottleReasons) -> Option<Slow> {
    const HEAT: ThrottleReasons =
        ThrottleReasons::SW_THERMAL_SLOWDOWN.union(ThrottleReasons::HW_THERMAL_SLOWDOWN);
    const POWER: ThrottleReasons =
        ThrottleReasons::SW_POWER_CAP.union(ThrottleReasons::HW_POWER_BRAKE_SLOWDOWN);
    if load_pct < BUSY_PCT {
        None
    } else if reasons.intersects(HEAT) {
        Some(Slow::Heat)
    } else {
        reasons.intersects(POWER).then_some(Slow::Power)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Readings {
    temp_c: u32,
    load_pct: u32,
    clock_mhz: u32,
    power_w: f32,
    memory_used_mb: u64,
    memory_total_mb: u64,
    slow: Option<Slow>,
    /// What runs on the GPU, and so keeps it awake.
    apps: Option<Vec<App>>,
}

/// A program on the GPU, once for all its processes.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct App {
    name: String,
    /// Empty when Windows does not tell it, or has no choice for this program.
    path: Option<String>,
    /// Windows gives it the Intel chip from its next start on.
    intel: bool,
}

/// No cached values and no driver connection for a sleeping GPU. Both NVML
/// process lists must succeed before an unattended switch can assume idle.
pub fn workload() -> crate::gpu_switch::Workload {
    use crate::gpu_switch::Workload;
    match devices::nvidia_awake_state() {
        Some(false) => return Workload::Idle,
        None => return Workload::Unknown,
        Some(true) => {}
    }
    let Ok(nvml) = Nvml::init() else { return Workload::Unknown };
    if !matches!(nvml.device_count(), Ok(1)) {
        return Workload::Unknown;
    }
    let Ok(device) = nvml.device_by_index(0) else { return Workload::Unknown };
    let graphics = device.running_graphics_processes();
    let compute = device.running_compute_processes();
    let unknown = graphics.is_err() || compute.is_err();
    let mut names = std::collections::BTreeSet::new();
    for p in graphics.into_iter().flatten().chain(compute.into_iter().flatten()) {
        let name = process::name_of(p.pid).unwrap_or_else(|| "Unknown program".into());
        names.insert(format!("{name} (PID {})", p.pid));
    }
    if names.is_empty() && !unknown {
        return Workload::Idle;
    }
    if names.is_empty() {
        return Workload::Unknown;
    }
    if unknown {
        names.insert("Other programs could not be checked".into());
    }
    Workload::Busy(names.into_iter().collect())
}

fn apps(device: &Device) -> Option<Vec<App>> {
    let graphics = device.running_graphics_processes().ok()?;
    let compute = device.running_compute_processes().ok()?;
    let mut apps: Vec<App> = Vec::new();
    for id in graphics.iter().chain(&compute).map(|p| p.pid) {
        let path = process::path_of(id);
        let file = path.as_deref().and_then(|p| p.rsplit('\\').next()).map(str::to_owned);
        // A program that has just ended has no name any more.
        let name = file.or_else(|| process::name_of(id)).unwrap_or_else(|| format!("PID {id}"));
        let path = path.filter(|p| gpu_choice::can_choose(p));
        if !apps.iter().any(|app| app.name == name && app.path == path) {
            let intel = path.as_deref().is_some_and(gpu_choice::is_intel);
            apps.push(App { name, path, intel });
        }
    }
    apps.sort_by_key(|app| app.name.to_lowercase());
    Some(apps)
}

pub struct Monitor {
    nvml: Option<Nvml>,
    last: Gpu,
    next_read: Instant,
    idle_reads: u32,
}

impl Monitor {
    pub fn new() -> Self {
        Self { nvml: None, last: Gpu::Unknown, next_read: Instant::now(), idle_reads: 0 }
    }

    /// `with_apps`: also which programs run on the GPU.
    pub fn poll(&mut self, with_apps: bool) -> Gpu {
        if nvidia_power::is_off() {
            self.release();
            self.last = Gpu::Off;
        } else if !devices::nvidia_is_awake() {
            // Dropping the connection lets the GPU stay asleep.
            self.nvml = None;
            self.idle_reads = 0;
            self.next_read = Instant::now();
            self.last = Gpu::Asleep;
        } else if Instant::now() >= self.next_read {
            self.last = self.read(with_apps).map_or(Gpu::Unknown, Gpu::Awake);
            self.next_read = Instant::now() + self.pause();
        }
        self.last.clone()
    }

    /// Closes the connection to the driver, which would stop the GPU being disabled.
    pub fn release(&mut self) {
        self.nvml = None;
        self.idle_reads = 0;
        self.next_read = Instant::now();
    }

    fn pause(&mut self) -> Duration {
        let idle = matches!(&self.last, Gpu::Awake(r) if r.load_pct == 0);
        self.idle_reads = if idle { self.idle_reads + 1 } else { 0 };
        if self.idle_reads < IDLE_READS {
            return INTERVAL;
        }
        self.idle_reads = 0;
        self.nvml = None;
        REST
    }

    fn read(&mut self, with_apps: bool) -> Result<Readings, NvmlError> {
        let nvml = match self.nvml.take() {
            Some(nvml) => nvml,
            None => Nvml::init()?,
        };
        let nvml = self.nvml.insert(nvml);
        let device = nvml.device_by_index(0)?;
        let memory = device.memory_info()?;
        let load_pct = device.utilization_rates()?.gpu;
        Ok(Readings {
            temp_c: device.temperature(TemperatureSensor::Gpu)?,
            load_pct,
            clock_mhz: device.clock_info(Clock::Graphics)?,
            power_w: device.power_usage()? as f32 / 1000.0,
            memory_used_mb: memory.used >> 20,
            memory_total_mb: memory.total >> 20,
            // Not every driver answers this. The other readings still count.
            apps: if with_apps { apps(&device) } else { None },
            slow: device.current_throttle_reasons().ok().and_then(|why| why_slow(load_pct, why)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_why_the_gpu_is_slow_only_under_load() {
        let (heat, power) = (ThrottleReasons::SW_THERMAL_SLOWDOWN, ThrottleReasons::SW_POWER_CAP);
        assert_eq!(why_slow(99, heat | power), Some(Slow::Heat));
        assert_eq!(why_slow(99, power), Some(Slow::Power));
        assert_eq!(why_slow(99, ThrottleReasons::empty()), None);
        assert_eq!(why_slow(99, ThrottleReasons::GPU_IDLE), None);
        assert_eq!(why_slow(10, heat), None);
    }
}
