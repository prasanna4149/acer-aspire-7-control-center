# Keys and events

## Hotkey and system events

The vendor service receives firmware events and writes them to the Windows event log
(`OutLog`) as `Arg001^<code>`. The old `FnKey.exe` watches that log. The old service source
subscribes to WMI `CLEVO_EVENT` (namespace `root\wmi`), but no `CLEVO_*` classes showed up in a
non-admin query on this laptop.

| Code | Seen with | Meaning |
|---|---|---|
| 149 | opens the control center | Control Center key [log] |
| 200 | "num on" OSD | Num Lock on [log] |
| 201 / 202 | caps OSD off / on | Caps Lock [log] |
| 89 | power mode OSD | Fn+3, next power mode [log] |
| 93 | touchpad OSD | Touchpad key [guess] |
| 215 | mouse hook starts, then `SetDCHU_Data(94, 1)` | Probably screen-off key [guess] |
| 186 | screen turns on | Wake or lid open [guess] |
| 240 / 241 | refresh rate and battery checks | Power source or battery change [guess] |
| 78, 250 | | unknown |

To finish this table: press each remaining Fn key and read the code from the log.

**How the new app can receive keys**
- **Through the vendor service (recommended):** keep `CCDCHUService` running and watch the `OutLog`
  log for new `Arg001^<code>` entries (source `PowerBIOSServer_Out`). Reading the log needs no admin.
  Not yet tested: whether the service still writes codes when the old `FnKey.exe` is closed.
- **Without the service:** not solved. `CLEVO_EVENT` is not registered on this laptop
  (`clevomof.dll` is missing), and the installed service also talks to `CLV0001` directly.

On suspend, resume and shutdown the old app re-applies settings. After resume, re-send fan mode,
power mode and keyboard lighting.

## Key locks (command 4, `SetDCHU_DataEx`)

Read: input byte 0 = 24. Set: input byte 0 = 25, bytes 1-5 as below (1 to 5 in the read reply are output bytes 0 to 4). The set has not been tried.

| Set byte | Meaning | Values (old app) | Saved setting | Read on this laptop |
|---|---|---|---|---|
| 1 | Fn lock | 1 on, 2 off | 292 | 2 |
| 2 | Win key lock | 2 locked, 1 unlocked (screenshot shows unlocked) | 293 | 1 |
| 3 | Swap Win and Fn | 1 on, 2 off | 294 | 2 |
| 4 | Fn+0-9 hotkeys | 1 on, 2 off | 299 | 0 (not offered) |
| 5 | Copilot lock | 1 on, 2 off | 300 | 0 (not offered) |

Send all five bytes together, keeping the ones you are not changing as read.
