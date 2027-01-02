# Hardware interface

How to control this laptop (Acer Aspire A715-79G, Clevo platform).

| File | What is in it |
|---|---|
| [sensors-and-fans.md](sensors-and-fans.md) | Temperatures, fan speed, fan curve, fan modes |
| [power-modes.md](power-modes.md) | Power modes, Fn+3, NVIDIA in Power Saving |
| [keyboard-backlight.md](keyboard-backlight.md) | Zones, colours, brightness, effects, sleep timer |
| [battery-charging.md](battery-charging.md) | Charge limit |
| [keys-and-events.md](keys-and-events.md) | Fn key events, Fn lock, Win key lock, Win/Fn swap |
| [commands.md](commands.md) | Command tables, feature detection, GPU mode |

Sources: a study of how the old Control Center 7.103.2.0 talks to this laptop, the old app's `OutLog` Windows event
log from this laptop (28 Aug to 31 Dec 2026), and screenshots of the old app.

**Confidence:** [log] = seen working on this laptop. [code] = read from the old code, not seen live.
[guess] = inferred, test before relying on it.

The return value equals the command number when a call worked. [tested]

**Tested from new code (31 Dec 2026, no admin):** integer reads 70/72/84, buffers 12 and 13, and the
capability query (command 4, function 8). Writes tried so far: keyboard zone colours and breathing, and on 1 Jan 2027 power mode, fan mode, extra
fan speed (no effect) and the NVIDIA switch.

## How to talk to the hardware

`InsydeDCHU.dll` (x64, copy in `../../vendor/`) sends requests to the ACPI device `CLV0001`
("Acpi Bridge", Insyde driver, already installed). A second device, `CLV0002` ("Acpi Bridge1"),
hosts the vendor service `CCDCHUService` (`DCHUService.exe`). [log: devices and service present]

```c
int GetDCHU_Data_Integer(int cmd, ref int data);                  // read one 32-bit value
int GetDCHU_Data_Buffer (int cmd, ref byte buf256);               // read a 256-byte block
int SetDCHU_Data        (int cmd, byte[] in, int len);            // write
int SetDCHU_DataEx      (int cmd, byte[] in, int len /*256*/, ref byte out256); // write + reply
int ReadAppSettings / WriteAppSettings (int page, int offset, int len, ref byte buf);
```

**The reply is 257 bytes, not 256.** Every read and query writes one byte past a 256-byte buffer (measured
on 1 Jan 2027 with reads 12 and 13 and queries 8, 24 and 30). Give the DLL a larger buffer: with 256 the new
app crashed at about one start in eight.

- 32-bit write with a sub-command: 4 bytes little-endian, **byte 3 = sub-command**. So `value | (sub << 24)`.
- The old app runs one call at a time (lock) with a 5 s timeout. Do the same.
- Copies of the DLL differ. Only some export `SetDCHU_DataEx`; the one in `../../vendor/` does.
- `AppSettings` is only the old app's saved settings (index = page*256 + offset). The new app should
  keep its own config and not use it.
- The vendor DLL is for use on your own machine. Don't ship it with the app without permission.

## Open questions

1. How to get key events without the vendor service: WMI as admin, or talk to `CLV0002` directly?
2. Do the calls need admin rights?
3. Fan mode names 5 and 8.
4. ~~Does writing the battery charge limit work as documented?~~ Yes, with function 31 (1 Jan 2027).
5. What the built-in effects in [keyboard-backlight.md](keyboard-backlight.md) do here. Their names come from another project; only Random and breathing do something (tried on 2 January 2027). Closed.
6. ~~Does the fan curve write work?~~ Yes (1 Jan 2027), see [sensors-and-fans.md](sensors-and-fans.md). Fn lock, Windows key lock and Win/Fn swap work (1 Jan 2027).
