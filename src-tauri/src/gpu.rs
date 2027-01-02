//! NVIDIA readings. Asking the driver keeps the GPU awake, so its power state is checked first,
//! and an idle GPU is left alone for a while so that it can fall asleep.

use crate::os::{devices, nvidia_power};
use nvml_wrapper::{
    Nvml,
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

    pub fn load_pct(&self) -> Option<u32> {
        if let Self::Awake(now) = self { Some(now.load_pct) } else { None }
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

    pub fn poll(&mut self) -> Gpu {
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
            self.last = self.read().map_or(Gpu::Unknown, Gpu::Awake);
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

    fn read(&mut self) -> Result<Readings, NvmlError> {
        let nvml = match self.nvml.take() {
            Some(nvml) => nvml,
            None => Nvml::init()?,
        };
        let nvml = self.nvml.insert(nvml);
        let device = nvml.device_by_index(0)?;
        let memory = device.memory_info()?;
        Ok(Readings {
            temp_c: device.temperature(TemperatureSensor::Gpu)?,
            load_pct: device.utilization_rates()?.gpu,
            clock_mhz: device.clock_info(Clock::Graphics)?,
            power_w: device.power_usage()? as f32 / 1000.0,
            memory_used_mb: memory.used >> 20,
            memory_total_mb: memory.total >> 20,
        })
    }
}
