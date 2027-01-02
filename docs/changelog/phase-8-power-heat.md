# Phase 8: Power, heat and battery

2 January 2027, version 0.4.0. N1 to N12 of [next.md](../product/next.md), apart from N5, which waits for a test under load.
Version 0.3.0 was not released, so 0.4.0 also brings everything of [phase 7](phase-7-strong-base.md).

Review fixes: settings from a newer format now use the last good copy and keep the
unreadable file aside. A profile without a fan or power mode no longer resends the fan mode. Both
have automated tests; neither has been tried on the laptop. A pending light effect now checks that
the light is still on before painting. A rule skips its mouse change if the previous mouse settings
cannot be read, so it does not make a change it cannot put back.
An unselected fan mode is also left alone when a profile's GPU switch is refused.
Damaged settings copies now get distinct names instead of overwriting an earlier damaged file.
Settings exports also choose a new filename instead of replacing an older backup; this has an automated test.
Effects stop sending colours when the idle or light-sleep deadline is reached, including effects
that follow a reading. This has an automated test and still needs the laptop sleep-timer test.
Mouse undo and restore now keep unknown bits as they are and refuse blocks outside the known memory;
this has been checked with the mock mouse, not the real one.
Unreadable mouse backup or undo files are left untouched and block another save; this also has a mock test.
The problem report filters current colour names, shortcut text and targets, and rule program names.
It uses fixed summaries for recent log events, so old free text is not copied. The owner still needs
to read the whole report before sharing it.
A crash writes only the source file name and line to the app log, without its message or folders.
The Windows graphics choice now stops if its existing value cannot be read, and handles values
longer than the old fixed buffer. This was checked without changing a Windows graphics setting.
It also keeps unrelated fields whose names begin with `GpuPreference`.
Old rule rows with unknown fields are now rejected instead of silently becoming an empty list;
the old four-field format still has a conversion test.
Imported rules with number zero are rejected because that number is reserved by the program chooser.
When upgrading old settings, the last charger or battery source is kept so a change while the app
was closed is detected. This has an automated conversion and rule-watcher test.
The NVIDIA task check now requires one action with the exact executable and arguments, and no
working directory. The check has unit tests; the installed tasks still need a laptop test.
The installer helper checks both task names before changing either and leaves foreign tasks alone.
GPU switch helpers also use a shared lock, and a second helper refuses instead of waiting to run later.
After an error, mode changes and GPU polling wait until that lock is free. The lock-state logic is
unit-tested; the Windows lock and GPU switch still need a laptop test.
Startup and wake restores now wait for an in-progress GPU switch without blocking the keys thread;
they also refuse firmware restoration when a helper from an earlier app process holds the shared lock.
Both paths have mock tests; the actual Windows lock still needs a laptop test.
Sample mouse runs use a new temporary folder each time instead of deleting the shared sample folder.
Backend tests also create their own temporary folders before removing them.
Settings and history saves now leave existing temporary drafts alone; a test covers draft preservation.
Import now changes the in-memory settings only after the new settings have been saved; a test covers
a failed save.
The winget preparation script now refuses an existing version output folder; it has only been syntax-checked.
Rule recovery records a pending turn before sending it, so a crash between two temporary rules does
not mistake the second rule's settings for a manual change. This has an automated test.
If the pending state cannot be saved, a rule does not change settings and retries after a pause.
Charging to 100% once now requires the old limit to be saved before changing it. An uncertain write
keeps that recovery state, and a restart does not disable a limit already restored. These have mock
tests, including a failed read during recovery; the real charging path still needs a laptop test.
Charging reads, saves and writes now share the same lock.
If Windows accepts a shortcut's key-down but not its matching key-up, the app now tries the release
again and reports failure if Windows refuses it. This has a unit test; typing still needs a laptop test.
If the shortcut thread cannot answer, the app no longer reports its keys as available; concurrent
shortcut-list updates are also kept in order. Recording waits for the shortcuts to pause and stops
if that cannot be confirmed. These have automated tests; recording still needs a laptop test.
The one-minute fan boost now needs a saved recovery state; the emergency heat response still runs
if settings cannot be saved. An unfinished fan command keeps its recovery state. These have mock tests.
An unknown NVIDIA reading is no longer displayed as proof that the GPU is on; this has a UI test.
Screen capture and overlay drawing now refuse failed graphics allocations, and the music effect
balances its audio initialization. These still need the planned laptop checks.
A rule that ends while the external mouse is away now keeps its old mouse settings as still to be put
back, also across a restart of the app, and does it when the mouse returns. A setting changed in the
mouse meanwhile stays. This was tested with the mock mouse only.
Allowing the old app again now takes back only the right to run from what Everyone is denied on its
starter, not every deny entry. This was tested on a file of the test's own, not on the old app.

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

After the review two things of part C were added. A shortcut can show or hide the readings over games. "Check the zones" on the
Lighting page shows three colours and asks how many are seen; with "One" the page hides Tricolour, Wave and the two extra colour
pickers, and moving effects send the average of their three zones. The check was used with sample data only.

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

## Tried on the laptop with 0.4.0 installed (2 January 2027)
- Installed over 0.2.2: settings were kept, and a "plugged in" rule was in the new list.
- Boost on the charger: off in Quiet, on in Entertainment and Performance.
- Full speed from Automatic, Maximum and Custom came back each time. After a forced close during it, the next start restored Automatic.
- A test build with a 70 °C limit put both fans to full. The load took the processor to 98 °C. The way back was not seen.
- Each software effect ran without an error; the colours on the keyboard were not watched. Wave cost 10% of one processor thread.
- The new-version check got an answer from GitHub, and a whole problem report held no private names.

- Uninstalled once: boost was back to its old value, the tasks were gone, and the settings stayed. The released installer then went on.

Not tried: the rest of part A in [next.md](../product/next.md). The owner released 0.4.0 anyway.

## 5. Good to know
- No new package; one more part of the `windows` package.
- The tray panel is 52 px taller.
- Moving a program to Intel is a Windows setting: it stays when this app is removed. "Let Windows decide" also removes an earlier "High performance" for it.
- 0.3.0 can read the new settings file; it leaves out what it does not know.
- In the tray the temperatures are now read every 5 s for everyone, because of the 95 °C rule. Without it, or the 90 °C warning, it was every 10 s.
