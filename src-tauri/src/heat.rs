//! The warning above 90 °C: only after 10 s in a row, and then at most once every 10 minutes.
//! The one when the temperatures cannot be read at all. And the rule that puts both fans at full speed
//! from 95 °C.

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
    pub fn interrupt(&mut self) {
        self.since = None;
    }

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

/// Long before the chips protect themselves, but above what a hot game reaches.
const TOO_HOT_C: u32 = 95;
const TOO_HOT_FOR: Duration = Duration::from_secs(5);
const COOL_C: u32 = 80;
const COOL_FOR: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    Start,
    End,
}

/// When both fans have to run at full speed because of the heat.
#[derive(Default)]
pub struct Rescue {
    /// Since when it has been too hot, or cool again.
    since: Option<Instant>,
    was_on: bool,
    rests_until: Option<Instant>,
}

impl Rescue {
    pub fn interrupt(&mut self) {
        self.since = None;
    }

    /// `on`: the fans are at full speed for the heat now. Somebody else ending that while it is still
    /// hot counts as a wish to be left alone for a while. Without a temperature nothing starts, and
    /// nothing ends either.
    pub fn check(&mut self, temp_c: Option<u32>, on: bool, now: Instant) -> Option<Turn> {
        if on != self.was_on {
            self.since = None;
            if !on {
                self.rest(QUIET, now);
            }
            self.was_on = on;
        }
        let due = temp_c.is_some_and(|t| if on { t < COOL_C } else { t >= TOO_HOT_C });
        if !due {
            self.since = None;
            return None;
        }
        let since = *self.since.get_or_insert(now);
        let hold = if on { COOL_FOR } else { TOO_HOT_FOR };
        if (!on && self.rests(now)) || now.duration_since(since) < hold {
            return None;
        }
        if on {
            return Some(Turn::End);
        }
        // Counts as on already, so that ending it before the next reading is noticed too.
        self.since = None;
        self.was_on = true;
        Some(Turn::Start)
    }

    /// The fans went back because it is cool again, so the next time counts at once.
    pub fn ended(&mut self) {
        *self = Self::default();
    }

    /// Leaves the fans alone for a while, also after a change that failed.
    pub fn rest(&mut self, how_long: Duration, now: Instant) {
        self.since = None;
        self.was_on = false;
        self.rests_until = Some(now + how_long);
    }

    pub fn rests(&self, now: Instant) -> bool {
        self.rests_until.is_some_and(|until| now < until)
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
    fn full_speed_starts_at_95_and_ends_below_80() {
        let mut rescue = Rescue::default();
        let start = Instant::now();
        let mut at = |s, temp, on| rescue.check(temp, on, start + Duration::from_secs(s));
        // One hot reading is not enough.
        assert_eq!(at(0, Some(96), false), None);
        assert_eq!(at(4, Some(94), false), None);
        assert_eq!(at(5, Some(95), false), None);
        assert_eq!(at(10, Some(95), false), Some(Turn::Start));
        // 80 is not cool, and a missing temperature never ends it.
        assert_eq!(at(12, Some(79), true), None);
        assert_eq!(at(60, Some(80), true), None);
        assert_eq!(at(61, Some(79), true), None);
        assert_eq!(at(100, None, true), None);
        assert_eq!(at(125, Some(70), true), None);
        assert_eq!(at(184, Some(70), true), None);
        assert_eq!(at(185, Some(70), true), Some(Turn::End));
    }

    #[test]
    fn full_speed_waits_after_the_user_ended_it() {
        let mut rescue = Rescue::default();
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        assert_eq!(rescue.check(Some(97), true, at(0)), None);
        // Ended by hand, still hot.
        assert_eq!(rescue.check(Some(97), false, at(10)), None);
        assert_eq!(rescue.check(Some(97), false, at(600)), None);
        assert_eq!(rescue.check(Some(97), false, at(611)), Some(Turn::Start));
        // After it ended by itself there is no wait.
        assert_eq!(rescue.check(Some(70), true, at(620)), None);
        rescue.ended();
        assert_eq!(rescue.check(Some(97), false, at(700)), None);
        assert_eq!(rescue.check(Some(97), false, at(705)), Some(Turn::Start));
        // Ended before the next reading.
        assert_eq!(rescue.check(Some(97), false, at(710)), None);
        assert_eq!(rescue.check(Some(97), false, at(1300)), None);
        assert_eq!(rescue.check(Some(97), false, at(1315)), Some(Turn::Start));
        // It could not be switched on.
        rescue.rest(Duration::from_secs(60), at(1315));
        assert_eq!(rescue.check(Some(97), false, at(1320)), None);
        assert_eq!(rescue.check(Some(97), false, at(1375)), Some(Turn::Start));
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
