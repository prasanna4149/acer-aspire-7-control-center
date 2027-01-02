use super::{ioctl, u32_at};
use serde::Serialize;
use std::{fs::File, fs::OpenOptions};
use windows::{
    Win32::{
        Devices::DeviceAndDriverInstallation::{
            CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
            CM_Get_Device_Interface_ListW, CR_SUCCESS,
        },
        System::Power::{
            GUID_DEVICE_BATTERY, GetSystemPowerStatus, IOCTL_BATTERY_QUERY_INFORMATION,
            IOCTL_BATTERY_QUERY_STATUS, IOCTL_BATTERY_QUERY_TAG, SYSTEM_POWER_STATUS,
        },
    },
    core::PCWSTR,
};

const UNKNOWN: u32 = u32::MAX;
const UNKNOWN_RATE: u32 = 0x8000_0000;
const CHARGING: u32 = 4;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Battery {
    level_pct: u8,
    pub plugged_in: bool,
    pub charging: bool,
    stored_mwh: Option<u32>,
    pub full_mwh: Option<u32>,
    pub design_mwh: Option<u32>,
    voltage_mv: Option<u32>,
    /// Above zero while charging, below zero while discharging.
    rate_mw: Option<i32>,
}

/// A new rate counts this much. It jumps from reading to reading.
const NEWEST: f32 = 0.1;
/// Readings before the first answer.
const ENOUGH: u32 = 5;
/// Less is as good as nothing, and the answer would be days.
const LEAST_MW: f32 = 500.0;

/// How long the battery lasts, or how long it still charges, from the average of the rate.
#[derive(Default)]
pub struct TimeLeft {
    rate_mw: f32,
    reads: u32,
}

impl TimeLeft {
    /// In minutes. `stop_pct`: where charging ends.
    pub fn check(&mut self, battery: Option<&Battery>, stop_pct: u8) -> Option<u32> {
        let rate = battery.and_then(|b| b.rate_mw.filter(|_| b.charging || !b.plugged_in));
        let (Some(battery), Some(rate)) = (battery, rate.filter(|&r| r != 0)) else {
            *self = Self::default();
            return None;
        };
        let rate = rate as f32;
        // The charger came or went.
        if self.reads == 0 || (self.rate_mw > 0.0) != (rate > 0.0) {
            *self = Self { rate_mw: rate, reads: 0 };
        }
        self.reads += 1;
        self.rate_mw += (rate - self.rate_mw) * NEWEST;
        if self.reads < ENOUGH || self.rate_mw.abs() < LEAST_MW {
            return None;
        }
        let stored = battery.stored_mwh? as f32;
        let to_go = if rate > 0.0 {
            battery.full_mwh? as f32 * f32::from(stop_pct) / 100.0 - stored
        } else {
            stored
        };
        (to_go > 0.0).then(|| (to_go / self.rate_mw.abs() * 60.0).round() as u32)
    }
}

/// Whether the charger is connected, and the level in percent. Much cheaper than `read`.
pub fn now() -> Option<(bool, u8)> {
    let mut power = SYSTEM_POWER_STATUS::default();
    // SAFETY: `power` is a valid out pointer.
    unsafe { GetSystemPowerStatus(&mut power).ok()? };
    match (power.ACLineStatus, power.BatteryLifePercent) {
        (line @ (0 | 1), level @ ..=100) => Some((line == 1, level)),
        _ => None,
    }
}

pub fn plugged_in() -> Option<bool> {
    now().map(|(plugged_in, _)| plugged_in)
}

