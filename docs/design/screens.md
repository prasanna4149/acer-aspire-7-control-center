# Screens

Components and tokens are in [DESIGN.md](DESIGN.md). The look is in the owner's design,
[Aspire-7-Control-Center.html](Aspire-7-Control-Center.html).
**Now** is what the app does today. **Later** is planned, with its phase from [phases.md](../product/phases.md).

## Shell
```
+--------------------------------------------------------------------------+
| logo Control Center      [ Find a control  Ctrl K ]   79%  theme  _ [] X |
+------+-------------------------------------------------------------------+
| Home |                                                                   |
| Modes|   page                                                            |
| ...  |                                                                   |
| Set. |                                                                   |
+------+-------------------------------------------------------------------+
```
- Order in the sidebar: Home, Modes, Cooling, Lighting, Battery, Devices, System, then Settings at the bottom.
- The battery in the title bar opens the Battery page.
- Search (Ctrl K) finds pages and laptop parts.

## Home
```
| Aspire 7 | A715-79G      ( Laptop  Exploded  Thermal )   | Temperatures |
|                                                          |  CPU    GPU  |
|  label ---.      3D laptop       .--- label              |  chart       |
|                                                          | Fan speed    |
|  drag to rotate     [labels - 100% + reset]     expand   |  CPU    GPU  |
| Power mode                                               | Readings     |
| [ Quiet ] [ Power saving ] [ Entertainment ] [ Perform. ]|              |
```
Now:
- **Exploded** (start): keyboard, cooling and board apart. Labels: Keyboard, GPU fan, Battery, Memory.
- **Laptop:** closed up, screen open. Labels: Display, Keyboard.
- **Thermal:** keyboard off, chips glow with their temperature, air at the vents. Labels: both fans, CPU, GPU.
- Click a label or a part to inspect it: the model shows only that part, the side column its numbers, and a bar
  switches between CPU, GPU, Cooling, Memory, Battery and Keyboard. Esc or the arrow goes back.
- Expand hides the side column and the deck. Esc goes back.
- Side column: temperatures with load and clock, fans with rpm and duty, and memory, GPU and battery readings.

Later: working mode buttons (2), fan mode under the fans (2), Quick controls for touchpad, camera, Windows key lock and
airplane mode in place of Readings (4).

## Modes
- Now: four cards with line art, one sentence, speed, noise, NVIDIA state and a "Use this mode" button. The same
  four buttons are on Home. Refresh rate 60 / 144 Hz and "Follow the charger". No mode is marked until one is
  chosen, because the laptop does not report it. The accent follows the choice.
- Power Saving turns the NVIDIA GPU off, with a warning first because that closes programs using it. While it is
  off, GPU readings say "Off" and "Turn NVIDIA on" is offered here and on Home. Choosing another mode also turns
  it on. Later: blue light filter.

## Cooling
- Now: large temperature chart with a scale, the cooling model turning at the real speed, both fans.
  Automatic, Maximum, Custom; the stored curve as a table. No extra speed: it has no effect on this laptop.
- Later (5): fan curve editor. Nothing is sent until
  "Apply", and "Reset" is always there.

## Lighting
- Now: colours Ember, Ocean, Violet, Rose, Amber, Mint, White, Tricolour and Custom (one colour for each of the
  three zones), brightness Off and 1 to 4, breathing, sleep timer (Off, 30 s, 1, 5, 15 min), "Restore colours at
  start-up". The models take the chosen colours, and are neutral white until one is chosen, because the laptop
  does not report it. The picture does not pulse while breathing.

## Battery
- Now: level, model, stored energy, voltage, power, charge limit, 100 cells with the stop line, health against
  the original capacity.
- Charging limits: Full charge, Recommended (70 to 80%), Custom with the allowed values. Values where the start is
  not below the stop are disabled. The choice shown is read from the laptop. Opening Custom sends nothing.

## Devices
- Now: models and facts of the Ant Esports GM320 mouse and MK1200 Mini keyboard. The app does not check yet if they are
  plugged in.
- Later (6): sensitivity, polling rate and lights of the mouse where proven safe; pointer speed and key repeat.

## System
- Now: model, Windows and BIOS; processor, graphics, memory, display, both drives with temperature and wear, battery.
  "Copy details" copies them as text without serial numbers. "Inside view" goes to the model on Home.

## Settings
- Now: dark and light theme, follow Windows, the four mode colours.
- Later (4): start with Windows, keep running in the tray, restore after sleep, notifications, warning above 90 °C, import and
  export, logs folder, about.

## Tray flyout (phase 4, 390 px wide)
Name and battery, four modes in two rows, CPU and GPU temperature, fan mode, keyboard brightness, "Open Control Center".
The Tray page of the reference file shows it.

## Popups (phase 4)
Icon, name and one line: mode change, keyboard light, Caps Lock, Num Lock, touchpad, camera, airplane mode.

## First run (phase 4)
One screen: what was detected, whether the old app is running, and that nothing changes until you
change it.
