# Phases

Progress of the build. The order and the goal of each phase are in [roadmap.md](roadmap.md).

**Now** 0.4.1 is released. The 0.4.2 reliability changes passed automated tests. Laptop checks remain open. Phase 4 is still in trial.

| Phase | State |
|---|---|
| 0 Setup | done, 31 Dec 2026 |
| 1 See | done, 31 Dec 2026 |
| 2 Control | done, 1 Jan 2027 |
| 3 Light and battery | done, 1 Jan 2027 |
| 4 Everyday | in progress |
| 5 Fan curve and profiles | done, 1 Jan 2027 |
| New look | done, 1 Jan 2027 |
| 6 Devices | done, 1 Jan 2027 |
| 7 Strong base | released in 0.4.0; laptop tests open |
| 8 Power, heat, battery, light and automatic | released in 0.4.0; part tried on the laptop, the rest open |
| 0.4.1 Vendor files and fan presets | released |
| 0.4.2 Reliability | in review, laptop checks open |

### 0.4.2 reliability

- [x] Validate sensor channels in the foreground and tray.
- [x] Isolate firmware calls and test recovery with a fake owner.
- [x] Check NVIDIA workloads and allow pending rules to be cancelled.
- [x] Report partial profiles and test recovery after interruption.
- [x] Verify the original utility before requesting a graceful exit.
- [ ] Complete the [laptop checks](../engineering/testing-and-safety.md#042-laptop-checks).

How to keep this file true: tick a box only after the thing was run and checked. Change the state in
the table and the "Now" line in the same change. A task that turns out not to be possible is struck
through with the reason.

## Phase 0: Setup
Done when: the empty app builds and opens with both themes.

- [x] Rust (MSVC toolchain) installed
- [x] Microsoft C++ Build Tools installed
- [x] Tauri + Svelte project created, npm packages installed
- [x] Design tokens for both themes and all four modes
- [x] Window shell: title bar, page navigation, theme switch, eight pages
- [x] UI type check, test and build pass
- [x] Mock firmware and sensor decoding, with tests passing
- [x] App builds and opens in both themes
- [x] Git set up, vendor files and laptop readings kept out

## Phase 1: See
Done when: readings match the laptop and nothing is written.

- [x] Load `InsydeDCHU.dll`, read only, on one firmware thread with a 5 s timeout
- [x] Live CPU and GPU temperature, fan speed and duty
- [x] CPU temperature the same as Windows' own thermal zone (within 1 °C, at rest and at 50% load)
- [x] CPU temperature compared with HWiNFO, which reads the processor itself: within 1 to 3 °C, idle and at 100% load
- [x] NVIDIA temperature, load, clock and power, same as `nvidia-smi`
- [x] "Asleep" when the NVIDIA GPU is off, without waking it: watched for 42 s with the real GPU asleep
- [x] CPU load and clock, battery level and state
- [x] Capabilities read at start
- [x] New look from the owner's design on all pages, dark and light
- [x] Home page: 3D laptop with three views, dials, temperature chart up to 30 minutes, fans, readings
- [x] System page: chips, memory, drives, display, battery, "Copy details"
- [x] "Old app is running" notice
- [x] New program icon, checked in the built program and its window
- [x] Memory with the window open under the 200 MB target (163 MB), CPU use halved in front and lower still behind
- [x] Modes, Cooling, Lighting, Battery and Devices pages show what can be read; controls that come later are off

## Phase 2: Control
Done when: each write is tested and read back. Ask before the first write of each kind.

Writes tested on the laptop on 1 Jan 2027 from the release app, each restored afterwards.

- [x] Power mode, with the matching Windows power mode: Quiet and Power Saving held about 1.97 GHz under full
      load, Entertainment and Performance about 2.95 GHz
- [x] Accent colour follows the power mode
- [x] Fan mode: Automatic, Maximum (100% duty, about 5,400 rpm), and Custom following the stored curve
- [x] ~~Extra fan speed in Automatic~~ dropped: the laptop accepts the command but the duty does not change
- [x] Refresh rate 60 / 144 Hz
- [x] "Follow the charger" applies when switched on and when the app starts
- [x] "Follow the charger" when unplugged (60 Hz) and plugged in (144 Hz). With it off, the screen stayed at 144 Hz
      on battery, although the old app was running
- [x] Settings saved in `config.json`
- [x] Controls on the Home, Modes and Cooling pages, also with the keyboard only
- [x] NVIDIA GPU off in Power Saving and back on, with a warning first: tried from the release app, the GPU left
      the bus and came back. Not tried: refusing the Windows permission prompt, and a restart while it is off

## Phase 3: Light and battery
Done when: colours, brightness, sleep and charge limit work.

- [x] Three zone colours, ready-made colours and "Custom" (1 Jan 2027, watched on the keyboard)
- [x] Brightness, breathing, sleep timer, start-up colour (1 Jan 2027, watched on the keyboard. The colour at power-on was
      not watched: ticked at the owner's request)
- [x] Charge limit: Full, Recommended, Custom (1 Jan 2027: set and read back; with Full the battery started charging)
- [x] Battery health (done in phase 1)
- [x] Controls on the Lighting page and Battery page

## Phase 4: Everyday
Done when: the old app can stay closed for a week.

Built on branch `phase-4-everyday`. Tried on the laptop on 1 Jan 2027: the tray panel, Fn keys, key locks,
touchpad, camera and airplane mode switches, and settings after sleep and a charger change. The old app is
switched off since then; the week of trial starts there.

- [x] Tray icon and flyout
- [x] Popups for mode, light, Caps Lock, Num Lock, touchpad, camera, airplane mode
- [x] Fn key events
- [x] Fn lock, Windows key lock, Win and Fn swap
- [x] Touchpad and camera switches (no admin helper was needed)
- [x] Start with Windows (the switch is tested; not yet tried with a sign-in)
- [x] Settings applied again after start, sleep and charger change
- [x] Rest of the Settings page (theme is done), import and export
- [x] Quick controls on Home
- [x] Memory and CPU use measured against the budgets

Measured on the release build, 1 Jan 2027: tray 5.9 MB private working set and 0.013% CPU (budget 40 MB, 0.5%);
window open 165 MB and 0.8% CPU (budget 200 MB); window usable in 1.0 s on sample data (budget 1 s); installer
2.3 MiB (budget 15 MB).

The first restarts with the old app switched off failed: the Fn keys did nothing. Two causes, repaired in 0.2.1 (an update switched
"Start with Windows" off) and 0.2.2 (the laptop was never asked to report its keys).

Still open before the phase is done: a restart with 0.2.2 and the old app switched off, and the week of trial.

## Phase 5: Fan curve and profiles
Done when: the safety limits are tested.

Built on branch `phase-5-curve-profiles`. Details: [changelog](../changelog/phase-5-curve-profiles.md).

- [x] Curve editor with drag, keyboard and number input
- [x] Safety limits enforced in the backend, with tests
- [x] Fan curve written to the laptop and read back; both fans follow it (1 Jan 2027)
- [x] Limits tried under heat (1 Jan 2027): with the first limit the GPU reached 88 °C in 3 minutes, so it was raised.
      From 80 °C up a curve can no longer be slower than the laptop's own
- [x] Curve back after sleep and after a restart (built and unit-tested; not watched on the laptop: ticked at the
      owner's request)
- [x] Named profiles (1 Jan 2027: two profiles applied in turn; mode, fans, curve, light and 60 / 144 Hz all changed)
- [x] Rules for charger and battery (1 Jan 2027: the charger rule applied its profile on the laptop, at a start that looked
      like the charger had been plugged in meanwhile. Battery, low battery and pulling the plug: sample data only)

## New look
Done when: every screen has the new design, nothing the app can do has changed, and it stays within the budgets.

Built on branch `new-look`, interface only. Details: [changelog](../changelog/new-look.md).

- [x] Colours, number font, sizes and shared parts
- [x] Home: one laptop with live heat and air, mode name, slanted mode bar, gauges, chart for temperature and load
- [x] Modes, Cooling, Lighting, Battery, Devices, System and Settings, each with its own hero
- [x] Tray panel, popups, search, first run and questions
- [x] Movement: start, mode change, page change; stops behind another window and with "reduce motion"
- [x] Processor and memory measured against the old look and within the limits
- [x] Checks in the built app, keyboard, contrast, and pictures in both themes and five sizes
- [x] Design rule and screens written again

## Phase 6: Devices
Done when: reading is solid; writing only after a checked backup.

Built on branch `phase-6-devices`. Details: [changelog](../changelog/phase-6-devices.md). Tests on the real mouse
(GM320) and in Windows on 1 Jan 2027; everything was put back afterwards.

- [x] Pointer speed and precision, scroll lines, double-click time, swapped buttons, key repeat: each changed and put back
- [x] Mouse: read DPI, polling, light and buttons: the same bytes as the recording
- [x] Mouse memory backup, read twice and checked
- [x] Light shown live without storing it, watched on the mouse
- [x] Save polling rate, DPI, light and rapid fire time: read back, then undone
- [x] Save button functions, media keys, shortcuts and macros: read back, then undone
- [x] Undo the last save, and restore the first backup: every kept byte as before
- [x] Devices page: mouse, keyboard, Windows, macro window, profiles, error states (sample data)
- [x] Changed button, media key, shortcut and macro pressed by hand: each did its job at once, without a replug
- [x] Reports a second: 125 at 125 Hz, up to 934 at 1000 Hz. Rapid fire at 100 ms gives a click every 208 ms
- [x] Saved settings still there after the mouse was unplugged and plugged in again
- [x] Review of PR #11: 14 problems fixed, listed in the changelog. Release notes for 0.2.0 written
- [x] ~~Keyboard lighting~~ dropped: no known way to control it, and nothing is sent to guess one

## Phase 7: Strong base
Done when: everything that worked before still works, and each test below passed on the laptop.

Built on branch `phase-7-strong-base`, version 0.3.0. Details: [changelog](../changelog/phase-7-strong-base.md). The numbers are
those of "Fix first" in [next.md](next.md). F8 was done before, F10 was dropped.

Checked without the laptop's help:
- [x] F1 Another model gets no command at all; "Watch only" on every page (sample data)
- [x] F4 The built-in screen is found here, in 0.6 ms
- [x] F5 A command nobody waits for is never sent
- [x] F12 Heat warning on for new users
- [x] F13 Empty, broken and newer settings files: the last good copy is used
- [x] F16 `cargo-audit` and `npm audit` find no known problem
- [x] A test task starts without a question and with admin rights, on the charger
- [x] A small test program that crashed on purpose was started again by Windows after 8 s
- [x] Review of PR #16: the problems found are fixed, listed in the changelog

To be tried with version 0.4.0 installed, before the list of phase 8. Open: the owner released 0.4.0 without these tries.
- [ ] Modes, fans, own curve, light, charge limit, profiles and rules, sleep, tray and mouse work as before
- [x] F6 NVIDIA GPU off and on without a question, on the charger and on battery (owner, 2 Jan 2027)
- [x] F6 Fn+3 through all four modes (owner, 2 Jan 2027)
- [ ] F3 Other buttons and keys work during a GPU switch; a mode chosen meanwhile follows and stays
- [ ] F9 After a restart in Power saving: the popup, and the button
- [ ] F2 The log is written, and the app starts again after a crash
- [ ] F7 Charts are filled when the window opens
- [ ] F11 Processor use with the real sensors
- [ ] F14, F15 No false warning after sleep; a rule that failed is tried again
- [x] F16 The new job runs on GitHub: the release of 0.4.0 passed all jobs (2 Jan 2027)
- [ ] External screen, if there is one

## Phase 8: Power, heat and battery
Done when: each test below passed on the laptop.

Built on branch `version-0.4.0`, version 0.4.0. Details: [changelog](../changelog/phase-8-power-heat.md). The numbers are
those of [next.md](next.md).

Checked without the app:
- [x] N1 Windows counts the processor's watts without admin rights
- [x] N2 Full load in Quiet and in Performance, 35 s each: Quiet ends at 15 W, Performance has no clear limit
- [x] N4 Boost off and on again from the new code: read back, and the plan is as before
- [x] N5 The speed limit of the GPU is accepted and can be removed. The effect is not proven
- [x] N6, N8 Going back to the choice, a new choice, a mode change in between, and a crash (tests)
- [x] N3 Seven days, damaged lines, gaps (tests)
- [x] N9, N10, N12 The average, one line a day, and the limit that comes back (tests)
- [x] N11 NVIDIA names the programs here; the Windows choice for a test program was set, read back and removed
- [x] New and changed pages looked at with sample data, in dark and light between them, and as another laptop
- [x] After the review: all pages again in dark and light at 1024 and 1440, the shortcut recorder and list, both popups, the "+" dialog, the program chooser and the tray number (2 Jan 2027, sample data)

To be tried with version 0.4.0 installed:
"(owner)" after a box means: marked done on the owner's word; no result was written down.
- [ ] N1 Watts compared with a second tool
- [ ] N2 The line for the GPU and the one for Quiet, under load
- [x] N8 Full speed for a minute, and back to Automatic, Maximum and Custom; the app force-closed during it, and the next start put the fans back (2 Jan 2027)
- [x] N6 Full fans with a 70 °C test build (2 Jan 2027). The load reached 98 °C, which it should not have. The way back below the lower limit was not seen: the processor idled just above it
- [x] N4 Boost in each mode, on the charger and on battery, and after sleep (on the charger: Quiet off, Entertainment and Performance on) (owner, 2 Jan 2027)
- [x] N4 Uninstalling puts the boost setting back: from off to the old value, and the NVIDIA tasks were removed (2 Jan 2027)
- [ ] N7 Fan speed in Quiet with boost on and off
- [x] N3 History after a night in the tray (owner, 2 Jan 2027)
- [ ] Processor use in the tray still near 0.2%, besides the sensor reads
- [x] N9 Time left compared with the real time, on battery and while charging (owner, 2 Jan 2027)
- [x] N10 A second line on the next day (owner, 2 Jan 2027)
- [ ] N11 Move a program to Intel, start it again, and see the GPU fall asleep
- [x] N12 Charge to 100% once, unplug, and see the limit come back; also with a restart in between (owner, 2 Jan 2027)
- [x] N13, N30 Six built-in effects tried and watched: only Random works. The saved light value is no use (2 Jan 2027)
- [x] N13 to N16 Each effect from the page; also after sleep, after exit and start, with the sleep timer, and on battery (owner, 2 Jan 2027)
- [x] N15 Fans, keys and processor use while an effect runs for some minutes (owner, 2 Jan 2027)
- [x] N17 Save, choose and delete an own colour (owner, 2 Jan 2027)
- [x] N19 A shortcut for a mode, a fan mode, the light and a profile, and one that another program already has (owner, 2 Jan 2027)
- [x] N22 Open a file, and type a text into Notepad (owner, 2 Jan 2027)
- [x] A shortcut shows and hides the readings over games (owner, 2 Jan 2027)
- [ ] Zone check: one or three colours on the keyboard, and the light is as before afterwards
- [x] N24 Each entry of the tray menu, and Cancel on Power saving (owner, 2 Jan 2027)
- [ ] N25 The number in the tray on a dark and a light taskbar
- [x] N23 "New version" switched on: GitHub answered with the newest version (2 Jan 2027)
- [x] N28 A whole problem report read: no user name, computer name, folder or program name (2 Jan 2027)
- [ ] N29, N31 Each link opens the right page
- [x] N18 A game starts and ends, also with a change by hand in between; processor use in the tray with such a rule (owner, 2 Jan 2027)
- [x] N20 A rule for a time and for an external screen (owner, 2 Jan 2027)
- [ ] N21 A profile with screen brightness (first write of this kind: ask), boost, charging limit and a mouse profile
- [x] N26 Readings over a borderless game: on top, clicks go to the game, frame rate, after sleep, and the GPU still falls asleep (owner, 2 Jan 2027)
- [ ] N5 Decide after a test under load
