# Keys and events

## Hotkey and system events

The vendor service receives firmware events and writes them to the Windows event log
(`OutLog`) as `Arg001^<code>`. The old `FnKey.exe` watches that log. The old service source
subscribes to WMI `CLEVO_EVENT` (namespace `root\wmi`), but no `CLEVO_*` classes showed up in a
non-admin query on this laptop.

| Code | Meaning | Proof |
|---|---|---|
| 89 | Fn+3, next power mode. The laptop changes nothing by itself: the app must | [tested with the old app closed, 1 Jan 2027] |
| 199 / 200 | Num Lock off / on | [tested with the old app closed, 1 Jan 2027] |
| 201 / 202 | Caps Lock off / on | [tested with the old app closed, 1 Jan 2027] |
| 149 | Control Center key | [log] |
| 93 | Touchpad key. The key switches the touchpad itself (the old app only shows a popup), so the app only reads the state | [tested 1 Jan 2027] |
| 129 / 130 | Keyboard light down / up. The app changes the level | [tested 1 Jan 2027] |
| 158 / 159 | Keyboard light off and on | [old app code; never seen in this log] |
| 246 / 247 | Camera key: switch off / on. The key only asks; the app sends command 34 (0 / 1) | [tested 1 Jan 2027] |
| 37 | Fn lock changed | [old app code; never seen in this log] |
| 215 | Probably screen off | [guess] |
| 186 | Wake or lid open | [guess] |
| 240 / 241 | Power source or battery change | [guess] |
| 78, 250, 251 | unknown. 251 came once among presses of Fn+3 | |

To finish this table: press each remaining Fn key and read the code from the log.

**How the app receives keys:** it subscribes (`EvtSubscribe`) to new `OutLog` entries from source
`PowerBIOSServer_Out` and takes only a message that is exactly `Arg001^<number>`. The vendor service
`CCDCHUService` writes them and must keep running. Reading the log needs no admin. Any program can write
to this log, so a code only ever starts something harmless.

**The laptop reports keys only after it was asked to.** `GetDCHU_Data_Integer(70)` does that; it answers 8448 here. The
laptop forgets it when it is switched off. The old app sent it at every start, and the Linux drivers for Clevo laptops know it as
"set events enabled" (`0x46`). Tested on 1 January 2027: in two starts with only the new app no key was reported; 19 seconds
after sending it once, Fn+3 and Caps Lock arrived. The app sends it at every start and after sleep, up to five times,
2 seconds apart. To test keys, start the laptop **without** the old app: once it has run, the keys work for everyone.

Without the service this is not solved: `CLEVO_EVENT` is not registered on this laptop (`clevomof.dll`
is missing), and the installed service talks to `CLV0001` directly.

## The old app starting again

The same service starts the old app at every sign-in and unlock: `LaunchFnkey.exe`, which waits about
two minutes and runs `AddFn.exe`, which starts `FnKey.exe`. It copies `LaunchFnkey.exe` back if it is
missing, and waits forever if the store app is removed. So the new app removes nothing: its "Old Control
Center off" switch denies Everyone the right to run `AddFn.exe`, and requests a graceful exit from the verified helper.
Turning the switch off removes that denial.

Read-only check on 2 Jan 2027: the CLEVO Store package (version 7.103.2.0) has family
`CLEVOCO.FnhotkeysandOSD_6h6z29zh29qx0`. Its manifest lists `FnKey\FnKey.exe` under the package root.
Windows reported Store origin. The executable has no separate Authenticode signature.
The watcher uses the registered root for the running version and leaves unverified matches alone.
Actual exit behavior on sign-in and unlock still needs testing.

## Key locks (command 4, `SetDCHU_DataEx`)

Read: input byte 0 = 24. Set: input byte 0 = 25, bytes 1-5 as below (1 to 5 in the read reply are output bytes 0 to 4). The set works without admin rights (1 Jan 2027): sending the read values again changed nothing, Fn lock on and off changed what `F1`-`F12` do, the Windows key lock blocked and released the Windows key, and swap made the Windows and Fn keys trade places.

| Set byte | Meaning | Values (old app) | Saved setting | Read on this laptop |
|---|---|---|---|---|
| 1 | Fn lock | 1 on, 2 off | 292 | 2 |
| 2 | Win key lock | 2 locked, 1 unlocked (screenshot shows unlocked) | 293 | 1 |
| 3 | Swap Win and Fn | 1 on, 2 off | 294 | 2 |
| 4 | Fn+0-9 hotkeys | 1 on, 2 off | 299 | 0 (not offered) |
| 5 | Copilot lock | 1 on, 2 off | 300 | 0 (not offered) |

Send all five bytes together, keeping the ones you are not changing as read.
