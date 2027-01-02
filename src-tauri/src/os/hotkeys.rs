//! Keyboard shortcuts that work in every program, with `RegisterHotKey`. Windows sends only the asked-for
//! combinations, so the app never sees other keys. A thread of its own, because Windows
//! reports them to the thread that asked.

use crate::shortcuts::Keys;
use std::{
    sync::{
        Mutex, PoisonError,
        mpsc::{Receiver, Sender, channel},
    },
    thread,
    time::Duration,
};
use windows::Win32::{
    Foundation::{LPARAM, WPARAM},
    System::Threading::GetCurrentThreadId,
    UI::{
        Input::KeyboardAndMouse::{
            HOT_KEY_MODIFIERS, MOD_NOREPEAT, RegisterHotKey, UnregisterHotKey,
        },
        WindowsAndMessaging::{
            GetMessageW, KillTimer, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, SetTimer,
            WM_APP, WM_HOTKEY, WM_TIMER,
        },
    },
};

const ANSWER_WITHIN: Duration = Duration::from_secs(2);
/// A page that stopped while it recorded keys must not leave the shortcuts off.
const REST_MS: u32 = 30_000;
/// For a try. The real ones count from 0.
const TRY_ID: i32 = 0xbfff;

enum Order {
    /// Ask for these instead of the ones before.
    Set(Vec<Keys>),
    /// Is this one free now?
    Try(Keys),
    /// Let go of all while new keys are recorded, or take them again.
    Rest(bool),
    /// Ask again for the ones that were taken.
    Again,
}

/// Answers with the keys that are taken.
type Answer = Sender<Vec<Keys>>;

/// Empty in a sample run, where every combination counts as free and none works.
#[derive(Default)]
pub struct Hotkeys {
    line: KeyboardLine,
    wanted: Mutex<Vec<Keys>>,
}

#[derive(Default)]
enum KeyboardLine {
    #[default]
    Sample,
    Failed,
    Live(Line),
}

struct Line {
    thread: u32,
    orders: Mutex<Sender<(Order, Answer)>>,
}

impl Hotkeys {
    pub fn start(pressed: impl Fn(Keys) + Send + 'static) -> Self {
        let (orders, inbox) = channel();
        let (ready, started) = channel();
        thread::spawn(move || run(&inbox, &ready, pressed));
        let thread = started.recv_timeout(ANSWER_WITHIN).ok();
        let line = thread.map_or(KeyboardLine::Failed, |thread| {
            KeyboardLine::Live(Line { thread, orders: Mutex::new(orders) })
        });
        Self { line, wanted: Mutex::new(Vec::new()) }
    }

    fn ask(&self, order: Order) -> Option<Vec<Keys>> {
        let line = match &self.line {
            KeyboardLine::Sample => return Some(Vec::new()),
            KeyboardLine::Failed => return None,
            KeyboardLine::Live(line) => line,
        };
        let (answer, taken) = channel();
        if !line.orders.lock().is_ok_and(|orders| orders.send((order, answer)).is_ok()) {
            return None;
        }
        // SAFETY: only wakes our own thread.
        unsafe { PostThreadMessageW(line.thread, WM_APP, WPARAM(0), LPARAM(0)) }.ok()?;
        taken.recv_timeout(ANSWER_WITHIN).ok()
    }

    /// Answers with the ones that Windows or another program has.
    pub fn set(&self, keys: Vec<Keys>) -> Vec<Keys> {
        // Keep requests in the same order as their recorded lists, even across windows.
        let mut wanted = self.wanted.lock().unwrap_or_else(PoisonError::into_inner);
        *wanted = keys.clone();
        self.ask(Order::Set(keys.clone())).unwrap_or(keys)
    }

    pub fn is_free(&self, keys: Keys) -> bool {
        self.ask(Order::Try(keys)).is_some_and(|taken| taken.is_empty())
    }

    pub fn rest(&self, on: bool) -> bool {
        self.ask(Order::Rest(on)).is_some()
    }

    pub fn taken(&self) -> Vec<Keys> {
        self.ask(Order::Again)
            .unwrap_or_else(|| self.wanted.lock().unwrap_or_else(PoisonError::into_inner).clone())
    }
}

/// What `Desk` needs from Windows.
trait Keyboard {
    fn take(&mut self, id: i32, keys: Keys) -> bool;
    fn free(&mut self, id: i32);
}

struct Windows;

impl Keyboard for Windows {
    fn take(&mut self, id: i32, keys: Keys) -> bool {
        let (modifiers, key) = keys.for_windows();
        // SAFETY: plain numbers. Without a window the message comes to this thread.
        unsafe { RegisterHotKey(None, id, HOT_KEY_MODIFIERS(modifiers) | MOD_NOREPEAT, key) }
            .is_ok()
    }

    fn free(&mut self, id: i32) {
        // SAFETY: an own number.
        let _ = unsafe { UnregisterHotKey(None, id) };
    }
}

/// Each wanted combination, and if this app has it. Its place is its number.
struct Desk<K> {
    keyboard: K,
    keys: Vec<(Keys, bool)>,
    resting: bool,
}

impl<K: Keyboard> Desk<K> {
    fn drop_all(&mut self) {
        for (id, (_, ours)) in self.keys.iter_mut().enumerate() {
            if std::mem::take(ours) {
                self.keyboard.free(id as i32);
            }
        }
    }

