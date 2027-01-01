# Phase 6: Devices (1 January 2027)

**Goal:** every useful function of the GM320 mouse, read and written from this app, without the maker's program.

## 1. Mouse
- **DPI and speed:** 6 stages, each on or off, with 23 values from 200 to 12,800 and a colour; polling 125, 250, 500 or
  1000 Hz; rapid fire time.
- **Light:** 14 modes, speed, brightness, direction and 7 colours. The mouse shows a choice at once, without storing it.
- **Buttons:** 8 buttons with clicks, back, forward, double click, rapid fire, DPI, light, show desktop, off, 12 media keys,
  shortcuts and macros.
- **Macros:** record keys with their pauses, change them, play 1 to 255 times or while held. Up to 127 steps.
- **Profiles:** up to 10 in the app, each with all of the above. They are part of export and import.
- **Try it here:** counts reports and clicks a second and shows the last keys.

## 2. Safe writing
- Nothing is stored before **Save to mouse**, and then only what changed.
- No save without a first backup. Each block is read, changed, stored and read again.
- The old values are in a file before the first byte goes out. After a pulled cable the app offers to put them back.
- Only known bits are changed. The USB identity of the mouse is never written.
- No save while the maker's program runs. One button always stays the left click.
- **Undo** takes back the last save, **Restore** brings back the first backup.

## 3. Windows and keyboard
- Pointer speed and precision, scroll lines, double-click time, swapped buttons, key repeat delay and rate.
- The external keyboard: plugged in or not, facts (blue switches) and key repeat. There is no known way to control its
  lights, so nothing is sent to it.

## 4. Tested
| Test | Result |
|---|---|
| Mouse read by the app | the same bytes as the recording |
| Live light: steady, moving, off | seen on the mouse; nothing stored |
| Nine kinds of save: polling, DPI, light, rapid fire time, button, fire button, media key, shortcut, macro | kept, read back, undone |
| First backup restored | every kept byte as before |
| By hand: changed button, mute, shortcut, macro | each works at once, no replug needed |
| By hand: reports a second | 125 at 125 Hz, up to 934 at 1000 Hz |
| By hand: rapid fire at 100 ms | a click every 208 ms, about 5 a second |
| By hand: unplugged and plugged in again | all settings still there |
| Seven Windows settings | changed and put back |
| Page, macro window, failed and cut-off save | sample data |
| Built app: save, undo, cable pulled in the middle of a save, put back, restore, profiles | sample data |

## 5. Not tried by hand
A macro that plays while held, and rapid fire times other than 100 ms.

## 6. Left out on purpose
- The 4 profiles inside the mouse: they hold only buttons, and switching writes to the block with the USB identity.
- Music light and light per button.
- Recoil macros for games: that is cheating and can get an account banned.
- Light of the external keyboard: nobody has published how, and the app never sends guesses.

## 7. Found out on the way
| What | Result |
|---|---|
| Mode byte for modes 8 to 11 | the extra bit belongs to these four only, not to 8 to 13 |
| Steady light | uses the colour of the DPI stage in use; flowing water uses the light colours |
| Rapid fire time | not the time between two clicks: 100 ms gave a click every 208 ms. The text in the app says what was measured |
| Replug after a button change | not needed, although one public project says so |
| DPI and light buttons on the mouse | they change the stored values too, so a save keeps what they changed in the meantime |

Fixed while testing: the step count in the macro window was cut off, and the button names ran into each other in a small window.

## 8. Fixed after the review of PR #11
| Problem | Now |
|---|---|
| After unplugging and plugging in the mouse, the first read failed, because the old USB opening was used | the opening is checked first and made again |
| A change made while a save was running was lost | it stays and waits to be saved |
| After closing the maker's program, saving stayed off until the page was opened again | noticed within 2 seconds |
| A macro this app cannot read could be overwritten when another button was changed | the save is refused and says which step helps |
| Closing the window left the mouse with a light that was only a preview | the kept light comes back, also when the app ends |
| A backup with 10 full mouse profiles (590 KB) could be exported but not imported | the limit is 1 MB |
| A profile could hold more macros than fit in the mouse | refused when it is saved |
| An unusual double-click time set by another program blocked every other Windows setting | only a changed value is checked |
| Ctrl, Shift, Alt or Windows of one button stayed chosen for the next one | cleared for each button |
| A held Enter was taken as the key of a shortcut | repeats are ignored |
| Recording a macro could not be stopped with the keyboard | hold Esc |
| Scroll lines stopped at 20, Windows allows 100 | up to 100 |
| A DPI stage number the mouse should not have would have blocked every save | ignored; the stage shown in the app is used |
| Small buttons for macro steps and light colours; slider hints not read out by screen readers | 32 px; read out |

The pretend mouse now also loses its opening when the cable is pulled, so the tests see what real USB does.

## 9. Code
- **New, backend:** `mouse/` (memory, macros, link, real, mock, recorded sample), `os/pointer.rs`, `ipc/devices.rs`.
- **New, interface:** `routes/devices/` in parts, `stores/mouse.svelte.ts`, `stores/input.svelte.ts`, `macro.ts`, `keys.ts`,
  `mouse-light.ts`, `Slider.svelte`.
- **Changed:** `config.rs` (mouse profiles; a backup file may now be 1 MB), `os/devices.rs`, `os/process.rs`, search words, the mouse model.
- No new package: the mouse is reached through the `windows` crate. No admin rights.
- 64 backend and 20 interface tests. Six more need the real hardware and are off by default:
  `cargo test real_mouse -- --ignored --list` shows those for the mouse.

## 10. Not checked
- Each of the 14 light modes, 23 DPI values and 12 media keys on the real mouse. One or more of each kind was tried.
- A walk through the new page with the keyboard only, and its contrast worked out in numbers.
- Any mouse other than this GM320 (USB `30FA:1440`): the app does not talk to others.
