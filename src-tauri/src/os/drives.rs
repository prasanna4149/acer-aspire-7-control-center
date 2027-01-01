use super::{ioctl, u16_at, u32_at};
use serde::Serialize;
use std::{
    ffi::CStr,
    fs::{File, OpenOptions},
    os::windows::fs::OpenOptionsExt,
};
use windows::Win32::System::Ioctl::{
    IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_QUERY_PROPERTY,
};

const MAX_DRIVES: u32 = 16;
const SHARE_READ_WRITE: u32 = 3;
const BUS_NVME: u32 = 17;

#[derive(Serialize)]
pub struct Drive {
    name: String,
    size_gb: u64,
    health: Option<Health>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Health {
    temp_c: u16,
    /// Share of the rated write life already used.
    wear_pct: u8,
    healthy: bool,
}

/// NVMe drives only: an SD card or USB stick is not part of the laptop.
pub fn list() -> Vec<Drive> {
    (0..MAX_DRIVES).filter_map(read).collect()
}

fn read(index: u32) -> Option<Drive> {
    // No access rights are asked for, so this works without admin and cannot change the drive.
    let drive = OpenOptions::new()
        .access_mode(0)
        .share_mode(SHARE_READ_WRITE)
        .open(format!("\\\\.\\PhysicalDrive{index}"))
        .ok()?;
    // Property 0 is the device description.
    let mut about = [0; 1024];
    ioctl(&drive, IOCTL_STORAGE_QUERY_PROPERTY, &[0; 12], &mut about)?;
    if u32_at(&about, 28)? != BUS_NVME {
        return None;
    }
    let name_at = u32_at(&about, 16)? as usize;
    let name = CStr::from_bytes_until_nul(about.get(name_at..)?).ok()?;
    let mut geometry = [0; 256];
    ioctl(&drive, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], &mut geometry)?;
    let size = u64::from_le_bytes(geometry[24..32].try_into().ok()?);
    Some(Drive {
        name: name.to_string_lossy().trim().to_owned(),
        size_gb: (size as f64 / 1e9).round() as u64,
        health: health(&drive),
    })
}

fn health(drive: &File) -> Option<Health> {
    // Property 50 (protocol data), standard query, NVMe, log page, page 2, -, offset 40, length 512.
    let mut query = [0; 48];
    for (i, value) in [50u32, 0, 3, 2, 2, 0, 40, 512].iter().enumerate() {
        query[i * 4..i * 4 + 4].copy_from_slice(&value.to_le_bytes());
    }
    let mut reply = [0; 48 + 512];
    ioctl(drive, IOCTL_STORAGE_QUERY_PROPERTY, &query, &mut reply)?;
    decode_health(reply.get(48..)?)
}

/// NVMe health log: warning flags, temperature in kelvin, ..., wear at byte 5.
fn decode_health(log: &[u8]) -> Option<Health> {
    let kelvin = u16_at(log, 1)?;
    // An empty log means the drive does not report.
    let temp_c = kelvin.checked_sub(273).filter(|_| kelvin != 0)?;
    Some(Health { temp_c, wear_pct: *log.get(5)?, healthy: log[0] == 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_health_log() {
        let mut log = [0; 512];
        log[1..3].copy_from_slice(&321u16.to_le_bytes());
        log[5] = 3;
        assert_eq!(decode_health(&log), Some(Health { temp_c: 48, wear_pct: 3, healthy: true }));
    }

    #[test]
    fn an_empty_log_is_no_data() {
        assert_eq!(decode_health(&[0; 512]), None);
    }
}
