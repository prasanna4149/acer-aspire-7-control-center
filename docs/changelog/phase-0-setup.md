# Phase 0: Setup (31 December 2026)

**Goal:** learn what the old Control Center does on this laptop, decide what the new app will be, and set up
the project. **Nothing here is app behaviour yet.**

**Laptop:** Acer Aspire A715-79G (Clevo platform), BIOS 1.14RA1, Windows 11 Home build 26300.

## 1. Research on the old app and the laptop
The old app (Control Center 7.103.2.0) was used **only as a source of hardware facts**. None of its code,
interface or images is used.

| Topic | Found | Document |
|---|---|---|
| How to reach the firmware | `InsydeDCHU.dll` talking to the ACPI device `CLV0001`; function signatures; one call at a time with a 5 s limit | [hardware/README.md](../hardware/README.md) |
| Commands | Write command `121` and its sub-commands, command `4` functions, feature detection bytes | [commands.md](../hardware/commands.md) |
| Sensors and fans | Byte positions for temperature, speed and duty; the fan curve layout; fan modes 0, 1 and 6 | [sensors-and-fans.md](../hardware/sensors-and-fans.md) |
| Power modes | 0 Quiet, 1 Power Saving, 2 Performance, 3 Entertainment; what Fn+3 does | [power-modes.md](../hardware/power-modes.md) |
| Keyboard light | 3 zones, colour byte order B, R, G at half value, brightness levels, breathing | [keyboard-backlight.md](../hardware/keyboard-backlight.md) |
| Battery charge limit | How to read it, allowed values, two possible ways to set it | [battery-charging.md](../hardware/battery-charging.md) |
| Fn keys and key locks | Event codes in the `OutLog` event log, Fn lock, Windows key lock | [keys-and-events.md](../hardware/keys-and-events.md) |
| External mouse and keyboard | Ant Esports GM320 and MK1200 Mini: identifiers, settings channel, how to read stored settings | [external-mouse-and-keyboard.md](../devices/external-mouse-and-keyboard.md) |
| The laptop itself | Processor, graphics, panel, memory slots, drives and their health, battery | [specs.md](../laptop/specs.md) |

Confidence is marked on each fact: seen in the log, read from code, or a guess.

**Written to the hardware during research:** keyboard zone colours and breathing only, with the owner
confirming the result (left, middle and right zones).

## 2. Product plan
- [features.md](../product/features.md): what the app should do.
- [old-app-checklist.md](../product/old-app-checklist.md): every feature of the old app, and whether this laptop has it.
- [roadmap.md](../product/roadmap.md): seven phases, each ending with something usable.

## 3. Design
- [DESIGN.md](../design/DESIGN.md): colour tokens for dark and light, one accent per power mode, type, spacing, motion.
- [screens.md](../design/screens.md): layout of each screen.
- [Aspire-7-Control-Center.html](../design/Aspire-7-Control-Center.html): the owner's own design, used as the reference.

## 4. Engineering rules
- [architecture.md](../engineering/architecture.md): the UI never touches hardware; one firmware thread;
  firmware behind a trait with a mock; commands as enums.
- [testing-and-safety.md](../engineering/testing-and-safety.md): ask before the first write of each kind, change
  one thing at a time, restore it, never send unknown or raw embedded controller commands.
- [tech-stack.md](../engineering/tech-stack.md) and [conventions.md](../engineering/conventions.md).

## 5. Project setup
- Rust (MSVC toolchain) and Microsoft C++ Build Tools installed.
- Tauri 2, Svelte 5, TypeScript and Vite.
- Design tokens for both themes and all four modes; bundled fonts with their licence; app icon.
- `.gitignore` keeps vendor DLLs, vendor drivers and raw laptop readings (`docs/data/`) out of git.
- `.gitattributes` fixes line endings to LF.

## Known gaps at the end of phase 0
- The vendor DLL is not in the repository. Put `InsydeDCHU.dll` in `vendor/` before building.
- How the NVIDIA GPU is switched off had not been worked out (solved in phase 2).
