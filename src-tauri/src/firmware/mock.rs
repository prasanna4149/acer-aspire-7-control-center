//! Replays recorded readings, so the app and tests run without touching the laptop.
//! Start the app with `CC_MOCK=1` to use it.

use super::{
    Block, Error, Firmware,
    commands::{Query, REPORT_KEYS, Read, Write},
};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicU8, Ordering},
};

// Recorded on 31 Dec 2026, docs/data/laptop. The rest of each block is zero.
const SENSORS: [u8; 26] = [
    0x00, 0x00, 0x04, 0x02, 0x04, 0x17, 0x00, 0x00, 0xc4, 0x3d, 0x5b, 0x01, 0x01, 0x3f, 0x00, 0x00,
    0x47, 0x2e, 0x37, 0x47, 0x2a, 0x2e, 0x00, 0x2a, 0x00, 0x01,
];
const CAPABILITIES: [u8; 25] = [
    0x01, 0x00, 0x25, 0x00, 0x69, 0x04, 0x53, 0x00, 0x02, 0x70, 0x1c, 0x02, 0x00, 0x93, 0x08, 0x02,
    0x00, 0x00, 0x00, 0x40, 0x00, 0x08, 0x00, 0x00, 0x08,
];
// Recorded fan table: the curve this laptop ships with.
const FAN_CURVE: [u8; 32] = [
    0x00, 0x00, 0x00, 0x00, 0xc8, 0x00, 0x00, 0xc8, 0x00, 0x00, 0xc8, 0x00, 0x02, 0x00, 0x08, 0x06,
    0x2d, 0x47, 0x3c, 0x80, 0x50, 0xa8, 0x64, 0xff, 0x2d, 0x47, 0x3c, 0x94, 0x50, 0xa8, 0x63, 0xff,
];
// On, 70 to 80%, then the allowed starts at 16 and stops at 32.
const CHARGE_LIMIT: [u8; 37] = [
    1, 70, 80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 40, 50, 60, 70, 80, 95, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 60, 70, 80, 90, 100,
];

// Fn lock off, Windows key not locked, no swap.
const KEY_LOCKS: [u8; 5] = [2, 1, 2, 0, 0];

#[derive(Default)]
pub struct Mock {
    /// The writes that would have reached the laptop.
    pub written: Arc<Mutex<Vec<Write>>>,
    /// The charge limit last written, so that reading it back works.
    limit: Mutex<Option<[u8; 3]>>,
    locks: Mutex<Option<[u8; 5]>>,
    /// The points last written. Like the laptop, a power mode change forgets them.
    curve: Mutex<Option<[u8; 8]>>,
    /// Acts like a laptop that does not keep a curve.
    pub drops_curve: bool,
    /// How often the next calls to report the keys fail.
    pub keys_fail: AtomicU8,
    #[cfg(test)]
    pub reject_auto_once: std::sync::atomic::AtomicBool,
}

impl Firmware for Mock {
    fn read(&self, command: Read) -> Result<Block, Error> {
        Ok(match command {
            Read::Sensors => block(&SENSORS),
            Read::FanCurve => {
                let mut table = block(&FAN_CURVE);
                if let Some(points) = self.curve.lock().ok().and_then(|c| *c) {
                    table[18..22].copy_from_slice(&points[..4]);
                    table[26..30].copy_from_slice(&points[4..]);
                }
                table
            }
        })
    }

    fn query(&self, function: Query) -> Result<Block, Error> {
        Ok(match function {
            Query::Capabilities => block(&CAPABILITIES),
            Query::KeyLocks => block(&self.locks.lock().ok().and_then(|l| *l).unwrap_or(KEY_LOCKS)),
            Query::ChargeLimit => {
                let mut reply = block(&CHARGE_LIMIT);
                if let Some(limit) = self.limit.lock().ok().and_then(|l| *l) {
                    reply[..3].copy_from_slice(&limit);
                }
                reply
            }
        })
    }

    fn write(&self, command: Write) -> Result<(), Error> {
        #[cfg(test)]
        if command == Write::Fan(super::commands::FanMode::Automatic)
            && self.reject_auto_once.swap(false, Ordering::Relaxed)
        {
            return Err(Error::Rejected { command: 0, code: -1 });
        }
        if let (Write::ChargeLimit { on, start, stop }, Ok(mut limit)) =
            (command, self.limit.lock())
        {
            *limit = Some([u8::from(on), start, stop]);
        }
        if let (Write::KeyLocks(bytes), Ok(mut locks)) = (command, self.locks.lock()) {
            *locks = Some(bytes);
        }
        if let Ok(mut curve) = self.curve.lock() {
            match command {
                Write::FanCurve(new) if !self.drops_curve => {
                    *curve = new.bytes()[2..10].try_into().ok();
                }
                Write::Power(_) => *curve = None,
                _ => {}
            }
        }
        if let Ok(mut written) = self.written.lock() {
            written.push(command);
        }
        Ok(())
    }

    fn report_keys(&self) -> Result<(), Error> {
        let left = self.keys_fail.load(Ordering::Relaxed);
        self.keys_fail.store(left.saturating_sub(1), Ordering::Relaxed);
        if left == 0 { Ok(()) } else { Err(Error::Rejected { command: REPORT_KEYS, code: -2 }) }
    }
}

fn block(start: &[u8]) -> Block {
    let mut block = [0; 256];
    block[..start.len()].copy_from_slice(start);
    block
}
