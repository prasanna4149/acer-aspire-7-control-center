# Architecture

```
 Svelte UI (main window, tray flyout, popup)
        |  Tauri commands (requests)      ^  Tauri events (live data)
        v                                 |
 ipc.rs and actions.rs: what buttons, keys, waking and the charger do
        |
   +----+--------------+----------------+----------------+
 firmware            gpu            os                 devices
 (InsydeDCHU.dll)    (NVML)         (Win32 / WinRT)    (USB HID)
        |
   ACPI driver CLV0001
 events: OutLog event log  -->  app service
```

## Folders
```
src/                    Svelte UI
  lib/components/       shared controls
  lib/stores/           live readings, history, system details, theme, current page and part
  lib/art/              dials, fans and the turnable 3D models
  lib/art/models/       drawing code of the models
  lib/fonts/            bundled fonts and their licence
  lib/styles/tokens.css design tokens (from docs/design/DESIGN.md)
  routes/               one folder per screen
src-tauri/src/
  firmware/             DLL loading, commands, decoding, mock
  gpu.rs                NVIDIA readings, without keeping the chip awake
  os/                   Windows: processor, memory, drives, battery; sets the power mode and refresh rate
  os/log.rs             app.log; os/restart.rs: a new start after a crash; os/gpu_task.rs: the two Windows tasks
  live.rs               reads everything every 2 seconds and sends it to the windows
  os/gpu_choice.rs      which graphics chip Windows gives a program
  health.rs             what the battery held, one line a day
  os/boost.rs           processor boost in the Windows power plan, and putting it back
  history.rs            the last 30 minutes in memory and 7 days in a file, for the charts
  mouse/                the GM320 mouse: its memory, macros, the one owner of its channel, a pretend mouse
  os/pointer.rs         pointer, wheel and key repeat settings of Windows
  ipc.rs, ipc/          the only files the UI talks to; ipc/devices.rs is for the Devices page
  actions.rs            one thread for keys, start, waking and the charger
  curve.rs              the fan curve, its safety limits and its bytes
  profiles.rs           named profiles, and which one a rule picks (no sending)
  rules.rs              one thread that looks which rule holds and applies its profile
  when.rs, layers.rs    the list of rules, and how things go back when a rule ends
  effects.rs            one thread for the moving keyboard light; paints only zones that changed
  overlay.rs            readings over games, drawn in os/overlay_window.rs
  shortcuts.rs, quick.rs  own shortcuts (os/hotkeys.rs, no key hook) and what keys and tray menu do
  news.rs, report.rs    new version notice, and the problem report
  panes.rs              makes and removes the three windows
  tray.rs               the icon next to the clock
  heat.rs               the rules for the 90 °C warning, full fans from 95 °C, and missing temperatures
  config.rs             saved settings and reading a backup
src/flyout/, src/popup/ the two small windows, each with its own page
```
Tests sit next to the code they test. Recorded readings are in `src-tauri/src/firmware/mock.rs`.

## Rules
1. **The UI never touches hardware.** It calls typed commands in `ipc.rs`.
2. **One firmware owner.** The desktop queues typed requests to an unelevated child over inherited pipes.
   The child checks the laptop model. Named Windows mutexes protect ownership and serialize DLL calls
   with the GPU helper. The child response deadline is four seconds inside a five-second caller timeout.
   Stale requests expire. A new owner waits for the previous one to exit. Reconnection backs off to 30 s.
   Writes pause until ownership and required readbacks succeed. A timeout leaves the outcome uncertain
   for settings the laptop cannot report. Recovery never replays that request.
3. **Firmware behind a trait.** `Real` uses the DLL; `Mock` replays recorded readings, so the UI and
   tests run without touching the laptop. Start the app with `CC_MOCK=1` to use it.
