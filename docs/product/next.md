# What comes next

Everything found in the deep check of 1 January 2027, after version 0.2.0: what to fix, what to add, and in which order. The
fixes and nearly all features are built. What is still open is in the next part. Tasks of a part in work are in [phases.md](phases.md).

**How sure:** [measured] = seen on this laptop. [code] = read in our code, not provoked. [others] = other projects say so, not
tried here. [idea] = not checked yet.
**Size:** S, M or L.

## What is left
State of 2 January 2027, version 0.4.0. Built does not mean tried: all of it passed the automatic tests, but the new app has **not yet run
on the laptop**. The owner asked for this order: review and sample-screen checks, build C, decide B,
try A together, then finish D.

The code review of the branch, the sample-screen checks and part C are done; see the
[phase 8 changelog](../changelog/phase-8-power-heat.md). The decisions of part B, the laptop checks of part A
and part D are open. The installer built before the review is not the final installer.

### A. To try on the laptop, before a release
The short boxes to tick are in [phases.md](phases.md). Here is how to try each one, and what is right.

**Needs a question to the owner first, because it writes something new**
| What | How | Right when |
|---|---|---|
| Screen brightness in a profile (N21) | Note the brightness now. Add "screen 40%" to a profile and apply it, then go back | The screen changes at once, and the old value comes back |
| Mouse profile in a rule (N21) | Only with the ANT Esports mouse connected and backed up. A rule stores settings in the mouse at its start and its end | The mouse has its old settings again after the rule |

**With a risk, so try these first**
| What | How | Right when |
|---|---|---|
| Full fans when hot (N6) | A test build with a lower limit, so that nothing gets to 95 °C | Fans go to full, and back to your fan mode below the lower limit |
| Full speed for a minute (N8) | From Automatic, Maximum and Custom; once exit the app meanwhile | Your fan mode is back each time |
| Boost (N4, N7) | Each power mode, on charger and battery, after sleep, and after uninstalling. Compare the fan speed in Quiet with boost on and off | Windows has its old boost value after uninstalling. The fan speeds are written down for N7 |
| NVIDIA GPU off and on (F6, F3, F9) | Without a question from Windows, with Fn+3, and a restart in Power saving | Other buttons keep working, and the popup comes after the restart |
| Charge to 100% once (N12) | Start it, unplug; once with a restart in between | Your limit is back |

**Keyboard light**
| What | How | Right when |
|---|---|---|
| Zone check | Lighting > Check the zones, then count the colours on the keyboard | Your answer is kept, and the light is as before |
| Each effect (N13 to N16) | Random, Heartbeat, Spectrum, Wave, Temperature, Battery, Power mode, Screen, Music | It does what the page says, and "Still" brings your colour back |
| Cost of an effect (N15) | Let Wave run for 5 minutes and look at Task Manager. Expected: about a tenth of one processor thread | Fans, Fn keys and temperatures work as before |
| Rest | Unplug the charger; leave the laptop alone for 5 minutes; use the 30 s sleep timer | The light stands still, and the sleep timer still turns it off |
| After sleep and after a restart | With an effect on | The effect is back. With "Restore at start-up" off it is not |
| My colours (N17) | Save, choose, delete, and use one in a profile | |

**Automatic**
| What | How | Right when |
|---|---|---|
| A game starts and ends (N18) | Rule "Program runs". Change one thing by hand in between | The old settings come back 15 s after the end, apart from what you changed |
| Time, external screen, hot (N20) | One rule for each | It acts once, and goes back at the end |
| Old rules | Install over the version in use now | Your rules for charger and battery are in the new list |
| Own shortcuts (N19, N22) | A mode, fans, light, a profile, the readings over games; one that another program has; open a file; type a text into Notepad | The popup names what happened. No key stays pressed |
| Use in the tray | A program rule on, window closed, 5 minutes | Still near 0.2% of one thread, besides the sensor reads |

**Everyday**
| What | How | Right when |
|---|---|---|
| Tray menu (N24) | Each entry, and Cancel on Power saving | The mark goes back after Cancel |
| Temperature in the tray icon (N25) | Dark and light taskbar | The number can be read |
| Readings over games (N26) | A borderless game; also after sleep and with another screen size | On top, clicks go to the game, same frame rate, and the NVIDIA GPU still falls asleep afterwards |
| New version (N23) | Switch it on and wait 3 minutes after a start. The question to GitHub was never really asked yet | The log has no error |
| Problem report (N28) | Read the whole text | No name, folder, serial number or own text |
| Links (N29, N31) | Night light, colour profile, Acer support page | The right page opens. The Acer address comes from search results and was not opened |
| Watts, time left, history, health (N1, N3, N9, N10), programs on the GPU (N11) | Against a second tool; a night in the tray; the next day; move one program to Intel | The numbers are believable, and the GPU falls asleep |

