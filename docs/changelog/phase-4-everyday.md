# Phase 4: Everyday (1 January 2027, in trial)

**Goal:** the old app can stay closed for a week.

## 1. Life in the tray
- An icon next to the clock. A left click opens a small panel: battery, the four power modes, CPU and GPU
  temperature, fan mode, keyboard brightness and "Open Control Center". A right click offers Open and Exit.
- Closing the main window keeps the app running (can be switched off). Windows are removed when not in use.
- A second start of the app opens the first one. `--tray` starts without a window.
- "Start with Windows" (one value in the user's `Run` key).

## 2. Fn keys and popups
The app reads key codes from the Windows log that the vendor service writes. No admin rights are needed.

| Key | What the app does |
|---|---|
| Fn+3 | Next power mode; quick presses make one change |
| Keyboard light down / up | Changes the level and shows it |
| Camera | Switches the camera (the key only asks) |
| Touchpad | Shows on or off (the key switches it itself) |
| Caps Lock, Num Lock | Shows on or off |

Popups also cover Scroll Lock, fan mode, Fn lock, charging, airplane mode, a temperature warning and failed
changes. They never take the keyboard or the mouse.

## 3. Switches
- Home: Touchpad, Camera, Fn lock, Windows key lock, Airplane mode.
- Settings: Fn lock, Windows key lock, swap Windows and Fn keys. Each change is read back.

## 4. Settings applied again
Saved power mode, fan mode and keyboard light are sent again at start, after waking and after a charger change.

## 5. Settings page and first run
Startup, keys, notifications (including a warning above 90 °C), export and import, logs folder, about. A bad
import file changes nothing. A first-run screen says what was found.

## 6. Switching the old app off
"Old Control Center off" denies running `AddFn.exe`, the file that starts the old app. Nothing is deleted or
uninstalled, and the same switch removes the block.

## 7. Fixed on the way
- The app could crash at start: the vendor library writes 257 bytes into a 256-byte reply. The app now gives
  it more room. This was there since phase 1.
- The tray panel closed itself as soon as it opened.
- The camera key did nothing, and the touchpad key was switched twice.

## 8. Tried on the laptop

| What | Result |
|---|---|
| Fn lock, Windows key lock, Win/Fn swap | each worked and went back |
| Camera key and switch, touchpad key and switch | worked |
| Keyboard light keys, Fn+3, Caps Lock, Num Lock | worked |
| Airplane mode on and off | Wi-Fi and Bluetooth went off and came back |
| Charger out and in, sleep and wake | light unchanged, popups still appear (does not prove the re-send) |
| Tray panel | opens and stays |
| Old app blocked | set; not yet checked after a restart |

## 9. Measured on the release build

| What | Measured | Budget |
|---|---|---|
| Tray, private working set | 5.9 MB | 40 MB |
| Tray, CPU (all threads, 30 s) | 0.013% | 0.5% |
| Window open, private working set | 165 MB | 200 MB |
| Window open, CPU (all threads, 30 s) | 0.8% | none |
| Window usable, sample data | 1.0 s | 1 s |
| Installer | 2.3 MiB | 15 MB |

28 backend tests and 7 UI tests pass. Export, import, and 20 close and reopen rounds were run on sample data.

## 10. What the app now sends or changes
| Action | How |
|---|---|
| Fn lock, Windows key lock, swap | command 4, function 25: `[25, fn, win, swap, b4, b5]`; read with function 24 first |
| Camera off / on | command 34, one number 0 / 1 |
| Touchpad switch (screen) | Windows shortcut `Ctrl+Win+F24`, only on a click |
| Airplane mode | Windows radio interface: Wi-Fi and Bluetooth off, later only those that were on |
| Start with Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, value `ControlCenter` |
| Old app off | `icacls` denies Everyone running `AddFn.exe` (asks for admin); `/remove:d` undoes it |
| Export | `control-center-settings.json` in the Downloads folder |

## 11. Decisions
- **Keys come from the Windows log** that the vendor service already writes, so the service stays and no admin or
  driver work is needed. Any program can write to that log, so a code only ever starts something harmless.
- **The old app is switched off, not removed.** The service copies a missing starter back, and waits in an endless
  loop for a missing store app, so nothing is deleted.
- **A key never opens an admin question.** With the NVIDIA GPU off, Fn+3 says to open the app.
- **No new plugins** for start-up or file dialogs: one registry value, a file input and the Downloads folder.

## 12. Where the code is
| File | What |
|---|---|
| `src-tauri/src/actions.rs` | keys, start, waking and charger, on one thread |
| `src-tauri/src/panes.rs`, `tray.rs` | the three windows and the tray icon |
| `src-tauri/src/heat.rs` | the 90 °C rule |
| `src-tauri/src/os/` | `key_events`, `resume`, `touchpad`, `camera`, `radios`, `autostart`, `elevate`, `old_app` |
| `src/flyout/`, `src/popup/` | the tray panel and the popup |
| `src/lib/components/` | `QuickControls`, `Toggle`, `Welcome` |

## Facts corrected or learned
- The vendor library can write one byte past its 256-byte reply (reads 12 and 13, functions 8, 24 and 30).
- Command 34 switches the camera; it is not `121` sub 34 or function 34.
- The camera key only sends a request; the touchpad key switches the touchpad itself.
- Fn+3 changes nothing by itself: the app must change the mode.
- Code 78 is not screen brightness; in the old app it is a battery threshold lookup.
- Codes 250 and 251 arrive and are still unknown; the app ignores them.

## Not yet checked
- A sign-in or restart: does the app start in the tray and the old app stay closed.
- Airplane popup and the 90 °C warning on the laptop. Popups over a full-screen window.
- The "Open logs folder" button.
- The week with the old app closed.

## Not in this phase
Fan curves, profiles and rules (phase 5). Receiving keys without the vendor service.
