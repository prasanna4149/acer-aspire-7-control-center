# External mouse and keyboard

Read from the two devices while plugged in, 31 Dec 2026. Raw data is in `../data/external/`.

**[device]** = read from your hardware. **[published]** = from other people's reverse engineering of
the same chip, not yet tried on yours. **[unknown]** = not known.

## Summary

| | Mouse | Keyboard |
|---|---|---|
| Product (from the owner) | Ant Esports GM320 | Ant Esports MK1200 Mini |
| Name it reports | INSTANT "USB GAMING MOUSE" | SEMICO "USB Gaming Keyboard" |
| VID:PID, revision | `30FA:1440`, 01.00 | `1A2C:9FFA`, 01.10 |
| Polling | 1 ms (1000 Hz) | 10 ms (100 Hz) |
| Max power | 100 mA | 100 mA |
| Settings channel | usage page `FF01`, feature report 7, 8 bytes | usage page `FF01`, feature + output report 7, 8 bytes |
| Stored settings readable | yes | not found |
| Software light control | possible | unknown |

The owner's design also gives: mouse with optical sensor, 8 buttons, up to 12,800 DPI; keyboard with 60%
layout, 61 keys, blue switches, 14 light modes. These are product facts, not read from the devices.

## Mouse

### Interfaces [device]
- Interface 0: mouse input, 7-byte reports.
- Interface 1: keyboard keys (ID 3), media keys (ID 2), power keys (ID 8), vendor input (ID 6,
  usage page `FF00`), vendor settings (ID 7, usage page `FF01`).

Open the `FF01` collection with access 0, shared read/write. It needs no driver and no admin rights.
On Windows use `HidD_SetFeature` / `HidD_GetFeature` with 8 bytes, report ID 7 first.

### Reading stored settings [device]
Read 8 bytes at address `A` (low byte `aL`, high byte `aH`), with about 2-3 ms between reports:

1. Prepare: for `i` = 0..7 send `07 18 03 i aL aH 00 07`
2. Send `07 18 00 00 aL aH 00 00`
3. For each `i`: send `07 18 05 i aL aH 00 07`, then get feature 7; **byte 1** is the value
4. Send `07 18 00 00 00 00 00 00`

Without step 1 every address returns the first block.

### Current status block [device]
Getting feature 7 with a 32-byte buffer returns:
`07 00 60 09 4F 00 03 1B 13 03 00 08 0E 00 00 10 20 5A A5 00 ...`
Byte 8 (`13` = mode 1, speed 3) agrees with the stored lighting byte, and `5A A5` at bytes 17-18
matches the published layout.

The full 4 KB memory was read twice and both reads were identical.

### Settings memory
The backup `../data/external/mouse-30fa-1440-settings.bin` holds 4096 bytes (`0x000-0xFFF`) [device].
`0x400-0x42F` holds what looks like macro data, `0x460-0xF9F` is empty (`FF`), and `0xFE4` holds
`5A 05 B6 02`. The meanings below are [published] unless marked.

| Address | Meaning | Value on your mouse |
|---|---|---|
| `0x00-0x07` | Header | `5A 03 A5 40 14 FA 30 10` (contains the VID and PID) [device] |
| `0x08-0x10` | Button assignments | `21 22 23 24 25 35 00 26 29` |
| `0x13`, `0x15-0x17` | DPI codes for 6 stages (high bits, low nibbles) | `34`, `79 4E 03` |
| `0x18` | `0x08` + current DPI stage (0-5) | `0B` = stage 3 |
| `0x19` | Enabled DPI stages | `3F` = all 6 |
| `0x1C` | Lighting: `0x80 \| mode<<4 \| speed` | `93` = mode 1, speed 3 |
| `0x1D` | `0x80 \|` colour mask | `FF` |
| `0x1E` | Polling: 0=1000, 1=500, 3=250, 7=125 Hz | `00` = 1000 Hz, matches the descriptor |
| `0x20-0x31` | 6 x (R,G,B): low nibble = DPI stage colour, high = effect palette | see below |

Colours are 4-bit and **inverted**: 0 = full, 15 = off.
Your DPI stage colours 1-6 decode to yellow, blue, magenta, green-blue, red, cyan.

DPI code table: `01`-`0A` = 200-2000 in steps of 200, `0C`=2400, `0D`=3200,
`0E`-`17` = 4000-11200 in steps of 800, `18`=12800. Your codes decode to
1400, 1800, 8800, 4000, 5600, 8000. That order is unusual, so **verify this table on your mouse**
(press the DPI button and compare) before relying on it.

### Changing things live, not saved [device]
| Command | Use |
|---|---|
| `07 13 b2 b3 b4 b5 80? 02` | Lighting mode. `b2 = 0x80 \| colour mask`; `b3 = 0x80 \| (mode&7)<<4 \| speed`; `b4 = direction<<4 \| 0x0B`; `b5 = 7 - brightness`; byte 6 = `0x80` for modes 8-11 |
| `07 14 (slot<<5)\|G (R<<4)\|B 00 00 00 00` | DPI stage colour |
| `07 14 (slot<<5)\|0x10\|G (R<<4)\|B 00 00 00 00` | Effect palette colour |

Checked on this mouse on 1 January 2027 with modes 2, 3 and 13, both ends of the brightness and both directions.
Nothing was stored: the saved light settings read back the same afterwards. The stage colours were sent as red and
the palette as blue. Static (2) showed red, flowing water (3) showed blue, and 13 showed no light. So **static uses the
colour of the DPI stage in use, and flowing water uses the palette**. The other modes are still as published.

