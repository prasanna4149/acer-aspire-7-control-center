//! One thread owns the firmware and answers one request at a time, with a time limit.
//! It is also the one place that keeps commands away from other laptop models.

use super::{
    Block, Error, Firmware,
    commands::{Query, Read, Write, Zone},
};
use crate::os::log;
use std::{
    sync::{
        Arc,
        atomic::{AtomicU8, Ordering::SeqCst},
        mpsc::{Sender, channel},
    },
    thread,
    time::Duration,
};

const TIME_LIMIT: Duration = Duration::from_secs(5);
const KEY_TRIES: u8 = 5;

enum Request {
    Read(Read),
    Query(Query),
    Write(Write),
    /// A colour of a moving light: many a second, so the log keeps quiet about them.
    Paint(Zone, [u8; 3]),
    ReportKeys,
}

impl Request {
    /// The only things asked of a laptop this app does not know: temperatures, and what it supports.
    fn is_harmless(&self) -> bool {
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
    request: Request,
    state: Arc<AtomicU8>,
    reply: Sender<Result<Block, Error>>,
}

pub struct Queue {
    jobs: Sender<Job>,
    time_limit: Duration,
}

impl Queue {
    /// `open` runs on the firmware thread. If it fails, every request returns that error.
    pub fn start<F: Firmware>(open: impl FnOnce() -> Result<F, Error> + Send + 'static) -> Self {
        Self::run(open, false)
    }

    /// For another laptop model: nothing is changed, whatever the rest of the app asks for.
    pub fn watch_only<F: Firmware>(
        open: impl FnOnce() -> Result<F, Error> + Send + 'static,
    ) -> Self {
        Self::run(open, true)
    }

    fn run<F: Firmware>(
        open: impl FnOnce() -> Result<F, Error> + Send + 'static,
        watch_only: bool,
    ) -> Self {
        let (jobs, inbox) = channel::<Job>();
        thread::spawn(move || {
            let firmware = open();
            for Job { request, state, reply } in inbox {
                if !moves(&state, STARTED) {
                    continue;
                }
                let change = request.change();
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
                if let Some(change) = change {
                    log::line(match &result {
                        Ok(_) => format!("sent {change}"),
                        Err(why) => format!("{change} failed: {why}"),
                    });
                }
                // The caller may have given up already.
                let _ = reply.send(result);
            }
        });
        Self { jobs, time_limit: TIME_LIMIT }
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
                Err(Error::OtherLaptop) => return Err(Error::OtherLaptop),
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
        let job = Job { request, state: state.clone(), reply };
        self.jobs.send(job).map_err(|_| Error::Timeout)?;
        answer.recv_timeout(self.time_limit).unwrap_or_else(|_| {
            if moves(&state, GIVEN_UP) {
                if let Some(change) = change {
                    log::line(format!("{change} dropped: the firmware is busy"));
                }
                return Err(Error::Timeout);
            }
            // The answer may have come in this very moment.
            answer.try_recv().unwrap_or(Err(Error::Unfinished))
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
    fn a_slow_call_times_out_and_the_next_one_still_works() {
        let mut queue = Queue::start(|| Ok(Slow));
        queue.time_limit = Duration::from_millis(20);
        assert_eq!(queue.read(Read::Sensors), Err(Error::Unfinished));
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
        assert_eq!(queue.write(Write::Fan(FanMode::Maximum)), Err(Error::Timeout));
        queue.time_limit = Duration::from_secs(5);
        queue.write(Write::Fan(FanMode::Automatic)).unwrap();
        assert_eq!(*written.lock().unwrap(), [Write::Fan(FanMode::Automatic)]);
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
    fn a_failed_start_is_reported_on_every_call() {
        let queue = Queue::start(|| Err::<Slow, _>(Error::Library("missing".into())));
        assert_eq!(queue.read(Read::Sensors), Err(Error::Library("missing".into())));
    }
}
