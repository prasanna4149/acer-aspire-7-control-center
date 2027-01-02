# Screens

What is on each screen. How it looks is in [DESIGN.md](DESIGN.md).
**Later** is planned, with its phase from [phases.md](../product/phases.md).

| Screen | Hero |
|---|---|
| Home | the opened-up laptop in front of the name of the power mode |
| Modes | the name of the power mode over its waves |
| Cooling | the fan curve |
| Lighting | the glowing keyboard |
| Battery | the level, 140 px and more |
| Devices | mouse and keyboard on the lit floor |
| System | the two chips |
| Settings | none, on purpose |

## Shell
- Title bar: logo, search (Ctrl K: pages and laptop parts), "Old app is running" when it does, battery, theme, window buttons. The
  battery opens its page and is hidden on Home.
- Sidebar: Home, Modes, Cooling, Lighting, Battery, Devices, System, and Settings at the bottom.

## Home
```
| Aspire 7 A715-79G                             | Heat and fans      |
|        P E R F O R M A N C E                  |  CPU 55°  GPU 46°  |
|  label --.    opened-up laptop   .-- label    |  fans with meters  |
|  label --'    on a lit floor     '-- label    | Heat Load Power Fans|
|            [ labels  - 100% +  reset ]        |  chart, max, avg   |
| [ Quiet / Power saving / Entertainm. / Perf. ]| Quick controls     |
| Battery | Memory | Lighting | Profile         |  5 tiles           |
```
- **One laptop.** Chips glow with their temperature, fans turn and air leaves at the real speed.
- Labels: keyboard colour and level, GPU and CPU name with load, battery health, memory size and type.
- A click on a label or part shows only that part, its numbers, and a bar for the other parts. Esc or the arrow goes back.
- Expand hides everything else. Esc goes back.
- The chart shows heat, load, power or fan speed, over 1 to 30 minutes, a day or 7 days.
- Quick controls: Touchpad, Camera, Fn lock, Windows key lock, Airplane mode.

## Modes
- The chosen mode as a word with its one sentence, then the slanted bar with speed, noise and NVIDIA for all four. Before one is
  chosen nothing is marked and the page says that the laptop does not report it. Refresh rate 60 / 144 Hz in the page title.
- Power saving turns the NVIDIA GPU off, with a warning first because that closes programs using it. While it is off, GPU
  readings say "Off" and "Turn NVIDIA on" is offered here and on Home. Choosing another mode also turns it on. While it
  switches, the page says so and only the modes wait. If Power saving is chosen but the GPU is on, as after a restart, "Switch it off" is offered.
- **Processor boost:** a switch for each power mode, and "Always off on battery". Off in Quiet and Power saving at first.
- **My profiles:** up to 10, each with its name and what it sets. Apply; save into it, rename and delete show when a row is pointed at
  or focused. "In use" when everything in it matches. Saving a new one is one field and one button.
- **Switch by itself:** one list each for plugged in, on battery, and battery below 10 to 50%, and "Screen follows the charger". Says
  beforehand that programs using the NVIDIA GPU close when a profile switches it. A used profile cannot be deleted.
- Later: blue light filter.

## Cooling
- Automatic, Maximum or Custom in the page title. No extra speed: it has no effect on this laptop.
- "Full speed for a minute" next to it. While it runs, or while both fans are on full because of the heat, a line says so, with "Stop".
- On the right, temperature and speed of both fans, with load, clock and watts. Under load one line says what holds the chip back, only
  where that is known: Quiet at 15 W, or the GPU by heat or its power limit. Below, the chart and the cooling model turning at the real speed.
- Fan curve: 40 to 100 °C by 0 to 100%. One fan is edited at a time, the other stays as a dashed
  line, because both often have points in the same place. Two points move by dragging, with the arrow keys (Shift
  for steps of 5) or as numbers, with guide lines to both scales. The red area is not allowed; a point stops at its edge. Rings show both fans now.
- Nothing is sent until "Apply", which also turns Custom on. "Undo" goes back, "Reset" puts in the laptop's own curve. "Quiet", "Balanced" and "Cool" draw a ready curve; it also waits for "Apply".

