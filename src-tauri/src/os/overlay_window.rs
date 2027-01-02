//! The window of `overlay.rs`: always on top, never with the focus, and clicks go through it. A plain
//! layered window on a thread of its own, drawn with GDI only when a number changes. That needs no
//! web view, and a failure here never reaches the live loop.

use super::log;
use crate::overlay::{self, Area, Font, Look, Measure, Plan, Size, Values};
use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    thread,
};
use windows::{
    Win32::{
        Foundation::{COLORREF, E_FAIL, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM},
        Graphics::Gdi::{
            AC_SRC_ALPHA, AC_SRC_OVER, ANTIALIASED_QUALITY, BI_RGB, BITMAPINFO, BITMAPINFOHEADER,
            BLENDFUNCTION, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection, CreateFontW,
            DEFAULT_CHARSET, DIB_RGB_COLORS, DeleteDC, DeleteObject, FF_DONTCARE, FW_SEMIBOLD,
            GdiFlush, GetMonitorInfoW, GetTextExtentPoint32W, GetTextMetricsW, HDC, HGDIOBJ,
            MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, OUT_DEFAULT_PRECIS,
            SelectObject, SetBkMode, SetTextColor, TEXTMETRICW, TRANSPARENT, TextOutW,
        },
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentProcessId},
        UI::{
            HiDpi::{
                DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI,
                SetThreadDpiAwarenessContext,
            },
            WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
                GetForegroundWindow, GetMessageW, GetWindowThreadProcessId, HWND_TOPMOST, MSG,
                PostMessageW, RegisterClassW, SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE,
                SWP_NOSIZE, SetWindowPos, ShowWindow, ULW_ALPHA, UpdateLayeredWindow, WM_APP,
                WM_CLOSE, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_SETTINGCHANGE, WNDCLASSW,
                WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
                WS_EX_TRANSPARENT, WS_POPUP,
            },
        },
    },
    core::{Error, Result, w},
};

/// Sent to the window when there is something new to draw, or when it should close.
const LOOK_AGAIN: u32 = WM_APP + 1;

#[derive(Default)]
pub struct State {
    /// Empty while it is off.
    look: Option<Look>,
    values: Values,
    /// The thread is there. Its window may still be on the way.
    running: bool,
    window: Option<isize>,
}

pub type Link = Arc<Mutex<State>>;

fn lock(link: &Link) -> MutexGuard<'_, State> {
    link.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Opens, changes or closes the window.
pub fn look(link: &Link, look: Option<Look>) {
    let mut state = lock(link);
    if state.look.is_none() {
        // Numbers from the last time are old.
        state.values = Values::default();
    }
    state.look = look;
    if state.running {
        tell(&state);
    } else if look.is_some() {
        let own = link.clone();
        state.running = thread::Builder::new().spawn(move || run(&own)).is_ok();
    }
}

pub fn values(link: &Link, values: Values) {
    let mut state = lock(link);
    if state.look.is_some() {
        state.values = values;
        tell(&state);
    }
}

fn tell(state: &State) {
    // A window on the way looks by itself once it is there.
    if let Some(window) = state.window {
        // SAFETY: posting to a window that has just gone only fails.
        let _ = unsafe { PostMessageW(Some(hwnd(window)), LOOK_AGAIN, WPARAM(0), LPARAM(0)) };
    }
}

fn hwnd(window: isize) -> HWND {
    HWND(window as *mut _)
}

fn run(link: &Link) {
    let window = match create() {
        Ok(window) => window,
        Err(error) => {
            log::line(format!("the readings over games have no window: {error}"));
            // Tried again when it is next switched on.
            *lock(link) = State::default();
            return;
        }
    };
    lock(link).window = Some(window.0 as isize);
    let mut drawn = None;
    let mut failed = false;
    while follow(link, window, &mut drawn, &mut failed) {
        let mut message = MSG::default();
        loop {
            // SAFETY: the window belongs to this thread, and `message` is a valid out pointer.
            let got = unsafe { GetMessageW(&mut message, None, 0, 0) };
            if got.0 <= 0 {
                let mut state = lock(link);
                (state.running, state.window, state.look) = (false, None, None);
                return;
            }
            if message.message == LOOK_AGAIN {
                break;
            }
            // SAFETY: as it came from `GetMessageW`.
            unsafe { DispatchMessageW(&message) };
        }
    }
    // SAFETY: made by this thread.
    let _ = unsafe { DestroyWindow(window) };
}

/// Everything the picture depends on. It is drawn again only when this changes.
type Drawn = (Look, Vec<overlay::Row>, Area, u32);

