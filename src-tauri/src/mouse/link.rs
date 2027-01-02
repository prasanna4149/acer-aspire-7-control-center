//! Reading and writing the mouse. This is the only place that sends anything to it, one thing at a time.
//!
//! A change reads the block, changes only what differs, stores it, and reads it again. The old values are
//! in a file before the first byte goes out, so a pulled cable can be put right.

use super::{
    LIGHT_OFF, LIGHT_PRESS, Light, Settings, Stage,
    macros::KEYS,
    memory::{self, Block, Memory, SETTINGS, SIZE, mode_byte, nibbles},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    thread,
    time::Duration,
};

/// One report, with its number 7 first.
pub type Packet = [u8; 8];

pub trait Wire: Send {
    fn send(&mut self, packet: Packet) -> Result<(), String>;
    fn receive(&mut self) -> Result<Packet, String>;
    /// How long the mouse needs after each report.
    fn pause(&self) -> Duration {
        PAUSE
    }
}

/// What the backup holds: all settings, and all keys with the mouse's own data before them.
const KEPT: [std::ops::Range<usize>; 2] = [SETTINGS, 0x400..KEYS.end];
const PAUSE: Duration = Duration::from_millis(2);

type Open = Box<dyn Fn() -> Result<Box<dyn Wire>, String> + Send>;

pub struct Link(Mutex<Inner>);

struct Inner {
    open: Open,
    wire: Option<Box<dyn Wire>>,
    folder: PathBuf,
    /// The mouse shows a light that is not kept.
    previewing: bool,
    /// Another program that talks to the mouse is running.
    busy: fn() -> bool,
}

