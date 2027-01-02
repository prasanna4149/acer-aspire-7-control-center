# What the new app needs

Hardware calls are in [the hardware docs](../hardware/README.md).

## Build first
1. **Monitoring:** CPU and GPU temperature, fan RPM and duty. Read-only, so it is the safest first step.
2. **Power mode:** performance, entertainment, quiet, power saving.
3. **Fan mode:** Automatic, Maximum, Custom curve (2 editable points per fan).
4. **Keyboard lighting:** 3-zone colour, brightness (4 steps), static and breathing, sleep timer.

## External mouse and keyboard
Details in [the devices doc](../devices/external-mouse-and-keyboard.md).
- **Any mouse or keyboard:** pointer speed, key repeat, double-click time (Windows settings).
- **Your mouse:** 6 DPI stages, polling rate, rapid fire, 14 light modes shown live, 8 buttons with media keys, shortcuts and
  macros, up to 10 mouse profiles, backup, undo and restore.
- **Your keyboard:** lighting control is not known yet.

## Build second
- Re-apply settings at startup and after sleep.
- Fn key popups (Caps/Num Lock, touchpad, camera and so on) and the Control Center key.
- Panel refresh rate switching between charger and battery (standard Windows display API).
- Battery charge limit (supported, currently 70-80%).
- Fn lock, Win key lock, swap Win and Fn.

## Leave out
- CPU overclocking (Intel XTU). The i5-210H is not an unlocked chip, so there is little to tune.
- GPU overclocking: the old app itself logs "NotSupportGPUOC" here.
- Online updater (only a notice, if switched on), install and cleanup tools, benchmarks, sound boost, colour profiles,
  light bar, logo light, per-key RGB, third fan. None are needed for this laptop.

## Running next to the old app
The old `FnKey.exe` re-applies its own settings, so it will overwrite yours. Close it while testing.
Keep `CCDCHUService` and the two drivers until the open questions on key events are answered.
