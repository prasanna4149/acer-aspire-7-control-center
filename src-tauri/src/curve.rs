//! The fan curve and its safety limits. `SafeCurve::new` is the only way to a curve that can be
//! sent, so an unsafe one cannot reach the laptop, whoever asks.
//! Limits: docs/engineering/testing-and-safety.md. Bytes: docs/hardware/sensors-and-fans.md.

use crate::firmware::{Block, decode::percent};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub temp_c: u8,
    pub duty_pct: u8,
}

/// The second and third point of each fan. The first and last are fixed, so they are not in here.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Curve {
    pub cpu: [Point; 2],
    pub gpu: [Point; 2],
}

const fn point(temp_c: u8, duty_pct: u8) -> Point {
    Point { temp_c, duty_pct }
}

/// The fans never stop, and always reach full speed.
const FIRST: Point = point(45, 28);
const LAST: Point = point(100, 100);
/// What the laptop goes back to by itself.
pub const DEFAULT: Curve =
    Curve { cpu: [point(60, 50), point(80, 66)], gpu: [point(60, 58), point(80, 66)] };

const TEMP_STEP: u8 = 5;
/// From here up the fans may not be slower than with the laptop's own curve. With 60% here
/// 3 minutes of load brought the GPU to 88 °C and the CPU to 87 °C (1 Jan 2027).
const HOT_C: u8 = 80;
const HOT_DUTY: f64 = 66.0;

/// The values of the third fan, which this laptop does not have, as the old app sends them.
const THIRD_POINTS: [u8; 4] = [0, 3, 0, 5];
const THIRD_SLOPES: [u8; 6] = [0, 0, 0, 0, 0, 40];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "Curve")]
pub struct SafeCurve(Curve);

impl TryFrom<Curve> for SafeCurve {
    type Error = String;
    fn try_from(curve: Curve) -> Result<Self, String> {
        Self::new(curve)
    }
}

impl SafeCurve {
    pub fn new(curve: Curve) -> Result<Self, String> {
        check(curve.cpu).map_err(|why| format!("CPU fan: {why}"))?;
        check(curve.gpu).map_err(|why| format!("GPU fan: {why}"))?;
        Ok(Self(curve))
    }

    /// The data of command 14: points, then the slopes between them.
    pub fn bytes(self) -> [u8; 32] {
        let mut data = [0; 32];
        let fans = [self.0.cpu, self.0.gpu];
        for (i, [second, third]) in fans.into_iter().enumerate() {
            data[2 + 4 * i..][..4].copy_from_slice(&[
                second.temp_c,
                duty_byte(second.duty_pct),
                third.temp_c,
                duty_byte(third.duty_pct),
            ]);
            for (j, pair) in all([second, third]).windows(2).enumerate() {
                data[14 + 6 * i + 2 * j..][..2].copy_from_slice(&slope(pair[0], pair[1]));
            }
        }
        data[10..14].copy_from_slice(&THIRD_POINTS);
        data[26..].copy_from_slice(&THIRD_SLOPES);
        data
    }

    /// True when the laptop reports exactly this curve.
    pub fn is_in(self, table: &Block) -> bool {
        let sent = self.bytes();
        is_known(table) && table[18..22] == sent[2..6] && table[26..30] == sent[6..10]
    }
}

/// Two fans with the fixed points this app knows. Nothing is written to any other table.
pub fn is_known(table: &Block) -> bool {
    table[12] == 2
        && table[16..18] == [45, 71]
        && table[22..24] == [100, 255]
        && table[24..26] == [45, 71]
        // The laptop itself has 99 °C here.
        && table[30..32] == [99, 255]
}

/// The curve in the laptop now, from read command 13.
pub fn stored(table: &Block) -> Curve {
    let points = |from: usize| [from, from + 2].map(|i| point(table[i], percent(table[i + 1])));
    Curve { cpu: points(18), gpu: points(26) }
}

fn all([second, third]: [Point; 2]) -> [Point; 4] {
    [FIRST, second, third, LAST]
}

fn check(fan: [Point; 2]) -> Result<(), String> {
    for pair in all(fan).windows(2) {
        if pair[1].temp_c < pair[0].temp_c.saturating_add(TEMP_STEP) {
            return Err(format!("each temperature must be {TEMP_STEP} °C above the one before"));
        }
        if pair[1].duty_pct <= pair[0].duty_pct {
            return Err("each speed must be above the one before".into());
        }
    }
    // Both are made of straight lines, so the corners are enough.
    for temp_c in [HOT_C, fan[0].temp_c, fan[1].temp_c] {
        if temp_c >= HOT_C && duty_at(fan, temp_c) < lowest(temp_c) - 1e-9 {
            return Err(format!("too slow at {temp_c} °C, it needs {:.0}%", lowest(temp_c).ceil()));
        }
    }
    Ok(())
}

