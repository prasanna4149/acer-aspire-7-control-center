//! The icon next to the clock: a click opens the flyout, a right click the menu. The icon can show the
//! temperature, and the menu marks what this app has sent.
//!
//! Every change of the icon or the menu waits for the main thread. So it happens on a thread of its own,
//! and the live loop, which also cools the laptop, only leaves a note.

mod number;

use crate::{
    config::Config,
    firmware::commands::{FanMode, PowerMode},
    ipc::Control,
    os::taskbar,
    panes, quick,
};
use std::{
    sync::{
        Mutex,
        mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{
    App, AppHandle, Manager,
    image::Image,
    menu::{CheckMenuItem, IsMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
};

const OPEN: &str = "open";
const EXIT: &str = "exit";
const FULL: &str = "full";
/// Before the name of a profile.
const PROFILE: &str = "profile:";
const NAME: &str = "Control Center";
/// In the order of the Modes page.
const MODES: [(&str, &str, PowerMode); 4] = [
    ("mode:quiet", "Quiet", PowerMode::Quiet),
    ("mode:saving", "Power saving", PowerMode::PowerSaving),
    ("mode:entertainment", "Entertainment", PowerMode::Entertainment),
    ("mode:performance", "Performance", PowerMode::Performance),
];
const FANS: [(&str, &str, FanMode); 3] = [
    ("fan:automatic", "Automatic fans", FanMode::Automatic),
    ("fan:maximum", "Maximum fans", FanMode::Maximum),
    ("fan:custom", "Custom fans", FanMode::Custom),
];
/// Three readings missed in the tray, where one comes every 5 to 10 s.
const MISSING: Duration = Duration::from_secs(35);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Temps {
    cpu: Option<u32>,
    /// Empty while the NVIDIA GPU sleeps or is off.
    gpu: Option<u32>,
}

impl Temps {
    fn hottest(self) -> u32 {
        self.cpu.max(self.gpu).expect("at least one temperature")
    }

    fn text(self) -> String {
        let gpu = self.gpu.map(|t| format!("\nNVIDIA {t} °C")).unwrap_or_default();
        let cpu = self.cpu.map(|t| format!("\nProcessor {t} °C")).unwrap_or_default();
        format!("{NAME}{cpu}{gpu}")
    }
}

/// What the menu shows.
#[derive(Clone, Debug, Default, PartialEq)]
struct Shown {
    mode: Option<PowerMode>,
    fans: Option<FanMode>,
    full: bool,
    profiles: Vec<String>,
}

enum Note {
    Look {
        shown: Shown,
        number: bool,
    },
    Temps(Option<Temps>),
    /// Windows moves the mark by itself when an entry is clicked.
    Clicked,
}

/// Where the live loop and the menu leave notes. They never wait here.
#[derive(Default)]
pub struct Tray(Mutex<Option<Sender<Note>>>);

impl Tray {
    fn note(&self, note: Note) {
        if let Ok(Some(sender)) = self.0.lock().as_deref() {
            let _ = sender.send(note);
        }
    }

    /// Once a second, from the live loop.
    pub fn look(&self, config: &Config, control: &Control) {
        let (mode, fans) = control.sent();
        let shown = Shown {
            mode,
            fans,
            full: control.full().is_some(),
            profiles: config.profiles.iter().map(|p| p.name.clone()).collect(),
        };
        self.note(Note::Look { shown, number: config.tray_temp });
    }

    /// Each reading the live loop made anyway.
    pub fn temps(&self, cpu: Option<u32>, gpu: Option<u32>) {
        self.note(Note::Temps(cpu.or(gpu).map(|_| Temps { cpu, gpu })));
    }
}

pub fn create(app: &App) -> tauri::Result<()> {
    let items = Items::new(app)?;
    let mut tray = TrayIconBuilder::new()
        .tooltip(NAME)
        .menu(&items.menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref().to_owned();
            if id == EXIT {
                return app.exit(0);
            }
            let app = app.clone();
            // Not from this event: creating a window here locks up Windows, and the laptop takes its time.
            thread::spawn(move || {
                chosen(&app, &id);
                app.state::<Tray>().note(Note::Clicked);
            });
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle().clone();
                thread::spawn(move || panes::toggle_flyout(&app));
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    let tray = tray.build(app)?;
    let (sender, inbox) = channel();
    if let Ok(mut slot) = app.state::<Tray>().0.lock() {
        *slot = Some(sender);
    }
    let app = app.handle().clone();
    thread::spawn(move || follow(&app, &tray, &items, &inbox));
    Ok(())
}

fn chosen(app: &AppHandle, id: &str) {
    // At once too, because a mode can take many seconds.
    app.state::<Tray>().note(Note::Clicked);
    if let Some((.., mode)) = MODES.iter().find(|(own, ..)| *own == id) {
        quick::power_mode(app, *mode);
    } else if let Some((.., mode)) = FANS.iter().find(|(own, ..)| *own == id) {
        quick::fan_mode(app, *mode);
    } else if let Some(name) = id.strip_prefix(PROFILE) {
        quick::profile(app, name, true);
    } else if id == FULL {
        quick::full_speed(app);
    } else if id == OPEN {
        panes::open_main(app);
    }
}

struct Items {
    menu: Menu<tauri::Wry>,
    modes: Vec<(PowerMode, CheckMenuItem<tauri::Wry>)>,
    fans: Vec<(FanMode, CheckMenuItem<tauri::Wry>)>,
    full: CheckMenuItem<tauri::Wry>,
    profiles: Submenu<tauri::Wry>,
}

impl Items {
    fn new(app: &App) -> tauri::Result<Self> {
        // On another laptop they could only fail.
        let known = app.state::<Control>().known;
        let mark = |id: &str, name: &str| {
            CheckMenuItem::with_id(app, id, name, known, false, None::<&str>)
        };
        let modes = MODES
            .iter()
            .map(|(id, name, mode)| Ok((*mode, mark(id, name)?)))
            .collect::<tauri::Result<Vec<_>>>()?;
        let fans = FANS
            .iter()
            .map(|(id, name, mode)| Ok((*mode, mark(id, name)?)))
            .collect::<tauri::Result<Vec<_>>>()?;
        let full = mark(FULL, "Full speed for a minute")?;
        // Filled by the first look.
        let profiles = Submenu::new(app, "Profiles", false)?;
        let open = MenuItem::with_id(app, OPEN, "Open Control Center", true, None::<&str>)?;
        let exit = MenuItem::with_id(app, EXIT, "Exit", true, None::<&str>)?;
        let lines = [(); 4].map(|()| PredefinedMenuItem::separator(app));
        let [a, b, c, d] = lines;
        let (a, b, c, d) = (a?, b?, c?, d?);

        let mut all: Vec<&dyn IsMenuItem<tauri::Wry>> = vec![&open, &a];
        all.extend(modes.iter().map(|(_, item)| item as &dyn IsMenuItem<_>));
        all.push(&b);
        all.extend(fans.iter().map(|(_, item)| item as &dyn IsMenuItem<_>));
        all.extend([&full as &dyn IsMenuItem<_>, &c, &profiles, &d, &exit]);
        let menu = Menu::with_items(app, &all)?;
        Ok(Self { menu, modes, fans, full, profiles })
    }

    /// Marks only what this app has sent: the laptop does not report it.
    fn mark(&self, now: &Shown) -> tauri::Result<()> {
        for (mode, item) in &self.modes {
            item.set_checked(now.mode == Some(*mode))?;
        }
        for (mode, item) in &self.fans {
            item.set_checked(now.fans == Some(*mode))?;
        }
        self.full.set_checked(now.full)
    }

    fn list(&self, app: &AppHandle, profiles: &[String]) -> tauri::Result<()> {
        for _ in self.profiles.items()? {
            self.profiles.remove_at(0)?;
        }
        for name in profiles {
            let id = format!("{PROFILE}{name}");
            self.profiles.append(&MenuItem::with_id(app, id, label(name), true, None::<&str>)?)?;
        }
        self.profiles.set_enabled(!profiles.is_empty() && app.state::<Control>().known)
    }
}

/// Windows takes a single & as a mark for the next letter.
fn label(name: &str) -> String {
    name.replace('&', "&&")
}

/// What the icon looks like: a number, its size and the colour of the taskbar.
type Look = Option<(u32, u32, bool)>;

fn follow(app: &AppHandle, tray: &TrayIcon, items: &Items, inbox: &Receiver<Note>) {
    let mut wanted = false;
    let mut last: Option<(Temps, Instant)> = None;
    let mut shown: Option<Shown> = None;
    let mut look: Look = None;
    let mut tip = NAME.to_owned();
    loop {
        match inbox.recv_timeout(MISSING) {
            Ok(Note::Look { shown: now, number }) => {
                wanted = number;
                if shown.as_ref() != Some(&now) {
                    // Tried again with the next look if it fails.
                    let listed = shown.as_ref().is_some_and(|s| s.profiles == now.profiles);
                    let list = if listed { Ok(()) } else { items.list(app, &now.profiles) };
                    shown = items.mark(&now).and(list).is_ok().then_some(now);
                }
            }
            Ok(Note::Temps(temps)) => last = temps.map(|t| (t, Instant::now())),
            Ok(Note::Clicked) => {
                if let Some(now) = &shown {
                    let _ = items.mark(now);
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let temps = fresh(wanted, last, Instant::now());
        let next = temps.map(|t| (t.hottest(), taskbar::icon_size(), taskbar::is_light()));
        if next != look {
            let icon = match next {
                Some((temp_c, size, light)) => {
                    Some(Image::new_owned(number::draw(temp_c, size, light), size, size))
                }
                None => app.default_window_icon().cloned(),
            };
            if tray.set_icon(icon).is_ok() {
                look = next;
            }
        }
        let text = temps.map_or_else(|| NAME.to_owned(), Temps::text);
        if text != tip && tray.set_tooltip(Some(&text)).is_ok() {
            tip = text;
        }
    }
}

/// What to show: nothing when it is switched off, or when the last reading is old.
fn fresh(wanted: bool, last: Option<(Temps, Instant)>, now: Instant) -> Option<Temps> {
    last.filter(|(_, at)| wanted && now.saturating_duration_since(*at) < MISSING).map(|(t, _)| t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_hotter_one_and_names_both() {
        let both = Temps { cpu: Some(61), gpu: Some(70) };
        assert_eq!(both.hottest(), 70);
        assert_eq!(both.text(), "Control Center\nProcessor 61 °C\nNVIDIA 70 °C");
        let gpu = Temps { cpu: None, gpu: Some(97) };
        assert_eq!(gpu.hottest(), 97);
        assert!(!gpu.text().contains("Processor"));
        let alone = Temps { cpu: Some(61), gpu: None };
        assert_eq!((alone.hottest(), alone.text().lines().count()), (61, 2));
    }

    #[test]
    fn an_old_reading_is_not_shown() {
        let temps = Temps { cpu: Some(61), gpu: None };
        let (read, soon) = (Instant::now(), Duration::from_secs(20));
        let last = Some((temps, read));
        assert_eq!(fresh(true, last, read + soon), Some(temps));
        assert_eq!(fresh(true, last, read + MISSING), None);
        assert_eq!(fresh(false, last, read + soon), None);
        assert_eq!(fresh(true, None, read), None);
    }

    #[test]
    fn notes_before_the_icon_is_there_are_dropped() {
        Tray::default().temps(Some(50), None);
        assert_eq!(label("Me & you"), "Me && you");
    }

    #[test]
    fn every_mode_has_one_entry() {
        let ids: std::collections::HashSet<_> =
            MODES.iter().map(|m| m.0).chain(FANS.iter().map(|f| f.0)).collect();
        assert_eq!(ids.len(), 7);
    }
}
