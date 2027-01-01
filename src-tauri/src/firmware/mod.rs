//! Access to the laptop firmware. See docs/hardware/README.md.

pub mod commands;
pub mod decode;
pub mod mock;
pub mod queue;
pub mod real;

use commands::{Query, Read};
use std::fmt;

/// Every reply is a block of this size.
pub type Block = [u8; 256];

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// The vendor DLL is missing or is not the expected one.
    Library(String),
    /// The firmware did not accept the command.
    Rejected { command: i32, code: i32 },
    /// No answer in time.
    Timeout,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library(reason) => write!(f, "vendor library: {reason}"),
            Self::Rejected { command, code } => write!(f, "command {command} returned {code}"),
            Self::Timeout => write!(f, "no answer in time"),
        }
    }
}

/// Read-only for now. Writes are added in phase 2, each with a read-back.
pub trait Firmware {
    fn read(&self, command: Read) -> Result<Block, Error>;
    fn query(&self, function: Query) -> Result<Block, Error>;
}
