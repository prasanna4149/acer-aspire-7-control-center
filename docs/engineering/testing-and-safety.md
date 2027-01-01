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
- Temperatures strictly rising; duty never falling.
- The last point stays 100 °C at 100%.
- A minimum duty at 80 °C and above (start with 60%).
- "Back to Automatic" is always one click away.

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
| Fan curve | no |
| Battery charge limit (function 31) | yes, 1 Jan 2027 |
| Fn lock, Win key lock, Win/Fn swap (function 25) | yes, 1 Jan 2027 |
| Camera off and on (command 34) | yes, 1 Jan 2027 |
| Touchpad shortcut and airplane mode (not firmware) | yes, 1 Jan 2027 |
| Old app blocked from starting (not firmware) | set 1 Jan 2027; not yet checked after a restart |

Update this table after each test.
