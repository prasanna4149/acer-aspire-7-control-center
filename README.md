# Control Center (new app)

A new control app for the Acer Aspire A715-79G, replacing the vendor Control Center.
Progress: [docs/product/phases.md](docs/product/phases.md).

```
NEW/
  README.md    this file
  CLAUDE.md    rules for Claude Code
  docs/        everything known about the laptop, devices and features
  src/         interface (Svelte)
  src-tauri/   backend (Rust)
  vendor/      vendor DLL and driver copies the app depends on
```

Start at [docs/README.md](docs/README.md), then [what to build](docs/product/features.md).
Commands to run and test the app are in [CLAUDE.md](CLAUDE.md).

## Before writing to hardware
- Change one setting at a time and read it back.
- Always offer a way back to the Automatic fan mode.
- Close the old app's `FnKey.exe` while testing, because it re-applies its own settings.
