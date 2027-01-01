//! The warning above 90 °C: only after 10 s in a row, and then at most once every 10 minutes.

use std::time::{Duration, Instant};

const LIMIT_C: u32 = 90;
const HOLD: Duration = Duration::from_secs(10);
const QUIET: Duration = Duration::from_secs(600);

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
