//! How much the battery still holds, once a day, in `battery.csv` next to the settings. One line is
//! about 25 bytes, so nothing is ever removed.

use crate::{config, os::log};
use serde::Serialize;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

const DAY_S: u64 = 24 * 60 * 60;
const HEAD: &str = "time,full_mwh,design_mwh";

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Day {
    /// Seconds since 1970.
    time: u64,
    full_mwh: u32,
    design_mwh: u32,
}

impl Day {
    /// `None` for a damaged line.
    fn from_line(line: &str) -> Option<Self> {
        let cells: Vec<_> = line.split(',').collect();
        let [time, full, design] = cells[..] else { return None };
        let design_mwh = design.parse().ok().filter(|&mwh| mwh > 0)?;
        Some(Self { time: time.parse().ok()?, full_mwh: full.parse().ok()?, design_mwh })
    }
}

pub struct Health {
    path: Option<PathBuf>,
    days: Mutex<Vec<Day>>,
}

impl Health {
    /// Only reads, because a second copy of the app gets this far too.
    pub fn open(sample: bool) -> Self {
        let name = if sample { "battery-sample.csv" } else { "battery.csv" };
        Self::at(config::Store::folder().map(|f| f.join(name)))
    }

    fn at(path: Option<PathBuf>) -> Self {
        let bytes = path.as_deref().and_then(|p| fs::read(p).ok()).unwrap_or_default();
        let days = String::from_utf8_lossy(&bytes).lines().filter_map(Day::from_line).collect();
        Self { path, days: Mutex::new(days) }
    }

    fn days(&self) -> MutexGuard<'_, Vec<Day>> {
        self.days.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn all(&self) -> Vec<Day> {
        self.days().clone()
    }

    /// Nothing was noted yet today.
    pub fn is_due(&self) -> bool {
        self.is_due_at(now())
    }

    fn is_due_at(&self, time: u64) -> bool {
        self.days().last().is_none_or(|last| last.time / DAY_S != time / DAY_S)
    }

    pub fn note(&self, full_mwh: u32, design_mwh: u32) {
        self.note_at(now(), full_mwh, design_mwh);
    }

    fn note_at(&self, time: u64, full_mwh: u32, design_mwh: u32) {
        if full_mwh == 0 || design_mwh == 0 || !self.is_due_at(time) {
            return;
        }
        // Also kept when it cannot be saved, so that it is not tried again every few seconds.
        self.days().push(Day { time, full_mwh, design_mwh });
        if let Some(path) = &self.path {
            let line = format!("{time},{full_mwh},{design_mwh}\n");
            let _ = log::failed("saving the battery health", append(path, &line));
        }
    }
}

fn append(path: &Path, line: &str) -> io::Result<()> {
    path.parent().map_or(Ok(()), fs::create_dir_all)?;
    let before = fs::read(path).unwrap_or_default();
    let start = match before.last() {
        None => format!("{HEAD}\n"),
        Some(b'\n') => String::new(),
        // Cut off in the middle of a line.
        Some(_) => "\n".into(),
    };
    let mut file = fs::OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all((start + line).as_bytes())
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_a_day_that_survives_a_cut() {
        let folder = std::env::temp_dir().join(format!("cc-health-{}", std::process::id()));
        let path = folder.join("battery.csv");
        let start = 1_800_000_000 / DAY_S * DAY_S;
        let health = Health::at(Some(path.clone()));
        health.note_at(start, 34_800, 52_500);
        health.note_at(start + 3600, 34_700, 52_500);
        // No reading.
        health.note_at(start + DAY_S, 0, 52_500);
        assert!(health.is_due_at(start + DAY_S));
        health.note_at(start + DAY_S, 34_600, 52_500);
        assert_eq!(health.all().len(), 2);
        assert_eq!(Health::at(Some(path.clone())).all(), health.all());

        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, &text[..text.len() - 8]).unwrap();
        let health = Health::at(Some(path.clone()));
        assert_eq!(health.all().len(), 1);
        health.note_at(start + 2 * DAY_S, 34_500, 52_500);
        let full: Vec<_> = Health::at(Some(path)).all().iter().map(|d| d.full_mwh).collect();
        assert_eq!(full, [34_800, 34_500]);
        fs::remove_dir_all(folder).unwrap();
    }
}