/// False once it was switched off.
fn follow(link: &Link, window: HWND, drawn: &mut Option<Drawn>, failed: &mut bool) -> bool {
    let (look, rows) = {
        let mut state = lock(link);
        let Some(look) = state.look else {
            // Under the lock, so that switching it on again starts a new thread.
            (state.running, state.window) = (false, None);
            return false;
        };
        (look, overlay::rows(&state.values, &look))
    };
    let result = screen().and_then(|(area, dpi)| {
        let wanted = (look, rows, area, dpi);
        if drawn.as_ref() != Some(&wanted) {
            draw(window, &wanted)?;
            *drawn = Some(wanted);
        }
        Ok(())
    });
    if let Err(error) = &result
        && !*failed
    {
        log::line(format!("the readings over games cannot be drawn: {error}"));
    }
    *failed = result.is_err();
    raise(window);
    true
}

fn create() -> Result<HWND> {
    let name = w!("ControlCenterReadings");
    // SAFETY: the class name and the window function live as long as the app. A class that is already
    // registered stays as it is.
    unsafe {
        // Sizes in real pixels, also if the process was set up in another way.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(None)?.into();
        let class = WNDCLASSW {
            lpfnWndProc: Some(answer),
            hInstance: instance,
            lpszClassName: name,
            ..Default::default()
        };
        RegisterClassW(&class);
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            name,
            w!("Control Center readings"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )
    }
}

unsafe extern "system" fn answer(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        // The screen got another size, scale or taskbar.
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
            // SAFETY: a plain message to this very window.
            let _ = unsafe { PostMessageW(Some(window), LOOK_AGAIN, WPARAM(0), LPARAM(0)) };
            LRESULT(0)
        }
        // Only the setting closes it.
        WM_CLOSE => LRESULT(0),
        // SAFETY: the values Windows handed over.
        _ => unsafe { DefWindowProcW(window, message, w, l) },
    }
}

/// A game that was started later may be on top too. Not above this app's own flyout, which is in front
/// only while it is used.
fn raise(window: HWND) {
    let mut owner = 0;
    // SAFETY: only asks who is in front, and orders the own window.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut owner));
        if owner != GetCurrentProcessId() {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let _ = SetWindowPos(window, Some(HWND_TOPMOST), 0, 0, 0, 0, flags);
        }
    }
}

/// The free area and the scale of the main screen.
fn screen() -> Result<(Area, u32)> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi, mut same) = (96, 96);
    // SAFETY: the size is set, and the out pointers are valid.
    unsafe {
        let monitor = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
        GetMonitorInfoW(monitor, &mut info).ok()?;
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut same)?;
    }
    let free = info.rcWork;
    let area = Area { left: free.left, top: free.top, right: free.right, bottom: free.bottom };
    Ok((area, dpi))
}

fn draw(window: HWND, (look, rows, area, dpi): &Drawn) -> Result<()> {
    let mut pen = Pen::new(look.size, *dpi)?;
    let plan = overlay::plan(rows, look.size, *dpi, &pen);
    pen.draw(&plan)?;
    let (x, y) = overlay::place(look.corner, *area, (plan.w, plan.h), *dpi);
    let blend = BLENDFUNCTION {
        BlendOp: AC_SRC_OVER as u8,
        SourceConstantAlpha: 255,
        AlphaFormat: AC_SRC_ALPHA as u8,
        ..Default::default()
    };
    // SAFETY: the context holds the picture, and Windows copies it.
    unsafe {
        UpdateLayeredWindow(
            window,
            None,
            Some(&POINT { x, y }),
            Some(&SIZE { cx: plan.w, cy: plan.h }),
            Some(pen.context.0),
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        )?;
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
    }
    Ok(())
}

struct Context(HDC);

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: made in `Pen::new` and deleted only here.
        let _ = unsafe { DeleteDC(self.0) };
    }
}

/// A font or a picture.
struct Object(HGDIOBJ);

impl Drop for Object {
    fn drop(&mut self) {
        // SAFETY: made by `Pen`, whose context is gone by now.
        let _ = unsafe { DeleteObject(self.0) };
    }
}

/// The context comes first, because it has to be deleted before what is selected into it.
struct Pen {
    context: Context,
    value: Object,
    small: Object,
    picture: Option<Object>,
}

fn failed() -> Error {
    // Not every GDI call says why it failed.
    Error::new(E_FAIL, "GDI")
}

impl Pen {
    fn new(size: Size, dpi: u32) -> Result<Self> {
        // SAFETY: deleted on drop.
        let context = Context(unsafe { CreateCompatibleDC(None) });
        if context.0.is_invalid() {
            return Err(failed());
        }
        let font = |font| {
            // SAFETY: the name lives as long as the app. Windows takes another font if it is missing.
            let made = unsafe {
                CreateFontW(
                    -overlay::font_px(font, size, dpi),
                    0,
                    0,
                    0,
                    FW_SEMIBOLD.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    // Grey edges: coloured ones need to know the picture below.
                    ANTIALIASED_QUALITY,
                    FF_DONTCARE.0.into(),
                    w!("Segoe UI Semibold"),
                )
            };
            if made.is_invalid() { Err(failed()) } else { Ok(Object(made.into())) }
        };
        Ok(Self { value: font(Font::Value)?, small: font(Font::Small)?, context, picture: None })
    }

