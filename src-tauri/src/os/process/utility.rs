//! Identify the packaged CLEVO helper before asking its windows to close.

use super::find;
use std::collections::HashSet;
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, FILETIME, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WAIT_TIMEOUT, WPARAM,
        },
        Storage::Packaging::Appx::{
            GetPackageFamilyName, GetPackageFullName, GetPackagePathByFullName,
            GetStagedPackageOrigin, PackageOrigin_Store, PackageOrigin_Unknown,
        },
        System::Threading::{
            GetProcessId, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, QueryFullProcessImageNameW,
            WaitForSingleObject,
        },
        UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE},
    },
    core::{BOOL, HSTRING, PWSTR},
};

// The Store family includes the publisher ID and survives version updates.
// The relative executable is App's manifest entry, not the launcher's directory.
const FAMILY: &str = "CLEVOCO.FnhotkeysandOSD_6h6z29zh29qx0";
const EXECUTABLE: &str = r"FnKey\FnKey.exe";

#[derive(Clone)]
struct Identity {
    family: String,
    store: bool,
    root: String,
    image: String,
}

impl Identity {
    fn trusted(&self) -> bool {
        self.store
            && self.family == FAMILY
            && !self.root.is_empty()
            && self.image.eq_ignore_ascii_case(&format!(
                r"{}\{}",
                self.root.trim_end_matches('\\'),
                EXECUTABLE
            ))
    }
}

trait Target {
    fn identity(&self) -> Option<Identity>;
    fn alive(&self) -> Option<bool>;
    fn request_close(&self) -> bool;
}

#[derive(Debug, PartialEq)]
enum Outcome {
    Gone,
    Unverified,
    Running,
    Requested,
    StillRunning,
}

fn inspect(target: &impl Target, close: bool) -> Outcome {
    let verified = target.identity().is_some_and(|id| id.trusted());
    match target.alive() {
        Some(false) => Outcome::Gone,
        None => Outcome::Unverified,
        Some(true) if !verified => Outcome::Unverified,
        Some(true) if !close => Outcome::Running,
        Some(true) if target.request_close() => Outcome::Requested,
        Some(true) => match target.alive() {
            Some(false) => Outcome::Gone,
            _ => Outcome::StillRunning,
        },
    }
}

struct Process(HANDLE);

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: the single handle from OpenProcess is owned by this wrapper.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

impl Process {
    fn open(pid: u32) -> Option<Self> {
        // SAFETY: only query and wait access. Never acquire termination rights.
        unsafe {
            OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, false, pid)
                .ok()
                .map(Self)
        }
    }

    fn created(&self) -> Option<u64> {
        let [mut start, mut end, mut kernel, mut user] = [FILETIME::default(); 4];
        // SAFETY: each output is a distinct writable FILETIME.
        unsafe {
            GetProcessTimes(self.0, &mut start, &mut end, &mut kernel, &mut user).ok()?;
        }
        Some((u64::from(start.dwHighDateTime) << 32) | u64::from(start.dwLowDateTime))
    }
}

// AppModel lengths include the terminator. Reject truncation and invalid UTF-16.
fn package_text(read: impl FnOnce(*mut u32, PWSTR) -> bool) -> Option<String> {
    let mut buf = vec![0u16; 32768];
    let mut n = buf.len() as u32;
    if !read(&mut n, PWSTR(buf.as_mut_ptr())) {
        return None;
    }
    let text = buf.get(..n as usize)?.strip_suffix(&[0])?;
    if text.is_empty() || text.contains(&0) {
        return None;
    }
    String::from_utf16(text).ok()
}

fn installation(full: &HSTRING) -> Option<(bool, String)> {
    let mut origin = PackageOrigin_Unknown;
    // SAFETY: the full package name lives through both synchronous calls.
    unsafe {
        GetStagedPackageOrigin(full, &mut origin).ok().ok()?;
        let root = package_text(|n, p| GetPackagePathByFullName(full, n, Some(p)).is_ok())?;
        Some((origin == PackageOrigin_Store, root))
    }
}

