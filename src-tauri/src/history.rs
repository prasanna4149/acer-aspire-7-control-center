//! Readings for the charts. The last 30 minutes are kept in memory, so that a window shows them as
//! soon as it opens, also for the time it was closed. Besides that there is one line a minute for the
//! last 7 days, in `history.csv` next to the settings. It never leaves the laptop.

use crate::{config, os::log};
use serde::Serialize;
use std::{
    collections::VecDeque,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// As long as the longest chart from memory, `HISTORY_MS` in `src/lib/stores/history.ts`.
const KEPT: Duration = Duration::from_secs(30 * 60);
/// One a second. Also holds when the clock is set back.
const MOST: usize = 1800;

const MINUTE: u64 = 60_000;
const DAY: u64 = 24 * 60 * MINUTE;
const DAYS: u64 = 7;
/// Lines that wait in memory. A crash loses no more than these.
const WAITING: usize = 10;
/// Old lines stay in the file until there are this many.
const OLD: usize = 1440;
/// The most points a chart gets. `LONG_POINTS` in `src/lib/stores/history.ts`.
const POINTS: u64 = 700;

const HEAD: &str = "time,cpu_temp,gpu_temp,cpu_temp_max,gpu_temp_max,cpu_load,gpu_load,\
                    cpu_watts,gpu_watts,cpu_fan,gpu_fan";

/// `Sample` in `src/lib/stores/history.ts`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Sample {
    /// Milliseconds since 1970. Filled in by `add`.
    pub time: u64,
    pub cpu_temp: Option<u8>,
    /// Empty while the NVIDIA GPU sleeps: there is no reading to show.
    pub gpu_temp: Option<u8>,
    /// Only where a sample stands for more than one reading.
    pub cpu_temp_max: Option<u8>,
    pub gpu_temp_max: Option<u8>,
    pub cpu_load: Option<u32>,
    pub gpu_load: Option<u32>,
    pub cpu_watts: Option<f32>,
    pub gpu_watts: Option<f32>,
    pub cpu_fan: Option<u32>,
    pub gpu_fan: Option<u32>,
}

impl Sample {
    /// One for all of them, at the time of the first. Missing readings do not count.
    fn average(all: &[Self]) -> Self {
        let mean = |pick: fn(&Self) -> Option<f64>| {
            let values: Vec<f64> = all.iter().filter_map(pick).collect();
            (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
        };
        let whole = |pick| mean(pick).map(|n| n.round() as u32);
        let tenth = |pick| mean(pick).map(|n| ((n * 10.0).round() / 10.0) as f32);
        let degrees = |pick| mean(pick).map(|n| n.round() as u8);
        Self {
            time: all.first().map_or(0, |s| s.time),
            cpu_temp: degrees(|s| s.cpu_temp.map(f64::from)),
            gpu_temp: degrees(|s| s.gpu_temp.map(f64::from)),
            cpu_temp_max: all.iter().filter_map(|s| s.cpu_temp_max.max(s.cpu_temp)).max(),
            gpu_temp_max: all.iter().filter_map(|s| s.gpu_temp_max.max(s.gpu_temp)).max(),
            cpu_load: whole(|s| s.cpu_load.map(f64::from)),
            gpu_load: whole(|s| s.gpu_load.map(f64::from)),
            cpu_watts: tenth(|s| s.cpu_watts.map(f64::from)),
            gpu_watts: tenth(|s| s.gpu_watts.map(f64::from)),
            cpu_fan: whole(|s| s.cpu_fan.map(f64::from)),
            gpu_fan: whole(|s| s.gpu_fan.map(f64::from)),
        }
    }

    fn to_line(&self) -> String {
        fn cell(value: Option<impl ToString>) -> String {
            value.map(|v| v.to_string()).unwrap_or_default()
        }
        [
            // In seconds: shorter, and a line stands for a whole minute.
            (self.time / 1000).to_string(),
            cell(self.cpu_temp),
            cell(self.gpu_temp),
            cell(self.cpu_temp_max),
            cell(self.gpu_temp_max),
            cell(self.cpu_load),
            cell(self.gpu_load),
            cell(self.cpu_watts),
            cell(self.gpu_watts),
            cell(self.cpu_fan),
            cell(self.gpu_fan),
        ]
        .join(",")
    }

    /// `None` for a damaged line.
    fn from_line(line: &str) -> Option<Self> {
        fn cell<T: std::str::FromStr>(text: &str) -> Option<Option<T>> {
            if text.is_empty() { Some(None) } else { text.parse().ok().map(Some) }
        }
        let cells: Vec<_> = line.split(',').collect();
        let [time, ct, gt, ctm, gtm, cl, gl, cw, gw, cf, gf] = cells[..] else { return None };
        Some(Self {
            time: time.parse::<u64>().ok()?.checked_mul(1000)?,
            cpu_temp: cell(ct)?,
            gpu_temp: cell(gt)?,
            cpu_temp_max: cell(ctm)?,
            gpu_temp_max: cell(gtm)?,
            cpu_load: cell(cl)?,
            gpu_load: cell(gl)?,
            cpu_watts: cell::<f32>(cw)?.filter(|w| w.is_finite()),
            gpu_watts: cell::<f32>(gw)?.filter(|w| w.is_finite()),
            cpu_fan: cell(cf)?,
            gpu_fan: cell(gf)?,
        })
    }
}

#[derive(Default)]
pub struct History {
    recent: Mutex<VecDeque<Sample>>,
    week: Mutex<Week>,
}

#[derive(Default)]
struct Week {
    path: Option<PathBuf>,
    /// One a minute, the oldest first.
    lines: VecDeque<Sample>,
    /// The readings of the minute that is not over yet.
    minute: Vec<Sample>,
    /// How many of the newest lines are not in the file yet.
    waiting: usize,
    /// Lines in the file that are too old or damaged.
    old: usize,
}

impl History {
    /// Sample runs (`CC_MOCK=1`) have a file of their own. Only reads, because a second copy of the app
    /// gets this far too.
    pub fn open(sample: bool) -> Self {
        let name = if sample { "history-sample.csv" } else { "history.csv" };
        Self::at(config::Store::folder().map(|f| f.join(name)), now())
    }