/// The values from before the last change.
#[derive(Serialize, Deserialize)]
struct Undo {
    /// False while the change is being stored, and after it was cut off.
    finished: bool,
    blocks: Vec<(u16, Block)>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum UndoState {
    None,
    Ready,
    /// The last change was cut off.
    Unfinished,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Status {
    pub settings: Settings,
    pub undo: UndoState,
    /// Without the first backup nothing can be saved.
    pub backup: bool,
    pub other_program: bool,
}

impl Link {
    pub fn new(open: Open, folder: PathBuf, busy: fn() -> bool) -> Self {
        Self(Mutex::new(Inner { open, wire: None, folder, previewing: false, busy }))
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn read(&self) -> Result<Status, String> {
        self.lock().with(|inner, wire| {
            let memory = read_all(wire)?;
            Ok(inner.status(&memory))
        })
    }

    /// Keeps the mouse as it was before this app changed anything. Does nothing when that is there already.
    pub fn back_up(&self) -> Result<(), String> {
        self.lock().with(|inner, wire| {
            let path = inner.file("mouse-backup.bin");
            if path.try_exists().map_err(|e| format!("not saved: {e}"))? {
                return inner.backup().map(drop).map_err(|_| {
                    "the existing mouse backup cannot be read; it was left untouched".into()
                });
            }
            let first = read_kept(wire)?;
            if first != read_kept(wire)? {
                return Err("the mouse was read twice with different answers".into());
            }
            fs::create_dir_all(&inner.folder).map_err(|e| format!("not saved: {e}"))?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(path)
                .map_err(|e| format!("not saved: {e}"))?;
            file.write_all(&first)
                .and_then(|()| file.sync_all())
                .map_err(|e| format!("not saved: {e}"))?;
            drop(file);
            inner.backup().map(drop)
        })
    }

    /// `shown` is what the app read before. What the mouse's own keys changed since then stays.
    pub fn save(&self, settings: &Settings, shown: &Settings) -> Result<Status, String> {
        self.lock().with(|inner, wire| {
            if inner.undo()?.is_some_and(|u| !u.finished) {
                return Err("the last change was cut off, so undo it first".into());
            }
            let old = read_all(wire)?;
            let now = memory::decode(&old);
            let mut wanted = settings.clone();
            let in_use = wanted.stages.get(usize::from(now.stage));
            if wanted.stage == shown.stage && in_use.is_some_and(|stage| stage.on) {
                wanted.stage = now.stage;
            }
            if wanted.light == shown.light {
                wanted.light = now.light;
            }
            let new = memory::encode(&old, &wanted)?;
            if (0..SIZE).any(|i| old[i] != new[i] && !memory::may_change(i)) {
                return Err("this would change a part of the mouse that is not known".into());
            }
            let blocks = memory::changes(&old, &new);
            let plan = blocks.into_iter().map(|(at, want)| {
                let now = read_block(wire, at)?;
                let was = &old[usize::from(at)..];
                // Where nothing changes, the byte in the mouse stays.
                let want =
                    std::array::from_fn(|i| if want[i] == was[i] { now[i] } else { want[i] });
                Ok((at, now, want))
            });
            let plan = plan.collect::<Result<Vec<_>, String>>()?;
            inner.store(wire, &plan)?;
            Ok(inner.status(&read_all(wire)?))
        })
    }

    /// Puts back the values from before the last change. Doing it twice brings the change back.
    pub fn undo(&self) -> Result<Status, String> {
        self.lock().with(|inner, wire| {
            let undo = inner.undo()?.ok_or("there is nothing to undo")?;
            inner.put_back(wire, undo.blocks)
        })
    }

    /// Puts the mouse back as it was before this app changed anything.
    pub fn restore(&self) -> Result<Status, String> {
        self.lock().with(|inner, wire| {
            let backup = inner.backup()?;
            let blocks = memory::changes(&read_kept(wire)?, &backup);
            inner.put_back(wire, blocks)
        })
    }

    /// Shows a light without keeping it. It is gone after `end_preview`, or when the mouse is unplugged.
    pub fn preview(&self, light: &Light, stages: &[Stage; 6]) -> Result<(), String> {
        light.check()?;
        self.lock().with(|inner, wire| {
            inner.free()?;
            check_mouse(wire)?;
            inner.previewing = true;
            for (i, stage) in stages.iter().enumerate() {
                send_colour(wire, (i as u8) << 5, stage.colour)?;
            }
            for (i, colour) in light.colours.iter().enumerate() {
                send_colour(wire, (i as u8) << 5 | 0x10, colour.rgb)?;
            }
            let on = light.colours.iter().enumerate();
            let mask = on.fold(0, |mask, (i, colour)| mask | u8::from(colour.on) << i);
            let high = if (8..LIGHT_PRESS).contains(&light.mode) { 0x80 } else { 0 };
            let used = if light.mode == LIGHT_OFF { 0 } else { 0x80 | mask };
            let mode = mode_byte(light.mode, light.speed);
            let way = light.direction << 4 | 0x0b;
            send(wire, [7, 0x13, used, mode, way, 7 - light.brightness, high, 2])
        })
    }

    /// The mouse goes on with the light that is kept in it.
    pub fn end_preview(&self) -> Result<(), String> {
        self.lock().with(|inner, wire| {
            inner.free()?;
            apply(wire)?;
            inner.previewing = false;
            Ok(())
        })
    }

    /// For when the page is gone without a word: the window was closed or the app ends.
    pub fn leave(&self) {
        let previewing = self.lock().previewing;
        if previewing {
            let _ = self.end_preview();
        }
    }
}

impl Inner {
    /// Opens the mouse when needed. After an error it is opened again the next time.
    fn with<T>(
        &mut self,
        work: impl FnOnce(&mut Self, &mut dyn Wire) -> Result<T, String>,
    ) -> Result<T, String> {
        // What was opened before the mouse was unplugged is of no use any more.
        let kept = self.wire.take().and_then(|mut wire| wire.receive().is_ok().then_some(wire));
        let mut wire = match kept {
            Some(wire) => wire,
            None => (self.open)()?,
        };
        let result = work(self, wire.as_mut());
        if result.is_ok() {
            self.wire = Some(wire);
        }
        result
    }

    fn file(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    fn free(&self) -> Result<(), String> {
        if (self.busy)() {
            return Err("close the mouse maker's program first".into());
        }
        Ok(())
    }

    fn backup(&self) -> Result<Memory, String> {
        let bytes = fs::read(self.file("mouse-backup.bin")).unwrap_or_default();
        let memory = Memory::try_from(bytes).ok().filter(|m| memory::is_known(m));
        memory.ok_or_else(|| "there is no backup of the mouse yet".into())
    }

    fn undo(&self) -> Result<Option<Undo>, String> {
        let bytes = match fs::read(self.file("mouse-undo.json")) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(_) => {
                return Err("the mouse undo file cannot be read; it was left untouched".into());
            }
        };
        serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| "the mouse undo file cannot be read; it was left untouched".into())
    }

    fn keep_undo(&self, undo: &Undo) -> Result<(), String> {
        let text = serde_json::to_vec(undo).map_err(|e| e.to_string())?;
        write_file(&self.file("mouse-undo.json"), &text)
    }

    fn status(&self, memory: &Memory) -> Status {
        Status {
            settings: memory::decode(memory),
            undo: match self.undo() {
                Ok(None) => UndoState::None,
                Ok(Some(undo)) if undo.finished => UndoState::Ready,
                Ok(Some(_)) | Err(_) => UndoState::Unfinished,
            },
            backup: self.backup().is_ok(),
            other_program: (self.busy)(),
        }
    }

    fn put_back(&self, wire: &mut dyn Wire, blocks: Vec<(u16, Block)>) -> Result<Status, String> {
        check_mouse(wire)?;
        let plan = blocks.into_iter().map(|(at, want)| {
            if usize::from(at) + 8 > SIZE || at < 8 || at % 8 != 0 {
                return Err("this part of the mouse is never written".into());
            }
            let now = read_block(wire, at)?;
            let wanted = std::array::from_fn(|i| {
                let mask = memory::change_mask(usize::from(at) + i);
                (now[i] & !mask) | (want[i] & mask)
            });
            Ok((at, now, wanted))
        });
        let plan = plan.collect::<Result<Vec<_>, String>>()?;
        self.store(wire, &plan)?;
        Ok(self.status(&read_all(wire)?))
    }

    /// Stores blocks of (address, value now, new value).
    fn store(&self, wire: &mut dyn Wire, plan: &[(u16, Block, Block)]) -> Result<(), String> {
        self.free()?;
        self.backup()?;
        if plan.iter().any(|(at, now, want)| {
            *at < 8
                || at % 8 != 0
                || usize::from(*at) + 8 > SIZE
                || (0..8)
                    .any(|i| (now[i] ^ want[i]) & !memory::change_mask(usize::from(*at) + i) != 0)
        }) {
            return Err("this part of the mouse is never written".into());
        }
        let plan: Vec<_> = plan.iter().filter(|(_, now, want)| now != want).collect();
        // After a cut-off change the file has the good values, so it stays until they are back.
        let mending = self.undo()?.is_some_and(|u| !u.finished);
        let mut undo =
            Undo { finished: false, blocks: plan.iter().map(|(at, now, _)| (*at, *now)).collect() };
        if plan.is_empty() {
            if mending {
                let _ = fs::remove_file(self.file("mouse-undo.json"));
            }
            return Ok(());
        }
        if !mending {
            self.keep_undo(&undo)?;
        }
        for (at, _, want) in &plan {
            write_block(wire, *at, want)?;
            if read_block(wire, *at)? != *want {
                return Err("the mouse did not keep the change".into());
            }
        }
        apply(wire)?;
        thread::sleep(Duration::from_millis(50));
        check_mouse(wire)?;
        for (at, _, want) in &plan {
            if read_block(wire, *at)? != *want {
                return Err("the mouse did not keep the change".into());
            }
        }
        if mending {
            return fs::remove_file(self.file("mouse-undo.json")).map_err(|e| e.to_string());
        }
        undo.finished = true;
        self.keep_undo(&undo)
    }
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let draft = path.with_extension("tmp");
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&draft, bytes))
        .and_then(|()| fs::rename(&draft, path))
        .map_err(|e| format!("not saved: {e}"))
}

