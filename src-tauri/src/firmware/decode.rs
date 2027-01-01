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
}

pub fn capabilities(block: &Block) -> Capabilities {
    Capabilities { nvidia_off: block[19] & 0x40 != 0, gpu_switch: block[18] & 1 != 0 }
}

/// The percentage charging stops at, or `None` when the battery charges fully.
pub fn charge_stop_pct(block: &Block) -> Option<u8> {
    (block[0] == 1).then_some(block[2])
}

/// The firmware reports the time per turn, so 0 means the fan is stopped.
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
    fn decodes_recorded_capabilities_and_charge_limit() {
        let caps = capabilities(&Mock::default().query(Query::Capabilities).unwrap());
        assert_eq!(caps, Capabilities { nvidia_off: true, gpu_switch: false });
        assert_eq!(charge_stop_pct(&Mock::default().query(Query::ChargeLimit).unwrap()), Some(80));
        assert_eq!(charge_stop_pct(&[0; 256]), None);
    }
}