### B. To decide
| What | What is open |
|---|---|
| **N5 GPU speed limit** | The driver accepts a limit, but its effect is not proven. Needs 5 minutes with a game: speed, watts, temperature and noise with and without. If it helps: fixed steps, a Windows task like the one of the GPU switch, then also a part of a profile. Size M |
| **N22 the rest of Flexikey** | Left out on purpose: changing single keys, recorded macros, mouse buttons. They need a key hook, which can upset game protection. PowerToys does this already |
| **Log lines in the problem report** | Since the review the report names only the kind of each event, so that no old private text can get out. Why something failed is then only in the log on the laptop. The other way is to copy the lines of failures too, with the known names hidden |
| **Effects on battery** | They stand still on battery to save power. A switch is easy if you want them there too |

### C. To build: done
The zone check on the Lighting page, and a shortcut that shows or hides the readings over games. Neither was tried on the laptop.

### D. Before and after a release
| What | What is open |
|---|---|
| Commit, pull request, merge | Everything is on branch `version-0.4.0` |
| Installer | Build it, install it over the old version, uninstall it once |
| Pictures in the README | Take new ones: Modes, Lighting and Settings changed |
| **P2 winget** | Files and steps are ready in `packaging/winget`. Open: the name `prasanna4149.ControlCenter`, one run of `fill.ps1` with a real release, and sending it in. It may be refused: without the vendor DLL the app has no readings on their test computer, and the certificate is our own |
| **P1 Signing that Windows accepts** | Ask SignPath first, because the installer copies the vendor DLL |
| **P3 Other versions of this laptop** | Names and drawings have to follow what the laptop reports. Needs an owner of such a laptop |

## 1. Fix first: done
F1 to F16 are built, in versions 0.2.1, 0.2.2 and 0.3.0. What was wrong and what changed: [phase 7](../changelog/phase-7-strong-base.md).
F10 was dropped.

### Checked, and fine
- **Text contrast:** all text colours reach at least 4.5 to 1 on cards, dark and light, apart from the two chart colours in light, which are not used for text.
- **Keyboard only:** every input has a name, the 3D models turn with the arrow keys, and each laptop part also has a button.
  Still to do: a full walk through the Devices page with the keyboard.
- **Crashes:** no `unwrap`, `expect` or `panic` in the backend outside tests.
- **Packages:** no known problem in npm; actions in the release workflow are fixed to exact versions.
- **In the tray:** 0.2% of one processor thread and 24 MB for the app's own process.

## 2. New features

### Power and heat
Built in version 0.4.0, apart from N5: [phase 8](../changelog/phase-8-power-heat.md).

| No. | Feature | State |
|---|---|---|
| N1 | Processor power in watts | built |
| N2 | "Why is it slow?" | built. NVIDIA gives its reason. For the processor only the 15 W of Quiet is clear; the Windows counter says 90% at all times and is not used |
| N3 | History of a day and a week | built |
| N4 | Processor boost for each mode and for battery | built. Writing needs no admin rights [measured] |
| N5 | **GPU speed limit** | open. `nvidia-smi -lgc 210,1500` and `-rgc` were accepted here with admin rights [measured], but the GPU had little to do, so the effect is not proven. Next: a test with a game or another load, then fixed steps and Windows tasks like those for the GPU switch. Size M |
| N6 | Full fans when very hot | built: from 95 °C, until below 80 °C |
| N7 | Calm fans | boost is off in Quiet (N4). Still to be compared: fan speed with and without |
| N8 | Full speed for a minute | built |

### Battery
Built in version 0.4.0: [phase 8](../changelog/phase-8-power-heat.md).

| No. | Feature | State |
|---|---|---|
| N9 | Time left, and time to the charging limit | built |
| N10 | Health over months | built: one line a day |
| N11 | Which programs keep NVIDIA awake | built, with a button that moves a program to the Intel graphics. On 2 January it was Brave again, at 2.5 W [measured] |
| N12 | Charge to 100% once | built |

### Keyboard light
Built in version 0.4.0: [phase 8](../changelog/phase-8-power-heat.md).

| No. | Feature | State |
|---|---|---|
| N13 | Built-in effects | built: Random. Wave, cycle, dance, tempo and flash do nothing on this keyboard [measured] |
| N14 | Light that says something | built: temperature, battery level, power mode |
| N15 | Moving effects in software | built: spectrum, heartbeat, wave. 15 changes a second cost 23% of one thread [measured], so they are slower and rest on battery |
| N16 | Music and screen colours | built: the loudness Windows measures, and the average of each third of the screen |
| N17 | More own colours with names | built: 12 at most |
| N30 | See if the light is really on | not possible: the saved value stays 1 with the light off [measured] |

