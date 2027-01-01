# Phase 2: Control (1 January 2027)

**Goal:** the app changes settings. Every write was tried on the laptop from the release build, then restored.

## 1. Power modes
- Quiet, Power saving, Entertainment and Performance, on Home and on Modes.
- Sends command `121` sub 25, then sets the Windows power mode and reads it back:

| Mode | Firmware value | Windows power mode |
|---|---|---|
| Quiet | 0 | Best power efficiency |
| Power saving | 1 | Best power efficiency |
| Performance | 2 | Best performance |
| Entertainment | 3 | Balanced |

- The accent colour follows the chosen mode.
- The laptop cannot report its mode, so none is marked until you choose one.
- If the Windows part fails, the app says the laptop mode changed but Windows did not.

## 2. NVIDIA GPU off in Power saving
- A warning comes first, with **Cancel** focused: programs using the GPU will close.
- Disabling a device needs admin rights. The app starts itself as `--nvidia off|on`, Windows asks, and that
  copy does only the switch. The rest of the app runs as a normal user.
- **Off:** disable `ACPI\NVDA0820` (NVIDIA Platform Controllers), then send command `4` function 34 = 0. The GPU,
  its HD audio and its audio controller leave the PCI bus on their own.
- **On:** send function 34 = 1, then enable the device.
- The sequence was **observed** on the old app while the owner pressed Fn+3, not guessed. The GPU display device
  itself is never disabled.
- The app closes its own NVIDIA driver connection first, and shows "Off" while the GPU is gone.
- "Turn NVIDIA on" is offered while it is off, also after a restart of the app. Choosing another mode turns it on.
- Off takes about 5 s, on about 6 s.

## 3. Fans
- Automatic, Maximum and Custom (command `121` sub 1 = 0, 1, 6).
- A table of the stored fan curve, read from buffer 13.

## 4. Screen
- Refresh rate 60 or 144 Hz, offering only rates the screen reports.
- "Follow the charger": 60 Hz on battery, the fastest rate when plugged in. Applied when switched on, when the
  app starts, and on every charger change, also with the window behind or minimized.

## 5. Saved settings
`%APPDATA%\ControlCenter\config.json`, with a `version` field: theme, follow the charger, last values sent.
Written to a draft file first, so a crash cannot leave half a file. A broken file gives the defaults.

## 6. Safety
- Writes are typed enums with tested byte encodings; ranges are checked in the backend, not only in the UI.
- A choice only moves when the write worked; otherwise the reason is shown.
- The GPU switch-off undoes itself if a step fails. The device disable is not kept after a restart.
- With `CC_MOCK=1` nothing on the laptop or in Windows is changed.
- A notice says that the old app may change settings back while it runs.

## 7. Fixed during testing
- Pressing Enter on a control dropped the keyboard focus, because buttons were disabled during the write.

## 8. Dropped
- **Extra fan speed in Automatic** (sub 14). The laptop accepts it, but duty stayed at 28% with 40% and 100%, at
  rest and under full load.

## 9. Verified on the laptop
| Check | Result |
|---|---|
| Quiet and Power saving under full load | about 1.97 GHz |
| Entertainment and Performance under full load | about 2.95 GHz |
| Fan Maximum | 100% duty, about 5,400 rpm |
| Fan Custom | follows the stored curve (44% at 56 °C) |
| 60 / 144 Hz | switches and reads back |
| Follow the charger, unplugged and plugged in | 60 Hz and 144 Hz; with it off the screen stayed at 144 Hz |
| GPU off from the app, and back | devices gone and back; app shows "Off" then awake |
| Memory with the window open | 171 to 176 MB (target under 200 MB) |

Checks: `npm run check` with no errors or warnings, 7 UI tests, `cargo fmt` and `clippy` clean,
15 backend tests, release build.

## Known gaps
- Refusing the Windows permission prompt has not been tried.
- Restarting the laptop while the GPU is off has not been tried; whether the firmware keeps function 34 is unknown.
- CPU use with the window in front measured about 35% of one thread (phase 1: 26 to 30%). The cause is not known.
- The install folder is writable by the user, so another program could swap the file before the admin prompt.
  Acceptable for a personal build, not for a published one.
- The fan curve cannot be edited yet (phase 5).
