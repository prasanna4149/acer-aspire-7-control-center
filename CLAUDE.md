# Control Center (new app)

A light, modern Windows control app for the Acer Aspire A715-79G (Clevo platform), replacing the
vendor Control Center. Stack: Tauri 2 (Rust) + Svelte 5 (TypeScript). Progress is in `docs/product/phases.md`.

## Read before working
| For | Read |
|---|---|
| What to build, in which order | `docs/product/features.md`, `docs/product/roadmap.md`, `docs/product/phases.md` |
| Stack, structure, style | `docs/engineering/` |
| Anything visual | `docs/design/DESIGN.md`, `docs/design/screens.md`. `DESIGN.md` is the rule. The owner's first design, `docs/design/Aspire-7-Control-Center.html`, is where it started: do not change that file |
| Anything that talks to hardware | `docs/hardware/README.md`, `docs/engineering/testing-and-safety.md` |

## Working with the owner
- Reply in short, simple English.
- Do the work yourself; do not start sub-agents unless asked.
- Commit or push only when asked.

## Hard rules
- All code and design are new. The old app in `../OLD` is a reference for hardware facts only:
  never copy its code, interface or images. It has a CodeGraph index; pass that folder as the project path.
- Ask before the first write of each kind to the hardware, change one thing at a time, and restore it.
- Never send unknown commands or raw embedded controller writes.
- Never control the owner's mouse or keyboard with scripts. A script once left the Alt key stuck.
- The files in `vendor/` are committed and shipped: the owner has permission (2 January 2027). Do not change them.
- `docs/data` holds readings from a personal laptop: check it before sharing.
- Show only features this laptop has (`docs/product/old-app-checklist.md`).

## Facts that are easy to get wrong
- Fan modes here are Automatic (0), Maximum (1) and Custom (6) only.
- Power modes: 0 Quiet, 1 Power Saving, 2 Performance, 3 Entertainment.
- The keyboard has 3 zones; colour byte order is B, R, G, at half value.
- The laptop does not report its power mode or keyboard colour. Do not show a guess.
- Sensor reads need no admin rights.
- WebView2 runs here without a graphics process: no CSS blur and no endless CSS animation. Use `steps()` in `src/lib/art/spin.svelte.ts`.
- The old `FnKey.exe` overwrites settings while it runs.
- The external mouse has one owner: `src-tauri/src/mouse/link.rs`. Write only bits listed in `mouse/memory.rs`. Send nothing to the external keyboard.

## Commands
| Do | Command |
|---|---|
| Install packages | `npm install` |
| Run the app | `npm run tauri dev` (set `CC_MOCK=1` for recorded fan readings) |
| Check and test the UI | `npm run check`, `npm test` |
| Check and test the backend (in `src-tauri`) | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| Build the installer | `npm run tauri build` |
| Publish a release | on GitHub, by hand: `docs/engineering/releasing.md` |

If `cargo` is not found, open a new terminal or add `%USERPROFILE%\.cargo\bin` to the path.

## Keeping docs true
When a test or the code changes a fact, fix the doc that states it in the same change.
When a task is finished and checked, tick it in `docs/product/phases.md` in the same change, and update
the state table there.
