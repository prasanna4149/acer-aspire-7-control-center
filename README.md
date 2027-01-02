<div align="center">

<img src="src-tauri/icons/128x128.png" width="88" alt="Control Center icon">

# Control Center for Acer Aspire 7 (A715-79G)

**A free, open-source replacement for the Acer / Clevo Control Center on Windows 11.**<br>
Fan control with a custom fan curve, power modes, RGB keyboard light, battery charge limit, Fn keys and live temperatures.

[![Latest release](https://img.shields.io/github/v/release/prasanna4149/acer-aspire-7-control-center?color=ff7a3c)](https://github.com/prasanna4149/acer-aspire-7-control-center/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/prasanna4149/acer-aspire-7-control-center/total?color=ff7a3c)](https://github.com/prasanna4149/acer-aspire-7-control-center/releases)
[![Licence: GPL v3](https://img.shields.io/badge/licence-GPL--3.0-blue)](LICENSE)
![Windows 11](https://img.shields.io/badge/Windows-11-0078D4)
![Tauri 2, Rust and Svelte 5](https://img.shields.io/badge/Tauri_2-Rust_+_Svelte_5-24C8DB)

[**Download**](https://github.com/prasanna4149/acer-aspire-7-control-center/releases/latest) ·
[Features](#features) · [Screenshots](#screenshots) · [Questions](#questions) · [Documentation](docs/README.md) · [Changelog](CHANGELOG.md)

<img src="docs/images/home-dark.webp" width="900" alt="Control Center home page: 3D view of the Acer Aspire 7 with CPU and GPU temperature, fan speed, power modes and quick controls">

</div>

> [!WARNING]
> Made for the **Acer Aspire A715-79G** only. On any other model it only shows readings and changes nothing in the firmware.

## Why
This app does the daily work of the Control Center that comes with the laptop, in a small and modern program:

- **Small:** a 2 MB installer, about 6 MB of memory in the tray and about 185 MB with the window open.
- **In development** [0.4.2](docs/releases/0.4.2.md) adds driver recovery, GPU workload checks and a report for partially applied profiles.
- **Careful:** safety limits for the fans that cannot be switched off.
- **Private:** the app sends nothing to the internet, unless you switch on the notice about new versions. Then it asks GitHub once a day for the newest version. No account, no ads.

## Features
| | |
|---|---|
| **Fan control** | Automatic, Maximum, or your own fan curve for the CPU and GPU fan |
| **Power modes** | Quiet, Power saving (turns the NVIDIA GPU off), Entertainment and Performance, also with Fn+3 |
| **Keyboard light** | Colours in three zones, brightness, breathing and a sleep timer |
| **Battery** | Charge limit, such as stop at 80%, and battery health |
| **Live readings** | CPU and GPU temperature, load, clock, watts and fan speed, with charts from a minute to 7 days |
| **Profiles** | Save your settings and switch by hand, or automatically on charger, on battery or at low battery |
| **Screen** | 60 or 144 Hz, or follow the charger |
| **Keys** | Fn keys with small popups, Fn lock, Windows key lock, swap Windows and Fn |
| **Mouse** (from version 0.2.0) | Ant Esports GM320: DPI, polling rate, light, buttons, macros and profiles, without the maker's program |
| **Everyday** | Tray panel, start with Windows, dark and light theme, export and import |

## Screenshots
The readings in these pictures are sample data.

| Fan curve | Keyboard light |
|---|---|
| <img src="docs/images/fan-curve.webp" alt="Custom fan curve editor for the CPU and GPU fan of the Acer Aspire 7"> | <img src="docs/images/keyboard-light.webp" alt="RGB keyboard backlight colours, brightness and light effects"> |
| **Power modes and profiles** | **Battery charge limit** |
| <img src="docs/images/power-modes.webp" alt="Quiet, Power saving, Entertainment and Performance modes with automatic profiles"> | <img src="docs/images/battery-charge-limit.webp" alt="Battery charge limit from 70 to 80 percent and battery health"> |
| **Mouse settings** | **System information** |
| <img src="docs/images/mouse-settings.webp" alt="Ant Esports GM320 mouse settings: DPI stages, polling rate and rapid fire"> | <img src="docs/images/system-info.webp" alt="Processor, graphics, memory, drive, display and battery details"> |

<details>
<summary><b>Light theme</b></summary>
<br>
<img src="docs/images/home-light.webp" alt="Control Center home page in the light theme">
</details>

## Install
**You need** an Acer Aspire A715-79G and Windows 11. From version 0.4.1 the setup file brings the vendor's DLL and drivers
(not yet tried on a Windows without the old Control Center). Version 0.4.0 needs the old Control Center installed.

1. Download `ControlCenter-<version>-setup.exe` from [**Releases**](https://github.com/prasanna4149/acer-aspire-7-control-center/releases/latest).
2. Open it. If Windows says "Windows protected your PC", choose **More info**, then **Run anyway**.
3. Follow the steps.

The release page explains updating, removing, checking the download, and what to do if something does not work.

## Questions
<details>
<summary><b>Does it work on other Acer Aspire 7 or Clevo laptops?</b></summary>
<br>
It was tested on the A715-79G only. Other models can use different firmware commands, so the app makes no firmware changes there. Windows and external mouse settings can still be changed. If you work
on such a laptop yourself, the <a href="docs/hardware/README.md">hardware notes</a> may help you.
</details>

<details>
<summary><b>Can I remove the old Control Center?</b></summary>
<br>
Not tried yet. From version 0.4.1 the setup file brings the DLL and the background service that the app needs, but removing the
old app and installing after that has not been tested. In Settings, **Old Control Center off** blocks startup and asks the verified CLEVO utility to exit. If a warning appears, check which app is still running.
</details>

<details>
<summary><b>Why does Windows warn about the installer?</b></summary>
<br>
It is signed with a free certificate that Microsoft does not know. Each release has checksums, and is built on GitHub from
the code you see here.
</details>

<details>
<summary><b>Does it need admin rights?</b></summary>
<br>
Only to install, and to switch the old app on or off. If Windows does not run the tasks made by the installer, it also asks
before the NVIDIA GPU is switched.
</details>

<details>
<summary><b>Can it overclock or undervolt?</b></summary>
<br>
No. This laptop's processor is locked.
</details>

<details>
<summary><b>How do I set the fans back to normal?</b></summary>
<br>
Open <b>Cooling</b> and choose <b>Automatic</b>.
</details>

## Build it yourself
You need Windows 11, Node.js, Rust (MSVC) and the Microsoft C++ Build Tools. For the real laptop, also put your own copy of
`InsydeDCHU.dll` in `vendor/`, see [vendor/README.md](vendor/README.md).

```powershell
git clone https://github.com/prasanna4149/acer-aspire-7-control-center.git
cd acer-aspire-7-control-center
npm install
$env:CC_MOCK = 1        # sample data: nothing on the laptop changes
npm run tauri dev
```

| Folder | |
|---|---|
| `src/` | interface: Svelte 5, TypeScript, Vite |
| `src-tauri/` | backend: Rust, Tauri 2 |
| `docs/` | everything known about the laptop, its devices and the app |

Good places to start: [architecture](docs/engineering/architecture.md), [how the hardware is controlled](docs/hardware/README.md),
[GM320 mouse protocol](docs/devices/external-mouse-and-keyboard.md) and [progress](docs/product/phases.md).

## Help out
Found a problem or have an idea? [Open an issue](https://github.com/prasanna4149/acer-aspire-7-control-center/issues/new/choose). To change the
code, read [CONTRIBUTING.md](CONTRIBUTING.md) first. If the app is useful to you, a star helps other owners of this laptop find it.

## Licence
[GPL-3.0](LICENSE), © 2026–2027 Prasanna Patil. You may use, change and share it; programs you share that are built on it must be open
source under the same licence.

Additional permission under GNU GPL version 3, section 7: you may combine this program with the vendor library `InsydeDCHU.dll` and
share the result, without that library having to be under the GPL. The library, and the drivers in the setup file, are the vendor's:
they are not part of this project and not under its licence.

The fonts are under the [SIL Open Font License](src/lib/fonts/OFL.txt).

This is an independent project. It is not made or supported by Acer, Clevo, Insyde, Intel, NVIDIA or Ant Esports; their names
belong to them. It comes without any warranty, and you use it at your own risk.
