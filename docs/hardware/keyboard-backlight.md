# Keyboard backlight

This laptop reports **keyboard type 6**: RGB, 3 zones, "15 colour" effects. [log]

| Call | Use |
|---|---|
| `103` sub 240 / 241 / 242 | Left / middle / right zone colour [tested] |
| `103` sub 243 / 246 | Light bar / logo colour (probably not on this laptop) |
| `103` sub 244 | Brightness. Off = 0, levels 1-4 = 47, 95, 143, 191 [tested] |
| `103` sub 224 | Light on = `0x7B001`, off = 7. Sent after the colours or the brightness [tested] |
| command `4` function 63 | Breathing: `[63, 1]` on, `[63, 0]` off [tested]. Support: query 8, byte 24, bit 3 |
| `121` sub 24 | Sleep timer: `(seconds << 8) \| 0xFF`, 0 = off [tested with 30 s] |
| `121` sub 30 | Keep the colour from power-on: 1 or 0 [log] |

The value of `103` and `121` is 4 bytes little-endian, with the sub-command in the top byte.

Tried on 1 Jan 2027 from the app, and watched by the owner: brightness 1-4, off and on again, eight ready-made
colours, three different zone colours, breathing on and off, and the 30 s sleep timer with a key waking it.
The keyboard cannot report any of this, so the app shows only what it has sent.

A full light setup, in the old app's order: brightness, breathing, three colours, light on, sleep timer.
After breathing is switched off, send the colours again. After setting the timer, send the brightness again.

**Built-in effects:** send one 32-bit value to command `103`. Old mode number → value [code]:

| Mode | Value | Name in A7 Control Studio, not tried here |
|---|---|---|
| 0 | `0x70000000` | Random |
| 3 | `0x33000000` | Cycle (it sends `0x33010000`) |
| 4 | `0xB0000000` | Wave |
| 5 | `0x80000000` | Dance |
| 6 | `0x90000000` | Tempo. N-Glow7 calls it a colour cycle |
| 7 | `0xA0000000` | Flash |
| breathing | `0x1002A000` | Breathing (tested, works; the app uses function 63 instead) |

Only breathing has been seen on this keyboard. Try the others one at a time and write down what they do.

## Keyboard page in the old app, and the write test

- "Override boot effect" tick box (on).
- One colour strip with 15 colours and no zone selector, although the app sends zones 240, 241 and 242 (all the same value).
- Two effects: Static, and a second one that is likely Breathe.
- Sleep timer: off or on, hours, minutes, seconds (30 s stored).
- Brightness: off and levels 1-4.

Write test: red, green, blue sent to subs 240-242, then `0x1002A000`, then blue (`6553600`) restored. Every call returned 103. Confirmed by the user: left red, middle green, right blue, then breathing, then blue again. So the keyboard has 3 zones (240 left, 241 middle, 242 right), even though the old app shows one colour picker.
