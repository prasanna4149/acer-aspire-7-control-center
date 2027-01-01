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
    /// Fn lock, Windows key lock and the Win/Fn swap. See docs/hardware/keys-and-events.md.
    KeyLocks = 24,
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

/// The three parts of the keyboard light, and the sub-command that colours each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    Left = 240,
    Middle = 241,
    Right = 242,
}

/// Off and the four steps the keyboard has.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum Brightness {
    Off,
    One,
    Two,
    Three,
    Four,
}

impl TryFrom<u8> for Brightness {
    type Error = String;
    fn try_from(level: u8) -> Result<Self, String> {
        [Self::Off, Self::One, Self::Two, Self::Three, Self::Four]
            .get(usize::from(level))
            .copied()
            .ok_or_else(|| format!("no brightness level {level}"))
    }
}

impl From<Brightness> for u8 {
    fn from(level: Brightness) -> u8 {
        level as u8
    }
}

/// The number of the write command with a sub-command.
pub const SETTING: i32 = 121;
/// The number of the keyboard light command.
pub const LIGHT: i32 = 103;
/// The number of the embedded controller functions, `SetDCHU_DataEx`.
pub const FUNCTION: i32 = 4;
/// The number of the camera command.
pub const CAMERA: i32 = 34;

/// Everything the app can change in the firmware.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Write {
    Power(PowerMode),
    Fan(FanMode),
    /// Tells the firmware whether the NVIDIA GPU is in use. Function 34 of command 4.
    NvidiaPower(bool),
    /// Colour of one zone, as red, green, blue. See docs/hardware/keyboard-backlight.md.
    Colour(Zone, [u8; 3]),
    /// The light on or off, sent after the colours or the brightness.
    Backlight(bool),
    Brightness(Brightness),
    /// Function 63 of command 4.
    Breathing(bool),
    /// Seconds without typing until the light goes off. `None` keeps it on.
    LightSleep(Option<u16>),
    /// Keeps the colour from power-on, before Windows starts.
    BootColour(bool),
    /// The five key lock bytes, all of them, as read and with one changed. Function 25 of command 4.
    KeyLocks([u8; 5]),
    /// The built-in camera on or off.
    Camera(bool),
    /// Start and stop in percent. Function 31 of command 4.
    ChargeLimit {
        on: bool,
        start: u8,
        stop: u8,
    },
}

impl Write {
    /// The command number and the first bytes of its data.
    ///
    /// Commands 103 and 121 take 32 bits, little-endian: the value, with the sub-command in the top byte.
    /// Command 4 takes the function number, then the value.
    /// Only the key locks need more than four bytes.
    pub fn encode(self) -> (i32, [u8; 6]) {
        let (number, [a, b, c, d]) = match self {
            Self::KeyLocks([a, b, c, d, e]) => return (FUNCTION, [25, a, b, c, d, e]),
            Self::Camera(on) => (CAMERA, [u8::from(on), 0, 0, 0]),
            Self::Power(mode) => (SETTING, [mode as u8, 0, 0, 25]),
            Self::Fan(mode) => (SETTING, [mode as u8, 0, 0, 1]),
            Self::NvidiaPower(on) => (FUNCTION, [34, u8::from(on), 0, 0]),
            Self::Colour(zone, rgb) => {
                let [blue, red, green] = colour_bytes(rgb);
                (LIGHT, [green, red, blue, zone as u8])
            }
            Self::Backlight(true) => (LIGHT, [0x01, 0xb0, 0x07, 224]),
            Self::Backlight(false) => (LIGHT, [7, 0, 0, 224]),
            Self::Brightness(level) => {
                let value = [0, 47, 95, 143, 191][level as usize];
                (LIGHT, [value, 0, 0, 244])
            }
            Self::Breathing(on) => (FUNCTION, [63, u8::from(on), 0, 0]),
            Self::LightSleep(None) => (SETTING, [0, 0, 0, 24]),
            Self::LightSleep(Some(seconds)) => {
                let [low, high] = seconds.to_le_bytes();
                (SETTING, [0xff, low, high, 24])
            }
            Self::BootColour(on) => (SETTING, [u8::from(on), 0, 0, 30]),
            Self::ChargeLimit { on, start, stop } => (FUNCTION, [31, u8::from(on), start, stop]),
        };
        (number, [a, b, c, d, 0, 0])
    }
}

