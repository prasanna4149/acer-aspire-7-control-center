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
  live.rs               reads everything once a second and sends it to the windows
  mouse/                the GM320 mouse: its memory, macros, the one owner of its channel, a pretend mouse
  os/pointer.rs         pointer, wheel and key repeat settings of Windows
  ipc.rs, ipc/          the only files the UI talks to; ipc/devices.rs is for the Devices page
  actions.rs            one thread for keys, start, waking and the charger
  curve.rs              the fan curve, its safety limits and its bytes
  profiles.rs           named profiles, and which one a rule picks (no sending)
  rules.rs              one thread that watches charger and battery and applies the profile
  panes.rs              makes and removes the three windows
  tray.rs               the icon next to the clock
  heat.rs               the 90 °C warning rule
  config.rs             saved settings and reading a backup
src/flyout/, src/popup/ the two small windows, each with its own page
```
Tests sit next to the code they test. Recorded readings are in `src-tauri/src/firmware/mock.rs`.

## Rules
1. **The UI never touches hardware.** It calls typed commands in `ipc.rs`.
2. **One firmware thread.** All DLL calls go through one queue, one at a time, with a 5 s timeout.
3. **Firmware behind a trait.** `Real` uses the DLL; `Mock` replays recorded readings, so the UI and
   tests run without touching the laptop. Start the app with `CC_MOCK=1` to use it.
4. **Commands are enums.** Only listed commands can be sent. Reads and writes are separate types.
5. **Decode in pure functions.** Bytes in, typed values out. These are unit-tested.
6. **Capabilities decide the UI.** Read the capability block at start and show only what the laptop has.
7. **Validate in the backend.** Ranges and fan curve rules are enforced there, not only in the UI.
8. **Read back after every write.** Where no read exists, keep the last value sent and say so.

## Polling
| State | Sensors | NVIDIA |
|---|---|---|
| Window open | every 1 s | every 2 s while the GPU is awake; after 5 idle readings, a 30 s rest so it can sleep |
| Window minimised | off | off |
| Tray only | every 5 s, only if the 90 °C warning or Custom fan mode is on | off |

Reading NVML can keep the GPU awake, so the app checks the device power state first. That check does not
wake it.

## Windows
| Window | Life |
|---|---|
| Main | created on open, destroyed on close |
| Tray flyout | created on tray click, destroyed on blur |
| Popup (mode, Caps Lock) | created on first event, never takes focus or clicks, hidden after 1.5 s, destroyed after 60 s unused |

The flyout loses focus for a moment while focus moves into its page, so it looks again after 150 ms before it
closes. A window is never made from a window event or a plain command: that locks up Windows. A second start of
the app only opens the window of the first. `--tray` starts it without a window.

## Events
Subscribe to the `OutLog` event log (source `PowerBIOSServer_Out`) and handle `Arg001^<code>`.
See [keys and events](../hardware/keys-and-events.md). This needs the vendor service `CCDCHUService`. Keys are
ignored while the old app runs. A key never asks for admin rights.

## Start, sleep and power source
At start, about 3 s after waking and after a charger change, the saved power mode, fan mode and keyboard light
are sent again. Only things that were chosen are sent, and nothing while the old app runs. Key locks and the
charge limit are read at start and after waking, and sent only if they differ. The refresh rate follows
"Follow the charger", unless a rule's profile sets it.

The laptop forgets the fan curve, so Custom always means: curve first, then the mode. This happens in one place
(`Control::send_fans`), which every button, key, profile and rule goes through, and again after every power mode
change. Modes, curve, light and key locks are sent under one lock, so two changes never mix. Switching the NVIDIA GPU
has a lock of its own, because Windows can wait a minute for the answer.

## Profiles and rules
A profile is a copy of the choices: power mode, fan mode with its curve, light and refresh rate. What was never
chosen is empty and left alone. "In use" is worked out by comparing and never stored.

`rules.rs` checks charger and battery level once a second, on its own thread, because a profile may open the
Windows permission question and the keys have to keep working. A new source has to last 3 s. A rule acts only when
the source changes, also if it changed while the app was closed; editing a rule does not act. Low battery lasts
until the charger is back. Without permission the power mode stays, and the other parts are still set. While the old
app runs a due rule waits, and acts once the old app is closed.

## Mouse
`mouse/memory.rs` turns bytes into settings and back, and holds the list of bits the app may change. `mouse/link.rs` is the
only owner of the channel: one action at a time, and no save while the maker's program runs. A save reads the block,
changes only the known bits, stores it and reads it again. The first backup (`mouse-backup.bin`) has to exist before
any save, and the values from before the last save are in `mouse-undo.json`. Both are in `%APPDATA%\ControlCenter`.
Light is shown live without storing it. Nothing is stored until **Save to mouse** is pressed. Mouse profiles are in
`config.json`. With `CC_MOCK=1` a pretend mouse answers, made from the recorded memory.

## Permissions
Run as a normal user. Sensor reads, keyboard writes and the mode writes work without admin. Switching the
NVIDIA GPU needs it: the app starts itself again as `--nvidia off|on`, Windows asks, and that copy does only
the switch (`os/nvidia_power.rs`). It leaves `ok` or the error in `%APPDATA%\ControlCenter\nvidia.log`. The
installer puts the app in Program Files, so no other program can swap the file before the prompt. A build that
runs from the project folder does not have that protection.
Switching the old app off or on needs it too (`--old-app off|on`, shared code in `os/elevate.rs`). The touchpad
and camera switches do not. "Start with Windows" is one `HKCU\...\Run` value.
Without a choice by the user it is on when the old app is off, because then nothing else answers the Fn keys. The app puts a lost value back when it starts.

## Vendor files
A build on this laptop copies `InsydeDCHU.dll` from `vendor/` next to the program (`build.rs`). It is never in the
installer, which takes it from the old Control Center (`installer.nsh`), see [releasing](releasing.md).

## Living with the old app
`FnKey.exe` re-applies its own settings. If it is running, say on the pages with controls that it may change
them back. "Old Control Center off" denies running `AddFn.exe`, the file that starts it, and closes `FnKey.exe`
if it still appears. Every vendor file stays in place and the vendor service keeps running.

## Data
`%APPDATA%\ControlCenter\config.json` (theme, "follow the charger" and the last values sent, with a `version`
field, fan curve, profiles and rules). With `CC_MOCK=1` it is `config-sample.json`, so nothing chosen there reaches the laptop.
The keyboard light in it is sent again when the app opens, unless that is switched off or the old app runs.
A settings file that cannot be read is kept as `config.broken.json`, and the app starts with the defaults.
Settings can be exported to the Downloads folder and imported again; a bad file changes nothing.