fn send(wire: &mut dyn Wire, packet: Packet) -> Result<(), String> {
    wire.send(packet)?;
    thread::sleep(wire.pause());
    Ok(())
}

/// The memory command: what to do, which byte of the block, and its value.
fn memory_packet(step: u8, index: usize, at: u16, value: u8) -> Packet {
    let [low, high] = at.to_le_bytes();
    [7, 0x18, step, index as u8, low, high, value, 7]
}
const IDLE: Packet = [7, 0x18, 0, 0, 0, 0, 0, 0];

fn read_block(wire: &mut dyn Wire, at: u16) -> Result<Block, String> {
    for i in 0..8 {
        send(wire, memory_packet(3, i, at, 0))?;
    }
    let [_, _, _, _, low, high, ..] = memory_packet(0, 0, at, 0);
    send(wire, [7, 0x18, 0, 0, low, high, 0, 0])?;
    let mut block = [0; 8];
    for (i, byte) in block.iter_mut().enumerate() {
        send(wire, memory_packet(5, i, at, 0))?;
        *byte = wire.receive()?[1];
    }
    send(wire, IDLE)?;
    Ok(block)
}

fn write_block(wire: &mut dyn Wire, at: u16, block: &Block) -> Result<(), String> {
    for (i, byte) in block.iter().enumerate() {
        send(wire, memory_packet(3, i, at, *byte))?;
    }
    thread::sleep(PAUSE);
    send(wire, memory_packet(9, 0, at, 0))?;
    let [low, high] = at.to_le_bytes();
    send(wire, [7, 0x18, 0, 0, low, high, 0, 0])
}

