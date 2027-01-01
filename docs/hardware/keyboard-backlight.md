# Keyboard backlight

This laptop reports **keyboard type 6**: RGB, 3 zones, "15 colour" effects. [log]

| Call | Use |
|---|---|
| `103` sub 240 / 241 / 242 | Zone 1 / 2 / 3 colour |
| `103` sub 243 / 246 | Light bar / logo colour (probably not on this laptop) |
| `103` sub 244 | Brightness. Levels 1-4 = 47, 95, 143, 191 |
| `103` sub 224 | Custom effect setup (bit field) |
| `121` sub 24 | Sleep timer |

**Colour encoding for type 6:** `(B/2 << 16) | (R/2 << 8) | (G/2)`. The order is B, R, G.
If R=0, G=254/255 and B=127/129, the old app uses B=70 first. [code]
Other keyboard types (not 6 or 22) use `(round(B*40/51) << 16) | (R << 8) | G`.

**Built-in effects:** send one 32-bit value to command `103`. Old mode number → value [code]:

| Mode | Value |
|---|---|
| 0 | `0x70000000` |
| 3 | `0x33000000` |
| 4 | `0xB0000000` |
| 5 | `0x80000000` |
| 6 | `0x90000000` |
| 7 | `0xA0000000` |
| breathing | `0x1002A000` (tested, works) |

Only breathing has been matched to a name. Try the others and label what you see.

## Keyboard page in the old app, and the write test

- "Override boot effect" tick box (on).
- One colour strip with 15 colours and no zone selector, although the app sends zones 240, 241 and 242 (all the same value).
- Two effects: Static, and a second one that is likely Breathe.
- Sleep timer: off or on, hours, minutes, seconds (30 s stored).
- Brightness: off and levels 1-4.

Write test: red, green, blue sent to subs 240-242, then `0x1002A000`, then blue (`6553600`) restored. Every call returned 103. Confirmed by the user: left red, middle green, right blue, then breathing, then blue again. So the keyboard has 3 zones (240 left, 241 middle, 242 right), even though the old app shows one colour picker.