4. **Commands are enums.** Only listed commands can be sent. Reads and writes are separate types.
5. **Decode in pure functions.** Bytes in, typed values out. These are unit-tested.
6. **Capabilities decide the UI.** Read the capability block at start and show only what the laptop has.
7. **Validate in the backend.** Ranges and fan curve rules are enforced there, not only in the UI.
8. **Read back after every write.** Where no read exists, keep the last value sent and say so.
9. **Only this laptop.** The maker has to be Acer, and the model or the board `Aspire A715-79G` (registry,
   `HARDWARE\DESCRIPTION\System\BIOS`). On any other model the firmware thread itself refuses everything except temperatures
   and capabilities, the helpers with admin rights refuse too, and the app says "Watch only". `CC_MOCK=other` shows that.
10. **Groups.** Each group of controls (mode, fans, light, screen, …) waits only for itself. Within one, a second click
    is ignored while the first is under way (`controls.write` in the UI).

## Polling
| State | Sensors | NVIDIA |
|---|---|---|
| Window open | every 2 s, behind other windows every 3 s, every second while full speed counts down | every 2 s while the GPU is awake; after 5 idle readings, a 30 s rest so it can sleep |
| Window minimised or tray only | every 5 s if the 90 °C warning, full fans from 95 °C or Custom fan mode is on, otherwise every 10 s for the charts | never asked |

