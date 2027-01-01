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
