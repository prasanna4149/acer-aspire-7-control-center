//! The average colour of the left, middle and right third of the main screen. Only these three
//! colours are kept.

use crate::config::Zones;
use std::ffi::c_void;
use windows::Win32::{
    Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, COLORONCOLOR, CreateCompatibleDC, CreateDIBSection,
        DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetDC, HBITMAP, HDC, HGDIOBJ, ReleaseDC,
        SRCCOPY, SelectObject, SetStretchBltMode, StretchBlt,
    },
    UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN},
};

const WIDTH: usize = 48;
const HEIGHT: usize = 27;

/// A tiny picture that the screen is shrunk into.
pub struct Screen {
    memory: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
    pixels: *const u8,
}

impl Screen {
    pub fn open() -> Option<Self> {
        let header = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: WIDTH as i32,
            biHeight: HEIGHT as i32,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let info = BITMAPINFO { bmiHeader: header, ..Default::default() };
        // SAFETY: each object is checked before it is used, and `drop` frees them.
        unsafe {
            let memory = CreateCompatibleDC(None);
            if memory.is_invalid() {
                return None;
            }
            let mut pixels = std::ptr::null_mut::<c_void>();
            let bitmap = CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut pixels, None, 0);
            let Ok(bitmap) = bitmap else {
                let _ = DeleteDC(memory);
                return None;
            };
            if bitmap.is_invalid() || pixels.is_null() {
                let _ = DeleteObject(bitmap.into());
                let _ = DeleteDC(memory);
                return None;
            }
            let before = SelectObject(memory, bitmap.into());
            if before.is_invalid() {
                let _ = DeleteObject(bitmap.into());
                let _ = DeleteDC(memory);
                return None;
            }
            SetStretchBltMode(memory, COLORONCOLOR);
            Some(Self { memory, bitmap, before, pixels: pixels.cast() })
        }
    }

    /// `None` while Windows does not show its desktop, for example on the lock screen.
    pub fn zones(&mut self) -> Option<Zones> {
        // SAFETY: the picture has 4 bytes for each pixel, and Windows is done with it after the flush.
        let pixels = unsafe {
            let desktop = GetDC(None);
            if desktop.is_invalid() {
                return None;
            }
            let (width, height) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
            let (w, h) = (WIDTH as i32, HEIGHT as i32);
            let worked =
                StretchBlt(self.memory, 0, 0, w, h, Some(desktop), 0, 0, width, height, SRCCOPY);
            ReleaseDC(None, desktop);
            if !worked.as_bool() {
                return None;
            }
            if !GdiFlush().as_bool() {
                return None;
            }
            std::slice::from_raw_parts(self.pixels, WIDTH * HEIGHT * 4)
        };
        Some(thirds(pixels))
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        // SAFETY: made in `open`, and not used again.
        unsafe {
            SelectObject(self.memory, self.before);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.memory);
        }
    }
}

/// Averages of rows of blue, green, red and an unused byte.
fn thirds(pixels: &[u8]) -> Zones {
    let mut sums = [[0u32; 3]; 3];
    for (at, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        let zone = &mut sums[at % WIDTH * 3 / WIDTH];
        for (sum, part) in zone.iter_mut().zip([pixel[2], pixel[1], pixel[0]]) {
            *sum += u32::from(part);
        }
    }
    sums.map(|zone| zone.map(|sum| (sum / (WIDTH * HEIGHT / 3) as u32) as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_third_has_its_own_average() {
        let pixels: Vec<u8> = (0..WIDTH * HEIGHT)
            .flat_map(|at| match at % WIDTH / 16 {
                0 => [0, 0, 200, 0],
                1 => [0, 100, 0, 0],
                _ => [50, 0, 0, 0],
            })
            .collect();
        assert_eq!(thirds(&pixels), [[200, 0, 0], [0, 100, 0], [0, 0, 50]]);
    }

    #[test]
    #[ignore = "looks at the screen"]
    fn real_screen() {
        let mut screen = Screen::open().unwrap();
        let start = std::time::Instant::now();
        for _ in 0..20 {
            assert!(screen.zones().is_some());
        }
        println!("20 looks took {:?}", start.elapsed());
    }
}
