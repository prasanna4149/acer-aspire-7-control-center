//! Private, unelevated child. One typed request in flight on inherited pipes.
//! A timed-out process must exit before the queue can open another one.
use super::{
    Block, Error, Firmware,
    commands::{Query, Read, Write},
    decode,
    mock::Mock,
    queue::Request,
    real::Real,
};
use std::{
    io::{BufRead, BufReader, Read as _},
    os::windows::process::CommandExt,
    process::{Child, Command, Stdio},
    sync::mpsc::{Receiver, sync_channel},
    thread,
    time::Duration,
};

pub const ARGUMENT: &str = "--firmware-owner";
const DEADLINE: Duration = Duration::from_secs(4);
type Reply = Result<Vec<u8>, Error>;

fn receive<T: serde::de::DeserializeOwned>(reader: &mut impl BufRead) -> Option<T> {
    let mut bytes = Vec::new();
    reader.take(4096).read_until(b'\n', &mut bytes).ok()?;
    if bytes.last() != Some(&b'\n') {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

fn send(writer: &mut impl std::io::Write, value: &impl serde::Serialize) -> std::io::Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    writer.write_all(&bytes)?;
    writer.flush()
}

pub struct Process {
    child: Child,
    replies: Receiver<Reply>,
}

impl Process {
    pub fn open() -> Result<Self, Error> {
        let exe = std::env::current_exe().map_err(|e| Error::Library(e.to_string()))?;
        let mut child = Command::new(exe)
            .arg(ARGUMENT)
            .creation_flags(0x08000000) // CREATE_NO_WINDOW
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| Error::Library(e.to_string()))?;
        let mut reader = BufReader::new(child.stdout.take().expect("piped stdout"));
        let (tx, replies) = sync_channel(1);
        let owner = Self { child, replies };
        thread::Builder::new()
            .spawn(move || {
                while let Some(reply) = receive(&mut reader) {
                    if tx.send(reply).is_err() {
                        break;
                    }
                }
            })
            .map_err(|_| Error::Disconnected)?;
        owner.replies.recv_timeout(DEADLINE).map_err(|_| Error::Disconnected)??;
        Ok(owner)
    }

    fn call(&self, request: Request) -> Result<Block, Error> {
        let mut pipe = self.child.stdin.as_ref().ok_or(Error::Disconnected)?;
        send(&mut pipe, &request).map_err(|_| Error::Unfinished)?;
        self.replies
            .recv_timeout(DEADLINE)
            .map_err(|_| Error::Unfinished)??
            .try_into()
            .map_err(|_| Error::Unfinished)
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        // The queue never starts the replacement until wait completes. The
        // named owner lock is a second barrier if the caller exits or wait fails.
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}

impl Firmware for Process {
    fn read(&self, cmd: Read) -> Result<Block, Error> {
        self.call(Request::Read(cmd))
    }
    fn query(&self, cmd: Query) -> Result<Block, Error> {
        self.call(Request::Query(cmd))
    }
    fn write(&self, cmd: Write) -> Result<(), Error> {
        self.call(Request::Write(cmd)).map(drop)
    }
    fn report_keys(&self) -> Result<(), Error> {
        self.call(Request::ReportKeys).map(drop)
    }
}

pub fn serve() {
    let mut out = std::io::stdout().lock();
    let mock = std::env::var_os("CC_MOCK");
    let known = mock.as_ref().map_or_else(crate::os::system::is_this_laptop, |v| v != "other");
    let _owner = if mock.is_none() {
        let Ok(guard) = crate::os::nvidia_power::SwitchGuard::owner() else {
            let _ = send(&mut out, &Reply::Err(Error::Disconnected));
            return;
        };
        Some(guard)
    } else {
        None
    };
    let firmware: Box<dyn Firmware> = if mock.is_some() {
        Box::new(Mock::default())
    } else {
        match Real::load() {
            Ok(f) => Box::new(f),
            Err(e) => {
                let _ = send(&mut out, &Reply::Err(e));
                return;
            }
        }
    };
    if send(&mut out, &Reply::Ok(Vec::new())).is_err() {
        return;
    }
    let mut input = std::io::stdin().lock();
    while let Some(request) = receive(&mut input) {
        let result = dispatch(&*firmware, known, request).map(|block| block.to_vec());
        if send(&mut out, &result).is_err() {
            break;
        }
    }
}

fn dispatch(f: &dyn Firmware, known: bool, request: Request) -> Result<Block, Error> {
    if !known && !request.is_harmless() {
        return Err(Error::OtherLaptop);
    }
    match request {
        Request::Read(cmd) => return f.read(cmd),
        Request::Query(cmd) => return f.query(cmd),
        Request::ReportKeys => f.report_keys()?,
        Request::Paint(zone, rgb) => f.write(Write::Colour(zone, rgb))?,
        Request::Write(cmd) => {
            // Recheck device-dependent constraints on this side of the pipe.
            let allowed = match cmd {
                Write::NvidiaPower(_) => false, // elevated switch helper only
                Write::FanCurve(_) => crate::curve::is_known(&f.read(Read::FanCurve)?),
                Write::KeyLocks(bytes) => decode::key_locks(&f.query(Query::KeyLocks)?)
                    .is_some_and(|k| {
                        k.raw[3..] == bytes[3..] && bytes[..3].iter().all(|b| matches!(b, 1 | 2))
                    }),
                Write::LightSleep(Some(s)) => s >= 5,
                Write::ChargeLimit { on: false, start, stop } => (start, stop) == (95, 100),
                Write::ChargeLimit { on: true, start, stop } => {
                    decode::charge_limit(&f.query(Query::ChargeLimit)?).is_some_and(|limit| {
                        start < stop && limit.starts.contains(&start) && limit.stops.contains(&stop)
                    })
                }
                _ => true,
            };
            if !allowed {
                return Err(Error::Library("firmware helper rejected invalid settings".into()));
            }
            f.write(cmd)?;
        }
    }
    Ok([0; 256])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helper_rechecks_commands_and_model() {
        let mock = Mock::default();
        let write = || Request::Write(Write::Camera(true));
        assert_eq!(dispatch(&mock, false, write()), Err(Error::OtherLaptop));
        assert!(dispatch(&mock, false, Request::Read(Read::Sensors)).is_ok());
        for cmd in [
            Write::NvidiaPower(false),
            Write::LightSleep(Some(1)),
            Write::KeyLocks([0; 5]),
            Write::ChargeLimit { on: true, start: 99, stop: 10 },
        ] {
            assert!(dispatch(&mock, true, Request::Write(cmd)).is_err());
        }
        assert!(mock.written.lock().unwrap().is_empty());
        let mut wire = Vec::new();
        send(&mut wire, &write()).unwrap();
        dispatch(&mock, true, receive(&mut wire.as_slice()).unwrap()).unwrap();
        assert_eq!(*mock.written.lock().unwrap(), [Write::Camera(true)]);
    }
}