### Rules and profiles
One list "When ... then profile"; the first that holds wins, and rows move up and down. "+" on a profile adds screen brightness, boost,
charging limit or a mouse profile.

## Lighting
- The keyboard fills the page and glows in its colour. It is neutral white until one is chosen, because the laptop does not report it.
- Colours as slanted swatches: Ember, Ocean, Violet, Rose, Amber, Mint, White, Tricolour, and Custom with one colour for each of the
  three zones. Brightness Off and 1 to 4 in the page title.
- "Check the zones" under the swatches: shows Tricolour, asks "Three" or "One", then puts the light back. With "One" there is
  no Tricolour, no Wave, and one colour picker.
- "My colours": own colours with a name, under the ready-made ones.
- Effect: Still, Breathing, Random, Heartbeat, Spectrum, Wave, and light that follows temperature, battery, power mode, screen or music.
  Nothing is marked until chosen. The picture moves too.
- "Restore at start-up", and the sleep timer
  (Off, 30 s, 1, 5, 15 min).

## Battery
- Level, model, stored energy, voltage, power. A slanted meter shows the level with the start and stop of charging; light runs
  through it while charging. Low is amber.
- Charging limits: Full charge, Recommended (70 to 80%), Custom with the allowed values. Values where the start is not below the stop are
  disabled. The choice and the values shown are read from the laptop. Choosing Custom only opens its values; nothing is sent
  until one of them is chosen.
- Time left, or time to the charging limit, under the level.
- "Charge to 100% once" while a limit is on. While it lasts no limit is marked, a line says which one comes back, and a button brings it back now.
- Health against the capacity when new, with a line over time once there are two days.
- **Programs on the NVIDIA GPU:** each with "Move to Intel", or "Let Windows decide" once moved. Says so when the GPU sleeps or is off.

## Devices
- A switch for Mouse, Keyboard and Windows. The line under the title says if the device is plugged in; without it the model is dim.
- **Mouse:** the model shows its saved colours, with a label on each button; a click on a label chooses it. Beside it
  DPI and speed, Light, Buttons and Profiles. Light is shown live on the mouse. Nothing is stored before **Save to mouse**, in a
  bar that appears only when something changed. "Try it here" counts reports and clicks a second.
- **Macro window:** records keys with their pauses, each can be changed; plays a number of times or while held.
- **Keyboard:** facts and key repeat. Its lights stay on its own Fn keys.
- **Windows:** pointer speed and precision, scroll lines, double-click time, swapped buttons, key repeat.

## System
- Both chips with temperature, load, clock and watts. Then memory, both drives with temperature and wear, display, battery, Windows and BIOS, one
  line each. "Copy details" copies them as text without serial numbers.

## Settings
- Dark, Light or Windows theme, and the four mode colours.
- Startup: start with Windows, keep running in the tray, restore settings, old Control Center off.
- Keys: Fn lock, Windows key lock, swap. Notifications, the warning above 90 °C, and full fans from 95 °C.
- Export and import (asks first). Version and help: new version notice, problem report, logs folder.
- Readings over games: on or off, corner, size, and which readings. Your own shortcuts, and the temperature in the tray icon.

## Tray panel (390 px wide)
Battery, both temperatures with fan speed, the four modes, fans, full speed for a minute, keyboard light, profile, and a button to open the app.

## Tray menu (right click)
Open, the four modes, three fan modes, full speed, profiles, exit. Marks show only what this app has sent.

## Popups
Icon in its light, name and one line; slanted pieces for the keyboard light level. Mode, keyboard light, Caps Lock, Num Lock, touchpad, camera,
airplane mode, profile, and a failure in red. Warnings stay 6 s instead of 1.5: hot, both fans at full speed, no temperatures, settings not read, started
again after a crash, NVIDIA on again after a restart.

## On another laptop
A line in amber says "Watch only". Modes, fans, light, profiles, charge limit, key locks and camera are off. Readings, screen, touchpad, mouse and Windows settings work.

## First run
The laptop opens up. What was found, whether the old app is running, and that nothing changes until you change it.

## Search
Ctrl K. Pages and laptop parts; arrows and Enter.
