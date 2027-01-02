//! One thread owns the firmware and answers one request at a time, with a time limit.
//! It is also the one place that keeps commands away from other laptop models.

use super::{
    Block, Error, Firmware,
    commands::{Query, Read, Write, Zone},
};
use crate::os::log;
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicU8, Ordering::SeqCst},
        mpsc::{Sender, SyncSender, channel, sync_channel},
    },
    thread,
    time::Duration,
};

const TIME_LIMIT: Duration = Duration::from_secs(5);
const KEY_TRIES: u8 = 5;

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) enum Request {
    Read(Read),
    Query(Query),
    Write(Write),
    /// A colour of a moving light: many a second, so the log keeps quiet about them.
    Paint(Zone, [u8; 3]),
    ReportKeys,
}

impl Request {
    /// The only things asked of a laptop this app does not know: temperatures, and what it supports.
    pub(super) fn is_harmless(&self) -> bool {
        matches!(self, Self::Read(Read::Sensors) | Self::Query(Query::Capabilities))
    }

    /// What the log says about it. Nothing for a read: there is one every second.
    fn change(&self) -> Option<String> {
        match self {
            Self::Read(_) | Self::Query(_) | Self::Paint(..) => None,
            Self::Write(command) => Some(format!("{command:?}")),
            Self::ReportKeys => Some("ReportKeys".into()),
        }
    }
}

// Where a request is. It is either started or given up, never both.
const WAITING: u8 = 0;
const STARTED: u8 = 1;
const GIVEN_UP: u8 = 2;

fn moves(state: &AtomicU8, to: u8) -> bool {
    state.compare_exchange(WAITING, to, SeqCst, SeqCst).is_ok()
}

struct Job {
    generation: u64,
    request: Request,
    state: Arc<AtomicU8>,
    reply: Sender<Result<Block, Error>>,
}

#[derive(Clone, Default, serde::Serialize)]
pub struct Health {
    pub connected: bool,
    pub last_read_ms: Option<u64>,
    pub uncertain: bool,
    /// Comparison after an interrupted write. Never presented as an acknowledgement.
    pub readback_matches: Option<bool>,
    pub generation: u64,
    pub problem: Option<String>,
}

impl Health {
    fn disconnect(&mut self, reason: &Error) {
        if self.problem.is_none() {
            self.generation += 1;
        }
        self.problem = Some(reason.to_string());
        self.connected = false;
    }

    fn ready(&mut self) {
        self.connected = true;
        self.problem = None;
    }
}

pub struct Queue {
    jobs: SyncSender<Job>,
    health: Arc<Mutex<Health>>,
    time_limit: Duration,
}

// Only this owner calls the adapter. A stalled owner is never replaced while it
// might still issue a write. Recovery uses observations, never the old request.
fn reconcile(
    f: &impl Firmware,
    watch_only: bool,
    uncertain: Option<Write>,
) -> Result<Option<bool>, Error> {
    f.query(Query::Capabilities)?;
    if !watch_only {
        let table = f.read(Read::FanCurve)?;
        let limit = f.query(Query::ChargeLimit)?;
        let keys = f.query(Query::KeyLocks)?;
        let limit = super::decode::charge_limit(&limit).ok_or(Error::Disconnected)?;
        let keys = super::decode::key_locks(&keys).ok_or(Error::Disconnected)?;
        if !crate::curve::is_known(&table) {
            return Err(Error::Disconnected);
        }
        return Ok(match uncertain {
            Some(Write::KeyLocks(bytes)) => Some(keys.raw == bytes),
            Some(Write::FanCurve(curve)) => Some(curve.is_in(&table)),
            Some(Write::ChargeLimit { on, start, stop }) => {
                Some(limit.on == on && (!on || (limit.start_pct, limit.stop_pct) == (start, stop)))
            }
            _ => None,
        });
    }
    Ok(None)
}

impl Queue {
    pub fn start<F: Firmware>(open: impl FnOnce() -> Result<F, Error> + Send + 'static) -> Self {
        Self::once(open, false)
    }

    pub fn watch_only<F: Firmware>(
        open: impl FnOnce() -> Result<F, Error> + Send + 'static,
    ) -> Self {
        Self::once(open, true)
    }