    fn select(&self, font: Font) {
        let font = if font == Font::Value { &self.value } else { &self.small };
        // SAFETY: the fonts are deleted after the context.
        unsafe { SelectObject(self.context.0, font.0) };
    }

    /// Leaves the finished picture in the context. Also answers with its pixels.
    fn draw(&mut self, plan: &Plan) -> Result<&[u32]> {
        let dc = self.context.0;
        let count = usize::try_from(plan.w)
            .ok()
            .filter(|&n| n > 0)
            .and_then(|w| {
                usize::try_from(plan.h).ok().filter(|&n| n > 0).and_then(|h| w.checked_mul(h))
            })
            .ok_or_else(failed)?;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: plan.w,
                // Below zero: the first line is the top one.
                biHeight: -plan.h,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: the header describes the picture, and `bits` is a valid out pointer. A new picture
        // is all zero, which is black.
        let pixels = unsafe {
            let made = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
            if made.is_invalid() || bits.is_null() {
                let _ = DeleteObject(made.into());
                return Err(failed());
            }
            if SelectObject(dc, made.into()).is_invalid() {
                let _ = DeleteObject(made.into());
                return Err(failed());
            }
            self.picture = Some(Object(made.into()));
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0xff_ffff));
            for text in &plan.texts {
                self.select(text.font);
                let letters: Vec<u16> = text.text.encode_utf16().collect();
                TextOutW(dc, text.x, text.y, &letters).ok()?;
            }
            // Windows may still be drawing.
            if !GdiFlush().as_bool() {
                return Err(failed());
            }
            std::slice::from_raw_parts_mut(bits.cast::<u32>(), count)
        };
        // White on black, so every colour says how much of the pixel is covered.
        let ink: Vec<u8> = pixels.iter().map(|p| (p >> 8) as u8).collect();
        pixels.copy_from_slice(&overlay::compose(plan, &ink));
        Ok(pixels)
    }
}

impl Measure for Pen {
    fn width(&self, font: Font, text: &str) -> i32 {
        self.select(font);
        let letters: Vec<u16> = text.encode_utf16().collect();
        let mut size = SIZE::default();
        // SAFETY: a valid out pointer. It stays 0 after a failure.
        let _ = unsafe { GetTextExtentPoint32W(self.context.0, &letters, &mut size) };
        size.cx
    }

    fn line(&self, font: Font) -> (i32, i32) {
        self.select(font);
        let mut metrics = TEXTMETRICW::default();
        // SAFETY: as above.
        let _ = unsafe { GetTextMetricsW(self.context.0, &mut metrics) };
        (metrics.tmHeight, metrics.tmAscent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlay::tests::{over, sample};

    /// Opens no window. Run by hand, with a file to write:
    /// `CC_PICTURE=x.ppm cargo test draws_a_picture -- --ignored --nocapture`
    #[test]
    #[ignore = "writes a picture to look at"]
    fn draws_a_picture() {
        let mut rows_out: Vec<Vec<[u8; 3]>> = Vec::new();
        const WIDE: usize = 1000;
        for (size, dpi) in
            [(Size::Small, 96), (Size::Medium, 96), (Size::Medium, 144), (Size::Large, 144)]
        {
            for values in [sample(), Values::default()] {
                let look = Look { size, ..Look::default() };
                let start = std::time::Instant::now();
                let mut pen = Pen::new(size, dpi).unwrap();
                let plan = overlay::plan(&overlay::rows(&values, &look), size, dpi, &pen);
                let picture = pen.draw(&plan).unwrap();
                println!("{size:?} at {dpi}: {} x {} in {:?}", plan.w, plan.h, start.elapsed());
                for y in -8..plan.h + 8 {
                    let line = (0..WIDE as i32).map(|x| {
                        // White, and then a busy dark picture.
                        let (half, at) = (x / 500, x % 500 - 8);
                        let under = match half {
                            0 => [255; 3],
                            _ if (x / 9 + y / 7) % 2 == 0 => [40, 120, 30],
                            _ => [0; 3],
                        };
                        let own = (0..plan.w).contains(&at) && (0..plan.h).contains(&y);
                        if own { over(picture[(y * plan.w + at) as usize], under) } else { under }
                    });
                    rows_out.push(line.collect());
                }
            }
        }
        let mut file = format!("P6 {WIDE} {} 255\n", rows_out.len()).into_bytes();
        file.extend(rows_out.iter().flatten().flatten());
        std::fs::write(std::env::var("CC_PICTURE").unwrap(), file).unwrap();
    }
}
