# What comes next

Everything found in the deep check of 1 January 2027, after version 0.2.0: what to fix, what to add, and in which order. Nothing here is
built yet. When work on a part starts, its tasks move to [phases.md](phases.md).

**How sure:** [measured] = seen on this laptop. [code] = read in our code, not provoked. [others] = other projects say so, not
tried here. [idea] = not checked yet.
**Size:** S, M or L.

## 1. Fix first

| No. | Problem | What to do | How sure | Size |
|---|---|---|---|---|
| F1 | **No check of the laptop model.** The app is public now. On another Clevo laptop with the same DLL it would send this laptop's commands. Only the fan curve looks first whether the laptop is the expected one | Read the model at start. Another model: "watch only", so readings but no commands. Also warn in the installer | [code] | S |
| F2 | **Almost no log.** Only the NVIDIA switch and a mouse save leave a file. After a crash there is nothing to look at, and the app does not start again | A small log file with a size limit, without serial numbers or key presses; write the reason of a crash; start once more after one | [code] | M |
| F3 | **One wait blocks every control.** While Windows asks for permission or the GPU switches, other clicks do nothing and say nothing | Block only the control that is busy; keep the rest working | [code] | M |
| F4 | **The refresh rate goes to the main screen.** With an external monitor as the main screen, "Follow the charger", profiles and the rate switch change the monitor, or fail if it has no 60 Hz | Find the laptop's own screen and change only that one | [code] | M |
| F5 | **A command that timed out may still run later.** The app says "failed" after 5 s, but the request stays in the queue | Drop requests nobody waits for any more | [code] | S |
| F6 | **Windows asks for permission at every NVIDIA switch.** That is also why Fn+3 skips Power saving, and a rule can bring up the question by itself | Ask once, and set up a Windows task that can only switch the GPU | [code] | M |
| F7 | **Charts start empty.** Readings are kept by the window and are gone when it closes | Keep the history in the backend, also in the tray (see N3) | [code] | M |
| F8 | **Fn keys did not work after a restart.** Installing 0.2.0 over an older version deleted "Start with Windows" and let the old app start again | **Done, not released yet.** An update keeps both, and the app puts a lost start-up entry back | [measured] | S |
| F9 | **After a restart in Power saving the NVIDIA GPU is on**, while the app shows Power saving | Say so, with a button. With F6 the app can switch it off by itself | [code] | S |
| F10 | **Checks run only for a release.** A pull request from someone else is not tested | Run types, lint and tests on each pull request. No build and no release | [code] | S |
| F11 | **Cost with the window in front:** 30 to 35% of one processor thread, measured in phases 2 and 3 | Measure the real app first. A hidden test browser with sample data gave only 6% for Home and Cooling, 1.5% of it our own code, though it is not certain that everything was moving there. If that holds, the cost is in the sensor read (about 55 ms a second) and in WebView2 painting without the GPU. Aim: under 15% | [measured] earlier, to be measured again | L |
| F12 | The heat warning is off at first | Switch it on for new users | [measured] | S |
| F13 | **Settings can be lost.** The file is replaced safely, but not forced to the disk, so a power cut can leave it empty. A file that cannot be read gives the defaults without a word; this also happens when an older version meets a newer file. The bad file is kept, a good one is not | Force it to the disk, keep the last good copy, use that one, and tell the user | [code] | S |
| F14 | **No warning when temperatures cannot be read.** The heat check is skipped then, also with an own fan curve | After some failed reads in a row: say so, and go back to Automatic if an own curve is on | [code] | S |
| F15 | **A rule that failed is not tried again** until the charger or battery level changes | Try once more after a short wait, but never repeat a question for permission | [code] | S |
| F16 | **Rust packages are not checked for known security problems.** npm packages are: none found | `cargo audit` in the checks of F10 | [measured] | S |

### Checked, and fine
- **Text contrast:** all text colours reach at least 4.5 to 1 on cards, dark and light, apart from the two chart colours in light, which are not used for text.
- **Keyboard only:** every input has a name, the 3D models turn with the arrow keys, and each laptop part also has a button.
  Still to do: a full walk through the Devices page with the keyboard.
- **Crashes:** no `unwrap`, `expect` or `panic` in the backend outside tests.
- **Packages:** no known problem in npm; actions in the release workflow are fixed to exact versions.
- **In the tray:** 0.2% of one processor thread and 24 MB for the app's own process.

## 2. New features

### Power and heat
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N1 | **Processor power in watts** | Windows counter `\Energy Meter(RAPL_Package0_PKG)\Power`, in milliwatts. About 9 W with light use, 16 to 22 W under a few seconds of load. No driver, no admin rights, about 2 ms a read | [measured] | S |
| N2 | **"Why is it slow?"** | Windows has a counter for how much the processor is held back, but it read 90% with flag 2 both at rest and under load, so **it may not be usable alone**. NVIDIA reports its reason: power, heat or idle. Shown in plain words | [measured], the meaning of the flags is to be worked out | M |
| N3 | **History in the tray**, a day and a week | Temperatures, watts and fan speed once in 5 to 10 s, kept in a small file | [idea] | M |
| N4 | **Processor boost on or off, for each mode and for battery** | Windows settings `PERFBOOSTMODE`, `PERFEPP` and a highest clock exist here: boost 2, efficiency 45 on the charger, 60 on battery. Less heat and noise for little loss in daily work | [measured] reading; writing not tried | M |
| N5 | **GPU speed limit** | Cooler and quieter games. `nvidia-smi -lgc`, needs admin. NVIDIA's support on laptops like this is unclear; the watt limit cannot be set (`N/A`) | [others] | M |
| N6 | **Safety: full fans when very hot** | From about 95 °C Maximum, and back later. Several similar apps do this. The laptop's own curve already reaches 100% at 100 °C | [others] | S |
| N7 | **Calm fans** | Short peaks make the fans go up and down. Switching boost off in Quiet (N4) treats the cause | [others] | S after N4 |
| N8 | **Full speed for a minute**, then back to the mode before | To cool down quickly or blow out dust. Maximum is a tested mode, so the old app's own fan cleaning command is not needed | [idea] | S |

