use serde::Serialize;
use windows::{
    Win32::System::{
        Performance::{
            PDH_FMT_COUNTERVALUE, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PdhAddEnglishCounterW,
            PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterValue, PdhOpenQueryW,
        },
        SystemInformation::{
            GetLogicalProcessorInformationEx, RelationProcessorCore,
            SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX,
        },
    },
    core::{HSTRING, w},
};

use super::{system::registry_text, u32_at};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CpuLoad {
    pub load_pct: u32,
    pub clock_mhz: u32,
    /// The whole chip. Empty where Windows does not measure it.
    pub power_w: Option<f32>,
}

impl CpuLoad {
    /// The laptop holds the processor at about 15 W in Quiet, measured with all threads busy: 1.35 to
    /// 1.97 GHz. The load counter falls to about 61% then, because it also counts the low clock.
    pub fn is_held_in_quiet(&self) -> bool {
        let watts = self.power_w.is_some_and(|w| (14.0..=16.5).contains(&w));
        watts && self.load_pct >= 50 && self.clock_mhz < 2200
    }
}

/// Windows performance counters. A value needs two samples, so the first read is empty.
pub struct Monitor {
    query: PDH_HQUERY,
    load: PDH_HCOUNTER,
    clock: PDH_HCOUNTER,
    power: Option<PDH_HCOUNTER>,
}

impl Monitor {
    pub fn new() -> Option<Self> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: the out pointers are valid, and the query is closed on drop.
        unsafe {
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let mut monitor = Self {
                query,
                load: PDH_HCOUNTER::default(),
                clock: PDH_HCOUNTER::default(),
                power: None,
            };
            let load = w!("\\Processor Information(_Total)\\% Processor Utility");
            let clock = w!("\\Processor Information(_Total)\\Actual Frequency");
            if PdhAddEnglishCounterW(query, load, 0, &mut monitor.load) != 0
                || PdhAddEnglishCounterW(query, clock, 0, &mut monitor.clock) != 0
            {
                return None;
            }
            let power = w!("\\Energy Meter(RAPL_Package0_PKG)\\Power");
            let mut counter = PDH_HCOUNTER::default();
            if PdhAddEnglishCounterW(query, power, 0, &mut counter) == 0 {
                monitor.power = Some(counter);
            }
            PdhCollectQueryData(query);
            Some(monitor)
        }
    }

    pub fn poll(&mut self) -> Option<CpuLoad> {
        // SAFETY: the query is open for as long as `self` lives.
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return None;
        }
        Some(CpuLoad {
            // The counter goes above 100 when the CPU runs faster than its base clock.
            load_pct: value(self.load)?.min(100.0).round() as u32,
            clock_mhz: value(self.clock)?.round() as u32,
            // In milliwatts. 0 means that nothing was measured.
            power_w: self.power.and_then(value).filter(|&mw| mw > 0.0).map(|mw| mw as f32 / 1000.0),
        })
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        // SAFETY: opened in `new` and closed only here.
        unsafe { PdhCloseQuery(self.query) };
    }
}

fn value(counter: PDH_HCOUNTER) -> Option<f64> {
    let mut out = PDH_FMT_COUNTERVALUE::default();
    // SAFETY: a double was asked for, so the double field of the union is the one filled in.
    unsafe {
        (PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut out) == 0)
            .then_some(out.Anonymous.doubleValue)
    }
}

#[derive(Serialize)]
pub struct Cpu {
    pub name: String,
    /// Fast cores first, then efficient ones. One entry when all cores are the same.
    cores: Vec<u32>,
    threads: usize,
}

pub fn info() -> Cpu {
    Cpu {
        name: registry_text(
            &HSTRING::from("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"),
            "ProcessorNameString",
        )
        .unwrap_or_default(),
        cores: cores_by_class(),
        threads: std::thread::available_parallelism().map_or(0, |n| n.get()),
    }
}

fn cores_by_class() -> Vec<u32> {
    let mut length = 0;
    let mut buffer;
    // SAFETY: the first call reports the size, the second fills a buffer of that size.
    unsafe {
        let _ = GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut length);
        // u64 keeps the alignment the structure needs.
        buffer = vec![0u64; (length as usize).div_ceil(8)];
        let start = buffer.as_mut_ptr().cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>();
        if GetLogicalProcessorInformationEx(RelationProcessorCore, Some(start), &mut length)
            .is_err()
        {
            return Vec::new();
        }
    }
    let bytes: Vec<u8> = buffer.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut classes = std::collections::BTreeMap::<u8, u32>::new();
    let mut at = 0;
    // Each record: relationship (4), size (4), flags (1), efficiency class (1).
    while at < length as usize {
        let (Some(size), Some(&class)) = (u32_at(&bytes, at + 4), bytes.get(at + 9)) else { break };
        if size == 0 {
            break;
        }
        *classes.entry(class).or_default() += 1;
        at += size as usize;
    }
    classes.into_values().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_when_quiet_holds_the_processor_back() {
        let held = |load_pct, clock_mhz, power_w| {
            CpuLoad { load_pct, clock_mhz, power_w }.is_held_in_quiet()
        };
        // Measured on 2 Jan 2027: after 20 s, at the start of the load, and with little to do.
        assert!(held(61, 1350, Some(15.0)) && held(80, 1970, Some(15.0)));
        assert!(!held(100, 2800, Some(29.0)));
        assert!(!held(8, 1400, Some(6.0)));
        // Light work can also use 15 W, but then the clock is high.
        assert!(!held(55, 2900, Some(15.0)) && !held(61, 1350, None));
    }
}