impl Target for Process {
    fn identity(&self) -> Option<Identity> {
        // SAFETY: the handle remains open for all queries and the close request.
        // All buffer lengths are in UTF-16 code units.
        unsafe {
            let family = package_text(|n, p| GetPackageFamilyName(self.0, n, Some(p)).is_ok())?;
            if family != FAMILY {
                return None;
            }
            let full = package_text(|n, p| GetPackageFullName(self.0, n, Some(p)).is_ok())?;
            let (store, root) = installation(&HSTRING::from(full))?;
            let mut buf = vec![0u16; 32768];
            let mut n = buf.len() as u32;
            QueryFullProcessImageNameW(self.0, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n)
                .ok()?;
            let image = String::from_utf16(buf.get(..n as usize)?).ok()?;
            Some(Identity { family, store, root, image })
        }
    }

    fn alive(&self) -> Option<bool> {
        // SAFETY: a zero timeout only observes the held process.
        match unsafe { WaitForSingleObject(self.0, 0) } {
            WAIT_OBJECT_0 => Some(false),
            WAIT_TIMEOUT => Some(true),
            _ => None,
        }
    }

    fn request_close(&self) -> bool {
        let mut request = Close { target: self, sent: false };
        // SAFETY: EnumWindows invokes the callback synchronously with this live reference.
        let _ = unsafe { EnumWindows(Some(close_window), LPARAM(&raw mut request as isize)) };
        request.sent
    }
}

struct Close<'a> {
    target: &'a Process,
    sent: bool,
}

extern "system" fn close_window(hwnd: HWND, param: LPARAM) -> BOOL {
    // SAFETY: param points to the Close borrowed by request_close. Windows
    // accepts WM_CLOSE on a window, so also check its current process owner.
    unsafe {
        let request = &mut *(param.0 as *mut Close<'_>);
        let pid = GetProcessId(request.target.0);
        let mut owner = 0;
        if pid != 0
            && GetWindowThreadProcessId(hwnd, Some(&mut owner)) != 0
            && owner == pid
            && request.target.alive() == Some(true)
            && PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)).is_ok()
        {
            request.sent = true;
        }
    }
    BOOL(1)
}

#[derive(Default)]
pub struct Watch {
    // A queued WM_CLOSE may be ignored. Do not send it on every poll.
    attempted: HashSet<(u32, u64)>,
}

#[derive(Default)]
pub struct Status {
    pub running: bool,
    pub notice: Option<&'static str>,
}

impl Watch {
    fn check<T: Target>(
        &self,
        target: Option<&T>,
        key: Option<(u32, u64)>,
        close: bool,
        next: &mut HashSet<(u32, u64)>,
    ) -> Outcome {
        let Some(target) = target else { return Outcome::Unverified };
        let send = close && key.is_some_and(|k| !self.attempted.contains(&k));
        let outcome = inspect(target, send);
        if !close || matches!(outcome, Outcome::Gone | Outcome::Unverified) {
            return outcome;
        }
        if let Some(key) = key {
            next.insert(key);
        }
        if send { outcome } else { Outcome::StillRunning }
    }

