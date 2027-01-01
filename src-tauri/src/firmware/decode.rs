//! Pure functions: bytes in, typed values out.
//! Byte positions: docs/hardware.

use super::Block;
use serde::Serialize;

const RPM_FACTOR: f64 = 2_156_220.0;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FanReading {
    pub temp_c: u8,
    pub fan_rpm: u32,
    pub duty_pct: u8,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Readings {
    pub cpu: FanReading,
    pub gpu: FanReading,
}

impl Readings {
    pub fn hottest(&self) -> u32 {
        u32::from(self.cpu.temp_c.max(self.gpu.temp_c))
    }
}

pub fn sensors(block: &Block) -> Readings {
    let fan = |speed: usize, duty: usize, temp: usize| FanReading {
        temp_c: block[temp],
        fan_rpm: rpm(u16::from_be_bytes([block[speed], block[speed + 1]])),
        duty_pct: percent(block[duty]),
    };
    Readings { cpu: fan(2, 16, 18), gpu: fan(4, 19, 21) }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct CurvePoint {
    pub temp_c: u8,
    pub duty_pct: u8,
}

/// Four points per fan, coolest first. See docs/hardware/sensors-and-fans.md.
#[derive(Debug, PartialEq, Serialize)]
pub struct FanCurve {
    pub cpu: [CurvePoint; 4],
    pub gpu: [CurvePoint; 4],
}

pub fn fan_curve(block: &Block) -> FanCurve {
    let points = |start: usize| {
        std::array::from_fn(|i| CurvePoint {
            temp_c: block[start + 2 * i],
            duty_pct: percent(block[start + 2 * i + 1]),
        })
    };
    FanCurve { cpu: points(16), gpu: points(24) }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Capabilities {
    /// The laptop can switch the NVIDIA GPU off (used by Power Saving).
    pub nvidia_off: bool,
    /// The laptop has a switch between hybrid and NVIDIA-only graphics.
    pub gpu_switch: bool,
    /// The keyboard light can breathe.
    pub breathing: bool,
}

pub fn capabilities(block: &Block) -> Capabilities {
    Capabilities {
        nvidia_off: block[19] & 0x40 != 0,
        gpu_switch: block[18] & 1 != 0,
        breathing: block[24] & 0x08 != 0,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ChargeLimit {
    /// False means the battery charges to 100%.
    pub on: bool,
    pub start_pct: u8,
    pub stop_pct: u8,
    /// The values the laptop allows.
    pub starts: Vec<u8>,
    pub stops: Vec<u8>,
}

/// See docs/hardware/battery-charging.md. `None` when the laptop has no charge limit.
pub fn charge_limit(block: &Block) -> Option<ChargeLimit> {
    let allowed =
        |from: usize| block[from..from + 16].iter().copied().filter(|&v| v != 0).collect();
    let limit = ChargeLimit {
        on: block[0] == 1,
        start_pct: block[1],
        stop_pct: block[2],
        starts: allowed(16),
        stops: allowed(32),
    };
    (!limit.starts.is_empty() && !limit.stops.is_empty()).then_some(limit)
}

/// The firmware reports the time per turn, so 0 means the fan is stopped.
/// The key lock bytes as read, kept so that a change sends the others back unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct KeyLocks {
    pub fn_lock: bool,
    pub win_lock: bool,
    pub swap: bool,
    #[serde(skip)]
    pub raw: [u8; 5],
}

/// `None` unless all three read 1 or 2, so that an unexpected reply is never written back.
pub fn key_locks(block: &Block) -> Option<KeyLocks> {
    let raw: [u8; 5] = block[..5].try_into().ok()?;
    let known = raw[..3].iter().all(|b| matches!(b, 1 | 2));
    // 1 is on for all three; for the Windows key 2 is locked.
    known.then_some(KeyLocks {
        fn_lock: raw[0] == 1,
        win_lock: raw[1] == 2,
        swap: raw[2] == 1,
        raw,
    })
}

fn rpm(raw: u16) -> u32 {
    if raw == 0 { 0 } else { (RPM_FACTOR / f64::from(raw)).round() as u32 }
}

fn percent(duty: u8) -> u8 {
    (f64::from(duty) / 255.0 * 100.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::{
        Firmware,
        commands::{Query, Read},
        mock::Mock,
    };

    #[test]
    fn decodes_a_recorded_reading() {
        let readings = sensors(&Mock::default().read(Read::Sensors).unwrap());
        assert_eq!(readings.cpu, FanReading { temp_c: 55, fan_rpm: 2102, duty_pct: 28 });
        assert_eq!(readings.gpu, FanReading { temp_c: 46, fan_rpm: 2059, duty_pct: 28 });
    }

    #[test]
    fn decodes_the_recorded_fan_curve() {
        let curve = fan_curve(&Mock::default().read(Read::FanCurve).unwrap());
        assert_eq!(
            curve.cpu.map(|p| (p.temp_c, p.duty_pct)),
            [(45, 28), (60, 50), (80, 66), (100, 100)]
        );
        assert_eq!(
            curve.gpu.map(|p| (p.temp_c, p.duty_pct)),
            [(45, 28), (60, 58), (80, 66), (99, 100)]
        );
    }

    #[test]
    fn stopped_fan_is_zero_rpm() {
        assert_eq!(sensors(&[0; 256]).cpu.fan_rpm, 0);
    }

    #[test]
    fn full_duty_is_one_hundred_percent() {
        assert_eq!(percent(255), 100);
    }

    #[test]
    fn decodes_key_locks_and_refuses_other_replies() {
        let mut block = [0; 256];
        block[..3].copy_from_slice(&[2, 1, 2]);
        let locks = key_locks(&block).unwrap();
        assert_eq!((locks.fn_lock, locks.win_lock, locks.swap), (false, false, false));
        assert!(key_locks(&[0; 256]).is_none());
    }

    #[test]
    fn decodes_recorded_capabilities_and_charge_limit() {
        let caps = capabilities(&Mock::default().query(Query::Capabilities).unwrap());
        assert_eq!(caps, Capabilities { nvidia_off: true, gpu_switch: false, breathing: true });
        let limit = charge_limit(&Mock::default().query(Query::ChargeLimit).unwrap()).unwrap();
        assert_eq!((limit.on, limit.start_pct, limit.stop_pct), (true, 70, 80));
        assert_eq!(limit.starts, [40, 50, 60, 70, 80, 95]);
        assert_eq!(limit.stops, [60, 70, 80, 90, 100]);
        assert_eq!(charge_limit(&[0; 256]), None);
    }
}
