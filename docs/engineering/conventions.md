# Code conventions

## General
- Small files, one job each. No layer or setting without a present need.
- Names say the unit: `temp_c`, `fan_rpm`, `duty_pct`, `sleep_secs`.
- Command and sub-command numbers live in one file, with a link to the hardware doc.

## Rust
- `cargo fmt` and `cargo clippy -- -D warnings` must pass.
- Return `Result` with a typed error. No `unwrap` outside tests.
- `unsafe` only in the DLL and Win32 wrappers, with a comment saying why it is sound.

## TypeScript and Svelte
- `strict` on. No `any`.
- Svelte 5 runes. Shared state in `lib/stores`.
- Colours and timing come from tokens, never typed into a component. Exceptions: material colours in
  `lib/art`, the power mode colours in `lib/modes.ts`, the part colours in `lib/components/pages.ts`.

## IPC
- Commands are `verb_noun`: `get_sensors`, `set_power_mode`.
- Events are `noun:changed`: `sensors:changed`.
- Types are defined in Rust and mirrored in one TypeScript file.

## Text in the UI
- English, in one strings file, so it can be translated later.

## Git
- Do not commit `vendor/*.dll`, `vendor/drivers/`, logs or build output.
- Commit messages: a short line saying what changed, then why.
