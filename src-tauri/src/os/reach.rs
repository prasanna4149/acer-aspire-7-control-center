//! What an own shortcut may do outside the app: open something, or type a text. Both are missing from test
//! builds, so that no test can start a program or press a key.

#[cfg(not(test))]
pub use real::{open, type_text};

/// Two events for each part of each character: down, then up. They carry the character itself and no key,
/// so nothing can stay pressed.
fn strokes(text: &str) -> Vec<(u16, bool)> {
    text.encode_utf16().flat_map(|unit| [(unit, false), (unit, true)]).collect()
}

/// The next event releases the last key when Windows accepted only its down event.
fn release_after_partial(sent: usize, total: usize) -> Option<usize> {
    (sent < total && sent % 2 == 1).then_some(sent)
}

/// True when the keys of the shortcut are let go, seen twice in a row. False when that takes too long.
fn wait_until_free(mut held: impl FnMut() -> bool, mut pause: impl FnMut(), looks: u32) -> bool {
    let mut free = 0;
    for _ in 0..looks {
        free = if held() { 0 } else { free + 1 };
        if free == 2 {
            return true;
        }
        pause();
    }
    false
}

#[cfg(test)]
pub fn open(_target: &str) -> Result<(), String> {
    Err("not in a test".into())
}

#[cfg(test)]
pub fn type_text(_text: &str, _key: u8) -> Result<(), String> {
    Err("not in a test".into())
}

#[cfg(not(test))]
mod real {
    use super::{release_after_partial, strokes, wait_until_free};
    use std::{thread, time::Duration};
    use windows::{
        Win32::{
            System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
            UI::{
                Input::KeyboardAndMouse::{
                    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
                    KEYEVENTF_UNICODE, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LWIN, VK_MENU,
                    VK_RWIN, VK_SHIFT,
                },
                Shell::ShellExecuteW,
                WindowsAndMessaging::SW_SHOWNORMAL,
            },
        },
        core::{HSTRING, PCWSTR, w},
    };

    const LOOK_EVERY: Duration = Duration::from_millis(20);
    /// 3 seconds.
    const LOOKS: u32 = 150;

    /// As a double click would, without arguments, a shell or admin rights.
    pub fn open(target: &str) -> Result<(), String> {
        let target = HSTRING::from(target);
        // SAFETY: the text outlives the call. Some programs are opened through COM.
        let code = unsafe {
            let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let none = PCWSTR::null();
            let code = ShellExecuteW(None, w!("open"), &target, none, none, SW_SHOWNORMAL);
            if com {
                CoUninitialize();
            }
            code.0 as usize
        };
        // Above 32 it worked.
        if code > 32 { Ok(()) } else { Err(format!("Windows could not open it (error {code})")) }
    }

    /// Waits until Ctrl, Alt, Shift, Windows and the key itself are let go: the text would be shortcuts
    /// otherwise, and a key still held would repeat.
    pub fn type_text(text: &str, key: u8) -> Result<(), String> {
        let keys = [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN, VIRTUAL_KEY(key.into())];
        // SAFETY: only reads the state of a key.
        let held = || keys.iter().any(|k| unsafe { GetAsyncKeyState(k.0.into()) } < 0);
        if !wait_until_free(held, || thread::sleep(LOOK_EVERY), LOOKS) {
            return Err("the keys were held too long, so nothing was typed".into());
        }
        let events: Vec<INPUT> = strokes(text)
            .into_iter()
            .map(|(unit, up)| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wScan: unit,
                        dwFlags: if up {
                            KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
                        } else {
                            KEYEVENTF_UNICODE
                        },
                        ..Default::default()
                    },
                },
            })
            .collect();
        // SAFETY: the events are complete and their real size is passed. One call, so nothing comes between.
        let sent = unsafe { SendInput(&events, size_of::<INPUT>() as i32) };
        if sent as usize == events.len() {
            Ok(())
        } else {
            if let Some(index) = release_after_partial(sent as usize, events.len()) {
                // SAFETY: this is the matching key-up event from the original array.
                let released =
                    unsafe { SendInput(&events[index..=index], size_of::<INPUT>() as i32) };
                if released != 1 {
                    return Err("Windows did not let the app release a key".into());
                }
            }
            Err("Windows did not let the app type there".into())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_character_goes_down_and_up() {
        let all = strokes("aé😀");
        // The last one has two parts.
        assert_eq!(all.len(), 8);
        for pair in all.chunks(2) {
            assert_eq!((pair[0].0, pair[0].1, pair[1].1), (pair[1].0, false, true));
        }
    }

    #[test]
    fn a_partial_send_identifies_the_missing_release() {
        assert_eq!(release_after_partial(0, 6), None);
        assert_eq!(release_after_partial(1, 6), Some(1));
        assert_eq!(release_after_partial(2, 6), None);
        assert_eq!(release_after_partial(5, 6), Some(5));
        assert_eq!(release_after_partial(6, 6), None);
    }

    #[test]
    fn waits_until_the_keys_are_let_go() {
        let run = |held: &[bool]| {
            let mut left = held.iter().copied();
            wait_until_free(|| left.next().unwrap_or(true), || (), 6)
        };
        assert!(run(&[false, false]));
        assert!(run(&[true, true, false, true, false, false]));
        assert!(!run(&[true; 6]) && !run(&[false, true, false, true, false, true]));
    }

    #[test]
    fn a_test_can_neither_open_nor_type() {
        assert!(open("https://example.com").is_err() && type_text("a", 0).is_err());
    }
}
