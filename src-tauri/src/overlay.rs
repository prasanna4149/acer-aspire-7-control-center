//! Small readings above other windows, for games: what they say and how they look. The window itself
//! is in `os/overlay_window.rs`. Nothing here touches a game.

use crate::{
    firmware::decode,
    gpu::Gpu,
    ipc::Control,
    os::{
        cpu::CpuLoad,
        overlay_window::{self, Link},
    },
};
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Size {
    Small,
    Medium,
    Large,
}

/// The settings of the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub on: bool,
    pub corner: Corner,
    pub size: Size,
    pub temp: bool,
    pub load: bool,
    pub watts: bool,
    pub fans: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            on: false,
            corner: Corner::TopLeft,
            size: Size::Medium,
            temp: true,
            load: true,
            watts: true,
            fans: true,
        }
    }
}

impl Look {
    pub fn check(&self) -> Result<(), String> {
        if self.temp || self.load || self.watts || self.fans {
            return Ok(());
        }
        Err("choose at least one reading".into())
    }

    /// Only these come from the NVIDIA driver. The laptop itself reports the rest.
    pub fn asks_gpu(&self) -> bool {
        self.on && (self.load || self.watts)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Part {
    temp_c: Option<u32>,
    load_pct: Option<u32>,
    watts: Option<f32>,
    fan_rpm: Option<u32>,
}

/// One set of readings. What is missing stays empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Values {
    cpu: Part,
    gpu: Part,
}

impl Values {
    /// `gpu_rests`: the temperature the laptop reports for a sleeping GPU says nothing.
    pub fn new(
        fans: Option<&decode::Readings>,
        cpu: Option<&CpuLoad>,
        gpu: Option<&Gpu>,
        gpu_rests: bool,
    ) -> Self {
        Self {
            cpu: Part {
                temp_c: fans.and_then(|f| f.cpu.temp_c).map(Into::into),
                load_pct: cpu.map(|c| c.load_pct),
                watts: cpu.and_then(|c| c.power_w),
                fan_rpm: fans.map(|f| f.cpu.fan_rpm),
            },
            gpu: Part {
                temp_c: fans.filter(|_| !gpu_rests).and_then(|f| f.gpu.temp_c).map(Into::into),
                load_pct: gpu.and_then(Gpu::load_pct),
                watts: gpu.and_then(Gpu::power_w),
                fan_rpm: fans.map(|f| f.gpu.fan_rpm),
            },
        }
    }
}

type Colour = [u8; 3];
/// The dark values of `tokens.css`: `--bg`, `--text`, `--sub`, `--cpu` and `--gpu`.
const PLATE: Colour = [0x0b, 0x0c, 0x10];
const TEXT: Colour = [0xf4, 0xf5, 0xf8];
const UNIT: Colour = [0xb8, 0xbb, 0xc6];
const CPU: Colour = [0xff, 0x83, 0x46];
const GPU: Colour = [0x67, 0xc4, 0xff];
/// Dark enough to read the text on a white picture.
const PLATE_ALPHA: f32 = 0.84;
const MISSING: &str = "–";

#[derive(Clone, Debug, PartialEq)]
struct Cell {
    value: String,
    unit: &'static str,
    /// Keeps the place for it, so that nothing moves when a number grows.
    widest: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    name: &'static str,
    colour: Colour,
    cells: Vec<Cell>,
}

pub fn rows(values: &Values, look: &Look) -> Vec<Row> {
    let row = |name, colour, part: &Part| {
        let cell = |shown: bool, value: Option<u32>, unit, widest| {
            let value = value.map_or_else(|| MISSING.to_owned(), |n| n.to_string());
            shown.then_some(Cell { value, unit, widest })
        };
        let cells = [
            cell(look.temp, part.temp_c, "°C", "100"),
            cell(look.load, part.load_pct, "%", "100"),
            cell(look.watts, part.watts.map(|w| w.round() as u32), "W", "100"),
            cell(look.fans, part.fan_rpm, "rpm", "8888"),
        ];
        Row { name, colour, cells: cells.into_iter().flatten().collect() }
    };
    vec![row("CPU", CPU, &values.cpu), row("GPU", GPU, &values.gpu)]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Font {
    Value,
    Small,
}

/// Measures text in pixels.
pub trait Measure {
    fn width(&self, font: Font, text: &str) -> i32;
    /// The height of a line, and how much of it is above the base line.
    fn line(&self, font: Font) -> (i32, i32);
}

#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub text: String,
    pub font: Font,
    colour: Colour,
    pub x: i32,
    pub y: i32,
    w: i32,
    h: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub w: i32,
    pub h: i32,
    round: i32,
    pub texts: Vec<Text>,
}

/// Pixels for a length at 100% and medium size. `dpi` is 96 at 100%.
fn px(length: f32, size: Size, dpi: u32) -> i32 {
    let size = match size {
        Size::Small => 0.8,
        Size::Medium => 1.0,
        Size::Large => 1.35,
    };
    (length * size * dpi as f32 / 96.0).round() as i32
}

pub fn font_px(font: Font, size: Size, dpi: u32) -> i32 {
    px(if font == Font::Value { 16.0 } else { 12.0 }, size, dpi)
}

/// A table: a line for each chip, a column for each reading, numbers to the right.
pub fn plan(rows: &[Row], size: Size, dpi: u32, measure: &dyn Measure) -> Plan {
    let px = |length| px(length, size, dpi);
    let (pad_x, pad_y, gap, unit_gap) = (px(10.0), px(6.0), px(14.0), px(2.0));
    let (height, base) = measure.line(Font::Value);
    let widest = |widths: &mut dyn Iterator<Item = i32>| widths.max().unwrap_or(0);
    let names = widest(&mut rows.iter().map(|r| measure.width(Font::Small, r.name)));
    let mut texts = Vec::new();
    let mut add = |line: usize, text: &str, font, colour, x| {
        let (h, above) = measure.line(font);
        let y = pad_y + line as i32 * height + base - above;
        let w = measure.width(font, text);
        texts.push(Text { text: text.to_owned(), font, colour, x, y, w, h });
    };
    for (line, row) in rows.iter().enumerate() {
        add(line, row.name, Font::Small, row.colour, pad_x);
    }
    let mut x = pad_x + names;
    for column in 0..rows.iter().map(|r| r.cells.len()).max().unwrap_or(0) {
        let cells = || rows.iter().enumerate().filter_map(|(i, r)| Some((i, r.cells.get(column)?)));
        let value = |text: &str| measure.width(Font::Value, text);
        let values = widest(&mut cells().map(|(_, c)| value(&c.value).max(value(c.widest))));
        let units = widest(&mut cells().map(|(_, c)| measure.width(Font::Small, c.unit)));
        let end = x + gap + values;
        for (line, cell) in cells() {
            add(line, &cell.value, Font::Value, TEXT, end - value(&cell.value));
            add(line, cell.unit, Font::Small, UNIT, end + unit_gap);
        }
        x = end + unit_gap + units;
    }
    Plan { w: x + pad_x, h: 2 * pad_y + height * rows.len() as i32, round: px(8.0), texts }
}

/// How much of this pixel is inside the rounded plate, 0 to 1.
fn inside(plan: &Plan, x: i32, y: i32) -> f32 {
    let round = plan.round as f32;
    let past = |at: i32, length: i32| {
        let at = at as f32 + 0.5;
        (round - at).max(at - (length as f32 - round)).max(0.0)
    };
    (round - past(x, plan.w).hypot(past(y, plan.h)) + 0.5).clamp(0.0, 1.0)
}

/// Blue, green, red, alpha; the colours already multiplied by alpha, as Windows wants them.
fn pixel(colour: Colour, ink: u8, inside: f32) -> u32 {
    let ink = f32::from(ink) / 255.0;
    let plate = PLATE_ALPHA * inside * (1.0 - ink);
    let mix = |i: usize| (f32::from(colour[i]) * ink + f32::from(PLATE[i]) * plate).round() as u8;
    let alpha = ((ink + plate) * 255.0).round() as u8;
    u32::from_le_bytes([mix(2), mix(1), mix(0), alpha])
}

/// The finished picture. `ink` says how much of each pixel the white-on-black text covers.
pub fn compose(plan: &Plan, ink: &[u8]) -> Vec<u32> {
    let mut picture = Vec::with_capacity(ink.len());
    for (i, &ink) in ink.iter().enumerate() {
        let (x, y) = (i as i32 % plan.w, i as i32 / plan.w);
        let of = |t: &&Text| (t.x..t.x + t.w).contains(&x) && (t.y..t.y + t.h).contains(&y);
        let colour = match ink {
            0 => PLATE,
            // A letter may reach a little out of its box.
            _ => plan.texts.iter().find(of).map_or(TEXT, |t| t.colour),
        };
        picture.push(pixel(colour, ink, inside(plan, x, y)));
    }
    picture
}

/// The free part of a screen, without the taskbar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

pub fn place(corner: Corner, area: Area, (w, h): (i32, i32), dpi: u32) -> (i32, i32) {
    let edge = px(12.0, Size::Medium, dpi);
    let left = matches!(corner, Corner::TopLeft | Corner::BottomLeft);
    let top = matches!(corner, Corner::TopLeft | Corner::TopRight);
    (
        if left { area.left + edge } else { area.right - w - edge },
        if top { area.top + edge } else { area.bottom - h - edge },
    )
}

#[derive(Default)]
pub struct Overlay {
    link: Link,
    /// Held while the settings change, so that the window gets the ones saved last.
    turn: Mutex<()>,
}

impl Overlay {
    /// Does nothing while it is off.
    pub fn show(&self, values: Values) {
        overlay_window::values(&self.link, values);
    }

