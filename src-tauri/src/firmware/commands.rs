//! Every command the app may send. Source: docs/hardware/commands.md.
//! They are enums, so no other number can reach the firmware. All of them only read.

/// Blocks read with `GetDCHU_Data_Buffer`.
#[derive(Clone, Copy, Debug)]
pub enum Read {
    /// Temperatures, fan speed and duty. See docs/hardware/sensors-and-fans.md.
    Sensors = 12,
}

/// Questions asked with `SetDCHU_DataEx(4, [function])`. They answer and change nothing.
#[derive(Clone, Copy, Debug)]
pub enum Query {
    /// What the laptop supports. See docs/hardware/commands.md, feature detection.
    Capabilities = 8,
    /// Battery charge limit. See docs/hardware/battery-charging.md.
    ChargeLimit = 30,
}