/// Blue, red, green at half value: the order this keyboard takes.
fn colour_bytes([red, green, blue]: [u8; 3]) -> [u8; 3] {
    // As the old app does for this one teal, which looks too blue otherwise.
    let blue = match (red, green, blue) {
        (0, 254, 129) | (0, 255, 127) => 70,
        _ => blue,
    };
    [blue / 2, red / 2, green / 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_encode_to_the_documented_bytes() {
        assert_eq!(Write::NvidiaPower(false).encode(), (4, [34, 0, 0, 0, 0, 0]));
        assert_eq!(Write::NvidiaPower(true).encode(), (4, [34, 1, 0, 0, 0, 0]));
        assert_eq!(Write::Power(PowerMode::Quiet).encode(), (121, [0, 0, 0, 25, 0, 0]));
        assert_eq!(Write::Power(PowerMode::PowerSaving).encode(), (121, [1, 0, 0, 25, 0, 0]));
        assert_eq!(Write::Power(PowerMode::Performance).encode(), (121, [2, 0, 0, 25, 0, 0]));
        assert_eq!(Write::Power(PowerMode::Entertainment).encode(), (121, [3, 0, 0, 25, 0, 0]));
        assert_eq!(Write::Fan(FanMode::Automatic).encode(), (121, [0, 0, 0, 1, 0, 0]));
        assert_eq!(Write::Fan(FanMode::Maximum).encode(), (121, [1, 0, 0, 1, 0, 0]));
        assert_eq!(Write::Fan(FanMode::Custom).encode(), (121, [6, 0, 0, 1, 0, 0]));
    }

    #[test]
    fn light_and_charge_writes_encode_to_the_documented_bytes() {
        // Blue (0, 0, 200) is the value 6553600 = 0x640000.
        assert_eq!(Write::Colour(Zone::Left, [0, 0, 200]).encode(), (103, [0, 0, 100, 240, 0, 0]));
        assert_eq!(
            Write::Colour(Zone::Middle, [255, 120, 60]).encode(),
            (103, [60, 127, 30, 241, 0, 0])
        );
        assert_eq!(
            Write::Colour(Zone::Right, [0, 255, 127]).encode(),
            (103, [127, 0, 35, 242, 0, 0])
        );
        assert_eq!(Write::Backlight(true).encode(), (103, [0x01, 0xb0, 0x07, 224, 0, 0]));
        assert_eq!(Write::Backlight(false).encode(), (103, [7, 0, 0, 224, 0, 0]));
        let levels = [(0, 0), (1, 47), (2, 95), (3, 143), (4, 191)];
        for (level, value) in levels {
            let write = Write::Brightness(Brightness::try_from(level).unwrap());
            assert_eq!(write.encode(), (103, [value, 0, 0, 244, 0, 0]));
        }
        assert!(Brightness::try_from(5).is_err());
        assert_eq!(Write::Breathing(true).encode(), (4, [63, 1, 0, 0, 0, 0]));
        assert_eq!(Write::LightSleep(None).encode(), (121, [0, 0, 0, 24, 0, 0]));
        assert_eq!(Write::LightSleep(Some(300)).encode(), (121, [0xff, 0x2c, 0x01, 24, 0, 0]));
        assert_eq!(Write::BootColour(true).encode(), (121, [1, 0, 0, 30, 0, 0]));
        let limit = Write::ChargeLimit { on: true, start: 70, stop: 80 };
        assert_eq!(limit.encode(), (4, [31, 1, 70, 80, 0, 0]));
        assert_eq!(Write::KeyLocks([1, 1, 2, 0, 0]).encode(), (4, [25, 1, 1, 2, 0, 0]));
        assert_eq!(Write::Camera(false).encode(), (34, [0, 0, 0, 0, 0, 0]));
    }
}