    pub fn close(&self) {
        overlay_window::look(&self.link, None);
    }
}

/// Opens, changes or closes the window as the settings say.
pub fn apply(app: &AppHandle) {
    let look = app.state::<Control>().config.get().overlay;
    overlay_window::look(&app.state::<Overlay>().link, look.on.then_some(look));
}

pub fn set(app: &AppHandle, change: impl FnOnce(&mut Look)) -> Result<(), String> {
    let (control, overlay) = (app.state::<Control>(), app.state::<Overlay>());
    let _turn = overlay.turn.lock().unwrap_or_else(PoisonError::into_inner);
    let mut look = control.config.get().overlay;
    change(&mut look);
    look.check()?;
    let saved = control.config.update(|c| c.overlay = look);
    apply(app);
    // New readings at once.
    control.mark_changed();
    let _ = app.emit("config:changed", ());
    saved
}

/// For the flyout and a keyboard shortcut. Any thread may call it.
pub fn toggle(app: &AppHandle) -> Result<(), String> {
    set(app, |look| look.on = !look.on)
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Every letter is half as wide as the font is high.
    struct Plain;
    impl Measure for Plain {
        fn width(&self, font: Font, text: &str) -> i32 {
            let letter = if font == Font::Value { 8 } else { 6 };
            letter * text.chars().count() as i32
        }
        fn line(&self, font: Font) -> (i32, i32) {
            if font == Font::Value { (20, 16) } else { (15, 12) }
        }
    }

    pub fn sample() -> Values {
        let part = |temp_c, load_pct, watts, fan_rpm| Part {
            temp_c: Some(temp_c),
            load_pct: Some(load_pct),
            watts: Some(watts),
            fan_rpm: Some(fan_rpm),
        };
        Values { cpu: part(71, 8, 15.4, 2310), gpu: part(100, 97, 58.6, 980) }
    }

    fn words(values: &Values, look: &Look) -> Vec<String> {
        let cells = |r: &Row| -> String {
            r.cells.iter().map(|c| format!(" {}{}", c.value, c.unit)).collect()
        };
        rows(values, look).iter().map(|r| r.name.to_owned() + &cells(r)).collect()
    }

    #[test]
    fn says_only_what_was_chosen_and_read() {
        let all = Look::default();
        assert_eq!(words(&sample(), &all), ["CPU 71°C 8% 15W 2310rpm", "GPU 100°C 97% 59W 980rpm"]);
        let some = Look { load: false, fans: false, ..all };
        assert_eq!(words(&sample(), &some), ["CPU 71°C 15W", "GPU 100°C 59W"]);
        assert_eq!(words(&Values::default(), &some), ["CPU –°C –W", "GPU –°C –W"]);
    }

    #[test]
    fn a_resting_gpu_has_no_temperature_but_its_fan_still_counts() {
        let fan =
            |temp_c, fan_rpm| decode::FanReading { temp_c: Some(temp_c), fan_rpm, duty_pct: 40 };
        let fans = decode::Readings { cpu: fan(50, 2000), gpu: fan(45, 1900) };
        let cpu = CpuLoad { load_pct: 5, clock_mhz: 2000, power_w: None };
        let values = Values::new(Some(&fans), Some(&cpu), Some(&Gpu::Asleep), true);
        let look = Look::default();
        assert_eq!(words(&values, &look), ["CPU 50°C 5% –W 2000rpm", "GPU –°C –% –W 1900rpm"]);
        let none = Values::new(None, None, None, false);
        assert_eq!(none, Values::default());
    }

    #[test]
    fn asks_the_gpu_only_for_what_only_it_knows() {
        let on = Look { on: true, ..Look::default() };
        assert!(on.asks_gpu() && !Look::default().asks_gpu());
        assert!(!Look { load: false, watts: false, ..on }.asks_gpu());
        assert!(
            Look { temp: false, load: false, watts: false, fans: false, ..on }.check().is_err()
        );
    }

    #[test]
    fn nothing_moves_or_overlaps_when_a_number_changes() {
        let look = Look::default();
        let plan = |values: &Values| plan(&rows(values, &look), look.size, 96, &Plain);
        let (full, empty) = (plan(&sample()), plan(&Values::default()));
        assert_eq!((full.w, full.h), (empty.w, empty.h));
        for plan in [full, empty] {
            for (i, a) in plan.texts.iter().enumerate() {
                assert!(a.x >= 10 && a.x + a.w <= plan.w - 10 && a.y + a.h <= plan.h, "{a:?}");
                for b in &plan.texts[i + 1..] {
                    let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y != b.y;
                    assert!(apart, "{a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn follows_the_scale_of_the_screen() {
        assert_eq!(font_px(Font::Value, Size::Medium, 96), 16);
        assert_eq!(font_px(Font::Value, Size::Medium, 144), 24);
        assert!(font_px(Font::Value, Size::Small, 96) < font_px(Font::Value, Size::Large, 96));
    }

    #[test]
    fn stays_in_its_corner_of_any_screen() {
        // A second screen to the left gives places below zero.
        let area = Area { left: -1920, top: 0, right: 0, bottom: 1032 };
        let at = |corner| place(corner, area, (300, 50), 96);
        assert_eq!(at(Corner::TopLeft), (-1908, 12));
        assert_eq!(at(Corner::TopRight), (-312, 12));
        assert_eq!(at(Corner::BottomLeft), (-1908, 970));
        assert_eq!(at(Corner::BottomRight), (-312, 970));
    }

    /// What a pixel of the overlay looks like on a picture of one colour.
    pub fn over(pixel: u32, picture: Colour) -> Colour {
        let [b, g, r, a] = pixel.to_le_bytes();
        let see = |own: u8, under: u8| {
            own.saturating_add((f32::from(under) * (1.0 - f32::from(a) / 255.0)).round() as u8)
        };
        [see(r, picture[0]), see(g, picture[1]), see(b, picture[2])]
    }

    #[test]
    fn can_be_read_on_white_and_on_black() {
        let light = |colour: Colour| {
            let part = |c: u8| {
                let c = f32::from(c) / 255.0;
                if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
            };
            0.2126 * part(colour[0]) + 0.7152 * part(colour[1]) + 0.0722 * part(colour[2])
        };
        for picture in [[255; 3], [128; 3], [0; 3], [255, 131, 70]] {
            let plate = light(over(pixel(PLATE, 0, 1.0), picture)) + 0.05;
            for colour in [TEXT, UNIT, CPU, GPU] {
                let contrast = (light(over(pixel(colour, 255, 1.0), picture)) + 0.05) / plate;
                assert!(contrast >= 4.5, "{colour:?} on {picture:?}: {contrast}");
            }
        }
    }

    #[test]
    fn corners_are_round_and_clear() {
        let look = Look::default();
        let plan = plan(&rows(&sample(), &look), look.size, 96, &Plain);
        let picture = compose(&plan, &vec![0; (plan.w * plan.h) as usize]);
        assert_eq!(picture[0], 0);
        let middle = picture[(plan.h / 2 * plan.w + plan.w / 2) as usize];
        assert_eq!(middle >> 24, 214);
    }

    #[test]
    fn older_settings_have_it_off() {
        assert_eq!(serde_json::from_str::<Look>("{}").unwrap(), Look::default());
        let look: Look = serde_json::from_str(r#"{"on":true,"corner":"bottom-right"}"#).unwrap();
        assert!(look.on && look.corner == Corner::BottomRight && look.temp);
    }
}
