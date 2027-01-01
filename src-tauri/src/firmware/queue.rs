//! One thread owns the firmware and answers one request at a time, with a time limit.

use super::{
    Block, Error, Firmware,
    commands::{Query, Read, Write},
};
use std::{
    sync::mpsc::{Sender, channel},
    thread,
    time::Duration,
};

const TIME_LIMIT: Duration = Duration::from_secs(5);
const KEY_TRIES: u8 = 5;

enum Request {
    Read(Read),
    Query(Query),
    Write(Write),
    ReportKeys,
}

pub struct Queue {
    jobs: Sender<(Request, Sender<Result<Block, Error>>)>,
    time_limit: Duration,
}

impl Queue {
    /// `open` runs on the firmware thread. If it fails, every request returns that error.
    pub fn start<F: Firmware>(open: impl FnOnce() -> Result<F, Error> + Send + 'static) -> Self {
        let (jobs, inbox) = channel::<(Request, Sender<Result<Block, Error>>)>();
        thread::spawn(move || {
            let firmware = open();
            for (request, reply) in inbox {
                let result = match (&firmware, request) {
                    (Ok(f), Request::Read(command)) => f.read(command),
                    (Ok(f), Request::Query(function)) => f.query(function),
                    (Ok(f), Request::Write(command)) => f.write(command).map(|()| [0; 256]),
                    (Ok(f), Request::ReportKeys) => f.report_keys().map(|()| [0; 256]),
                    (Err(e), _) => Err(e.clone()),
                };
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

    /// Tried a few times, because right after a start the firmware may not be ready.
    pub fn report_keys(&self, pause: Duration) -> Result<(), Error> {
        for _ in 1..KEY_TRIES {
            if self.ask(Request::ReportKeys).is_ok() {
                return Ok(());
            }
            thread::sleep(pause);
        }
        self.ask(Request::ReportKeys).map(drop)
    }

    fn ask(&self, request: Request) -> Result<Block, Error> {
        let (reply, answer) = channel();
        self.jobs.send((request, reply)).map_err(|_| Error::Timeout)?;
        answer.recv_timeout(self.time_limit).map_err(|_| Error::Timeout)?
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
        assert_eq!(queue.read(Read::Sensors), Err(Error::Timeout));
        queue.time_limit = Duration::from_secs(5);
        assert_eq!(queue.query(Query::Capabilities), Ok([7; 256]));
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