    fn once<F: Firmware>(
        open: impl FnOnce() -> Result<F, Error> + Send + 'static,
        watch_only: bool,
    ) -> Self {
        let mut first = Some(open);
        Self::run(move || first.take().ok_or(Error::Disconnected)?(), watch_only, false)
    }

    pub fn supervised<F: Firmware>(
        open: impl FnMut() -> Result<F, Error> + Send + 'static,
        watch_only: bool,
    ) -> Self {
        Self::run(open, watch_only, true)
    }

    fn run<F: Firmware>(
        mut open: impl FnMut() -> Result<F, Error> + Send + 'static,
        watch_only: bool,
        reload: bool,
    ) -> Self {
        let (jobs, inbox) = sync_channel::<Job>(32);
        let health = Arc::new(Mutex::new(Health::default()));
        let shared = health.clone();
        thread::spawn(move || {
            let lock = || shared.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut firmware = open();
            if reload {
                for delay in [100, 300] {
                    if firmware.is_ok() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(delay));
                    firmware = open();
                }
            }
            match &firmware {
                Ok(_) if lock().problem.is_none() => lock().ready(),
                Ok(_) => {}
                Err(e) => lock().disconnect(e),
            }
            let mut interrupted = None;
            let mut delay = Duration::from_millis(100);
            loop {
                // An open failure or late reply leaves all queued work invalid.
                // Retry only readback with capped backoff. Exit when the queue closes.
                if lock().problem.is_some() && (firmware.is_ok() || reload) {
                    let until = std::time::Instant::now() + delay;
                    loop {
                        match inbox.recv_timeout(
                            until.saturating_duration_since(std::time::Instant::now()),
                        ) {
                            Ok(job) => {
                                let _ = job.reply.send(Err(Error::Disconnected));
                            }
                            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
                            Err(_) => break,
                        }
                        if std::time::Instant::now() >= until {
                            break;
                        }
                    }
                    if reload {
                        drop(firmware);
                        firmware = open();
                    }
                    match firmware
                        .as_ref()
                        .map_err(Clone::clone)
                        .and_then(|f| reconcile(f, watch_only, interrupted))
                    {
                        Ok(matches) => {
                            let mut h = lock();
                            if interrupted.take().is_some() {
                                h.readback_matches = matches;
                            }
                            h.last_read_ms = Some(crate::history::now());
                            h.ready();
                            delay = Duration::from_millis(100);
                        }
                        Err(e) => {
                            lock().disconnect(&e);
                            delay = (delay * 2).min(Duration::from_secs(30));
                        }
                    }
                    continue;
                }
                let Ok(Job { request, state, reply, generation }) = inbox.recv() else { break };
                {
                    let h = lock();
                    if generation != h.generation || !h.connected {
                        let _ = reply.send(Err(firmware
                            .as_ref()
                            .err()
                            .cloned()
                            .unwrap_or(Error::Disconnected)));
                        continue;
                    }
                    if !moves(&state, STARTED) {
                        continue;
                    }
                }
                let read = matches!(request, Request::Read(_) | Request::Query(_));
                let change = request.change();
                let write = match &request {
                    Request::Write(cmd) => Some(*cmd),
                    _ => None,
                };
                let result = match (&firmware, request) {
                    (_, request) if watch_only && !request.is_harmless() => Err(Error::OtherLaptop),
                    (Ok(f), Request::Read(command)) => f.read(command),
                    (Ok(f), Request::Query(function)) => f.query(function),
                    (Ok(f), Request::Write(command)) => f.write(command).map(|()| [0; 256]),
                    (Ok(f), Request::Paint(zone, rgb)) => {
                        f.write(Write::Colour(zone, rgb)).map(|()| [0; 256])
                    }
                    (Ok(f), Request::ReportKeys) => f.report_keys().map(|()| [0; 256]),
                    (Err(e), _) => Err(e.clone()),
                };
                let mut h = lock();
                let late = generation != h.generation;
                if !read && (late || matches!(result, Err(Error::Unfinished))) {
                    interrupted = write;
                    h.readback_matches = None;
                }
                if !late && result.is_ok() && read {
                    h.last_read_ms = Some(crate::history::now());
                }
                if matches!(result, Err(Error::Unfinished)) && reload {
                    h.uncertain |= !read;
                    h.disconnect(&Error::Unfinished);
                }
                if matches!(result, Err(Error::Disconnected | Error::Library(_))) {
                    h.disconnect(result.as_ref().unwrap_err());
                }
                let _ = reply.send(result.clone());
                drop(h);
                if let Some(change) = change {
                    log::line(match &result {
                        _ if late => format!("late reply for {change}, checking firmware"),
                        Ok(_) => format!("sent {change}"),
                        Err(why) => format!("{change} failed: {why}"),
                    });
                }
            }
        });
        Self { jobs, health, time_limit: TIME_LIMIT }
    }

    pub fn health(&self) -> Health {
        self.health.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }

    pub fn read(&self, command: Read) -> Result<Block, Error> {
        self.ask(Request::Read(command))
    }

    pub fn query(&self, function: Query) -> Result<Block, Error> {
        self.ask(Request::Query(function))
    }

    pub fn write(&self, command: Write) -> Result<(), Error> {
        self.ask(Request::Write(command)).map(drop)
    }

    pub fn paint(&self, zone: Zone, rgb: [u8; 3]) -> Result<(), Error> {
        self.ask(Request::Paint(zone, rgb)).map(drop)
    }

    /// Tried a few times, because right after a start the firmware may not be ready.
    pub fn report_keys(&self, pause: Duration) -> Result<(), Error> {
        for _ in 1..KEY_TRIES {
            match self.ask(Request::ReportKeys) {
                Ok(_) => return Ok(()),
                Err(e @ (Error::OtherLaptop | Error::Unfinished | Error::Disconnected)) => {
                    return Err(e);
                }
                Err(_) => {}
            }
            thread::sleep(pause);
        }
        self.ask(Request::ReportKeys).map(drop)
    }

    fn ask(&self, request: Request) -> Result<Block, Error> {
        let (reply, answer) = channel();
        let change = request.change();
        let state = Arc::new(AtomicU8::new(WAITING));
        let h = self.health();
        if h.problem.is_some() {
            return Err(Error::Disconnected);
        }
        let write = !matches!(request, Request::Read(_) | Request::Query(_));
        let job = Job { generation: h.generation, request, state: state.clone(), reply };
        if let Err(e) = self.jobs.try_send(job) {
            if matches!(e, std::sync::mpsc::TrySendError::Full(_)) {
                return Err(Error::Timeout);
            }
            self.health.lock().unwrap().disconnect(&Error::Disconnected);
            return Err(Error::Disconnected);
        }
        answer.recv_timeout(self.time_limit).unwrap_or_else(|_| {
            let mut health = self.health.lock().unwrap();
            if let Ok(result) = answer.try_recv() {
                return result;
            }
            if moves(&state, GIVEN_UP) {
                if !health.connected {
                    health.disconnect(&Error::Disconnected);
                }
                drop(health);
                if let Some(change) = change {
                    log::line(format!("{change} dropped: the firmware is busy"));
                }
                return Err(Error::Timeout);
            }
            health.disconnect(&Error::Unfinished);
            health.uncertain |= write;
            Err(Error::Unfinished)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::firmware::{commands::FanMode, mock::Mock};

    struct Slow;
    impl Firmware for Slow {
        fn read(&self, _: Read) -> Result<Block, Error> {
            thread::sleep(Duration::from_millis(300));
            Ok([0; 256])
        }
        fn query(&self, _: Query) -> Result<Block, Error> {
            Ok([7; 256])
        }
        fn write(&self, _: Write) -> Result<(), Error> {
            Ok(())
        }
        fn report_keys(&self) -> Result<(), Error> {
            Ok(())
        }
    }

    #[test]
    fn recovery_compares_observed_values_without_replaying_the_write() {
        let mock = Mock::default();
        let wanted = Write::ChargeLimit { on: true, start: 50, stop: 60 };
        assert_eq!(reconcile(&mock, false, Some(wanted)), Ok(Some(false)));
        mock.write(wanted).unwrap();
        assert_eq!(reconcile(&mock, false, Some(wanted)), Ok(Some(true)));
        assert_eq!(reconcile(&mock, false, Some(Write::Fan(FanMode::Maximum))), Ok(None));
        assert_eq!(*mock.written.lock().unwrap(), [wanted]);
    }

    #[test]
    fn retries_loading_then_records_a_read() {
        let mut attempts = 0;
        let q = Queue::supervised(
            move || {
                attempts += 1;
                if attempts < 3 {
                    Err(Error::Library("missing".into()))
                } else {
                    Ok(Mock::default())
                }
            },
            false,
        );
        q.read(Read::Sensors).unwrap();
        assert!(q.health().connected && q.health().last_read_ms.is_some());
    }

    #[test]
    fn exhausted_startup_retries_recover_after_a_later_probe() {
        let mut attempts = 0;
        let queue = Queue::supervised(
            move || {
                attempts += 1;
                if attempts <= 3 {
                    Err(Error::Library("missing".into()))
                } else {
                    Ok(Mock::default())
                }
            },
            false,
        );
        assert!(queue.read(Read::Sensors).is_err());
        assert!(queue.health().problem.is_some());
        for _ in 0..100 {
            if queue.health().connected {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(queue.read(Read::Sensors).is_ok());
        assert!(queue.health().problem.is_none());
    }

    #[test]
    fn replacement_waits_for_exclusive_ownership_and_does_not_replay() {
        struct Lost {
            active: Arc<AtomicU8>,
            mock: Mock,
        }
        impl Drop for Lost {
            fn drop(&mut self) {
                self.active.fetch_sub(1, SeqCst);
            }
        }
        impl Firmware for Lost {
            fn read(&self, cmd: Read) -> Result<Block, Error> {
                self.mock.read(cmd)
            }
            fn query(&self, cmd: Query) -> Result<Block, Error> {
                self.mock.query(cmd)
            }
            fn report_keys(&self) -> Result<(), Error> {
                Ok(())
            }
            fn write(&self, cmd: Write) -> Result<(), Error> {
                self.mock.write(cmd)?;
                Err(Error::Unfinished)
            }
        }
        let active = Arc::new(AtomicU8::new(0));
        let written = Arc::new(Mutex::new(Vec::new()));
        let writes = written.clone();
        let queue = Queue::supervised(
            move || {
                assert_eq!(active.fetch_add(1, SeqCst), 0);
                let mut mock = Mock::default();
                mock.written = writes.clone();
                Ok(Lost { active: active.clone(), mock })
            },
            false,
        );
        let cmd = Write::Fan(FanMode::Automatic);
        assert_eq!(queue.write(cmd), Err(Error::Unfinished));
        assert_eq!(queue.write(cmd), Err(Error::Disconnected));
        for _ in 0..100 {
            if queue.health().connected {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(queue.query(Query::Capabilities).is_ok());
        assert_eq!(*written.lock().unwrap(), [cmd]);
        assert!(queue.health().uncertain);
    }

    #[test]
    fn a_hung_write_quarantines_the_owner_until_readback() {
        struct Hung(Mock, std::sync::mpsc::Receiver<()>);
        impl Firmware for Hung {
            fn read(&self, cmd: Read) -> Result<Block, Error> {
                self.0.read(cmd)
            }
            fn query(&self, cmd: Query) -> Result<Block, Error> {
                self.0.query(cmd)
            }
            fn report_keys(&self) -> Result<(), Error> {
                Ok(())
            }
            fn write(&self, cmd: Write) -> Result<(), Error> {
                self.0.write(cmd)?;
                self.1.recv().unwrap();
                Ok(())
            }
        }
        let mock = Mock::default();
        let written = mock.written.clone();
        let (resume, paused) = channel();
        let mut q = Queue::start(|| Ok(Hung(mock, paused)));
        q.time_limit = Duration::from_millis(100);
        let command = Write::Fan(FanMode::Automatic);
        assert_eq!(q.write(command), Err(Error::Unfinished));
        assert!(!q.health().connected);
        assert_eq!(q.write(command), Err(Error::Disconnected));
        resume.send(()).unwrap();
        for _ in 0..100 {
            if q.health().connected {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(q.health().connected);
        assert!(q.health().uncertain);
        assert_eq!(*written.lock().unwrap(), [command]);
    }

    #[test]
    fn a_slow_call_times_out_and_the_next_one_still_works() {
        let mut queue = Queue::watch_only(|| Ok(Slow));
        queue.time_limit = Duration::from_millis(20);
        assert_eq!(queue.read(Read::Sensors), Err(Error::Unfinished));
        thread::sleep(Duration::from_millis(550));
        queue.time_limit = Duration::from_secs(5);
        assert_eq!(queue.query(Query::Capabilities), Ok([7; 256]));
    }

    #[test]
    fn a_given_up_write_is_never_sent() {
        struct Busy(Mock);
        impl Firmware for Busy {
            fn read(&self, command: Read) -> Result<Block, Error> {
                thread::sleep(Duration::from_millis(200));
                self.0.read(command)
            }
            fn query(&self, function: Query) -> Result<Block, Error> {
                self.0.query(function)
            }
            fn write(&self, command: Write) -> Result<(), Error> {
                self.0.write(command)
            }
            fn report_keys(&self) -> Result<(), Error> {
                self.0.report_keys()
            }
        }
        let mock = Mock::default();
        let written = mock.written.clone();
        let mut queue = Queue::start(|| Ok(Busy(mock)));
        queue.time_limit = Duration::from_millis(20);
        assert_eq!(queue.read(Read::Sensors), Err(Error::Unfinished));
        assert_eq!(queue.write(Write::Fan(FanMode::Maximum)), Err(Error::Disconnected));
        thread::sleep(Duration::from_millis(650));
        queue.time_limit = Duration::from_secs(5);
        queue.write(Write::Fan(FanMode::Automatic)).unwrap();
        assert_eq!(*written.lock().unwrap(), [Write::Fan(FanMode::Automatic)]);
    }

    #[test]
    fn a_queued_timeout_does_not_reach_the_device() {
        let queue = Queue::start(|| {
            thread::sleep(Duration::from_millis(150));
            Ok(Mock::default())
        });
        let mut queue = queue;
        queue.time_limit = Duration::from_millis(15);
        assert_eq!(queue.write(Write::Fan(FanMode::Maximum)), Err(Error::Timeout));
        assert!(!queue.health().uncertain);
    }

    #[test]
    fn another_laptop_is_only_watched() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let queue = Queue::watch_only(|| Ok(mock));
        assert!(queue.read(Read::Sensors).is_ok());
        assert!(queue.query(Query::Capabilities).is_ok());
        let refused = Error::OtherLaptop;
        assert_eq!(queue.read(Read::FanCurve), Err(refused.clone()));
        for query in [Query::KeyLocks, Query::ChargeLimit] {
            assert_eq!(queue.query(query), Err(refused.clone()));
        }
        assert_eq!(queue.report_keys(Duration::ZERO), Err(refused.clone()));
        assert_eq!(queue.write(Write::Fan(FanMode::Automatic)), Err(refused));
        assert!(written.lock().unwrap().is_empty());
    }

    #[test]
    fn writes_reach_the_firmware_in_order() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let queue = Queue::start(|| Ok(mock));
        let sent = [Write::Fan(FanMode::Maximum), Write::Fan(FanMode::Automatic)];
        for command in sent {
            queue.write(command).unwrap();
        }
        assert_eq!(*written.lock().unwrap(), sent);
    }

    #[test]
    fn asking_for_the_keys_is_tried_five_times() {
        let try_after = |failures: u8| {
            let mut mock = Mock::default();
            mock.keys_fail = failures.into();
            Queue::start(|| Ok(mock)).report_keys(Duration::ZERO)
        };
        assert_eq!(try_after(0), Ok(()));
        assert_eq!(try_after(4), Ok(()));
        assert!(try_after(5).is_err());
    }

    #[test]
    fn a_failed_one_shot_start_reports_the_load_error() {
        let queue = Queue::start(|| Err::<Slow, _>(Error::Library("missing".into())));
        assert!(queue.read(Read::Sensors).is_err());
        assert!(queue.health().problem.unwrap().contains("missing"));
    }
}
