//! The built-in camera. The laptop removes it from Windows when it is switched off.

use super::devices;

/// True while Windows sees the camera.
pub fn is_on() -> bool {
    devices::has_camera()
}
