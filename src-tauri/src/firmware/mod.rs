//! Access to the laptop firmware. See docs/hardware/README.md.

pub mod commands;
pub mod decode;
pub mod mock;
pub mod owner;
pub mod queue;
pub mod real;

use commands::{Query, Read, Write};
use std::fmt;

/// Every reply is a block of this size.
pub type Block = [u8; 256];

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Error {
    /// The vendor DLL is missing or is not the expected one.
    Library(String),
    /// The firmware did not accept the command.
    Rejected {
        command: i32,
        code: i32,
    },
    /// No answer in time, and the command was not sent.
    Timeout,
    Disconnected,
    /// No answer in time, but the command had already gone out.
    Unfinished,
    /// Another laptop model: this app only watches it.
    OtherLaptop,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library(reason) => write!(f, "vendor library: {reason}"),
            Self::Rejected { command, code } => write!(f, "command {command} returned {code}"),
            Self::Disconnected => write!(f, "Firmware unavailable. Writes paused."),
            Self::Timeout => write!(f, "no answer in time, so nothing was sent"),
            Self::Unfinished => write!(f, "no answer in time. It may still finish"),
            Self::OtherLaptop => write!(f, "this is another laptop model, so nothing was sent"),
        }
    }
}

/// Power and fan mode cannot be read back: the command number in the reply is the only confirmation.
pub trait Firmware {
    fn read(&self, command: Read) -> Result<Block, Error>;
    fn query(&self, function: Query) -> Result<Block, Error>;
    fn write(&self, command: Write) -> Result<(), Error>;
    /// Asks the laptop to report its Fn and lock keys. It forgets this when it is switched off.
    fn report_keys(&self) -> Result<(), Error>;
}