    fn at(path: Option<PathBuf>, now: u64) -> Self {
        let bytes = path.as_deref().and_then(|p| fs::read(p).ok()).unwrap_or_default();
        let text = String::from_utf8_lossy(&bytes);
        let oldest = now.saturating_sub(DAYS * DAY);
        let mut week = Week { path, ..Week::default() };
        for line in text.lines().filter(|line| *line != HEAD) {
            match Sample::from_line(line) {
                Some(sample) if sample.time > oldest => week.lines.push_back(sample),
                _ => week.old += 1,
            }
        }
        // Cut off in the middle: the next line must not be put behind it.
        if week.old > 0 || !(text.is_empty() || text.ends_with('\n')) {
            week.old = OLD;
        }
        Self { recent: Mutex::default(), week: Mutex::new(week) }
    }

    pub fn add(&self, sample: Sample) {
        self.add_at(now(), sample);
    }

    fn add_at(&self, time: u64, sample: Sample) {
        let sample = Sample { time, ..sample };
        self.week().add(sample.clone());
        let mut all = self.recent();
        let oldest = time.saturating_sub(KEPT.as_millis() as u64);
        while all.front().is_some_and(|s| s.time <= oldest) || all.len() >= MOST {
            all.pop_front();
        }
        all.push_back(sample);
    }

    pub fn all(&self) -> Vec<Sample> {
        self.recent().iter().cloned().collect()
    }

    /// The last day or days, as no more than about 700 points.
    pub fn days(&self, days: u32) -> Vec<Sample> {
        self.days_at(now(), u64::from(days).clamp(1, DAYS))
    }

    fn days_at(&self, now: u64, days: u64) -> Vec<Sample> {
        let step = (days * DAY / MINUTE).div_ceil(POINTS) * MINUTE;
        let week = self.week();
        let since = now.saturating_sub(days * DAY);
        let mut lines: Vec<_> =
            week.lines.iter().filter(|s| s.time > since && s.time <= now).cloned().collect();
        // Setting the clock back can mix them up.
        lines.sort_by_key(|s| s.time);
        lines.chunk_by(|a, b| a.time / step == b.time / step).map(Sample::average).collect()
    }

    /// Writes what is still waiting, when the app ends.
    pub fn save(&self) {
        let mut week = self.week();
        week.close_minute();
        week.save();
    }

