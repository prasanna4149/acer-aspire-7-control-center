# Phase 8: Power, heat and battery

2 January 2027, version 0.4.0. N1 to N12 of [next.md](../product/next.md), apart from N5, which waits for a test under load.
Version 0.3.0 was not released, so 0.4.0 also brings everything of [phase 7](phase-7-strong-base.md).

## 1. What is new
| No. | What | How |
|---|---|---|
| N1 | Watts of the processor | A third Windows counter, next to load and clock, on Cooling, System and the processor's panel on Home. Empty where Windows does not count it |
| N2 | "Why is it slow?" | One line under the chip on Cooling, only under load. The GPU's reason comes from NVIDIA: heat or power limit. For the processor only "Quiet holds the processor at about 15 W", after three readings in a row |
| N3 | History of a day and 7 days | One line a minute in `history.csv`. The charts also show watts and fan speed |
| N4 | Processor boost for each mode, and "Always off on battery" | Off in Quiet and Power saving from the start. In the Windows power plan; uninstalling puts it back |
| N6 | Full fans when very hot | From 95 °C for 5 s, until below 80 °C for a minute. On for everyone, with a switch |
| N7 | Calm fans | No code of its own: boost is off in Quiet. The comparison is still to be made |
| N8 | Full speed for a minute | On Cooling and in the tray panel, with the seconds left |
| N9 | Time left | On the Battery page and in the battery's panel on Home; also in the tray panel when the level is pointed at. Counts to the charging limit while charging |
| N10 | Battery health over months | One line a day in `battery.csv`, shown as a line once there are two days |
| N11 | Programs on the NVIDIA GPU | Named by NVIDIA, on the Battery page. A button moves one to the Intel graphics from its next start on, and another gives the choice back to Windows |
| N12 | Charge to 100% once | The limit comes back by itself after the charger is unplugged |

## 2. Measured first
| Test | Result |
|---|---|
| Boost off and on | Works without admin rights and is read back. The Windows power mode stays as it is |
| Full load, 35 s each | Quiet: about 15 W and 1.35 GHz after 20 s. Performance: 31 to 33 W and 2.96 GHz, no clear limit |
| Windows counter for the limit | 90% at all times, so it is not used |
| Programs on the GPU | Two processes of Brave, at 2.5 W with nothing to do |
| Windows choice of the graphics chip | Set, read back and removed for a test program, without admin rights |
| GPU speed limit (N5) | `nvidia-smi` accepts and removes it. The GPU had little to do, so nothing is proven yet |
| Built-in light effects | Only Random works; wave, cycle, dance, tempo and flash do nothing (watched by the owner) |
| Fast colours | 6.3 ms each; 45 a second cost 23% of one processor thread and looked smooth; sensor reads still took 43 to 51 ms |
| Is the light on (N30) | The saved value stays 1 with the light off, so it is not used |

Also built on 2 January: light effects and named colours (N13 to N17), and readings over games (N26, a plain Windows layered window
drawn only when a number changes, without hooks).

Own shortcuts (N19, and N22 in a small form), the tray menu (N24) and the temperature in the tray icon (N25) came the same day.
Shortcuts use `RegisterHotKey`, no key hook. "Open" takes only full paths and web addresses, "type" one line of 200 characters, and
both are switched off after an import. Left out of N22: changing single keys, and recorded macros.

New version notice (N23), problem report (N28), links to Windows and Acer (N29, N31) and the winget files (P2). Every address is in
`os/links.rs`. Windows has no address for its colour profile page, so that button opens the display page.

Rules are one list now (N18, N20), and a profile can hold more (N21, without the GPU limit). A rule for a program, time, screen or
heat puts back what was there before, part by part, and leaves alone what was changed by hand meanwhile (`layers.rs`). Programs are
looked up every 4 s, only if such a rule exists. Old rules and backups are turned into the list.

## 3. How it is kept safe
- Full speed never changes the saved fan mode. It ends with any fan mode, curve or profile with a fan mode that the user chooses, and at exit. A rule does not end it.
- After a crash the next start puts the fans back.
- Without temperatures the fans stay on full. Nothing starts while the old app runs, or on another laptop.
- What a power plan had is saved before the first change. If it cannot be saved, nothing is changed.
- "Once to 100%" saves the limit first, so it also comes back after a crash or a restart.

## 4. Checks
- 184 backend tests (84 before) and 33 interface tests (24 before); formatting, lint and types clean.
- New and changed pages looked at with sample data, in dark and light between them, in two window sizes, and as another laptop.
- Still to be tried with 0.4.0 installed: the lists of phases 7 and 8 in [phases.md](../product/phases.md).

## 5. Good to know
- No new package; one more part of the `windows` package.
- The tray panel is 52 px taller.
- Moving a program to Intel is a Windows setting: it stays when this app is removed. "Let Windows decide" also removes an earlier "High performance" for it.
- 0.3.0 can read the new settings file; it leaves out what it does not know.
- In the tray the temperatures are now read every 5 s for everyone, because of the 95 °C rule. Without it, or the 90 °C warning, it was every 10 s.
