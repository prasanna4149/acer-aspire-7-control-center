# Roadmap

Progress and tasks: [phases.md](phases.md).

Each phase ends with something usable. Do not start a phase before the previous one works.

| Phase | Content | Done when |
|---|---|---|
| 0 Setup | Tools, project skeleton, git, mock firmware, tokens | The empty app builds and opens with both themes |
| 1 See | Home and System screens, read-only | Readings match the laptop; nothing is written |
| 2 Control | Power mode, fan mode, refresh rate | Each write is tested and read back |
| 3 Light and battery | Lighting and Battery screens | Colours, brightness, sleep and charge limit work |
| 4 Everyday | Tray, flyout, popups, Fn key events, start with Windows, re-apply after sleep | Old app can stay closed for a week |
| 5 Fan curve and profiles | Curve editor, named profiles, rules for charger and battery | Safety limits are tested |
| 6 Devices | External mouse and keyboard | Reading is solid; writing only after a checked backup |
| 7 Strong base | Safe on other laptops, a log, no blocked controls, no permission question | Everything that worked before still works |
| 8 Power, heat, battery, light and automatic | Watts, reasons for a low speed, boost, full fans when hot, history, battery health, light effects, rules, shortcuts, tray menu, readings over games | Each new write is tried and goes back by itself |

## Extra features, after phase 6
The full list, with fixes, sizes and an order, is in [next.md](next.md). The first ideas were:
- Switch profile when a chosen program starts.
- Global shortcuts for modes and light.
- Temperature alerts and longer history.
- Key and mouse remapping and macros (the old app's Flexikey), in software.
- Battery health history.
- Colour profile selection.