### Battery
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N9 | **Time left**, and hours to full | From the power use that is already read | [idea] | S |
| N10 | **Health over months** | This battery holds 34.8 of 52.5 Wh, about 66%; on 31 December it read 36.3 Wh. One line a day is enough | [measured] | S |
| N11 | **Which programs keep NVIDIA awake** | Brave did during the check, at about 4 W. Windows and NVIDIA both name the programs. With a button that moves one to the Intel graphics (a Windows setting, no admin) | [measured] reading; the setting is not tried | M |
| N12 | **Charge to 100% once** | For a trip. The limit comes back by itself after the charger is unplugged. Much wanted in G-Helper | [idea] | S |

### Keyboard light
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N13 | **Built-in effects:** wave, cycle, dance, tempo, flash, random | The keyboard runs them by itself, so they cost nothing. Values and names are in [keyboard-backlight.md](../hardware/keyboard-backlight.md). The old app offers only two effects on this laptop, so some may do nothing. Each has to be watched | [others] | S |
| N14 | **Light that says something:** colour by temperature, battery level or power mode | Needs a change only when the value changes. Other projects measured 7 to 11 ms for one colour | [others] | M |
| N15 | **Moving effects in software:** spectrum, heartbeat, three-zone wave | 10 to 20 changes a second. One project measured 2.4% of one thread. Only if the fans and keys do not suffer, as all share one channel | [others] | M |
| N16 | Music and screen colours | Popular elsewhere. Costs more, and is of no use to most people | [others] | L |
| N17 | **More own colours** with names | One custom set today | [idea] | S |
| N30 | **See if the light is really on** | Lumina 79G reads it from the vendor's saved settings (`ReadAppSettings`, page 2, offset `0x50`, 0 is off). Test first: with the old app switched off, perhaps nobody updates that value | [others] | S |

This keyboard showed three colours side by side in our test. All other projects for the A715-79G call it a single zone, so models may differ.
The app should let the owner test this once.

### Automatic
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N18 | **Profile when a game or program starts**, and back when it ends | The most wanted feature in G-Helper | [others] | M |
| N19 | **Own keyboard shortcuts** for modes, fans, light, profiles and the window | | [idea] | M |
| N20 | **More rules:** time of day, external screen, hot for some minutes | One list "When … then …" instead of three fixed rows | [idea] | M |
| N21 | **More in a profile:** screen brightness, boost, GPU limit, mouse profile, charge limit | Brightness can be read and has 101 steps | [measured] | S each |
| N22 | **Keyboard shortcuts and macros for any keyboard** (the old app's Flexikey) | Large, and a key hook can upset game protection. Microsoft's PowerToys already changes keys. Do it last, or not at all | [idea] | L |

### Everyday
| No. | Feature | Why, and what is known | How sure | Size |
|---|---|---|---|---|
| N23 | **"New version" notice** | One question to GitHub a day, only if switched on, because the app promises to send nothing | [idea] | S |
| N24 | **Right-click menu in the tray:** modes, fans, profiles, exit | Wanted in G-Helper; quicker than the panel | [others] | S |
| N25 | **Temperature in the tray icon** | Another Clevo app has it | [others] | S |
| N26 | **Small readings on top of games:** temperature, watts, load | FPS needs rights to trace Windows, and a normal account here has none (with F6). Without FPS it needs none | [others] | L |
| N27 | **More languages** | All words are in one file already. Hindi would be a good first one | [code] | M |
| N28 | **Problem report** | One button collects version, model, BIOS and log, without serial numbers, ready for GitHub | [idea] | S after F2 |
| N29 | **Blue light and colour profile** | Windows has both; a shortcut to its page is enough | [idea] | S |
| N31 | **BIOS version with a link to Acer** | This laptop has 1.14RA1; another owner reports 1.16RA1. A link only: the app never updates a BIOS | [others] | S |

### For more people
| No. | What | Why, and what is known | Size |
|---|---|---|---|
| P1 | **Signing that Windows accepts** | SignPath Foundation signs free for open-source projects that are public and built automatically. It allows no closed component; our installer copies the vendor DLL from the laptop, so ask them first | M |
| P2 | **winget** (`winget install ...`) | Easy to install and to update. Possible now that the repository is public | S |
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

## 4. Order
| Phase | Content | Numbers |
|---|---|---|
| **7 Strong base** | Safe on any laptop, a log, no blocked controls, one permission | F1 to F6, F8 to F10, F12 to F16, N24, N28 |
| **8 Power and battery** | The biggest visible step | N1 to N3, N9 to N12, F7, F11 |
| **9 Automatic** | The app does the right thing by itself | N18 to N21, N23 |
| **10 Fine tuning** | Cooler and quieter | N4 to N8 |
| **11 Light** | The keyboard shows more | N13 to N17, N30 |
| Later | | N22, N25 to N27, N29, N31, P1 to P3 |

F1 is small and about safety, so it should go out first, as 0.2.1.

## 5. Where this comes from
- Our own code and measurements on this laptop, 1 January 2027. Only reads; no setting was changed.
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
