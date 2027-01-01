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
6. No writes to the external mouse or keyboard memory until a backup is checked.
7. Do not control the user's mouse or keyboard with scripts.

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
| Extra fan speed | yes, 1 Jan 2027: no effect |
| Windows power mode, refresh rate (not firmware) | yes, 1 Jan 2027 |
| NVIDIA GPU off and on | yes, 1 Jan 2027 |
| Fan curve (command 14) | yes, 1 Jan 2027 |
| Battery charge limit (function 31) | yes, 1 Jan 2027 |
| Fn lock, Win key lock, Win/Fn swap (function 25) | yes, 1 Jan 2027 |
| Camera off and on (command 34) | yes, 1 Jan 2027 |
| Touchpad shortcut and airplane mode (not firmware) | yes, 1 Jan 2027 |
| Old app blocked from starting (not firmware) | set 1 Jan 2027; not yet checked after a restart |

Update this table after each test.
