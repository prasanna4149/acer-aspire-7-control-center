//! The warning above 90 °C: only after 10 s in a row, and then at most once every 10 minutes.
//! And the one when the temperatures cannot be read at all.

use std::time::{Duration, Instant};

const LIMIT_C: u32 = 90;
const HOLD: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_secs(600);

/// This many failed reads in a row are more than a hiccup.
const MISSED: u32 = 5;
/// While an own fan curve is still on after that, it is said again after this many more.
const AGAIN: u32 = 15;

/// Counts reads that failed, so that a broken sensor does not go unnoticed.
#[derive(Default)]
pub struct Blind(u32);

impl Blind {
    /// True when the temperatures have been missing for too long: once, and again and again with an
    /// own fan curve, which may have been chosen later or could not be switched off. `settled` is
    /// false shortly after a start or sleep, when a failed read means nothing.
    pub fn check(&mut self, read: bool, settled: bool, own_curve: bool) -> bool {
        self.0 = if read || !settled { 0 } else { self.0.saturating_add(1) };
        let more = self.0.saturating_sub(MISSED);
        self.0 == MISSED || (own_curve && more > 0 && more.is_multiple_of(AGAIN))
    }
}

#[derive(Default)]
pub struct Watch {
    since: Option<Instant>,
    warned: Option<Instant>,
}

impl Watch {
    /// True when it is time to warn.
    pub fn check(&mut self, temp_c: u32, now: Instant) -> bool {
        if temp_c <= LIMIT_C {
            self.since = None;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        let quiet = self.warned.is_some_and(|at| now.duration_since(at) < QUIET);
        if quiet || now.duration_since(since) < HOLD {
            return false;
        }
        self.warned = Some(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_once_that_the_temperatures_are_missing() {
        let mut blind = Blind::default();
        let mut told = |reads: &[bool], settled| {
            reads.iter().filter(|&&read| blind.check(read, settled, false)).count()
        };
        assert_eq!(told(&[false; 4], true), 0);
        assert_eq!(told(&[true], true), 0);
        assert_eq!(told(&[false; 300], true), 1);
        assert_eq!(told(&[true, false, false, false, false, false], true), 1);
        assert_eq!(told(&[true], true), 0);
        assert_eq!(told(&[false; 50], false), 0);
    }

    #[test]
    fn an_own_curve_without_temperatures_is_not_forgotten() {
        let mut blind = Blind::default();
        let mut told =
            |own| (0..20).filter(|_| blind.check(false, true, own)).collect::<Vec<i32>>();
        assert_eq!(told(false), [4]);
        // Chosen only now, or Automatic did not work.
        assert_eq!(told(true), [14]);
        assert!(told(false).is_empty());
    }

    #[test]
    fn warns_after_ten_seconds_and_then_rests() {
        let mut watch = Watch::default();
        let start = Instant::now();
        let mut at = |s, temp| watch.check(temp, start + Duration::from_secs(s));
        assert!(!at(0, 95));
        assert!(!at(5, 95));
        assert!(!at(9, 89));
        assert!(!at(10, 95));
        assert!(at(20, 95));
        assert!(!at(60, 95));
        assert!(at(700, 95));
    }
}
