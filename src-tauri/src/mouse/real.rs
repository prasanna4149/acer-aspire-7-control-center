//! The USB channel of the mouse: 8-byte feature reports. Needs no driver and no admin rights.

use super::link::{Packet, Wire};
use crate::os::devices;
use std::{
    fs::{File, OpenOptions},
    os::windows::{fs::OpenOptionsExt, io::AsRawHandle},
};
use windows::Win32::{
    Devices::HumanInterfaceDevice::{
        HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetFeature, HidD_GetHidGuid,
        HidD_GetPreparsedData, HidD_SetFeature, HidP_GetCaps, PHIDP_PREPARSED_DATA,
    },
    Foundation::HANDLE,
};

const MOUSE: &str = "vid_30fa&pid_1440";
const KEYBOARD: &str = "vid_1a2c&pid_9ffa";
/// The maker's settings channel. The same device also has channels for clicks and keys.
const SETTINGS_PAGE: u16 = 0xff01;
const SHARE_ALL: u32 = 7;

pub struct Usb(File);

/// Whether the mouse and the keyboard are plugged in.
pub fn plugged_in() -> (bool, bool) {
    let paths = paths();
    let has = |id| paths.iter().any(|path| path.contains(id));
    (has(MOUSE), has(KEYBOARD))
}

fn paths() -> Vec<String> {
    // SAFETY: only answers with a constant.
    let kind = unsafe { HidD_GetHidGuid() };
    devices::interfaces(&kind).into_iter().map(|path| path.to_lowercase()).collect()
}

impl Usb {
    pub fn open() -> Result<Self, String> {
        paths()
            .iter()
            .filter(|path| path.contains(MOUSE))
            // Access 0 is enough for feature reports, and Windows keeps the mouse itself for more.
            .filter_map(|path| {
                OpenOptions::new().access_mode(0).share_mode(SHARE_ALL).open(path).ok()
            })
            .find(|file| page(file) == Some(SETTINGS_PAGE))
            .map(Self)
            .ok_or_else(|| "the mouse is not plugged in".into())
    }
}

fn page(device: &File) -> Option<u16> {
    let mut data = PHIDP_PREPARSED_DATA::default();
    let mut caps = HIDP_CAPS::default();
    // SAFETY: the handle is open, and the data is freed after its only use.
    unsafe {
        if !HidD_GetPreparsedData(HANDLE(device.as_raw_handle()), &mut data) {
            return None;
        }
        let status = HidP_GetCaps(data, &mut caps);
        HidD_FreePreparsedData(data);
        (status == HIDP_STATUS_SUCCESS).then_some(caps.UsagePage)
    }
}

impl Wire for Usb {
    fn send(&mut self, packet: Packet) -> Result<(), String> {
        // SAFETY: the buffer is 8 bytes long, the size of this report.
        let sent =
            unsafe { HidD_SetFeature(HANDLE(self.0.as_raw_handle()), packet.as_ptr().cast(), 8) };
        if sent { Ok(()) } else { Err("the mouse did not take the command".into()) }
    }

    fn receive(&mut self) -> Result<Packet, String> {
        let mut packet = [7, 0, 0, 0, 0, 0, 0, 0];
        // SAFETY: as above.
        let got = unsafe {
            HidD_GetFeature(HANDLE(self.0.as_raw_handle()), packet.as_mut_ptr().cast(), 8)
        };
        if got { Ok(packet) } else { Err("the mouse did not answer".into()) }
    }
}
