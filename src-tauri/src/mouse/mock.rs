//! A pretend mouse that understands the same packets. Its memory is a recorded one.

use super::{
    link::{Packet, Wire},
    memory::{Memory, SIZE},
};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

pub const SAMPLE: &Memory = include_bytes!("sample.bin");

#[derive(Default)]
pub struct Inside {
    pub memory: Vec<u8>,
    /// Blocks stored so far.
    #[cfg(test)]
    pub stored: usize,
    /// Every packet that is not part of reading.
    #[cfg(test)]
    pub sent: Vec<Packet>,
    /// The cable is pulled after this many more stored blocks.
    pub breaks_after: Option<usize>,
    /// How often the cable was pulled. What was opened before that stays dead.
    pulls: usize,
    /// Stores a wrong byte, as a broken mouse would.
    #[cfg(test)]
    pub broken: bool,
}

/// Copies share the same mouse, as if it was opened again.
#[derive(Clone)]
pub struct Mock {
    pub inside: Arc<Mutex<Inside>>,
    draft: [u8; 8],
    answer: u8,
    pulls: usize,
}

impl Default for Mock {
    fn default() -> Self {
        let inside = Inside { memory: SAMPLE.to_vec(), ..Default::default() };
        Self { inside: Arc::new(Mutex::new(inside)), draft: [0; 8], answer: 0, pulls: 0 }
    }
}

impl Mock {
    pub fn pull_after(&self, blocks: Option<usize>) {
        if let Ok(mut inside) = self.inside.lock() {
            inside.breaks_after = blocks;
            inside.pulls += usize::from(blocks == Some(0));
        }
    }

    /// As opening the real one: good until the cable is pulled.
    pub fn open(&self) -> Self {
        Self { pulls: self.inside.lock().map_or(0, |inside| inside.pulls), ..self.clone() }
    }

    pub fn plugged_in(&self) -> bool {
        self.inside.lock().is_ok_and(|inside| inside.breaks_after != Some(0))
    }
}

impl Wire for Mock {
    fn pause(&self) -> Duration {
        Duration::ZERO
    }

    fn send(&mut self, packet: Packet) -> Result<(), String> {
        let mut inside = self.inside.lock().map_err(|e| e.to_string())?;
        if inside.breaks_after == Some(0) || inside.pulls != self.pulls {
            return Err("the mouse is not plugged in".into());
        }
        let [7, command, step, index, low, high, value, _] = packet else {
            return Err("not a packet".into());
        };
        let index = usize::from(index & 7);
        let address = usize::from(u16::from_le_bytes([low, high]));
        match (command, step) {
            (0x18, 3) => self.draft[index] = value,
            (0x18, 5) => self.answer = inside.memory.get(address + index).copied().unwrap_or(0xff),
            (0x18, 9) if address + 8 <= SIZE => {
                inside.memory[address..address + 8].copy_from_slice(&self.draft);
                #[cfg(test)]
                if inside.broken {
                    inside.memory[address] ^= 1;
                }
                #[cfg(test)]
                {
                    inside.stored += 1;
                    inside.sent.push(packet);
                }
                inside.breaks_after = inside.breaks_after.map(|n| n - 1);
                inside.pulls += usize::from(inside.breaks_after == Some(0));
            }
            (0x18, 0) => {}
            #[cfg(test)]
            _ => inside.sent.push(packet),
            #[cfg(not(test))]
            _ => {}
        }
        Ok(())
    }

    fn receive(&mut self) -> Result<Packet, String> {
        let inside = self.inside.lock().map_err(|e| e.to_string())?;
        if inside.breaks_after == Some(0) || inside.pulls != self.pulls {
            return Err("the mouse is not plugged in".into());
        }
        Ok([7, self.answer, 0, 0, 0, 0, 0, 0])
    }
}