    fn take_missing(&mut self) {
        if self.resting {
            return;
        }
        for (id, (keys, ours)) in self.keys.iter_mut().enumerate() {
            *ours = *ours || self.keyboard.take(id as i32, *keys);
        }
    }

    fn taken(&self) -> Vec<Keys> {
        let lost = self.keys.iter().filter(|(_, ours)| !ours && !self.resting);
        lost.map(|(keys, _)| *keys).collect()
    }

    fn obey(&mut self, order: Order) -> Vec<Keys> {
        match order {
            Order::Try(keys) => {
                let free = self.keyboard.take(TRY_ID, keys);
                if free {
                    self.keyboard.free(TRY_ID);
                }
                return if free { Vec::new() } else { vec![keys] };
            }
            Order::Set(keys) => {
                self.drop_all();
                self.keys = keys.into_iter().map(|keys| (keys, false)).collect();
            }
            Order::Rest(on) => {
                self.resting = on;
                if on {
                    self.drop_all();
                }
            }
            Order::Again => {}
        }
        self.take_missing();
        self.taken()
    }
}

fn run(inbox: &Receiver<(Order, Answer)>, ready: &Sender<u32>, pressed: impl Fn(Keys)) {
    let mut message = MSG::default();
    // SAFETY: `message` is valid. Looking once makes the queue that others post to.
    let thread = unsafe {
        let _ = PeekMessageW(&mut message, None, 0, 0, PM_NOREMOVE);
        GetCurrentThreadId()
    };
    let _ = ready.send(thread);
    let mut desk = Desk { keyboard: Windows, keys: Vec::new(), resting: false };
    let mut timer = 0;
    // SAFETY: as above. 0 is the end and -1 a failure.
    while unsafe { GetMessageW(&mut message, None, 0, 0) }.0 > 0 {
        match message.message {
            WM_HOTKEY => pressed(Keys::from_message(message.lParam.0 as u32)),
            WM_APP => {
                for (order, answer) in inbox.try_iter() {
                    let _ = answer.send(desk.obey(order));
                }
            }
            WM_TIMER => drop(desk.obey(Order::Rest(false))),
            _ => {}
        }
        // SAFETY: a timer of this thread, without a function.
        unsafe {
            if desk.resting && timer == 0 {
                timer = SetTimer(None, 0, REST_MS, None);
            } else if !desk.resting && timer != 0 {
                let _ = KillTimer(None, timer);
                timer = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What others have, and what this app holds.
    #[derive(Default)]
    struct Fake {
        others: Vec<Keys>,
        ours: Vec<(i32, Keys)>,
    }

    impl Keyboard for Fake {
        fn take(&mut self, id: i32, keys: Keys) -> bool {
            assert!(self.ours.iter().all(|(other, _)| *other != id), "{id} twice");
            let free = !self.others.contains(&keys) && !self.ours.iter().any(|(_, k)| *k == keys);
            if free {
                self.ours.push((id, keys));
            }
            free
        }
        fn free(&mut self, id: i32) {
            self.ours.retain(|(other, _)| *other != id);
        }
    }

    #[test]
    fn says_what_is_taken_and_asks_again_later() {
        let [a, b] = b"AB".map(|key| Keys { ctrl: true, alt: true, key, ..Keys::default() });
        let keyboard = Fake { others: vec![b], ..Fake::default() };
        let mut desk = Desk { keyboard, keys: Vec::new(), resting: false };
        assert_eq!(desk.obey(Order::Set(vec![a, b])), [b]);
        assert_eq!(desk.obey(Order::Try(b)), [b]);
        assert_eq!(desk.keyboard.ours, [(0, a)]);

        // While new keys are recorded none is held, and none counts as taken.
        assert_eq!(desk.obey(Order::Rest(true)), []);
        assert_eq!((desk.keyboard.ours.len(), desk.obey(Order::Try(a))), (0, vec![]));
        assert_eq!(desk.obey(Order::Set(vec![b, a])), []);
        assert_eq!(desk.keyboard.ours.len(), 0);
        assert_eq!(desk.obey(Order::Rest(false)), [b]);

        // The other program was closed.
        desk.keyboard.others.clear();
        assert_eq!(desk.obey(Order::Again), []);
        assert_eq!(desk.keyboard.ours, [(1, a), (0, b)]);
        assert_eq!(desk.obey(Order::Set(vec![])), []);
        assert_eq!(desk.keyboard.ours, []);
    }

    #[test]
    fn a_sample_run_asks_windows_for_nothing() {
        let sample = Hotkeys::default();
        assert!(sample.is_free(Keys::default()) && sample.set(vec![Keys::default()]).is_empty());
    }

    #[test]
    fn a_failed_thread_does_not_claim_shortcuts_are_available() {
        let failed = Hotkeys { line: KeyboardLine::Failed, ..Hotkeys::default() };
        let keys = Keys { ctrl: true, alt: true, key: b'Q', ..Keys::default() };
        assert!(!failed.is_free(keys));
        assert!(!failed.rest(true));
        assert_eq!(failed.set(vec![keys]), [keys]);
        assert_eq!(failed.taken(), [keys]);
    }
}
