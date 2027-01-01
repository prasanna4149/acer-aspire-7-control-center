//! Switches the NVIDIA GPU off and on, for Power Saving. See docs/hardware/power-modes.md.
//!
//! Disabling a device needs admin rights, so the app starts itself again as `--nvidia off|on`.
//! The disable is not kept after a restart, so restarting the laptop always brings the GPU back.

use super::{devices, elevate};
use crate::firmware::{Error, Firmware, commands::Write, real::Real};
use std::{fs, path::PathBuf, thread, time::Duration};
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

/// Asks Windows for admin rights and waits for the helper to finish.
pub fn request(on: bool) -> Result<(), String> {
    // So that the reason below is never one from before.
    let _ = log_path().map(fs::remove_file);
    if elevate::run(&format!("{ARGUMENT} {}", if on { "on" } else { "off" }))? == 0 {
        return Ok(());
    }
    let reason = log_path().and_then(|p| fs::read_to_string(p).ok());
    Err(reason.unwrap_or_else(|| "the GPU switch did not finish".into()))
}

/// The elevated side. Returns the exit code and leaves the outcome in `nvidia.log`.
pub fn helper(on: bool) -> i32 {
    let known = super::system::is_this_laptop();
    let result = if known { Real::load() } else { Err(Error::OtherLaptop) }
        .map_err(|e| e.to_string())
        .and_then(|firmware| if on { turn_on(&firmware) } else { turn_off(&firmware) });
    if let Some(path) = log_path() {
        let text = result.as_ref().err().map_or("ok", String::as_str);
        let _ = path.parent().map(fs::create_dir_all);
        let _ = fs::write(path, text);
    }
    i32::from(result.is_err())
}

/// Seen from the old app on 1 Jan 2027: it disables only the platform device, then tells the firmware,
/// and the GPU with its audio devices leaves the PCI bus by itself.
fn turn_off(firmware: &impl Firmware) -> Result<(), String> {
    let platform = devices::nvidia_platform().ok_or("NVIDIA platform device not found")?;
    let result = disable(&platform)
        .and_then(|()| firmware.write(Write::NvidiaPower(false)).map_err(|e| e.to_string()))
        .and_then(|()| wait_for_gpu(false));
    if result.is_err() {
        let _ = turn_on(firmware);
    }
    result
}

/// Every step is tried, even after a failure.
fn turn_on(firmware: &impl Firmware) -> Result<(), String> {
    let first = firmware.write(Write::NvidiaPower(true)).map_err(|e| e.to_string());
    thread::sleep(Duration::from_millis(100));
    let second = devices::nvidia_platform()
        .ok_or_else(|| "NVIDIA platform device not found".to_owned())
        .and_then(|id| enable(&id));
    first.and(second).and_then(|()| wait_for_gpu(true))
}

/// Up to 15 s for the GPU to leave or come back.
fn wait_for_gpu(present: bool) -> Result<(), String> {
    for _ in 0..30 {
        if devices::nvidia_gpu().is_some() == present {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(format!("the GPU did not {}", if present { "come back" } else { "switch off" }))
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

fn disable(id: &str) -> Result<(), String> {
    let node = node(id).ok_or_else(|| format!("{id} not found"))?;
    let mut answer = CR_SUCCESS;
    // A program that is closing can refuse for a moment, so try three times.
    for _ in 0..3 {
        // SAFETY: a device node just looked up. No flag keeps it disabled after a restart.
        answer = unsafe { CM_Disable_DevNode(node, CM_DISABLE_UI_NOT_OK) };
        if answer == CR_SUCCESS {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(500));
    }
    Err(format!("Windows would not disable {} (code {})", short(id), answer.0))
}

fn enable(id: &str) -> Result<(), String> {
    let node = node(id).ok_or_else(|| format!("{id} not found"))?;
    // SAFETY: a device node just looked up.
    let answer = unsafe { CM_Enable_DevNode(node, 0) };
    if answer == CR_SUCCESS {
        Ok(())
    } else {
        Err(format!("Windows would not enable {} (code {})", short(id), answer.0))
    }
}

/// `PCI\VEN_10DE&DEV_28A1&...\...` is enough as `PCI\VEN_10DE&DEV_28A1`.
fn short(id: &str) -> String {
    id.split("&SUBSYS").next().unwrap_or(id).to_owned()
}

fn log_path() -> Option<PathBuf> {
    let folder = PathBuf::from(std::env::var_os("APPDATA")?);
    Some(folder.join("ControlCenter").join("nvidia.log"))
}
