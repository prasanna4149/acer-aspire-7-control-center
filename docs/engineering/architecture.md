# Architecture

```
 Svelte UI (main window, tray flyout, popup)
        |  Tauri commands (requests)      ^  Tauri events (live data)
        v                                 |
 app service: state, profiles, rules, safety checks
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
  live.rs               reads everything once a second and sends it to the window
  devices/              external mouse and keyboard (phase 6)
  events/               Fn key events
  service/              state, profiles, automation, safety
  ipc.rs                the only file the UI talks to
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
| Tray only | off, or every 5 s if an alert or rule needs it | off |

Reading NVML can keep the GPU awake, so the app checks the device power state first. That check does not
wake it.

## Windows
| Window | Life |
|---|---|
| Main | created on open, destroyed on close |
| Tray flyout | created on tray click, destroyed on blur |
| Popup (mode, Caps Lock) | created on first event, hidden after 1.5 s, destroyed after 60 s unused |

## Events
Subscribe to the `OutLog` event log (source `PowerBIOSServer_Out`) and handle `Arg001^<code>`.
See [keys and events](../hardware/keys-and-events.md). This needs the vendor service `CCDCHUService`.

## Start, sleep and power source
At start, after resume and after a charger change: apply the active profile again (power mode, fan mode,
keyboard light, refresh rate).

## Permissions
Run as a normal user. Sensor reads, keyboard writes and the mode writes work without admin. Switching the
NVIDIA GPU needs it: the app starts itself again as `--nvidia off|on`, Windows asks, and that copy does only
the switch (`os/nvidia_power.rs`). It leaves `ok` or the error in `%APPDATA%\ControlCenter\nvidia.log`. The
install folder is writable by the user, so another program could swap the file before the prompt. Acceptable for
a personal build, not for a published one. Touchpad and camera switches (phase 4) will need the same.

## Vendor files
The build copies `InsydeDCHU.dll` from `vendor/` next to the program, and into the installer. So the
installer is for your own use too: do not publish it.

## Living with the old app
`FnKey.exe` re-applies its own settings. If it is running, say on the pages with controls that it may change
them back.

## Data
`%APPDATA%\ControlCenter\config.json` (theme, "follow the charger" and the last values sent, with a `version`
field; profiles later). With `CC_MOCK=1` it is `config-sample.json`, so nothing chosen there reaches the laptop.
The keyboard light in it is sent again when the app opens, unless that is switched off or the old app runs.
 Planned: `logs\` (rotated, no personal data).
