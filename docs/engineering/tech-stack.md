# Tech stack

Goal: light, many features, modern look. Windows 11 x64, this laptop first. The choice was made on
fit, not on what is already installed.

## Choice: Tauri 2 (Rust) + Svelte 5 (TypeScript)

| Layer | Use | Why |
|---|---|---|
| App shell | Tauri 2 | Small installer, uses the WebView2 already in Windows, has tray and multi-window |
| Backend | Rust (stable, MSVC toolchain) | Calls the vendor DLL, Win32 and USB HID directly, low memory, no runtime to install |
| UI | Svelte 5 + TypeScript + Vite | Little code shipped, built-in transitions and springs |
| Styling | Plain CSS with design tokens | Full control of the look, no UI kit to fight |
| Icons | Lucide (`@lucide/svelte`) | One consistent line style |
| Fonts | Barlow Semi Condensed, Manrope, Inter, bundled (120 KB, SIL Open Font License) | Part of the design; works offline |
| 3D models | Own code on a 2D canvas | No 3D library to ship |
| Charts | Own SVG components | Only a few chart types are needed |
| Config | JSON with `serde` in `%APPDATA%` | Simple, readable |

### Rust crates
| Need | Crate |
|---|---|
| Load `InsydeDCHU.dll` | `libloading` |
| Win32 and WinRT (display, power, audio, event log, radios) | `windows` |
| External mouse | Windows HID calls through the `windows` crate, no extra package |
| NVIDIA readings | `nvml-wrapper` |
| CPU, RAM, drives, battery | `windows` (direct calls) |
| Logging | `tracing`, `tracing-appender` |
| Tauri plugins | `single-instance`, `autostart` |

Use the latest stable versions at setup time and commit the lock files. Add a dependency only when
the standard library, `windows` or a few lines of our own code cannot do the job.

## Why not the others
| Option | Good | Why not here |
|---|---|---|
| Electron | Easy, huge ecosystem | Ships a whole browser: large and memory-hungry |
| WinUI 3 (C#) | Native Windows 11 look | Heavier runtime, harder to make a custom look |
| WPF (C#) | Mature, easy DLL calls | Modern look and motion take much more work |
| Avalonia (C#) | Custom look, cross-platform | Good second choice if Rust is not wanted |
| Qt (C++) | Fast | Slow to build in, licensing to check |
| Flutter | Smooth | Windows hardware access needs a second language anyway |

## Costs of this choice
- Two languages (Rust and TypeScript).
- An open window uses more memory than a pure native app, because of WebView2. That is why the window
  is destroyed, not hidden, when closed to the tray.
- First Rust builds are slow.

## Budgets
Measured on 31 Dec 2026 with the phase 1 release build; memory and CPU in front again on 1 Jan 2027 with phase 2. Memory is the private working set, the number Task Manager
shows. CPU is a share of one of the 12 processor threads. "-" is not measured yet.

| Item | Target | Measured |
|---|---|---|
| Memory in tray, no window | under 40 MB | - (no tray yet) |
| Memory with window open | under 200 MB | 171 to 176 MB in front, 155 MB behind (phase 1: 163 MB, our program 21, the web view the rest) |
| CPU, Home in front, fans turning | none set | about 35% in Quiet mode (phase 1: 26 to 30%; the cause of the difference is not known) |
| CPU, window behind others | none set | 3 to 4% |
| CPU when idle in tray | under 0.5% | - |
| Window open to usable | under 1 s | - |
| Installer | under 15 MB | 2.15 MiB |

What keeps these low, so do not undo it:
- `--disable-gpu` in `tauri.conf.json`: the web view draws without a graphics process, which saves about 100 MB.
- `lib/art/Turntable.svelte`: only the fans are drawn again for each step, not the whole model.
- `lib/art/spin.svelte.ts`: one clock with 10 steps a second for everything that moves, stopped when the window is behind.
- `live.rs`: sensors are read every 2 seconds in front, every 3 seconds behind, and every 5 to 10 seconds in the tray.

## To install before development
All installed on this laptop on 31 Dec 2026. `winget` failed for the C++ tools here, so they came from
the installer on Microsoft's site.

1. Microsoft C++ Build Tools, workload "Desktop development with C++".
2. Rust through `rustup` (MSVC toolchain).
3. Node.js LTS with npm.
4. Git.
5. WebView2 runtime (part of Windows 11).
