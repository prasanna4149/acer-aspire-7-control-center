//! The last 30 minutes of temperatures and load. Kept here, so that a window shows them as soon as
//! it opens, also for the time it was closed. Gone when the app ends.

use serde::Serialize;
use std::{
    collections::VecDeque,
    sync::{Mutex, PoisonError},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// As long as the longest chart, `HISTORY_MS` in `src/lib/stores/history.ts`.
const KEPT: Duration = Duration::from_secs(30 * 60);
/// One a second. Also holds when the clock is set back.
const MOST: usize = 1800;

/// `Sample` in `src/lib/stores/history.ts`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    /// Milliseconds since 1970. Filled in by `add`.
    pub time: u64,
    pub cpu_temp: Option<u8>,
    /// Empty while the NVIDIA GPU sleeps: there is no reading to show.
    pub gpu_temp: Option<u8>,
    pub cpu_load: Option<u32>,
    pub gpu_load: Option<u32>,
}

#[derive(Default)]
pub struct History(Mutex<VecDeque<Sample>>);

impl History {
    pub fn add(&self, sample: Sample) {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        self.add_at(now.as_millis() as u64, sample);
    }

    fn add_at(&self, time: u64, sample: Sample) {
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let oldest = time.saturating_sub(KEPT.as_millis() as u64);
        while all.front().is_some_and(|s| s.time <= oldest) || all.len() >= MOST {
            all.pop_front();
        }
        all.push_back(Sample { time, ..sample });
    }

    pub fn all(&self) -> Vec<Sample> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_half_an_hour() {
        let history = History::default();
        for second in 0..4000 {
            history.add_at(second * 1000, Sample::default());
        }
        let times: Vec<_> = history.all().iter().map(|s| s.time).collect();
        assert_eq!((times.len(), times[0]), (1800, 2_200_000));
        // After a pause only what is still young enough stays.
        history.add_at(3_999_000 + 29 * 60_000, Sample::default());
        assert_eq!(history.all().len(), 61);
    }
}