This keyboard showed three colours side by side in our test. All other projects for the A715-79G call it a single zone, so models may differ.
The owner can check this once on the Lighting page.

### Automatic
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N18 | **Profile when a game or program starts**, and back when it ends | **Built in 0.4.0**. To be tried on the laptop | [others] | M |
| N19 | **Own keyboard shortcuts** for modes, fans, light, profiles and the window | **Built in 0.4.0**. To be tried on the laptop | [idea] | M |
| N20 | **More rules:** time of day, external screen, hot for some minutes | **Built in 0.4.0**. To be tried on the laptop | [idea] | M |
| N21 | **More in a profile:** screen brightness, boost, GPU limit, mouse profile, charge limit | **Built in 0.4.0**, without the GPU limit (N5). To be tried on the laptop | [measured] | S each |
| N22 | **Keyboard shortcuts and macros for any keyboard** (the old app's Flexikey) | **Built in 0.4.0** in a small form (open something, type a text). No key hook, no changed keys, no macros. To be tried on the laptop | [idea] | L |

### Everyday
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N23 | **"New version" notice** | **Built in 0.4.0**. To be tried on the laptop | [idea] | S |
| N24 | **Right-click menu in the tray:** modes, fans, profiles, exit | **Built in 0.4.0**. To be tried on the laptop | [others] | S |
| N25 | **Temperature in the tray icon** | **Built in 0.4.0**. To be tried on the laptop | [others] | S |
| N26 | **Small readings on top of games:** temperature, watts, load | **Built in 0.4.0**, without FPS, because FPS needs rights a normal account here has not. To be tried with a game | [others] | L |
| N28 | **Problem report** | **Built in 0.4.0**. To be tried on the laptop | [idea] | S after F2 |
| N29 | **Blue light and colour profile** | **Built in 0.4.0**. To be tried on the laptop | [idea] | S |
| N31 | **BIOS version with a link to Acer** | **Built in 0.4.0**. To be tried on the laptop | [others] | S |

### For more people
| No. | What | Why, and what is known | Size |
|---|---|---|---|
| P1 | **Signing that Windows accepts** | SignPath Foundation signs free for open-source projects that are public and built automatically. It allows no closed component; our installer copies the vendor DLL from the laptop, so ask them first | M |
| P2 | **winget** (`winget install ...`) | The files and steps are ready: [releasing.md](../engineering/releasing.md). Not sent in. Without the vendor DLL the app has no readings, and the own certificate may be stopped in winget's tests | S |
| P3 | **Other versions of this laptop** | The A715-79G is also sold with other processors and with the RTX 3050. Names and drawings must follow what the laptop reports | M |

## 3. Not possible or not wanted
| What | Why |
|---|---|
| Undervolting, overclocking the processor | locked chip |
| Overclocking the GPU, or changing its watt limit | the firmware and the driver refuse it |
| Screen directly on NVIDIA | the laptop has no such switch |
| Flushing memory, "game boosters" | little or no gain, and they upset other programs |
| Direct writes to the embedded controller | can damage the laptop |
| "Quiet Plus" power mode of the old app | this laptop reports that it has none (feature block, byte 17, bit 7) |
| The old app's fan cleaning command | not known if this laptop has it; N8 does the same with a tested mode |
| More languages (N27) | dropped by the owner on 2 January 2027: the app stays in English |

## 4. Order
| Phase | Content | Numbers |
|---|---|---|
| 7 Strong base | done: see part 1 | F1 to F16 |
| 8 Power, heat, battery, light and automatic | built, to be tried on the laptop | N1 to N4, N6 to N26, N28, N29, N31, P2; N5 is open |
| Later | | P1, P3 |

## 5. Where this comes from
- Our own code and measurements on this laptop, 1 January 2027. Only reads; no setting was changed. On 2 January also the writes named in [phase 8](../changelog/phase-8-power-heat.md).
- Projects for the same laptop: [KeyLume](https://github.com/mayanksaini002/KeyLume),
  [A7 Control Studio](https://github.com/Karthiik-001/control-center-for-acer-aspire),
  [AspireSense](https://github.com/netfreakkk/AspireSense), [Lumina 79G](https://github.com/Sahil1719/lumina-79g),
  [N-Glow7](https://github.com/NOVA2528/N-Glow7).
- Similar apps: [G-Helper](https://github.com/seerge/g-helper) and its most wanted requests,
  [Lenovo Legion Toolkit](https://github.com/LenovoLegionToolkit-Team/LenovoLegionToolkit),
  [Clevo Control Panel](https://github.com/xukuncai-hub/ClevoControlPanel),
  [Monster Control](https://github.com/Alperen12211/monster-abra-a5-17.2-control-center-upgrade).
- [SignPath Foundation terms](https://signpath.org/terms).

Facts only. No code, design or pictures were taken from any of them.