Both polling paths follow the [sensor validity rules](../hardware/sensors-and-fans.md#r1-validation-policy).
A missing temperature cannot prove cooling. History leaves a gap for an unavailable channel.

Reading NVML can keep the GPU awake, so the app checks the device power state first. That check does not
wake it.

`history.rs` keeps the last 30 minutes in memory. A window gets them when it opens or comes back from the taskbar. From the same
readings it makes one line a minute (averages, and the highest temperatures) for `history.csv`. Ten lines are written at a time and
the rest at exit, so a crash loses 10 minutes at most. Lines older than 7 days are left out, and damaged ones are skipped. A chart of
a day or a week gets at most 700 points, each the average of 3 or 15 minutes, with the highest temperature kept.

Five consecutive reads missing required temperatures give a popup, once until a read works. With an own fan curve the fans go to Automatic
first; if that fails, or Custom is chosen while there are still no temperatures, it is tried again after every 15 more reads. Reads within 30 s of a start or waking do not count.

## Windows
| Window | Life |
|---|---|
| Main | created on open, destroyed on close |
| Tray flyout | created on tray click, destroyed on blur |
| Popup (mode, Caps Lock) | created on first event, never takes focus or clicks, hidden after 1.5 s (6 s for a warning), destroyed after 60 s unused |

The flyout loses focus for a moment while focus moves into its page, so it looks again after 150 ms before it
closes. A window is never made from a window event or a plain command: that locks up Windows. A second start of
the app only opens the window of the first. `--tray` starts it without a window.

## Events
Subscribe to the `OutLog` event log (source `PowerBIOSServer_Out`) and handle `Arg001^<code>`.
See [keys and events](../hardware/keys-and-events.md). This needs the vendor service `CCDCHUService`. Keys are
ignored while the old app runs. A key never asks for admin rights. Modes chosen with Fn+3 are sent on a thread of
their own, because a GPU switch takes many seconds and the other keys have to keep working.

## Start, sleep and power source
At start, about 3 s after waking and after a charger change, the saved power mode, fan mode and keyboard light
are sent again. Only things that were chosen are sent, and nothing while the old app runs. Key locks and the
charge limit are read at start and after waking, and sent only if they differ. The refresh rate follows
"Follow the charger", unless a rule's profile sets it. Only the built-in screen is changed, found by how it is
connected; with the lid closed nothing is.

A restart brings the NVIDIA GPU back. If Power saving was chosen, a popup and a notice with a button say so; the app
does not switch it off by itself, because that closes programs.

The laptop forgets the fan curve, so Custom always means: curve first, then the mode. This happens in one place
(`Control::send_fans`), which every button, key, profile and rule goes through, and again after every power mode
change. Modes, curve, light, key locks and the charge limit are sent under one lock, so two changes never mix. Switching the NVIDIA GPU
has a lock of its own, because it takes many seconds and Windows may ask first. Every mode change waits for a switch under way,
so the mode chosen last is the one that stays.
Manual GPU shutdown asks for confirmation with fresh workload information. The driver must acknowledge release within five seconds.
GPU helpers also share a named Windows mutex. If a request fails or times out, modes wait and GPU
polling stays paused until that mutex can be taken again. The Windows behavior still needs a laptop test.

## Full speed for a while
The button (a minute) and the heat rule (from 95 °C for 5 s, until below 80 °C for a minute) both put the fans on Maximum for a
while (`Control::start_full`, `end_full`). The chosen fan mode stays saved and is sent again afterwards; without one it is Automatic.
- `follow_fans` is for changes that are not about the fans, such as a power mode or a rule: full speed goes on, and the choice waits.
  Every fan choice by the user goes through `send_fans`, which ends it.
- `fans_full` in the settings is set first. If it is still set at a start, the app had crashed, and the fans are put back. Exit puts them back too.
- Without temperatures the heat rule starts nothing and ends nothing. If the user ends it while it is hot, it waits 10 minutes.
- Nothing starts while the old app runs, or on another laptop.

## Processor boost
`os/boost.rs` sets "Processor performance boost mode" in the Windows power plan in use, one value for the charger and one for the
battery, together with each power mode. Windows itself picks the value when the charger changes. Before the first change to a plan its
values are saved in `boost_before`; "on" means those values. The uninstaller runs the app with `--boost off`, which puts them back.
Nothing is changed before a power mode was chosen in the app.

## Battery
- **Time left:** the average of the power use (`battery::TimeLeft`), after five readings. It starts again when the charger comes or goes. While
  charging it counts to the charging limit.
- **Health:** once a day, also in the tray, `health.rs` adds the full and the original capacity to `battery.csv`.
- **Once to 100%:** the limit in use is saved as `charge_once` first, and then switched off. Every 10 s the app looks if the charger was
  connected and is gone; after two looks the limit is sent again, and tried again until it works. It survives sleep, a restart and a
  crash. `charge`, the chosen limit, stays as it is. Choosing a limit ends it.
- **Programs on the GPU:** NVML names them in the same read as the other values, so an idle GPU still falls asleep. "Move to Intel" writes
  `GpuPreference=1;` for that program in `HKCU\Software\Microsoft\DirectX\UserGpuPreferences`, the list of the Windows graphics settings.
  Other parts of the text stay. Programs of Windows and of its store cannot be moved.

## Profiles and rules
A profile is a copy of the choices: power mode, fan mode with its curve, light and refresh rate. What was never
chosen is empty and left alone. "In use" is worked out by comparing and never stored.

`rules.rs` looks once a second at what the rules in the list ask for (programs every 4 s), on its own thread, because a profile may open the
Windows permission question and the keys have to keep working. A new source has to last 3 s. A rule acts only when
the source changes, also if it changed while the app was closed; editing a rule does not act. Low battery lasts
until the charger is back. While the original utility runs, a due rule waits. Rules never ask for elevation.
If NVIDIA is busy or its workload is unknown, the entire profile waits before the first change.
Every 30 s the rule can try again if its ID, winner, inputs and settings still match.
Cancelling in the main window or flyout invalidates that request.

Profile preflight and per-setting results live in `ipc/application.rs`. A failure stops subsequent
steps except cooling needed after a power change. Only brightness, refresh rate and charge limits
can be restored, and only when the value still matches this attempt. Modes offers a retry for
eligible manual failures during the same session. The latest report is stored next to settings in
`config.profile.json` or `config-sample.profile.json`. It contains the profile name, outcomes,
diagnostics and relevant prior values. Restart flags interrupted work for review. Dismiss removes the report.

Mouse settings that cannot go back because the mouse is not plugged in are saved as owed. While the
mouse is there again they are sent, every 30 s until a reading shows them. A value that is no longer
what the rule had set was chosen later, and stays.

A pending rule turn is saved before it changes settings. If that save fails, the rule waits and retries;
this keeps crash recovery from relying on a state that never reached disk. A saved pending turn also
distinguishes the rule's own changes from later manual changes after a crash.

## Mouse
`mouse/memory.rs` turns bytes into settings and back, and holds the list of bits the app may change. `mouse/link.rs` is the
only owner of the channel: one action at a time, and no save while the maker's program runs. A save reads the block,
changes only the known bits, stores it and reads it again. The first backup (`mouse-backup.bin`) has to exist before
any save, and the values from before the last save are in `mouse-undo.json`. Both are in `%APPDATA%\ControlCenter`.
Undo and restore put back only the known bits; unknown bits stay as the mouse reports them at that time.
Light is shown live without storing it. Nothing is stored until **Save to mouse** is pressed. Mouse profiles are in
`config.json`. With `CC_MOCK=1` a pretend mouse answers, made from the recorded memory.

## Permissions
Run as a normal user. Sensor reads, keyboard writes and the mode writes work without admin. Switching the
NVIDIA GPU needs it: a second copy of the app runs as `--nvidia off|on` and does only the switch (`os/nvidia_power.rs`). It
answers with its exit code and writes no file, because a file in the user's folder could be misused.

Two Windows tasks start that copy without a question: "Control Center NVIDIA off" and "… on" (`os/gpu_task.rs`). The
installer makes them (`--tasks on`), the uninstaller removes them. Each can only start the program in Program Files
with its one argument, and the app checks both before it uses a task. The user who installed the app may start them; only an admin may change them. They also run on
battery. Another program of the same user could start them too: all it could do is switch the GPU. If a task is missing
or does not start, Windows asks for permission as before. A build that runs from the project folder always asks.

Switching the old app off or on needs it too (`--old-app off|on`, shared code in `os/elevate.rs`). The touchpad
and camera switches do not. "Start with Windows" is one `HKCU\...\Run` value.
Without a choice by the user it is on when the old app is off, because then nothing else answers the Fn keys. The app puts a lost value back when it starts.

## Vendor files
A build on this laptop copies `InsydeDCHU.dll` from `vendor/` next to the program (`build.rs`). It is never in the
installer, which takes it from the old Control Center (`installer.nsh`), see [releasing](releasing.md).

## Living with the old app
`FnKey.exe` re-applies its own settings. If it is running, say on the pages with controls that it may change
them back. "Old Control Center off" denies running `AddFn.exe`, the file that starts it, and asks the verified Store helper to close.
The watcher checks the package family, Store origin and exact registered executable path on one
open process handle. It checks window ownership and process liveness before posting WM_CLOSE.
It tracks the PID and creation time across polls to avoid repeated requests. An unknown match
produces a warning. If a verified helper stays open, the user can close it manually.
Sample mode and unrecognized laptops never send the request. Every vendor file stays in place and the vendor service keeps running.

## Data
`%APPDATA%\ControlCenter\config.json` (theme, "follow the charger" and the last values sent, with a `version`
field, fan curve, profiles and rules). With `CC_MOCK=1` it is `config-sample.json`, so nothing chosen there reaches the laptop.
`history.csv` is next to it: temperatures, load, watts and fan speeds of 7 days, about 0.5 MB. `battery.csv` holds the battery health. Neither is part of an export.
The keyboard light in it is sent again when the app opens, unless that is switched off or the old app runs.
The file is forced to the disk before it replaces the old one. Each good start keeps a copy, `config.good.json`. A
settings file that cannot be read is kept as `config.broken.json`, or a numbered `config.broken-1.json`
and so on when an earlier broken file exists; the copy is used instead, or else the defaults, and a popup says so.
Settings can be exported to the Downloads folder and imported again; a bad file changes nothing.
An export uses a new numbered filename when an earlier backup already exists.

## Log and crashes
`%APPDATA%\ControlCenter\app.log`: start, version, model known or not, changes sent, failures, waking, charger, rules, GPU
switch and crashes. At 256 KB it becomes `app.old.log`. Never write serial numbers, names typed by the user, pressed keys or
macros into it. A sample run writes none. After a crash, also one inside the vendor DLL, Windows starts the app again in the tray
(`RegisterApplicationRestart`), but not within the first minute of a run.
