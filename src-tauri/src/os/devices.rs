//! Device manager facts: which graphics chips exist and whether the NVIDIA one is powered.

use super::{u32_at, wide_text};
use serde::Serialize;
use windows::{
    Win32::{
        Devices::{
            DeviceAndDriverInstallation::{
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_GETIDLIST_FILTER_CLASS,
                CM_GETIDLIST_FILTER_ENUMERATOR, CM_GETIDLIST_FILTER_PRESENT,
                CM_Get_DevNode_PropertyW, CM_Get_Device_ID_List_SizeW, CM_Get_Device_ID_ListW,
                CM_Get_Device_Interface_List_SizeW, CM_Get_Device_Interface_ListW,
                CM_LOCATE_DEVNODE_NORMAL, CM_Locate_DevNodeW, CR_SUCCESS,
            },
            Properties::{
                DEVPKEY_Device_DeviceDesc, DEVPKEY_Device_DriverVersion, DEVPKEY_Device_PowerData,
            },
        },
        Foundation::DEVPROPKEY,
    },
    core::{GUID, HSTRING, PCWSTR},
};

const DISPLAY_CLASS: &str = "{4d36e968-e325-11ce-bfc1-08002be10318}";
const CAMERA_CLASS: &str = "{ca3e7ab9-b4c3-4ae6-8251-579ef933890f}";
const NVIDIA: &str = "PCI\\VEN_10DE";
/// `DEVICE_POWER_STATE`: D0, fully on.
const POWER_ON: u32 = 1;

#[derive(Serialize)]
pub struct GraphicsChip {
    pub name: String,
    pub driver: String,
}

pub fn graphics_chips() -> Vec<GraphicsChip> {
    let text = |id: &str, key| {
        let bytes = property(id, key).unwrap_or_default();
        wide_text(&bytes.as_chunks().0.iter().map(|&c| u16::from_le_bytes(c)).collect::<Vec<_>>())
    };
    display_ids()
        .iter()
        .map(|id| GraphicsChip {
            name: text(id, &DEVPKEY_Device_DeviceDesc),
            driver: text(id, &DEVPKEY_Device_DriverVersion),
        })
        .collect()
}

/// False when the chip is asleep, switched off or not there. Asking does not wake it.
pub fn nvidia_is_awake() -> bool {
    nvidia_awake_state() == Some(true)
}

pub fn nvidia_awake_state() -> Option<bool> {
    display_ids()
        .iter()
        .find(|id| id.starts_with(NVIDIA))
        .and_then(|id| property(id, &DEVPKEY_Device_PowerData))
        // CM_POWER_DATA: size, then the most recent power state.
        .and_then(|data| u32_at(&data, 4))
        .and_then(|state| match state {
            POWER_ON => Some(true),
            2..=4 => Some(false),
            _ => None,
        })
}

pub fn nvidia_gpu() -> Option<String> {
    display_ids().into_iter().find(|id| id.starts_with(NVIDIA))
}

/// "NVIDIA Platform Controllers and Framework", which Power Saving switches off with the GPU.
pub fn nvidia_platform() -> Option<String> {
    ids("ACPI", CM_GETIDLIST_FILTER_ENUMERATOR)
        .into_iter()
        .find(|id| id.starts_with("ACPI\\NVDA0820\\"))
}

/// A camera on the laptop's own USB bus that Windows sees now.
pub fn has_camera() -> bool {
    ids(CAMERA_CLASS, CM_GETIDLIST_FILTER_CLASS).iter().any(|id| id.starts_with("USB\\"))
}

fn display_ids() -> Vec<String> {
    ids(DISPLAY_CLASS, CM_GETIDLIST_FILTER_CLASS)
}

/// The devices that are plugged in, including disabled ones.
fn ids(filter: &str, kind: u32) -> Vec<String> {
    let class = HSTRING::from(filter);
    let flags = kind | CM_GETIDLIST_FILTER_PRESENT;
    let mut length = 0;
    // SAFETY: the buffer has the length the first call asked for.
    let buffer = unsafe {
        if CM_Get_Device_ID_List_SizeW(&mut length, &class, flags) != CR_SUCCESS {
            return Vec::new();
        }
        let mut buffer = vec![0u16; length as usize];
        if CM_Get_Device_ID_ListW(&class, &mut buffer, flags) != CR_SUCCESS {
            return Vec::new();
        }
        buffer
    };
    texts(&buffer)
}

/// The paths of one kind of device, which a program can open.
pub fn interfaces(kind: &GUID) -> Vec<String> {
    let flags = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    let mut length = 0;
    // SAFETY: the buffer has the length the first call asked for.
    let buffer = unsafe {
        if CM_Get_Device_Interface_List_SizeW(&mut length, kind, None, flags) != CR_SUCCESS {
            return Vec::new();
        }
        let mut buffer = vec![0u16; length as usize];
        if CM_Get_Device_Interface_ListW(kind, None, &mut buffer, flags) != CR_SUCCESS {
            return Vec::new();
        }
        buffer
    };
    texts(&buffer)
}

/// A list of texts with a zero after each.
fn texts(buffer: &[u16]) -> Vec<String> {
    buffer.split(|&c| c == 0).filter(|id| !id.is_empty()).map(String::from_utf16_lossy).collect()
}

fn property(id: &str, key: &DEVPROPKEY) -> Option<Vec<u8>> {
    let id = HSTRING::from(id);
    let mut node = 0;
    let mut kind = Default::default();
    let mut buffer = vec![0u8; 1024];
    let mut size = buffer.len() as u32;
    // SAFETY: `size` holds the real buffer length and the id is a valid wide string.
    unsafe {
        if CM_Locate_DevNodeW(&mut node, PCWSTR(id.as_ptr()), CM_LOCATE_DEVNODE_NORMAL)
            != CR_SUCCESS
        {
            return None;
        }
        let data = Some(buffer.as_mut_ptr());
        if CM_Get_DevNode_PropertyW(node, key, &mut kind, data, &mut size, 0) != CR_SUCCESS {
            return None;
        }
    }
    buffer.truncate(size as usize);
    Some(buffer)
}
