//! Switches the NVIDIA GPU off and on, for Power Saving. See docs/hardware/power-modes.md.
//!
//! Disabling a device needs admin rights, so the app starts itself again as `--nvidia off|on`: with a
//! task made by the installer (`gpu_task`), or else Windows asks for permission.
//! The disable is not kept after a restart, so restarting the laptop always brings the GPU back.

use super::{devices, elevate, gpu_task};
use crate::firmware::{Firmware, commands::Write, real::Real};
use std::{fmt, thread, time::Duration};
use windows::{
    Win32::Devices::DeviceAndDriverInstallation::{
        CM_DEVNODE_STATUS_FLAGS, CM_DISABLE_UI_NOT_OK, CM_Disable_DevNode, CM_Enable_DevNode,
        CM_Get_DevNode_Status, CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CM_PROB,
        CM_PROB_DISABLED, CR_SUCCESS,
    },
    core::{HSTRING, PCWSTR},
};

pub const ARGUMENT: &str = "--nvidia";

/// True while the platform device is disabled or the GPU is gone from the PCI bus.
pub fn is_off() -> bool {
    match devices::nvidia_platform().as_deref().and_then(node) {
        Some(platform) => disabled(platform) || devices::nvidia_gpu().is_none(),
        None => false,
    }
}

/// Why the elevated side failed, as its exit code. It writes no file: with admin rights and without
/// a question, a file in the user's folder could be turned against Windows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Failure {
    OtherLaptop = 10,
    Library,
    NoDevice,
    Disable,
    Enable,
    Firmware,
    StaysOn,
    StaysOff,
}

const FAILURES: [Failure; 8] = {
    use Failure::*;
    [OtherLaptop, Library, NoDevice, Disable, Enable, Firmware, StaysOn, StaysOff]
};

/// Not an exit code of the helper: it still ran when the time was up.
pub const UNFINISHED: u32 = 99;

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OtherLaptop => "this is another laptop model, so nothing was sent",
            Self::Library => "the vendor library does not load, install the app again",
            Self::NoDevice => "the NVIDIA device was not found",
            Self::Disable => {
                "Windows would not switch the NVIDIA GPU off. A program may be using it"
            }
            Self::Enable => "Windows would not switch the NVIDIA GPU on",
            Self::Firmware => "the laptop did not take the command",
            Self::StaysOn => "the GPU did not switch off",
            Self::StaysOff => "the GPU did not come back",
        })
    }
}

fn outcome(code: u32) -> Result<(), String> {
    match code {
        0 => Ok(()),
        UNFINISHED => Err("this takes longer than a minute and may still finish by itself".into()),
        _ => Err(FAILURES
            .into_iter()
            .find(|f| *f as u32 == code)
            .map_or_else(|| "the GPU switch did not finish".into(), |f| f.to_string())),
    }
}

/// Switches with admin rights and waits. Only with `may_ask` may Windows ask for them.
pub fn request(on: bool, may_ask: bool) -> Result<(), String> {
    if let Some(code) = gpu_task::run(on) {
        return outcome(code);
    }
    if !may_ask {
        return Err("switching the NVIDIA GPU needs your permission".into());
    }
    outcome(elevate::run(&format!("{ARGUMENT} {}", if on { "on" } else { "off" }))?)
}

/// The elevated side. Returns the exit code.
pub fn helper(on: bool) -> i32 {
    if !super::system::is_this_laptop() {
        return Failure::OtherLaptop as i32;
    }
    let Ok(firmware) = Real::load() else { return Failure::Library as i32 };
    let result = if on { turn_on(&firmware) } else { turn_off(&firmware) };
    result.err().map_or(0, |failure| failure as i32)
}

/// Seen from the old app on 1 Jan 2027: it disables only the platform device, then tells the firmware,
/// and the GPU with its audio devices leaves the PCI bus by itself.
fn turn_off(firmware: &impl Firmware) -> Result<(), Failure> {
    let platform = devices::nvidia_platform().ok_or(Failure::NoDevice)?;
    let result = disable(&platform)
        .and_then(|()| firmware.write(Write::NvidiaPower(false)).map_err(|_| Failure::Firmware))
        .and_then(|()| wait_for_gpu(false));
    if result.is_err() {
        let _ = turn_on(firmware);
    }
    result
}

/// Every step is tried, even after a failure.
fn turn_on(firmware: &impl Firmware) -> Result<(), Failure> {
    let first = firmware.write(Write::NvidiaPower(true)).map_err(|_| Failure::Firmware);
    thread::sleep(Duration::from_millis(100));
    let second = devices::nvidia_platform().ok_or(Failure::NoDevice).and_then(|id| enable(&id));
    first.and(second).and_then(|()| wait_for_gpu(true))
}

/// Up to 15 s for the GPU to leave or come back.
fn wait_for_gpu(present: bool) -> Result<(), Failure> {
    for _ in 0..30 {
        if devices::nvidia_gpu().is_some() == present {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(if present { Failure::StaysOff } else { Failure::StaysOn })
}

fn node(id: &str) -> Option<u32> {
    let id = HSTRING::from(id);
    let mut node = 0;
    // SAFETY: the id is a valid wide string.
    let found =
        unsafe { CM_Locate_DevNodeW(&mut node, PCWSTR(id.as_ptr()), CM_LOCATE_DEVNODE_NORMAL) };
    (found == CR_SUCCESS).then_some(node)
}

fn disabled(node: u32) -> bool {
    let mut status = CM_DEVNODE_STATUS_FLAGS::default();
    let mut problem = CM_PROB::default();
    // SAFETY: both are valid out pointers.
    let read = unsafe { CM_Get_DevNode_Status(&mut status, &mut problem, node, 0) };
    read == CR_SUCCESS && problem == CM_PROB_DISABLED
}

fn disable(id: &str) -> Result<(), Failure> {
    let node = node(id).ok_or(Failure::NoDevice)?;
    // A program that is closing can refuse for a moment, so try three times.
    for _ in 0..3 {
        // SAFETY: a device node just looked up. No flag keeps it disabled after a restart.
        let answer = unsafe { CM_Disable_DevNode(node, CM_DISABLE_UI_NOT_OK) };
        if answer == CR_SUCCESS {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(Failure::Disable)
}

fn enable(id: &str) -> Result<(), Failure> {
    let node = node(id).ok_or(Failure::NoDevice)?;
    // SAFETY: a device node just looked up.
    let answer = unsafe { CM_Enable_DevNode(node, 0) };
    if answer == CR_SUCCESS { Ok(()) } else { Err(Failure::Enable) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_exit_code_has_words() {
        assert_eq!(outcome(0), Ok(()));
        for failure in FAILURES {
            assert_eq!(outcome(failure as u32), Err(failure.to_string()));
        }
        assert!(outcome(UNFINISHED).is_err() && outcome(1).is_err());
    }
}
