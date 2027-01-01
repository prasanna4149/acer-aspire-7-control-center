//! Every command the app may send. Source: docs/hardware/commands.md.
//! They are enums, so no other number can reach the firmware.

use serde::{Deserialize, Serialize};

/// Blocks read with `GetDCHU_Data_Buffer`.
#[derive(Clone, Copy, Debug)]
pub enum Read {
    /// Temperatures, fan speed and duty. See docs/hardware/sensors-and-fans.md.
    Sensors = 12,
    /// The stored fan curve.
    FanCurve = 13,
}

/// Questions asked with `SetDCHU_DataEx(4, [function])`. They answer and change nothing.
#[derive(Clone, Copy, Debug)]
pub enum Query {
    /// What the laptop supports. See docs/hardware/commands.md, feature detection.
    Capabilities = 8,
    /// Battery charge limit. See docs/hardware/battery-charging.md.
    ChargeLimit = 30,
}

/// See docs/hardware/power-modes.md.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PowerMode {
    Quiet = 0,
    PowerSaving = 1,
    Performance = 2,
    Entertainment = 3,
}

/// The three fan modes this laptop has.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FanMode {
    Automatic = 0,
    Maximum = 1,
    Custom = 6,
}

/// The number of the write command with a sub-command.
pub const SETTING: i32 = 121;
/// The number of the embedded controller functions, `SetDCHU_DataEx`.
pub const FUNCTION: i32 = 4;

/// Everything the app can change in the firmware.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Write {
    Power(PowerMode),
    Fan(FanMode),
    /// Tells the firmware whether the NVIDIA GPU is in use. Function 34 of command 4.
    NvidiaPower(bool),
}

impl Write {
    /// The command number and the first bytes of its data.
    ///
    /// Command 121 takes 32 bits, little-endian: the value, with the sub-command in the top byte.
    /// Command 4 takes the function number, then the value.
    pub fn encode(self) -> (i32, [u8; 4]) {
        match self {
            Self::Power(mode) => (SETTING, [mode as u8, 0, 0, 25]),
            Self::Fan(mode) => (SETTING, [mode as u8, 0, 0, 1]),
            Self::NvidiaPower(on) => (FUNCTION, [34, u8::from(on), 0, 0]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_encode_to_the_documented_bytes() {
        assert_eq!(Write::NvidiaPower(false).encode(), (4, [34, 0, 0, 0]));
        assert_eq!(Write::NvidiaPower(true).encode(), (4, [34, 1, 0, 0]));
        assert_eq!(Write::Power(PowerMode::Quiet).encode(), (121, [0, 0, 0, 25]));
        assert_eq!(Write::Power(PowerMode::PowerSaving).encode(), (121, [1, 0, 0, 25]));
        assert_eq!(Write::Power(PowerMode::Performance).encode(), (121, [2, 0, 0, 25]));
        assert_eq!(Write::Power(PowerMode::Entertainment).encode(), (121, [3, 0, 0, 25]));
        assert_eq!(Write::Fan(FanMode::Automatic).encode(), (121, [0, 0, 0, 1]));
        assert_eq!(Write::Fan(FanMode::Maximum).encode(), (121, [1, 0, 0, 1]));
        assert_eq!(Write::Fan(FanMode::Custom).encode(), (121, [6, 0, 0, 1]));
    }
}
