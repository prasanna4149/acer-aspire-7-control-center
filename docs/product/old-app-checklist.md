# Everything the old app can do

Taken from its screens and code (Control Center 3.0, 7.103.2.0). The app is shared by many laptop
models, so not everything applies to yours.

**This laptop:** ✅ applies · ❌ does not · ❔ not confirmed

## 1. System monitoring
| Feature | This laptop |
|---|---|
| CPU temperature, clock speed, usage | ✅ |
| GPU temperature, clock speed, usage | ✅ |
| NPU usage | ❌ no NPU device present (checked) |
| CPU and GPU fan speed (RPM) | ✅ |
| Case fan, fan 3, fan 4 | ❌ firmware reports 2 fans (checked) |
| RAM and storage size | ✅ |

## 2. Performance modes
| Feature | This laptop |
|---|---|
| Performance, Entertainment | ✅ seen in the log |
| Quiet, Power Saving | ✅ tested with Fn+3: quiet = 0, power saving = 1. Power Saving also turns NVIDIA GPU use off |
| Idle, adaptive performance actions | ❌ not a setting: a text readout on the old System page ("Idle"). No code found that changes it, so nothing to copy |
| Switch mode with a hotkey (Fn+3 on some models) | ✅ tested: Fn+3 sends event 89; the app moves Entertainment → Power Saving → Quiet → Performance |
| GPU overclock: core and memory increment | ❌ the app logs it as not supported |
| CPU overclock: core ratios, power limits 1 and 2, limit time, VR limit, voltage and offsets | ❌ Intel XTU service is not installed, and the chip is locked |

## 3. Fans
| Feature | This laptop |
|---|---|
| Automatic, with an increment (offset) | ✅ |
| Maximum | ✅ |
| Custom curve for CPU and GPU, with Default and Save | ✅ |
| Turbo, Noiseless | ❌ the firmware reports neither (capability byte 16 bit 4 and byte 20 bit 0 are 0) |
| Max-Q, IQST | ❌ not shown: the old fan page offers only Automatic, Maximum and Custom (screenshot) |

## 4. Keyboard lighting
| Feature | This laptop |
|---|---|
| Zone colours, "select all" | ✅ 3 zones (tested: red, green, blue side by side) |
| Brightness levels | ✅ |
| Effects: static, breathe, cycle, wave, dance, tempo, flash, random, blink, off | ✅ static and breathe (tested). The old app shows only these two here |
| Sleep timer (hours, minutes, seconds) | ✅ |
| Boot effect on/off | ✅ |
| Profiles: add, delete, import, export, restore | ✅ app-side |
| Per-key effects (ripple, scan, snake, reactive, meteor) | ❌ 3-zone keyboard, not per-key (checked) |
| White-only backlight | ❌ keyboard is RGB; set zones to white instead (checked) |
| Light bar, logo light, top cover light | ❌ firmware bits off, light bar status 0 (checked) |

## 5. Flexikey (key and mouse remapping, macros)
All done in software, so your app can offer it on any keyboard.
- Change what a key or mouse button does, or disable it
- Launch an app, type a text, send a key combination
- Record macros with delays and repeat counts
- Profiles, quick disable (Fn+Backspace), restore defaults
- Usage statistics for keyboard and mouse

## 6. Battery and charging
| Feature | This laptop |
|---|---|
| Charge to 100% | ✅ default |
| Recommended limit (start below 70%, stop at 80%) | ✅ **on right now** (read from firmware) |
| Custom start and stop levels, with notification | ✅ start 40/50/60/70/80/95, stop 60/70/80/90/100 |
| USB Power Delivery compatibility level (60-100%) | ❌ not on this laptop: capability byte 23 bit 1 is 0, and the PD reads (functions 54, 56, 61) return zeros |

## 7. Quick switches
| Feature | This laptop |
|---|---|
| Touchpad, camera, airplane mode on/off | ✅ |
| Windows key lock | ✅ |
| Caps, Num, Scroll Lock state | ✅ |
| Fn lock, swap Win and Fn, Copilot key lock | ✅ Fn lock and swap: firmware command 4 (24 reads, 25 sets); both read "off" now; setting untested. ❌ Copilot lock: the firmware returns 0, so it is not offered |
| Hotkeys for the control center | ✅ |
| Touch screen on/off | ❌ no touch screen device (checked) |
| GPU switch: integrated only, discrete only, MSHybrid, Dynamic | ❌ the firmware reports no MSHybrid/discrete switch. The screen runs from the Intel GPU. Per-app GPU choice can be done with Windows settings |

## 8. Display and sound
| Feature | This laptop |
|---|---|
| Brightness and volume sliders | ✅ |
| Blue light filter | ✅ |
| Colour profile: standard, calibration, restore, download | ✅ can be rebuilt with the Windows colour APIs (no special hardware). No vendor profile (.icm) is in the old code folder or installed on this laptop |
| Switch refresh rate (60/144 Hz) between battery and charger | ✅ seen in the log |
| OLED care: hide taskbar, taskbar transparency, dark mode, screen-off time, screen saver | These are ordinary Windows settings. The panel is an N156HRA LCD, not OLED (checked) |

## 9. On-screen popups
Volume, mute, brightness, keyboard light level, Caps/Num/Scroll Lock, touchpad, touchpad light, camera,
airplane mode, Wi-Fi, Bluetooth, mobile data, GPS, power mode, fan speed, battery, Fn lock,
combo key, dock, silent mode, sound boost.

## 10. Background jobs
- Listens for Fn keys and shows the popups
- Re-applies settings at startup and after sleep
- Changes refresh rate when the charger is plugged in or out
- Sets wake-on-LAN options
- Turns the keyboard light off after the sleep timer
- Checks for online updates

## Where to find how each one works
[the hardware docs](../hardware/README.md) (fans, sensors, power modes, keyboard, Fn keys) and
[capabilities.md](../laptop/capabilities.md) (Windows and NVIDIA functions).
Flexikey, profiles, popups and the quick switches need only ordinary Windows programming.

## What the old app shows on this laptop (screenshots)

- Power modes: Performance, Entertainment, Power Saving, Quiet.
- Fan modes: Automatic, Maximum, Custom. No Max-Q, IQST, Turbo or Noiseless.
- Preference: Win key lock, swap Win-Fn, Fn lock (all off), touchpad, camera, airplane mode, Caps, Num, Scroll Lock. No Copilot lock.
- Charger page: maximum (100%), recommended (70-80%), custom start and stop. No USB PD level.
- Readouts: CPU and GPU clock, temperature, usage; fan RPM and duty; memory and storage use.
