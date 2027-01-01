# Control Center

A light Windows control app for the **Acer Aspire A715-79G** (Clevo platform). It replaces the vendor Control Center.
Built with Tauri 2 (Rust) and Svelte 5 (TypeScript).

**State:** phases 0 to 5 are built and merged, and the interface has a new look. Phase 4 is in its week of trial, phase 6 (external mouse and keyboard)
is built and tested. See [phases](docs/product/phases.md) and the [changelog](CHANGELOG.md).

> Made for this one laptop. It writes to the firmware, so do not run it on another model.

## What it does
| Page | |
|---|---|
| Home | 3D laptop with live heat and fans, temperatures and load over time, power modes, quick switches |
| Modes | Quiet, Power saving, Entertainment, Performance; refresh rate; own profiles and rules for charger and battery |
| Cooling | Fans on Automatic, Maximum or Custom, with a fan curve editor that keeps safe limits |
| Lighting | Keyboard colours in three zones, brightness, breathing, sleep timer |
| Battery | Level, health and charge limit |
| Devices | GM320 mouse: DPI, polling, light, buttons, macros and profiles. Pointer and key repeat settings of Windows |
| System | Processor, graphics, memory, drives, display |
| Settings | Start with Windows, tray, key locks, notifications, backup, theme (follows Windows at first) |

It also lives in the tray, handles the Fn keys and shows small popups.

## Install
Download the installer from [Releases](https://github.com/prasanna4149/control-center/releases/latest). The steps and the
Windows warning are explained there. Releases are built on GitHub, see [releasing](docs/engineering/releasing.md).

## Run it from the code
Needs Windows 11, Node.js, Rust (MSVC) and the Microsoft C++ Build Tools. The vendor file `InsydeDCHU.dll` is not in this
repository: put your own copy in `vendor/`, see [vendor/README.md](vendor/README.md).

| Do | Command |
|---|---|
| Install packages | `npm install` |
| Run | `npm run tauri dev` |
| Run on sample data, nothing on the laptop changes | set `CC_MOCK=1` first |
| Check and test the interface | `npm run check`, `npm test` |
| Check and test the backend, in `src-tauri` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| Build the installer | `npm run tauri build` |

## Folders
```
docs/        everything known about the laptop, devices and features
src/         interface (Svelte)
src-tauri/   backend (Rust)
vendor/      vendor files the app needs; only its README is in git
signing/     public part of the signing certificate
CLAUDE.md    working rules for this project
```
Start at [docs/README.md](docs/README.md).

## Before writing to hardware
Read [testing and safety](docs/engineering/testing-and-safety.md) first.
- Change one setting at a time and read it back.
- Always offer a way back to the Automatic fan mode.
- Close the old app's `FnKey.exe` while testing, because it re-applies its own settings.