Modes: 0 DPI breathing, 1 cycle breathing, 2 static, 3 flowing water, 4 mono water, 5 comet, 6 neon,
7 ambilight, 8 flicker, 9 star trek, 10 ripple, 11 enraptured, 12 button response, 13 off.
Speed 0-5 (7 turns the light off). Direction: 0 clockwise, 1 anticlockwise, 2 two-way.

The DPI button also sends input report 6: `06 F8 xx` (up) or `06 F6 xx` (down).

### Saving to the mouse [device]
Tried on this mouse on 1 January 2027. To store one block of 8 bytes at address `A`:

1. For `i` = 0..7 send `07 18 03 i aL aH value 07`
2. Send `07 18 09 00 aL aH 00 07`, then `07 18 00 00 aL aH 00 00`, and read the block again
3. After the last block send `07 18 10 00 00 00 00 00`: the mouse starts to use what is stored

| Stored, read back after opening the mouse again, and undone | Result |
|---|---|
| Polling 1000 to 125 Hz | kept |
| DPI value, colour and on/off of a stage | kept |
| Light mode, speed, brightness, direction, one colour | kept |
| Rapid fire time | kept |
| Another function on the forward and the fire button | kept |
| Media key, shortcut (Ctrl + C), macro (`abc`, 3 times) on the forward button | kept |
| First backup restored | every kept byte the same as before |

Then tried by hand on the same day, with the owner pressing and only the mouse's own reports being counted:

| Test | Result |
|---|---|
| Reports a second while moving fast | up to 934 at 1000 Hz, 125 at 125 Hz |
| Mute on the forward button | the mouse sent mute |
| Ctrl + F13 on the back button, macro `abc` and Forward on the two top buttons | all sent |
| Rapid fire time 100 | a click every 208 ms, about 5 a second. Measured at this one value only |
| Unplugged and plugged in again | all settings still there, mute still worked |
| First backup restored | settings as before |

Button changes work at once. **No replug is needed**, although one public project says so. A held macro was not tried by hand.

Two programs that talk to the mouse at the same time have damaged settings in a public project. So the app is the only
owner of the channel and refuses to save while the maker's program runs. It never writes `0x00-0x07` (USB identity)
or any part with an unknown meaning.

More addresses the app uses [published], each stored and read back here:

| Address | Meaning |
|---|---|
| `0x08-0x0D`, `0x0F`, `0x10` | Left, wheel, right, back, forward, lower top, upper top, fire. The low 5 bits are the function |
| `0x1A-0x1B` | Rapid fire time, lower is faster |
| `0x33` bit 7 | Light modes 8-11 |
| `0x3A` bits 4-5 | Light direction |
| `0x3E-0x3F` | 7th light colour; `0x3F` bits 4-6 are 7 - brightness |
| `0xA1 + 10 x button` | Entry of a macro, shortcut or media key |
| `0x460-0x7FF` | Keys of macros and shortcuts from this app, up to 127 steps each |

Button functions: 0 off, 1 left, 2 wheel click, 3 right, 4 back, 5 forward, 6 next DPI, 7 show desktop, 8 double click,
9 rapid fire, `0B` DPI up, `0C` DPI down, `0D` macro a number of times, `0E` held macro or shortcut, `0F` media key,
`15` next light.

Left out on purpose: the 4 profiles inside the mouse (switching writes to the block with the USB identity), music light,
light per button, and recoil macros for games.

### Sources
Facts only, no code: `Nithin1777/aula-f75-linux-control` (the GM320 itself), `rugbedbugg/Aurora`,
`Livicianaa/rampage-blink-driver`, `pranjaltripathi684-wq/blazectl`, `xuckless/mousectl`, `leotrax3d/freeRGB`, OpenRGB.

## Keyboard

### Interfaces [device]
- Interface 0: standard keyboard, with Num/Caps/Scroll lock output.
- Interface 1: media, power, extra key collections (report IDs 1-6), vendor input (ID 3, `FF00`)
  and vendor settings (ID 7, `FF01`, feature and output).

Feature report 7 currently reads `07 01 00 00 00 00 00 00`.

### Lighting [unknown]
No protocol is known for `1A2C:9FFA`, and nothing has been sent to it. To find it, the maker's
Windows software is needed, with its USB traffic captured. If the keyboard's lights are only changed
with its own Fn keys, software control may not exist.

## Mouse and keyboard speed in Windows
These work for any device and need no vendor protocol (`SystemParametersInfo`):

| Setting | Get / set | Range | Now |
|---|---|---|---|
| Pointer speed | `SPI_GETMOUSESPEED` / `SPI_SETMOUSESPEED` | 1-20 | 10 |
| Enhance pointer precision | `SPI_GETMOUSE` / `SPI_SETMOUSE` | on/off | off |
| Key repeat delay | `SPI_GETKEYBOARDDELAY` / `SET...` | 0-3 | 1 |
| Key repeat rate | `SPI_GETKEYBOARDSPEED` / `SET...` | 0-31 | 31 |
| Double-click time | `GetDoubleClickTime` / `SetDoubleClickTime` | ms | 500 |
| Swap buttons | `SwapMouseButton` | on/off | off |

These are per user and apply to all mice or keyboards, including the built-in ones.