    fn recent(&self) -> MutexGuard<'_, VecDeque<Sample>> {
        self.recent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn week(&self) -> MutexGuard<'_, Week> {
        self.week.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Week {
    fn add(&mut self, sample: Sample) {
        if self.minute.first().is_some_and(|s| s.time / MINUTE != sample.time / MINUTE) {
            self.close_minute();
            if self.waiting >= WAITING {
                self.save();
            }
        }
        self.minute.push(sample);
    }

    fn close_minute(&mut self) {
        if self.minute.is_empty() {
            return;
        }
        let mut line = Sample::average(&self.minute);
        self.minute.clear();
        line.time -= line.time % 1000;
        let oldest = line.time.saturating_sub(DAYS * DAY);
        while self.lines.front().is_some_and(|s| s.time <= oldest) {
            self.lines.pop_front();
            self.old += 1;
        }
        self.lines.push_back(line);
        self.waiting += 1;
    }

    /// What could not be written is tried again with the next lines.
    fn save(&mut self) {
        let Some(path) = self.path.as_deref().filter(|_| self.waiting > 0) else { return };
        let fresh = !path.is_file();
        let all = fresh || self.old >= OLD;
        let skip = if all { 0 } else { self.lines.len().saturating_sub(self.waiting) };
        let mut text = if all { format!("{HEAD}\n") } else { String::new() };
        for line in self.lines.iter().skip(skip) {
            text += &line.to_line();
            text.push('\n');
        }
        if log::failed("saving the history", write(path, &text, all).map_err(|e| e.to_string()))
            .is_ok()
        {
            self.waiting = 0;
            if all {
                self.old = 0;
            }
        } else {
            // Half a line may be in the file now.
            self.old = OLD;
        }
    }
}

/// Behind what is there, or `all` of it anew, next to the file first.
fn write(path: &Path, text: &str, all: bool) -> io::Result<()> {
    if !all {
        return fs::OpenOptions::new().append(true).open(path)?.write_all(text.as_bytes());
    }
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    let draft = path.with_extension("csv.tmp");
    fs::write(&draft, text)?;
    fs::rename(&draft, path)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: u64 = 1_800_000_000_000;

    fn warm(temp: u8) -> Sample {
        Sample { cpu_temp: Some(temp), ..Sample::default() }
    }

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

    #[test]
    fn a_line_reads_back_and_a_damaged_one_does_not() {
        let full = Sample {
            time: START,
            cpu_temp: Some(61),
            cpu_temp_max: Some(70),
            cpu_load: Some(12),
            cpu_watts: Some(7.5),
            cpu_fan: Some(2300),
            ..Sample::default()
        };
        assert_eq!(Sample::from_line(&full.to_line()), Some(full));
        for bad in ["", "abc", HEAD, "1800000000,61", "1800000000,999,,,,,,,,,", "x,,,,,,,,,,"] {
            assert_eq!(Sample::from_line(bad), None, "{bad}");
        }
    }

    #[test]
    fn one_line_a_minute_with_the_highest_temperature() {
        let history = History::default();
        for (second, temp) in [(0, 50), (20, 60), (40, 91), (60, 40), (120, 40)] {
            history.add_at(START + second * 1000, warm(temp));
        }
        let week = history.week();
        let lines: Vec<_> = week.lines.iter().map(|s| (s.cpu_temp, s.cpu_temp_max)).collect();
        assert_eq!(lines, [(Some(67), Some(91)), (Some(40), Some(40))]);
        assert_eq!(week.lines[0].gpu_temp, None);
    }

    #[test]
    fn a_week_is_few_points_and_keeps_the_gaps_and_the_highest() {
        let history = History::default();
        // 8 days with a night without readings, and one hot minute.
        for minute in 0..8 * 1440 {
            if !(9000..9500).contains(&minute) {
                let temp = if minute == 10_000 { 96 } else { 50 };
                history.add_at(START + minute * MINUTE, warm(temp));
            }
        }
        let now = START + 8 * DAY;
        let week = history.days_at(now, 7);
        assert!((600..=700).contains(&week.len()), "{}", week.len());
        assert_eq!(week.iter().filter_map(|s| s.cpu_temp_max).max(), Some(96));
        let longest = week.windows(2).map(|w| w[1].time - w[0].time).max();
        assert!(longest >= Some(500 * MINUTE));
        let day = history.days_at(now, 1);
        assert!((400..=700).contains(&day.len()) && day[0].time > now - DAY - 3 * MINUTE);
    }

    #[test]
    fn the_file_keeps_seven_days_and_skips_damaged_lines() {
        let folder = std::env::temp_dir().join(format!("cc-history-{}", std::process::id()));
        let path = folder.join("history.csv");
        let count = |now| History::at(Some(path.clone()), now).week().lines.len();
        let history = History::at(Some(path.clone()), START);
        for minute in 0..25 {
            history.add_at(START + minute * MINUTE, warm(50));
        }
        // A crash now would lose the last minutes only.
        assert_eq!(count(START), 20);
        history.save();
        history.save();
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!((count(START), text.lines().count()), (25, 26));
        assert!(text.starts_with(HEAD));

        // Cut off in the middle of a line, as after a power cut.
        fs::write(&path, &text[..text.len() - 9]).unwrap();
        let history = History::at(Some(path.clone()), START);
        assert_eq!(history.week().lines.len(), 24);
        history.add_at(START + 30 * MINUTE, warm(50));
        history.save();
        assert_eq!(count(START), 25);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.lines().skip(1).all(|line| Sample::from_line(line).is_some()));

        // A week later nothing is left, and the next save clears the file.
        let later = START + 8 * DAY;
        let history = History::at(Some(path.clone()), later);
        assert!(history.week().lines.is_empty());
        history.add_at(later, warm(50));
        history.save();
        assert_eq!(fs::read_to_string(&path).unwrap().lines().count(), 2);
        fs::remove_dir_all(folder).unwrap();
    }
}