/// The mouse reads its memory again and uses it.
fn apply(wire: &mut dyn Wire) -> Result<(), String> {
    send(wire, [7, 0x18, 0x10, 0, 0, 0, 0, 0])?;
    thread::sleep(Duration::from_millis(5));
    send(wire, IDLE)
}

fn send_colour(wire: &mut dyn Wire, slot: u8, rgb: super::Rgb) -> Result<(), String> {
    let [r, g, b] = nibbles(rgb);
    send(wire, [7, 0x14, slot | g, r << 4 | b, 0, 0, 0, 0])
}

/// The first answer after a pause can be an old one, so the block with the identity is read twice.
fn check_mouse(wire: &mut dyn Wire) -> Result<Block, String> {
    read_block(wire, 0)?;
    let head = read_block(wire, 0)?;
    if memory::is_known(&head) {
        Ok(head)
    } else {
        Err("this mouse is not the kind this app knows".into())
    }
}

fn read_into(
    wire: &mut dyn Wire,
    memory: &mut [u8],
    mut addresses: impl Iterator<Item = usize>,
    last: fn(&Block) -> bool,
) -> Result<(), String> {
    addresses
        .try_for_each(|at| {
            let block = read_block(wire, at as u16)?;
            memory[at..at + 8].copy_from_slice(&block);
            // An error without text ends the loop.
            if last(&block) { Err(String::new()) } else { Ok(()) }
        })
        .or_else(|e| if e.is_empty() { Ok(()) } else { Err(e) })
}

/// The settings, and the keys of macros as far as they go.
fn read_all(wire: &mut dyn Wire) -> Result<Memory, String> {
    let mut memory = [0xff; SIZE];
    memory[..8].copy_from_slice(&check_mouse(wire)?);
    read_into(wire, &mut memory, SETTINGS.step_by(8).skip(1), |_| false)?;
    read_into(wire, &mut memory, KEYS.step_by(8), |b| b.iter().all(|b| matches!(b, 0 | 0xff)))?;
    Ok(memory)
}