/// 66% at 80 °C, up to 100% at 100 °C.
fn lowest(temp_c: u8) -> f64 {
    let share = f64::from(temp_c - HOT_C) / f64::from(LAST.temp_c - HOT_C);
    HOT_DUTY + share * (f64::from(LAST.duty_pct) - HOT_DUTY)
}

fn duty_at(fan: [Point; 2], temp_c: u8) -> f64 {
    let points = all(fan);
    let pair = points.windows(2).find(|pair| temp_c <= pair[1].temp_c);
    let Some([from, to]) = pair else { return f64::from(LAST.duty_pct) };
    let share = (f64::from(temp_c) - f64::from(from.temp_c)) / f64::from(to.temp_c - from.temp_c);
    f64::from(from.duty_pct) + share * (f64::from(to.duty_pct) - f64::from(from.duty_pct))
}

fn duty_byte(pct: u8) -> u8 {
    (f64::from(pct) / 100.0 * 255.0).round_ties_even() as u8
}

/// Duty steps per degree, times 16, high byte first.
fn slope(from: Point, to: Point) -> [u8; 2] {
    let rise = f64::from(to.duty_pct - from.duty_pct) / f64::from(to.temp_c - from.temp_c);
    ((rise * 2.55 * 16.0).round() as u16).to_be_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cpu(second: (u8, u8), third: (u8, u8)) -> Result<SafeCurve, String> {
        let cpu = [point(second.0, second.1), point(third.0, third.1)];
        SafeCurve::new(Curve { cpu, ..DEFAULT })
    }

    #[test]
    fn the_bytes_are_those_the_old_app_sent() {
        // From the Windows log of 31 Dec 2026.
        let recorded = [
            0x00, 0x00, 0x3c, 0x80, 0x50, 0xa8, 0x3c, 0x94, 0x50, 0xa8, 0x00, 0x03, 0x00, 0x05,
            0x00, 0x3c, 0x00, 0x21, 0x00, 0x45, 0x00, 0x52, 0x00, 0x10, 0x00, 0x45, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x28,
        ];
        assert_eq!(SafeCurve::new(DEFAULT).unwrap().bytes(), recorded);
    }

    #[test]
    fn each_limit_just_inside_and_just_outside() {
        let good = [
            ((50, 29), (80, 66)),
            ((75, 65), (80, 66)),
            ((50, 29), (55, 30)),
            ((90, 83), (95, 92)),
            ((60, 50), (90, 83)),
        ];
        let bad = [
            ((49, 29), (80, 66)),
            ((76, 65), (80, 66)),
            ((90, 83), (96, 94)),
            ((50, 28), (80, 66)),
            ((60, 66), (80, 66)),
            ((60, 70), (80, 66)),
            ((60, 50), (80, 100)),
            ((60, 50), (80, 65)),
            ((90, 82), (95, 92)),
            ((60, 50), (90, 82)),
            // Fine at both points, too slow at 80 °C between them.
            ((70, 47), (90, 83)),
            ((79, 30), (95, 99)),
            ((0, 0), (0, 0)),
            ((255, 255), (255, 255)),
        ];
        for (second, third) in good {
            assert!(cpu(second, third).is_ok(), "{second:?} {third:?}");
        }
        for (second, third) in bad {
            assert!(cpu(second, third).is_err(), "{second:?} {third:?}");
        }
    }

    #[test]
    fn no_accepted_curve_is_ever_too_slow_when_hot() {
        let mut accepted = 0;
        for t2 in (46..100).step_by(2) {
            for t3 in t2..100 {
                for d2 in (28..100).step_by(3) {
                    for d3 in (d2..=100).step_by(2) {
                        if cpu((t2, d2), (t3, d3)).is_err() {
                            continue;
                        }
                        accepted += 1;
                        let fan = [point(t2, d2), point(t3, d3)];
                        for t in HOT_C..=100 {
                            assert!(duty_at(fan, t) >= lowest(t) - 1e-9, "{fan:?} at {t}");
                        }
                    }
                }
            }
        }
        assert!(accepted > 1000);
    }

    #[test]
    fn a_curve_reads_back_and_other_tables_are_refused() {
        use crate::firmware::{
            Firmware,
            commands::{Read, Write},
            mock::Mock,
        };
        let mock = Mock::default();
        let table = mock.read(Read::FanCurve).unwrap();
        assert!(is_known(&table) && !is_known(&[0; 256]));
        assert_eq!(stored(&table), DEFAULT);
        let curve = cpu((60, 70), (80, 90)).unwrap();
        assert!(!curve.is_in(&table));
        mock.write(Write::FanCurve(curve)).unwrap();
        let table = mock.read(Read::FanCurve).unwrap();
        assert!(curve.is_in(&table));
        assert_eq!(stored(&table), curve.0);
    }
}