pub fn read() -> Option<Battery> {
    let mut power = SYSTEM_POWER_STATUS::default();
    // SAFETY: `power` is a valid out pointer.
    unsafe { GetSystemPowerStatus(&mut power).ok()? };
    if power.BatteryLifePercent > 100 {
        return None;
    }
    let details = details();
    let known = |list: Option<[u32; 4]>, i: usize| list.map(|l| l[i]).filter(|&v| v != UNKNOWN);
    let (info, status) = details.unwrap_or_default();
    Some(Battery {
        level_pct: power.BatteryLifePercent,
        plugged_in: power.ACLineStatus == 1,
        charging: status.is_some_and(|s| s[0] & CHARGING != 0),
        stored_mwh: known(status, 1),
        voltage_mv: known(status, 2),
        rate_mw: known(status, 3).filter(|&r| r != UNKNOWN_RATE).map(|r| r as i32),
        design_mwh: known(info, 0),
        full_mwh: known(info, 1),
    })
}

type Values = Option<[u32; 4]>;

/// `[design, full, -, -]` and `[state, stored, voltage, rate]` from the battery driver.
fn details() -> Option<(Values, Values)> {
    let battery = open()?;
    let mut tag = [0; 4];
    ioctl(&battery, IOCTL_BATTERY_QUERY_TAG, &[0; 4], &mut tag)?;

    // Query: tag, information level 0 (BatteryInformation), rate.
    let mut query = [0; 12];
    query[..4].copy_from_slice(&tag);
    let mut info = [0; 36];
    let info = ioctl(&battery, IOCTL_BATTERY_QUERY_INFORMATION, &query, &mut info)
        .and_then(|_| Some([u32_at(&info, 12)?, u32_at(&info, 16)?, 0, 0]));

    // Wait request: tag, then zeros to be answered at once.
    let mut wait = [0; 20];
    wait[..4].copy_from_slice(&tag);
    let mut status = [0; 16];
    let status = ioctl(&battery, IOCTL_BATTERY_QUERY_STATUS, &wait, &mut status).and_then(|_| {
        Some([u32_at(&status, 0)?, u32_at(&status, 4)?, u32_at(&status, 8)?, u32_at(&status, 12)?])
    });
    Some((info, status))
}

fn open() -> Option<File> {
    let flags = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
    let mut length = 0;
    // SAFETY: the buffer has the length the first call asked for.
    let buffer = unsafe {
        let none = PCWSTR::null();
        if CM_Get_Device_Interface_List_SizeW(&mut length, &GUID_DEVICE_BATTERY, none, flags)
            != CR_SUCCESS
        {
            return None;
        }
        let mut buffer = vec![0u16; length as usize];
        if CM_Get_Device_Interface_ListW(&GUID_DEVICE_BATTERY, none, &mut buffer, flags)
            != CR_SUCCESS
        {
            return None;
        }
        buffer
    };
    OpenOptions::new().read(true).open(super::wide_text(&buffer)).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_left_follows_the_average() {
        let battery = |rate, plugged_in| Battery {
            level_pct: 50,
            plugged_in,
            charging: plugged_in && rate > 0,
            stored_mwh: Some(20_000),
            full_mwh: Some(40_000),
            design_mwh: None,
            voltage_mv: None,
            rate_mw: Some(rate),
        };
        let mut left = TimeLeft::default();
        let mut after = |reads, rate, plugged_in, stop| {
            (0..reads).map(|_| left.check(Some(&battery(rate, plugged_in)), stop)).last().flatten()
        };
        assert_eq!(after(4, -10_000, false, 80), None);
        assert_eq!(after(1, -10_000, false, 80), Some(120));
        // A short peak does not halve it.
        assert!(after(1, -20_000, false, 80) > Some(100));
        // To the limit, and not with the old rate.
        assert_eq!(after(4, 24_000, true, 80), None);
        assert_eq!(after(1, 24_000, true, 80), Some(30));
        assert_eq!(after(1, 24_000, true, 100), Some(50));
        assert_eq!(after(1, 24_000, true, 50), None);
        // Plugged in and not charging.
        assert_eq!(after(9, 0, true, 80), None);
        assert_eq!(after(9, -100, false, 80), None);
    }
}