fn read_kept(wire: &mut dyn Wire) -> Result<Memory, String> {
    let mut memory = [0; SIZE];
    check_mouse(wire)?;
    for part in KEPT {
        read_into(wire, &mut memory, part.step_by(8), |_| false)?;
    }
    Ok(memory)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mouse::{
        macros::{Action, Step},
        mock::{Mock, SAMPLE},
        real::Usb,
    };

    struct Desk {
        link: Link,
        mock: Mock,
        folder: PathBuf,
    }

    impl Desk {
        fn new(name: &str) -> Self {
            let folder = crate::test_folder(&format!("mouse-{name}"));
            let mock = Mock::default();
            let copy = mock.clone();
            let open = Box::new(move || Ok(Box::new(copy.open()) as Box<dyn Wire>));
            Self { link: Link::new(open, folder.clone(), || false), mock, folder }
        }
        fn memory(&self) -> Vec<u8> {
            self.mock.inside.lock().unwrap().memory.clone()
        }
    }
    impl Drop for Desk {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    fn with_macro(mut settings: Settings) -> Settings {
        let steps = [(4, true), (4, false)].map(|(key, down)| Step { key, down, wait_ms: 20 });
        settings.buttons[3] = Action::Macro { held: false, times: 3, steps: steps.to_vec() };
        settings.polling_hz = 500;
        settings
    }

    #[test]
    fn saves_undoes_and_restores() {
        let desk = Desk::new("save");
        let first = desk.link.read().unwrap();
        assert!(!first.backup && first.undo == UndoState::None);
        let new = with_macro(first.settings.clone());
        assert!(desk.link.save(&new, &first.settings).is_err(), "no backup yet");
        assert_eq!(desk.memory(), SAMPLE);

        desk.link.back_up().unwrap();
        let saved = desk.link.save(&new, &first.settings).unwrap();
        assert_eq!((&saved.settings, saved.undo), (&new, UndoState::Ready));
        assert_eq!(desk.memory()[..8], SAMPLE[..8]);

        // The same again stores nothing.
        let count = desk.mock.inside.lock().unwrap().stored;
        desk.link.save(&new, &first.settings).unwrap();
        assert_eq!(desk.mock.inside.lock().unwrap().stored, count);

        assert_eq!(desk.link.undo().unwrap().settings, first.settings);
        assert_eq!(desk.memory(), SAMPLE);
        assert_eq!(desk.link.undo().unwrap().settings, new);
        assert_eq!(desk.link.restore().unwrap().settings, first.settings);
        assert_eq!(desk.memory(), SAMPLE);
    }

    #[test]
    fn an_unreadable_backup_is_never_replaced() {
        let desk = Desk::new("bad-backup");
        let path = desk.folder.join("mouse-backup.bin");
        fs::write(&path, b"older backup").unwrap();
        assert!(desk.link.back_up().is_err());
        assert_eq!(fs::read(path).unwrap(), b"older backup");
        assert_eq!(desk.memory(), SAMPLE);
    }

    #[test]
    fn an_unreadable_undo_is_never_replaced() {
        let desk = Desk::new("bad-undo");
        desk.link.back_up().unwrap();
        let before = desk.link.read().unwrap().settings;
        let path = desk.folder.join("mouse-undo.json");
        fs::write(&path, b"older undo").unwrap();
        let wanted = with_macro(before.clone());
        assert!(desk.link.save(&wanted, &before).is_err());
        assert!(desk.link.undo().is_err());
        assert_eq!(fs::read(path).unwrap(), b"older undo");
        assert_eq!(desk.memory(), SAMPLE);
    }

    #[test]
    fn what_the_mouse_changed_itself_stays() {
        let desk = Desk::new("keys");
        desk.link.back_up().unwrap();
        let shown = desk.link.read().unwrap().settings;
        // The DPI button was pressed after the app read the mouse.
        desk.mock.inside.lock().unwrap().memory[0x18] = 0x09;
        let new = Settings { polling_hz: 250, ..shown.clone() };
        let saved = desk.link.save(&new, &shown).unwrap().settings;
        assert_eq!((saved.stage, saved.polling_hz), (1, 250));
        let chosen = desk.link.save(&Settings { stage: 4, ..saved.clone() }, &saved).unwrap();
        assert_eq!(chosen.settings.stage, 4);
    }

    #[test]
    fn undo_keeps_unknown_bits_and_refuses_an_invalid_block() {
        let desk = Desk::new("undo-bits");
        desk.link.back_up().unwrap();
        let before = desk.link.read().unwrap().settings;
        let hz = if before.polling_hz == 250 { 500 } else { 250 };
        desk.link.save(&Settings { polling_hz: hz, ..before.clone() }, &before).unwrap();
        let unknown = {
            let mut inside = desk.mock.inside.lock().unwrap();
            inside.memory[0x18] ^= 0x80;
            inside.memory[0x18] & 0x80
        };
        desk.link.undo().unwrap();
        assert_eq!(desk.memory()[0x18] & 0x80, unknown);
        desk.link
            .lock()
            .keep_undo(&Undo { finished: true, blocks: vec![(SIZE as u16, [0; 8])] })
            .unwrap();
        assert!(desk.link.undo().is_err());
    }

    #[test]
    fn store_refuses_changes_to_unknown_bits() {
        let desk = Desk::new("store-bits");
        desk.link.back_up().unwrap();
        let bytes = desk.memory();
        let now: Block = bytes[0x18..0x20].try_into().unwrap();
        let mut wanted = now;
        wanted[0] ^= 0x80;
        let result = desk.link.lock().with(|inner, wire| inner.store(wire, &[(0x18, now, wanted)]));
        assert!(result.is_err());
        assert_eq!(desk.memory(), bytes);
    }

    #[test]
    fn a_pulled_cable_can_be_put_right() {
        let desk = Desk::new("cable");
        desk.link.back_up().unwrap();
        let first = desk.link.read().unwrap().settings;
        desk.mock.inside.lock().unwrap().breaks_after = Some(2);
        assert!(desk.link.save(&with_macro(first.clone()), &first).is_err());
        assert_ne!(desk.memory(), SAMPLE);
        assert!(desk.link.read().is_err());

        // Plugged in again, and pulled again while it is put right.
        desk.mock.inside.lock().unwrap().breaks_after = Some(1);
        assert_eq!(desk.link.read().unwrap().undo, UndoState::Unfinished);
        assert!(desk.link.undo().is_err());
        desk.mock.inside.lock().unwrap().breaks_after = None;
        assert!(desk.link.save(&first, &first).unwrap_err().contains("undo it first"));
        assert_eq!(desk.link.undo().unwrap().undo, UndoState::None);
        assert_eq!(desk.memory(), SAMPLE);
    }

    #[test]
    fn works_at_once_after_a_replug() {
        let desk = Desk::new("replug");
        desk.link.read().unwrap();
        desk.mock.pull_after(Some(0));
        desk.mock.pull_after(None);
        assert!(desk.link.read().is_ok());
    }

    #[test]
    fn a_wrong_answer_is_noticed() {
        let desk = Desk::new("broken");
        desk.link.back_up().unwrap();
        let mut settings = desk.link.read().unwrap().settings;
        settings.polling_hz = 125;
        desk.mock.inside.lock().unwrap().broken = true;
        assert!(desk.link.save(&settings, &settings).unwrap_err().contains("did not keep"));
        assert_eq!(desk.mock.inside.lock().unwrap().stored, 1);

        let other = Desk::new("other");
        other.mock.inside.lock().unwrap().memory[3] = 0;
        assert!(other.link.read().is_err() && other.link.back_up().is_err());
    }

    #[test]
    fn nothing_is_sent_while_the_makers_program_runs() {
        let desk = Desk::new("busy");
        desk.link.back_up().unwrap();
        desk.link.lock().busy = || true;
        let status = desk.link.read().unwrap();
        assert!(status.other_program);
        assert!(desk.link.save(&with_macro(status.settings.clone()), &status.settings).is_err());
        assert!(desk.link.preview(&status.settings.light, &status.settings.stages).is_err());
        assert!(desk.mock.inside.lock().unwrap().sent.is_empty());
    }

    #[test]
    fn a_light_preview_stores_nothing() {
        let desk = Desk::new("light");
        let Settings { light, stages, .. } = desk.link.read().unwrap().settings;
        desk.link.preview(&Light { mode: 9, speed: 4, ..light }, &stages).unwrap();
        desk.link.preview(&Light { mode: LIGHT_OFF, ..light }, &stages).unwrap();
        desk.link.end_preview().unwrap();
        desk.link.leave();
        let inside = desk.mock.inside.lock().unwrap();
        assert!(inside.stored == 0 && inside.memory == SAMPLE);
        assert_eq!(inside.sent.len(), 29, "nothing more to end");
        assert_eq!(inside.sent[0], [7, 0x14, 0, 0x0f, 0, 0, 0, 0]);
        assert_eq!(inside.sent[13], [7, 0x13, 0xff, 0x94, 0x0b, 0, 0x80, 2]);
        assert_eq!(inside.sent[27][..4], [7, 0x13, 0, 0x87]);
        assert_eq!(inside.sent[28], [7, 0x18, 0x10, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_closed_window_ends_the_preview() {
        let desk = Desk::new("leave");
        let Settings { light, stages, .. } = desk.link.read().unwrap().settings;
        desk.link.leave();
        assert!(desk.mock.inside.lock().unwrap().sent.is_empty());
        desk.link.preview(&light, &stages).unwrap();
        desk.link.leave();
        let last = desk.mock.inside.lock().unwrap().sent.last().copied();
        assert_eq!(last, Some([7, 0x18, 0x10, 0, 0, 0, 0, 0]));
    }

    /// Reads the plugged-in mouse: `cargo test real_mouse -- --ignored --nocapture`.
    #[test]
    #[ignore = "needs the mouse"]
    fn real_mouse_reads() {
        let mut usb = Usb::open().unwrap();
        let start = std::time::Instant::now();
        let memory = read_all(&mut usb).unwrap();
        println!("settings in {:?}: {:#?}", start.elapsed(), memory::decode(&memory));
        let differ: Vec<_> = (0..0x100).filter(|&i| memory[i] != SAMPLE[i]).collect();
        println!("differs from the recording at {differ:x?}");
        assert!(memory::is_known(&memory));
        // The same opening is used again.
        drop(usb);
        let link = hands_link();
        let first = link.read().unwrap();
        assert_eq!(link.read().unwrap(), first);
    }

    /// Shows lights that are not kept: `cargo test real_mouse_light -- --ignored`.
    #[test]
    #[ignore = "changes the light of the mouse for half a minute"]
    fn real_mouse_light() {
        let folder = std::env::temp_dir().join("cc-mouse-light");
        let open = Box::new(|| Usb::open().map(|usb| Box::new(usb) as Box<dyn Wire>));
        let link = Link::new(open, folder, crate::os::process::mouse_app_is_running);
        let Settings { light, stages, .. } = link.read().unwrap().settings;
        let red = stages.map(|s| Stage { colour: [255, 0, 0], ..s });
        let mut blue = light;
        blue.colours.iter_mut().for_each(|c| c.rgb = [0, 0, 255]);
        let steps = [
            Light { mode: 2, brightness: 7, ..blue },
            Light { mode: 2, brightness: 0, ..blue },
            Light { mode: 3, brightness: 7, speed: 4, direction: 0, ..blue },
            Light { mode: 3, brightness: 7, speed: 4, direction: 1, ..blue },
            Light { mode: LIGHT_OFF, ..blue },
        ];
        for step in steps {
            link.preview(&step, &red).unwrap();
            thread::sleep(Duration::from_secs(6));
        }
        link.end_preview().unwrap();
        assert_eq!(link.read().unwrap().settings.light, light);
    }

    /// Stores one kind of change after the other and puts each back. Takes about 3 minutes:
    /// `cargo test real_mouse_saves -- --ignored --nocapture`.
    #[test]
    #[ignore = "stores settings in the mouse for a moment"]
    fn real_mouse_saves() {
        use crate::mouse::macros::{Function, Media};
        let folder = std::env::temp_dir().join("cc-mouse-saves");
        let fresh = || {
            let open = Box::new(|| Usb::open().map(|usb| Box::new(usb) as Box<dyn Wire>));
            Link::new(open, folder.clone(), crate::os::process::mouse_app_is_running)
        };
        fresh().back_up().unwrap();
        let before = fresh().read().unwrap().settings;
        let key = |key, down| Step { key, down, wait_ms: 30 };
        let abc = [4, 5, 6].into_iter().flat_map(|k| [key(k, true), key(k, false)]).collect();
        let plain = |function| Action::Plain { function };
        let copy = Action::Shortcut { ctrl: true, shift: false, alt: false, win: false, key: 6 };
        type Change = Box<dyn Fn(&mut Settings)>;
        let changes: [(&str, Change); 9] = [
            ("polling", Box::new(|s| s.polling_hz = 125)),
            (
                "dpi",
                Box::new(|s| {
                    s.stages[0] = Stage { on: false, dpi: 400, colour: [255, 0, 255] };
                    s.stages[5].dpi = 12800;
                }),
            ),
            (
                "light",
                Box::new(|s| {
                    let new = Light { mode: 9, speed: 5, brightness: 3, direction: 1, ..s.light };
                    s.light = new;
                    s.light.colours[6].rgb = [255, 0, 0];
                }),
            ),
            ("fire time", Box::new(|s| s.fire_ms = 100)),
            ("button", Box::new(move |s| s.buttons[4] = plain(Function::DoubleClick))),
            ("fire button", Box::new(move |s| s.buttons[7] = plain(Function::Off))),
            ("media key", Box::new(|s| s.buttons[4] = Action::Media { key: Media::Mute })),
            ("shortcut", Box::new(move |s| s.buttons[4] = copy.clone())),
            (
                "macro",
                Box::new(move |s| {
                    let steps: &Vec<Step> = &abc;
                    s.buttons[4] = Action::Macro { held: false, times: 3, steps: steps.clone() };
                }),
            ),
        ];
        for (name, change) in changes {
            let mut wanted = before.clone();
            change(&mut wanted);
            let saved = fresh().save(&wanted, &before).map(drop);
            // A new opening reads what is really in the mouse.
            let stored = fresh().read().map(|s| s.settings);
            let back = if saved.is_ok() { fresh().undo() } else { fresh().restore() };
            println!("{name}: saved {saved:?}, kept {}", stored.as_ref() == Ok(&wanted));
            if back.as_ref().map(|s| &s.settings) != Ok(&before) {
                println!("{name}: undo gave {back:?}, now the backup");
                fresh().restore().unwrap();
                panic!("{name}: undo did not work");
            }
            assert!(saved.is_ok(), "{name}: {saved:?}");
            assert_eq!(stored, Ok(wanted), "{name}");
        }
        assert_eq!(fresh().restore().unwrap().settings, before);
        let link = fresh();
        let backup = link.lock().backup().unwrap();
        let kept = link.lock().with(|_, wire| read_kept(wire)).unwrap();
        assert!(memory::changes(&kept, &backup).is_empty());
        println!("everything is as before");
    }

    fn for_hands(before: &Settings) -> Settings {
        use crate::mouse::macros::{Function, Media};
        let key = |key, down| Step { key, down, wait_ms: 30 };
        let abc = [4, 5, 6].into_iter().flat_map(|k| [key(k, true), key(k, false)]).collect();
        let mut s = Settings { polling_hz: 125, fire_ms: 100, ..before.clone() };
        // F13 is on no keyboard, so the shortcut does nothing in other programs.
        s.buttons[3] =
            Action::Shortcut { ctrl: true, shift: false, alt: false, win: false, key: 0x68 };
        s.buttons[4] = Action::Media { key: Media::Mute };
        s.buttons[5] = Action::Macro { held: false, times: 1, steps: abc };
        s.buttons[6] = Action::Plain { function: Function::Forward };
        s
    }

    fn hands_link() -> Link {
        let open = Box::new(|| Usb::open().map(|usb| Box::new(usb) as Box<dyn Wire>));
        let folder = std::env::temp_dir().join("cc-mouse-hands");
        Link::new(open, folder, crate::os::process::mouse_app_is_running)
    }

    /// For a test by hand: stores other buttons, 125 Hz and 100 ms, until `real_mouse_hands_end`.
    #[test]
    #[ignore = "stores settings in the mouse"]
    fn real_mouse_hands_start() {
        let link = hands_link();
        link.back_up().unwrap();
        let before = memory::decode(&link.lock().backup().unwrap());
        let now = link.read().unwrap().settings;
        link.save(&for_hands(&before), &now).unwrap();
    }

    /// Says if the settings are still there, and restores the backup.
    #[test]
    #[ignore = "needs real_mouse_hands_start first"]
    fn real_mouse_hands_end() {
        let link = hands_link();
        let before = memory::decode(&link.lock().backup().unwrap());
        let stored = link.read().map(|s| s.settings);
        let back = link.restore().map(|s| s.settings);
        let mut wanted = for_hands(&before);
        // The DPI and light buttons of the mouse may have been pressed.
        if let Ok(s) = &stored {
            (wanted.stage, wanted.light) = (s.stage, s.light);
        }
        println!("KEPT {}", stored == Ok(wanted));
        println!("RESTORED {}", back.as_ref() == Ok(&before));
        assert_eq!(back, Ok(before));
    }
}
