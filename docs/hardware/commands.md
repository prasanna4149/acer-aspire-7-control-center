# Commands

## Command `121` (write, with sub-command)

| Sub | Data | Meaning | Confidence |
|---|---|---|---|
| 1 | 0 auto, 1 max, 5 Max-Q (not offered here), 6 custom, 8 other | Fan mode | 0/1/6 [log]; names [guess] from code |
| 14 | 0-255 | Extra duty offset in Automatic. Accepted but **no effect here** (see below) | [tested] |
| 22 | bit flags (4, 8, ...) | Wake-on-LAN settings | [guess] |
| 24 | `(seconds << 8) \| 0xFF`, 0 = off | Keyboard light sleep timer | [tested] 7935 = 30 s |
| 25 | 0 quiet, 1 power saving, 2 performance, 3 entertainment (quiet plus also sends 0) | Power mode | all of 0-3 seen in the log |
| 26 | 0 / 1 | unknown | |
| 30 | 0 / 1 | Keyboard boot effect override | [log] |
| 34 | 1 | Probably reset fan table to default | [guess] |
| 39, 41, 45 | | unknown | |
| 40 | `start \| (enable << 7) \| (stop << 8)` | Battery charge limit, see [battery-charging.md](battery-charging.md) | [code], write not tested: the app uses function 31 |
| 44 | 1, 2, 3 | Sent after wake; unknown | |

The old app sends extra flags on sub 25 in some cases (`0x40`, `0x80`). [code]
It also sets the Windows power mode and panel refresh rate alongside sub 25. [log]

## Command `34`: camera (write)

One number: 0 off, 1 on (`SetDCHU_Data`). The camera key only sends codes 246 / 247, and this command does the
switching. Windows removes the camera while it is off. Not the same as `121` sub 34 or function 34. [tested]

## Command `4`: embedded controller functions (`SetDCHU_DataEx`, byte 0 = function)

| Function | Reply / use |
|---|---|
| 1 | Raw EC command: `[1..5]` data, `[6]` EC opcode. Opcode `0xDE` with `[1]=1..3` returns the EC version text |
| 8 | Capability block, see Feature detection below |
| 30 / 31 | Read / set the battery charge limit, see [battery-charging.md](battery-charging.md) [tested] |
| 63 | One byte: keyboard breathing, see [keyboard-backlight.md](keyboard-backlight.md) [tested] |
| 21 | GPU mode, see below [tested] |
| 3, 10, 12, 24, 25, 35, 39, 50, 62 | Seen in the log, meaning not worked out |
| 22 | Takes one byte; meaning unknown |
| 34 | One byte: 0 before the NVIDIA GPU is switched off, 1 when it is switched on again, see [power-modes.md](power-modes.md) [log]. Not the same as command 121 sub 34 |

Raw EC access (function 1, and commands 107/115/117) writes straight to the embedded controller.
The new app should not use it.

## Feature detection

`SetDCHU_DataEx(4, [8])` returns (little-endian) [log]:

| Bytes | Old name | Value here |
|---|---|---|
| 2-5 | 82 (BIOS feature list) | `0x04690025` |
| 6-9 | 122 (special features) | `0x70020053` |
| 10-11 | 96 | `0x021C` |
| 12 | 60 | 0 |
| 13-14 | 16 | `0x0893` |
| 15, 16 | flag bits | 2, 0 |
| 17 | low nibble: which power modes exist. Bit 7: Quiet Plus | 0, so no Quiet Plus |

`GetDCHU_Data_Integer(70)` = 8448. **Not only a read: it makes the laptop report its keys**, see
[keys-and-events.md](keys-and-events.md) [tested]. Other reads: `(84)` = `0x80000002`, `(72)` = 72. [log]

The old code tests bits `0x40000000` (white-only keyboard light) and `0x08000000` (charging status)
in value 82. Both are off here. The charge limit works through its own query, see [battery-charging.md](battery-charging.md).

## GPU mode (command 4, function 21)

Read on this laptop: `03 00`. The old app treats a first byte of 3 or 4 as "MSHybrid or DDS"; the second byte holds option flags, all zero here. Capability byte 18 bit 0 (MSHybrid/discrete switch) is 0, so there is no GPU switch to control. `nvidia-smi` shows no display attached to the RTX 4050.