    pub fn poll(&mut self, close: bool) -> Status {
        let mut status = Status::default();
        let mut attempted = HashSet::new();
        find(|pid, name| {
            if !name.eq_ignore_ascii_case("FnKey.exe") {
                return false;
            }
            let process = Process::open(pid);
            let key = process.as_ref().and_then(Process::created).map(|time| (pid, time));
            match self.check(process.as_ref(), key, close, &mut attempted) {
                Outcome::Gone => (),
                Outcome::Unverified => {
                    status.notice = Some(
                        "An FnKey.exe process could not be verified as the original Control Center. It was left alone.",
                    )
                }
                Outcome::Running => status.running = true,
                Outcome::Requested => {
                    status.running = true;
                    status.notice.get_or_insert(
                        "Asked the original Control Center to close. Waiting for it to exit.",
                    );
                }
                Outcome::StillRunning => {
                    status.running = true;
                    status.notice = Some(
                        "The original Control Center is still running. Close it manually to avoid conflicting settings.",
                    );
                }
            }
            false
        });
        self.attempted = attempted;
        status
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Fake {
        identity: Option<Identity>,
        alive: Cell<bool>,
        exit_during_check: bool,
        accepts: bool,
        requests: Cell<u32>,
    }

    impl Fake {
        fn new() -> Self {
            Self {
                identity: Some(Identity {
                    family: FAMILY.into(),
                    store: true,
                    root: r"C:\Apps\Clevo".into(),
                    image: r"C:\Apps\Clevo\FnKey\FnKey.exe".into(),
                }),
                alive: Cell::new(true),
                exit_during_check: false,
                accepts: true,
                requests: Cell::new(0),
            }
        }
    }

    impl Target for Fake {
        fn identity(&self) -> Option<Identity> {
            if self.exit_during_check {
                self.alive.set(false);
            }
            self.identity.clone()
        }
        fn alive(&self) -> Option<bool> {
            Some(self.alive.get())
        }
        fn request_close(&self) -> bool {
            assert!(self.alive.get());
            self.requests.set(self.requests.get() + 1);
            self.accepts
        }
    }

    #[test]
    fn inaccessible_process_is_left_alone() {
        let mut next = HashSet::new();
        assert_eq!(
            Watch::default().check::<Fake>(None, None, true, &mut next),
            Outcome::Unverified
        );
        assert!(next.is_empty());
    }

    #[test]
    fn repeat_polls_and_reused_pids_require_a_verified_instance() {
        let mut watch = Watch::default();
        let mut fake = Fake::new();
        let mut poll = |target: &Fake, time| {
            let mut next = HashSet::new();
            let outcome = watch.check(Some(target), Some((42, time)), true, &mut next);
            watch.attempted = next;
            outcome
        };
        assert_eq!(poll(&fake, 1), Outcome::Requested);
        assert_eq!(poll(&fake, 1), Outcome::StillRunning);
        assert_eq!(poll(&fake, 2), Outcome::Requested);
        fake.identity = None;
        assert_eq!(poll(&fake, 3), Outcome::Unverified);
        assert_eq!(fake.requests.get(), 2);
    }

    #[test]
    fn a_matching_filename_alone_never_authorizes_shutdown() {
        for change in 0..5 {
            let mut fake = Fake::new();
            let id = fake.identity.as_mut().unwrap();
            match change {
                0 => id.image = r"C:\Downloads\FnKey.exe".into(),
                1 => id.family = "DifferentPublisher".into(),
                2 => id.store = false,
                3 => id.image = r"C:\Apps\Clevo-copy\FnKey\FnKey.exe".into(),
                _ => fake.identity = None,
            }
            assert_eq!(inspect(&fake, true), Outcome::Unverified);
            assert_eq!(fake.requests.get(), 0);
        }
    }

    #[test]
    fn exit_during_identity_check_never_targets_a_new_process() {
        let mut fake = Fake::new();
        fake.exit_during_check = true;
        assert_eq!(inspect(&fake, true), Outcome::Gone);
        assert_eq!(fake.requests.get(), 0);
    }

    #[test]
    fn only_a_verified_live_target_receives_a_graceful_request() {
        let mut fake = Fake::new();
        assert_eq!(inspect(&fake, false), Outcome::Running);
        assert_eq!(fake.requests.get(), 0);
        assert_eq!(inspect(&fake, true), Outcome::Requested);
        fake.accepts = false;
        assert_eq!(inspect(&fake, true), Outcome::StillRunning);
        assert_eq!(fake.requests.get(), 2);
    }
}
