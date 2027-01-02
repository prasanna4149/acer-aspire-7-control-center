//! What the app did, in `%APPDATA%\ControlCenter\app.log`, to find out later what went wrong.
//!
//! People send this file to others. So never write serial numbers, names a user typed, pressed
//! keys or macros into it.

use std::{
    fmt::Display,
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{Mutex, TryLockError},
};
use windows::Win32::System::SystemInformation::GetLocalTime;

/// Then the file becomes `app.old.log`, in place of the one before.
const LIMIT: u64 = 256 * 1024;

struct Log {
    path: PathBuf,
    file: File,
    size: u64,
}

/// Empty in tests, in a sample run and in the helpers with admin rights: nothing is written then.
static LOG: Mutex<Option<Log>> = Mutex::new(None);

/// Without a file the app goes on without a log.
pub fn start(folder: &Path) {
    let opened = fs::create_dir_all(folder).and_then(|()| Log::open(folder.join("app.log")));
    if let (Ok(log), Ok(mut slot)) = (opened, LOG.lock()) {
        *slot = Some(log);
    }
}

pub fn line(text: impl Display) {
    // A panic while this is locked comes here too, and must not wait for itself.
    let mut slot = match LOG.try_lock() {
        Ok(slot) => slot,
        Err(TryLockError::WouldBlock) if std::thread::panicking() => return,
        Err(_) => match LOG.lock() {
            Ok(slot) => slot,
            Err(_) => return,
        },
    };
    if let Some(log) = slot.as_mut() {
        let _ = log.add(&format!("{} {}\r\n", now(), one_line(&text.to_string())));
    }
}

/// Writes down a failure and hands the result on.
pub fn failed<T, E: Display>(what: &str, result: Result<T, E>) -> Result<T, E> {
    if let Err(why) = &result {
        line(format!("{what} failed: {why}"));
    }
    result
}

/// The program ends after a panic, so this is the only trace of it.
pub fn catch_panics() {
    // Panic payloads and source paths can contain private text; never copy them to the log or stderr.
    std::panic::set_hook(Box::new(|info| {
        // Only the name of the source file: its folder names the account that built the app.
        let at = info.location().map(|at| {
            let file = at.file().rsplit(['/', '\\']).next().unwrap_or_default();
            format!(" at {file}:{}", at.line())
        });
        line(format!("crashed:{}", at.unwrap_or_default()));
    }));
}

impl Log {
    fn open(path: PathBuf) -> io::Result<Self> {
        let file = File::options().create(true).append(true).open(&path)?;
        let size = file.metadata()?.len();
        Ok(Self { path, file, size })
    }

    fn add(&mut self, text: &str) -> io::Result<()> {
        if self.size + text.len() as u64 > LIMIT {
            fs::rename(&self.path, self.path.with_extension("old.log"))?;
            *self = Self::open(self.path.clone())?;
        }
        self.file.write_all(text.as_bytes())?;
        self.size += text.len() as u64;
        Ok(())
    }
}

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn now() -> String {
    // SAFETY: only fills in and returns a struct.
    let t = unsafe { GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_small_files_are_kept() {
        let folder = crate::test_folder("log");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join("app.log");
        let mut log = Log::open(path.clone()).unwrap();
        let text = "x".repeat(1023) + "\n";
        for _ in 0..600 {
            log.add(&text).unwrap();
        }
        let size = |name| fs::metadata(folder.join(name)).unwrap().len();
        assert_eq!((size("app.old.log"), size("app.log")), (LIMIT, 88 * 1024));
        // The next start goes on in the same file.
        drop(log);
        Log::open(path).unwrap().add(&text).unwrap();
        assert_eq!(size("app.log"), 89 * 1024);
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn every_entry_is_one_line() {
        assert_eq!(one_line("panicked at a.rs:1:\nno  way\n"), "panicked at a.rs:1: no way");
        assert_eq!(now().len(), "2027-01-02 03:04:05".len());
    }
}
