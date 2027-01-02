# Phase 7: Strong base

2 January 2027, version 0.3.0. All of "Fix first" in [next.md](../product/next.md), F1 to F16. F8 was done in 0.2.1 and 0.2.2, and F10 was dropped.
One fix is one commit, so each can be taken out alone (F1 and F5 share one).

## 1. Safe on every laptop
| No. | Before | Now |
|---|---|---|
| F1 | Any laptop with the same vendor DLL would have got this laptop's commands | The model is read from Windows at start. On any other, the firmware thread refuses everything except temperatures and capabilities, and the copies with admin rights refuse too. The app says "Watch only"; readings, screen, mouse and Windows settings still work. The installer warns and goes on |
| F5 | "Failed" after 5 s, but the command could still run later | A command nobody waits for is dropped. If it had already started, the message says that it may still finish |
| F14 | Nothing was said when temperatures could not be read, also with an own fan curve | A popup after five failed reads in a row. With an own curve the fans go to Automatic first. Not within 30 s of a start or waking |
| F12 | The warning above 90 °C was off at first | On for new users. Saved settings stay as they are |

## 2. Nothing gets lost
| No. | Before | Now |
|---|---|---|
| F13 | A power cut could leave an empty settings file, and a bad one gave the defaults without a word | The file is forced to the disk. Each good start keeps a copy, which is used when the file cannot be read. A popup says so |
| F2 | Almost no log, and no new start after a crash | `app.log`, 256 KB and one older file, without serial numbers, names, pressed keys or macros. Windows starts the app again after a crash, also one inside the vendor DLL |
| F15 | A rule that failed waited for the next change of charger or battery | Tried once more after 30 s, never with a question, and not if anything was changed in between |
| F7 | Charts started empty with each window | The backend keeps 30 minutes, also in the tray. There it never asks the NVIDIA driver |

## 3. Smooth to use
| No. | Before | Now |
|---|---|---|
| F3 | One waiting question blocked every button | Each group waits only for itself. The pages say "Switching the NVIDIA GPU…" |
| F4 | The refresh rate of the main screen was changed, also of an external one | Only the built-in screen. Lid closed: nothing is changed. No 60 Hz: its slowest rate |
| F6 | Windows asked at every NVIDIA switch, and Fn+3 skipped Power saving | Two Windows tasks made by the installer. Fn+3 goes through all four modes, and other keys work during the switch. Without the tasks everything is as before |
| F9 | After a restart in Power saving the GPU was on, without a word | A popup at the start, and a notice with "Switch it off" |
| F11 | Home took 32% of one processor thread | 13%. See below |

Measured on 2 January 2027 with the release build in front, on the charger, on sample data, so without the sensor read. All processes of the app
together, as a share of one thread:

| Page | Before | Now | Now, with "reduce motion" |
|---|---|---|---|
| Home | 32% | 13% | 3% |
| Cooling | 6% (the window was not in front all the time) | 10% | 2% |
| Lighting | 10% | 1% | |
| Modes | 1% | 1% | |

Only 1.5% was our own code; the rest is WebView2 repainting without a graphics process, and it grows with the number of steps. So: 10
steps a second instead of 15, fewer changes of the light on the floor, and readings every 2 s instead of 1. The real sensor read adds about
3% (55 ms every 2 s), which is worked out, not measured. Sharpness of the fans and the fan meters made no difference.

## 4. Release
| No. | Now |
|---|---|
| F16 | The release on GitHub also checks all shipped packages for known security problems. Publishing waits for it |

## 5. Checks
- 84 backend tests (67 before) and 24 interface tests (20 before); formatting, lint and types clean.
- Watch only, the new notices, the question and all new popups looked at on sample data, dark and light.
- On the laptop, before the code was written: a harmless Windows task started three times without a question and with admin rights, in about 0.4 s,
  and could not be changed without them. A small program that crashed on purpose was started again by Windows after 8 s.
- Still to be tried with 0.3.0 installed: the list in [phases.md](../product/phases.md).

## 6. Review of PR #16
Found by reading the whole change again, and fixed. None was seen on the laptop.

| Part | Problem | Now |
|---|---|---|
| F3, F6 | A mode chosen while the NVIDIA GPU was being switched off did not wait. The older choice finished last and won | Every mode change waits for a switch under way, so the last choice wins |
| F14 | With no temperatures, the fans were put on Automatic only once. If that failed, or Custom was chosen later, the own curve stayed on | Tried again after every 15 more failed reads, as long as an own curve is on |
| F6 | After Fn+3 failed, the next press went on from the failed mode, even if another mode was chosen in the window since | The failure is forgotten once another mode is in use |
| F15 | The second try of a rule was lost if the old app ran at that moment, and it could undo a refresh rate just chosen by hand | It waits for the old app, and is dropped if the refresh rate was changed |
| F6 | The app checked which program a task starts, but not if it switches off or on | Both are checked, or Windows asks as before |
| F1 | On another laptop "Turn NVIDIA on" and the points of the fan curve could still be used, and Fn+3 named a mode that was never sent | They are off, and Fn+3 says that nothing was sent |

Looked at and fine: the locks (none is taken twice), the checksum of `cargo-audit`, that `npm audit` covers Svelte too, and that the vendor DLL
loads only parts of Windows when it runs with admin rights.

## 7. Good to know
- No new package; only more parts of the `windows` package.
- The settings file keeps its format, so 0.2.2 can read it.
- `nvidia.log` is no longer written. The copy with admin rights answers with a number instead.
