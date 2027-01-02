//! Keyboard light that moves or says something. The app sends the colours itself, on a thread of its
//! own, and only the zones that changed: one colour costs about 5 ms of a processor thread.

use crate::{
    config::{Light, Zones},
    firmware::commands::{Brightness, BuiltIn, PowerMode},
    ipc::Control,
    os::{idle, log, screen::Screen, sound::Meter},
};
use serde::{Deserialize, Serialize};
use std::{
    f32::consts::TAU,
    sync::{
        Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Manager};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Effect {
    /// The only effect in the keyboard itself that works here, besides breathing.
    Random,
    Spectrum,
    Wave,
    Heartbeat,
    Temperature,
    Battery,
    Mode,
    Screen,
    Music,
}

impl Effect {
    pub fn built_in(self) -> Option<BuiltIn> {
        (self == Self::Random).then_some(BuiltIn::Random)
    }

    /// Plays with the chosen colours instead of its own.
    pub fn uses_colours(self) -> bool {
        matches!(self, Self::Heartbeat | Self::Music)
    }

    /// Changes only when a value changes, so it also runs on battery.
    fn follows(self) -> bool {
        matches!(self, Self::Temperature | Self::Battery | Self::Mode)
    }

    fn pause(self) -> Duration {
        Duration::from_millis(match self {
            Self::Spectrum => 200,
            Self::Wave => 150,
            Self::Heartbeat | Self::Music => 100,
            Self::Screen => 250,
            _ => 500,
        })
    }
}

/// While nothing is to be painted.
const REST: Duration = Duration::from_secs(1);
/// After the keyboard did not answer.
const AFTER_FAILURE: Duration = Duration::from_secs(30);
/// Nobody there, unless the sleep timer says sooner.
const AWAY: Duration = Duration::from_secs(300);
/// A temperature has to move this far, so that the colour does not flicker.
const DEGREES: i32 = 3;

const RED: [u8; 3] = [255, 30, 40];
const AMBER: [u8; 3] = [255, 150, 43];
const MINT: [u8; 3] = [39, 217, 161];
const BLUE: [u8; 3] = [38, 104, 255];
/// For effects that use the chosen colours, before any was chosen.
const FIRST: Zones = [[255, 120, 59]; 3];

/// What the effects need to know from the rest of the app.
#[derive(Default)]
pub struct Glow {
    /// The hottest chip at the last reading.
    heat: Mutex<Option<i32>>,
    /// What was painted last, for the pictures in the window.
    shown: Mutex<Option<Zones>>,
    /// The old app is running and sets the light itself.
    pub held: AtomicBool,
    /// The light was sent in another way, so every zone is due.
    again: AtomicBool,
    /// An effect from the last time starts only if the light is restored.
    allowed: AtomicBool,
}

impl Glow {
    pub fn heat(&self, temp_c: Option<i32>) {
        *self.heat.lock().unwrap_or_else(PoisonError::into_inner) = temp_c;
    }

    pub fn shown(&self) -> Option<Zones> {
        *self.shown.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn show(&self, zones: Option<Zones>) {
        *self.shown.lock().unwrap_or_else(PoisonError::into_inner) = zones;
    }

    pub fn repaint(&self) {
        self.again.store(true, Ordering::Relaxed);
        self.allowed.store(true, Ordering::Relaxed);
    }
}

pub fn start(app: AppHandle) {
    thread::spawn(move || {
        let control = app.state::<Control>();
        if !control.known {
            return;
        }
        let mut painter = Painter::default();
        loop {
            let pause = painter.step(&control);
            thread::sleep(pause);
        }
    });
}

/// What the thread keeps between two steps.
#[derive(Default)]
struct Painter {
    effect: Option<Effect>,
    since: Option<Instant>,
    last: Option<Zones>,
    temp_c: Option<i32>,
    levels: [f32; 3],
    meter: Option<Meter>,
    screen: Option<Screen>,
}

impl Painter {
    /// Paints what is due and says how long to wait.
    fn step(&mut self, control: &Control) -> Duration {
        self.step_at_idle(control, idle::time())
    }

    fn step_at_idle(&mut self, control: &Control, idle_for: Duration) -> Duration {
        let (light, glow) = (control.config.light(), &control.glow);
        let wanted = light.effect.filter(|effect| {
            effect.built_in().is_none()
                && light.brightness != Some(Brightness::Off)
                && glow.allowed.load(Ordering::Relaxed)
                && !glow.held.load(Ordering::Relaxed)
        });
        if wanted != self.effect {
            *self = Self { effect: wanted, since: Some(Instant::now()), ..Self::default() };
        }
        let Some(effect) = wanted else {
            glow.show(None);
            return REST;
        };
        // Do not send even a final colour at the sleep deadline: it can wake the light again.
        if idle_for >= away(&light) {
            return REST;
        }
        if glow.again.swap(false, Ordering::Relaxed) {
            self.last = None;
        }
        let rests = !effect.follows() && on_battery(control);
        let base = light.zones.unwrap_or(FIRST);
        // Standing still, the chosen colours show.
        let zones = if rests { Some(base) } else { self.zones(effect, base, control) };
        let Some(zones) = zones.or(self.last).or(light.zones) else { return REST };
        // A keyboard with one zone gets the middle of the three.
        let zones = if light.one_zone == Some(true) { mixed(zones) } else { zones };
        if self.last != Some(zones) {
            match control.paint(effect, zones, self.last) {
                Ok(()) => {
                    self.last = Some(zones);
                    glow.show(Some(zones));
                }
                Err(text) => {
                    log::line(format!("keyboard light: {text}"));
                    self.last = None;
                    return AFTER_FAILURE;
                }
            }
        }
        if rests { REST } else { effect.pause() }
    }

    fn zones(&mut self, effect: Effect, base: Zones, control: &Control) -> Option<Zones> {
        let seconds = self.since.map_or(0.0, |since| since.elapsed().as_secs_f32());
        match effect {
            Effect::Random => None,
            Effect::Spectrum => Some(spectrum(seconds)),
            Effect::Wave => Some(wave(seconds)),
            Effect::Heartbeat => Some(base.map(|rgb| dimmed(rgb, beat(seconds)))),
            Effect::Temperature => {
                let now = *control.glow.heat.lock().unwrap_or_else(PoisonError::into_inner);
                self.temp_c = steady(self.temp_c, now);
                self.temp_c.map(|temp_c| [heat_colour(temp_c); 3])
            }
            Effect::Battery => control.power_now().map(|(_, pct)| [battery_colour(pct); 3]),
            Effect::Mode => control.sent().0.map(|mode| [mode_colour(mode); 3]),
            Effect::Screen => {
                if self.screen.is_none() {
                    self.screen = Screen::open();
                }
                self.screen.as_mut()?.zones().map(|zones| zones.map(vivid))
            }
            Effect::Music => {
                let meter = self.meter.get_or_insert_with(Meter::default);
                self.levels = louder(self.levels, meter.peaks());
                Some(std::array::from_fn(|i| dimmed(base[i], 0.12 + 0.88 * self.levels[i])))
            }
        }
    }
}

fn on_battery(control: &Control) -> bool {
    control.power_now().is_some_and(|(plugged_in, _)| !plugged_in)
}

/// With a sleep timer the keyboard goes dark by then, and painting could wake it.
fn away(light: &Light) -> Duration {
    match light.sleep_s {
        Some(seconds @ 1..) => Duration::from_secs(seconds.into()).min(AWAY),
        _ => AWAY,
    }
}

/// The colour circle; `turn` 0 and 1 are red.
fn hue(turn: f32) -> [u8; 3] {
    [0.0, 1.0 / 3.0, 2.0 / 3.0].map(|shift| {
        let away = ((turn - shift).rem_euclid(1.0) - 0.5).abs();
        ((away * 6.0 - 1.0).clamp(0.0, 1.0) * 255.0).round() as u8
    })
}

fn spectrum(seconds: f32) -> Zones {
    [hue(seconds / 14.0); 3]
}

/// Runs from left to right.
fn wave(seconds: f32) -> Zones {
    [0.0, 1.0, 2.0].map(|zone| hue(seconds / 6.0 - zone / 5.0))
}

/// Two beats and a rest, as light between a fifth and full. Steps of 5%, so that the rest sends nothing.
fn beat(seconds: f32) -> f32 {
    let at = seconds.rem_euclid(1.6);
    let pulse = |start: f32, length: f32| {
        let part = (at - start) / length;
        if (0.0..1.0).contains(&part) { (1.0 - (part * TAU).cos()) / 2.0 } else { 0.0 }
    };
    let light = 0.2 + 0.8 * pulse(0.0, 0.4).max(0.7 * pulse(0.4, 0.5));
    (light * 20.0).round() / 20.0
}

/// The average of the three zones, in each of them.
fn mixed(zones: Zones) -> Zones {
    let average = |i: usize| (zones.iter().map(|zone| u16::from(zone[i])).sum::<u16>() / 3) as u8;
    [std::array::from_fn(average); 3]
}

fn dimmed(rgb: [u8; 3], light: f32) -> [u8; 3] {
    rgb.map(|part| (f32::from(part) * light).round() as u8)
}

fn steady(shown: Option<i32>, now: Option<i32>) -> Option<i32> {
    match (shown, now) {
        (Some(shown), Some(now)) if (shown - now).abs() < DEGREES => Some(shown),
        (_, now) => now,
    }
}

/// Between the two nearest stops, which go up.
fn between(stops: &[(i32, [u8; 3])], at: i32) -> [u8; 3] {
    let after = stops.iter().position(|stop| stop.0 > at);
    let (Some(after), Some(last)) = (after, stops.last()) else {
        return stops.last().map_or([0; 3], |stop| stop.1);
    };
    let Some(before) = after.checked_sub(1) else { return stops.first().unwrap_or(last).1 };
    let ((low, from), (high, to)) = (stops[before], stops[after]);
    let part = (at - low) as f32 / (high - low) as f32;
    std::array::from_fn(|i| {
        (f32::from(from[i]) + (f32::from(to[i]) - f32::from(from[i])) * part).round() as u8
    })
}

fn heat_colour(temp_c: i32) -> [u8; 3] {
    between(&[(45, BLUE), (60, MINT), (75, AMBER), (88, RED)], temp_c)
}

fn battery_colour(level_pct: u8) -> [u8; 3] {
    between(&[(15, RED), (40, AMBER), (80, MINT)], level_pct.into())
}

/// As on the Modes page (`src/lib/modes.ts`).
fn mode_colour(mode: PowerMode) -> [u8; 3] {
    match mode {
        PowerMode::Quiet => [0x60, 0xc6, 0xff],
        PowerMode::PowerSaving => [0x52, 0xd9, 0x9d],
        PowerMode::Entertainment => [0xb1, 0x9b, 0xff],
        PowerMode::Performance => [0xff, 0x77, 0x3e],
    }
}

/// An average of a picture is nearly grey: the strongest colour is brought up, and grey stays grey.
/// In steps, so that small changes send nothing.
fn vivid(rgb: [u8; 3]) -> [u8; 3] {
    let most = rgb.iter().copied().max().unwrap_or(0);
    let least = rgb.iter().copied().min().unwrap_or(0);
    let floor = f32::from(least) * 0.7;
    let scale = f32::from(most) / (f32::from(most) - floor).max(1.0);
    rgb.map(|part| ((f32::from(part) - floor) * scale / 12.0).round().min(21.0) as u8 * 12)
}

/// Up at once, down slowly. In steps, so that silence sends nothing.
fn louder(shown: [f32; 3], [left, right]: [f32; 2]) -> [f32; 3] {
    let heard = [left, left.max(right), right];
    std::array::from_fn(|i| {
        let level = heard[i].clamp(0.0, 1.0).sqrt().max(shown[i] - 0.15);
        (level.max(0.0) * 16.0).round() / 16.0
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        config::Store,
        firmware::{
            commands::{Write, Zone},
            mock::Mock,
            queue::Queue,
        },
    };

    #[test]
    fn the_colour_circle_and_the_moving_effects() {
        assert_eq!(hue(0.0), [255, 0, 0]);
        assert_eq!(hue(1.0 / 3.0), [0, 255, 0]);
        assert_eq!(hue(-1.0 / 3.0), [0, 0, 255]);
        assert_eq!(hue(0.5), [0, 255, 255]);
        let [left, middle, right] = wave(3.0);
        assert!(left != middle && middle != right);
        // What the left zone shows now comes to the middle later.
        assert_eq!(wave(3.0 + 6.0 / 5.0)[1], left);
        assert!(beat(0.2) > 0.95 && beat(0.65) > 0.7);
        assert_eq!([beat(1.0), beat(1.3), beat(1.5)], [0.2; 3]);
    }

    #[test]
    fn colours_for_values() {
        assert_eq!([heat_colour(20), heat_colour(45)], [BLUE; 2]);
        assert_eq!([heat_colour(88), heat_colour(120)], [RED; 2]);
        assert_eq!([heat_colour(60), battery_colour(100)], [MINT; 2]);
        assert_eq!([battery_colour(0), battery_colour(15)], [RED; 2]);
        assert_eq!(steady(None, None), None);
        assert_eq!(steady(None, Some(50)), Some(50));
        assert_eq!(steady(Some(50), Some(52)), Some(50));
        assert_eq!(steady(Some(50), Some(53)), Some(53));
        // A missing reading clears the smoothing state.
        assert_eq!(steady(Some(50), None), None);
    }

    #[test]
    fn sound_and_picture() {
        assert_eq!(louder([0.0; 3], [0.0; 2]), [0.0; 3]);
        assert_eq!(louder([0.0; 3], [1.0, 0.0]), [1.0, 1.0, 0.0]);
        let quieter = louder([1.0; 3], [0.0; 2]);
        assert!(quieter[0] < 1.0 && quieter[0] > 0.7);
        assert_eq!(vivid([0; 3]), [0; 3]);
        assert_eq!(mixed([[255, 0, 0], [0, 255, 0], [0, 0, 30]]), [[85, 85, 10]; 3]);
        let [red, green, blue] = vivid([120, 90, 60]);
        assert!(red >= 110 && green < 90 && blue < 40);
        let [red, green, blue] = vivid([200; 3]);
        assert!(red == green && green == blue && red > 180);
    }

    #[test]
    fn only_changed_zones_are_sent_and_nothing_without_an_effect() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let control = Control::new(Queue::start(|| Ok(mock)), Store::at(None), true, true);
        let taken = || std::mem::take(&mut *written.lock().unwrap());
        let mut painter = Painter::default();
        // Simulate an active user regardless of how long the Windows runner has been idle.
        painter.step_at_idle(&control, Duration::ZERO);
        assert!(taken().is_empty());

        // Saved, but the light is not to be restored at the start.
        let _ = control.config.update(|c| c.light.effect = Some(Effect::Temperature));
        control.glow.heat(Some(45));
        painter.step_at_idle(&control, Duration::ZERO);
        assert!(taken().is_empty());

        control.glow.repaint();
        painter.step_at_idle(&control, Duration::ZERO);
        let blue = |zone| Write::Colour(zone, BLUE);
        let all = [blue(Zone::Left), blue(Zone::Middle), blue(Zone::Right), Write::Backlight(true)];
        assert_eq!(taken(), all);
        assert_eq!(control.glow.shown(), Some([BLUE; 3]));
        control.glow.heat(Some(46));
        painter.step_at_idle(&control, Duration::ZERO);
        assert!(taken().is_empty());
        control.glow.heat(Some(90));
        painter.step_at_idle(&control, Duration::ZERO);
        assert_eq!(taken().len(), 3);

        // Off, or with the old app: nothing.
        control.glow.held.store(true, Ordering::Relaxed);
        control.glow.heat(Some(45));
        painter.step_at_idle(&control, Duration::ZERO);
        assert!(taken().is_empty());
        control.glow.held.store(false, Ordering::Relaxed);
        let _ = control.config.update(|c| c.light.brightness = Some(Brightness::Off));
        painter.step_at_idle(&control, Duration::ZERO);
        assert!(taken().is_empty() && control.glow.shown().is_none());

        // An effect that was changed meanwhile is not painted over.
        control.paint(Effect::Wave, [BLUE; 3], None).unwrap();
        assert!(taken().is_empty());
    }

    #[test]
    fn rests_before_the_sleep_timer() {
        let away_after = |sleep_s| away(&Light { sleep_s, ..Light::default() }).as_secs();
        assert_eq!([None, Some(0), Some(30), Some(900)].map(away_after), [300, 300, 30, 300]);
    }

    #[test]
    fn no_effect_paints_after_the_sleep_deadline() {
        let mock = Mock::default();
        let written = mock.written.clone();
        let control = Control::new(Queue::start(|| Ok(mock)), Store::at(None), true, true);
        let _ = control.config.update(|c| {
            c.light.effect = Some(Effect::Temperature);
            c.light.sleep_s = Some(30);
        });
        control.glow.heat(Some(45));
        control.glow.repaint();
        let mut painter = Painter::default();
        painter.step_at_idle(&control, Duration::from_secs(30));
        assert!(written.lock().unwrap().is_empty());
        painter.step_at_idle(&control, Duration::ZERO);
        assert!(!written.lock().unwrap().is_empty());
    }
}
