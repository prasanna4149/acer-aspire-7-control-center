# Testing and hardware safety

## Tests
| Level | What | Hardware |
|---|---|---|
| Unit | decoding, encoding (colour, fan slope, charge value), safety limits | none |
| Service | profiles, rules, re-apply after resume | mock |
| UI | screens with mock data, both themes, keyboard only | mock |
| Manual | the write checklist below | real laptop |

Use the readings in `docs/data` as fixtures.

## Rules for writing to hardware
1. Ask the person at the laptop before the first write of each kind.
2. Change one thing at a time, and read it back.
3. Note the old value first and restore it after the test.
4. Only send values listed in `docs/hardware`. Never try unknown commands.
5. No raw embedded controller writes (command 4 function 1, commands 107, 115, 117).
6. No stored write to the external mouse without a checked backup, and only to the bits listed in
   `src-tauri/src/mouse/memory.rs`. Nothing is sent to the external keyboard.
7. Do not control the user's mouse or keyboard with scripts.
8. Commands go to the Aspire A715-79G only. Do not weaken the model check in `os/system.rs`.

## Fan limits (enforced in the backend)
In `src-tauri/src/curve.rs`. `SafeCurve::new` is the only way to a curve that can be sent, so the limits hold for
the editor, profiles, rules and imported files alike. `src/lib/curve.ts` has the same limits for the handles.
- Only points 2 and 3 exist as data. Points 1 (45 °C, 28%) and 4 (100 °C, 100%) are fixed, so the fans never stop
  and always reach full speed.
- Each temperature is at least 5 °C above the one before, each speed at least 1%.
- From 80 °C up the curve is never below a line from 66% at 80 °C to 100% at 100 °C, the laptop's own
  curve. It was 60% first: then 3 minutes of load brought the GPU to 88 °C and the CPU to 87 °C.
- Before a write the table is read: two fans and the expected fixed points, or no curve is sent.
- After a write the table is read again. If it differs, or any of this fails, the app sends Automatic and says so.
- While Custom is on, the 90 °C warning works even if it is switched off in Settings.
- "Automatic" is always one click away: next to the editor and in the tray panel.

## Full fans when very hot
In `src-tauri/src/heat.rs` (`Rescue`), on for everyone, with a switch in Settings. 95 °C or more for 5 s: both fans on Maximum. Below
80 °C for a minute: back to the chosen mode. To try it, lower `TOO_HOT_C` in a test build; do not heat the laptop to 95 °C.

## Write checklist
| Write | Tried from new code |
|---|---|
| Keyboard zone colours | yes, 31 Dec 2026 |
| Keyboard breathing | yes, 31 Dec 2026 |
| Keyboard brightness, light on/off, sleep timer | yes, 1 Jan 2027 |
| Keyboard breathing with function 63 | yes, 1 Jan 2027 |
| Keyboard colour at power-on (`121` sub 30) | sent 1 Jan 2027; effect at power-on not watched |
| Power mode | yes, 1 Jan 2027 |
| Fan mode | yes, 1 Jan 2027 |
| Maximum for a while, and back by itself | not yet |
| Extra fan speed | yes, 1 Jan 2027: no effect |
| Windows power mode, refresh rate (not firmware) | yes, 1 Jan 2027 |
| NVIDIA GPU off and on | yes, 1 Jan 2027 |
| Processor boost in the Windows power plan (not firmware) | yes, 2 Jan 2027: 2 to 0 and back, no admin rights, the Windows power mode stays |
| Graphics chip of a program in Windows (not firmware) | yes, 2 Jan 2027, for a test program, and removed; effect on a real program not watched |
| GPU speed limit, `nvidia-smi -lgc` (not firmware, not in the app) | accepted and removed, 2 Jan 2027; effect not proven, the GPU had little to do |
| Built-in effects of the keyboard light | yes, 2 Jan 2027, six of them, watched: only Random works; the light was put back |
| Fast colour changes, 15 a second | yes, 2 Jan 2027: smooth, and sensors still answer |
| Screen brightness from a profile (Windows, not firmware) | **never sent: ask the owner first** |
| Mouse profile in a rule | **not tried**: it stores settings in the mouse at the start and the end of the rule |
| Fan curve (command 14) | yes, 1 Jan 2027 |
| Battery charge limit (function 31) | yes, 1 Jan 2027 |
| Once to 100%, and the limit back by itself (same command) | not yet |
| Fn lock, Win key lock, Win/Fn swap (function 25) | yes, 1 Jan 2027 |
| Camera off and on (command 34) | yes, 1 Jan 2027 |
| Ask for key reports (command 70) | yes, 1 Jan 2027; not yet at a start with the new version |
| Touchpad shortcut and airplane mode (not firmware) | yes, 1 Jan 2027 |
| Old app blocked from starting (not firmware) | set 1 Jan 2027; not yet checked after a restart |


### External mouse (GM320)
| Write | Tried from new code |
|---|---|
| Live light, not stored | yes, 1 Jan 2027 |
| Polling rate | yes, 1 Jan 2027 |
| DPI stages | yes, 1 Jan 2027 |
| Light, stored | yes, 1 Jan 2027 |
| Buttons | yes, 1 Jan 2027, also pressed by hand |
| Media keys and shortcuts | yes, 1 Jan 2027, also pressed by hand |
| Macros | yes, 1 Jan 2027, also pressed by hand |

Run again with `cargo test real_mouse_saves -- --ignored --nocapture` (2 minutes, puts everything back).
Windows pointer and keyboard settings (not firmware): changed and put back, 1 Jan 2027.

Tests from the project folder that put everything back: `cargo test real_boost -- --ignored --nocapture` and
`cargo test real_gpu_choice -- --ignored` (a second each), and
`cargo test real_processor_limits -- --ignored --nocapture` (72 s of full load; on the charger).

Update these tables after each test.

## 0.4.2 laptop checks

Use the permission and restoration rules above. Record Windows and driver versions, power source,
expected and observed results, and restored settings. Leave a box open if the scenario was only simulated.

- [ ] Upgrade from 0.4.1 on the A715-79G. Check saved settings, profiles, rules and clean helper shutdown.
- [ ] Compare window and tray readings after startup, sleep and wake with the GPU asleep and awake. Check for chart gaps.
- [ ] Confirm the installed firmware helper reconnects and reports uncertain changes without replaying them. Use mocks for forced hangs.
- [ ] Check manual NVIDIA prompts with a disposable workload. Cancel a deferred rule and confirm it stays cancelled when idle. Check monitoring after permission denial.
- [ ] Check profile results on charger and battery, including a disconnected mouse. Review an interrupted attempt after restart and dismiss the report.
- [ ] Check the verified CLEVO utility at sign-in and unlock. Confirm the warning if it remains open. Restore the startup setting.
