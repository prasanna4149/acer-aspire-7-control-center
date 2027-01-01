# Phase 5: Fan curve and profiles (1 January 2027)

**Goal:** an own fan curve that cannot overheat the laptop, and sets of choices that switch with the charger.

## 1. Fan curve editor (Cooling page)
- A chart from 40 to 100 °C and 0 to 100%. Each fan has two points that move; the first (45 °C, 28%) and the last
  (100 °C, 100%) are fixed.
- Three ways to edit: drag, arrow keys (Shift for steps of 5), or numbers. All stop at the same limits, and the red
  area shows what is not allowed. Rings show where both fans are now.
- Nothing is sent before **Apply**, which also turns Custom on. **Undo** goes back to the saved curve, **Reset** puts in
  the laptop's own.

## 2. Safety limits
| Limit | Value |
|---|---|
| Temperature from point to point | at least 5 °C higher |
| Speed from point to point | at least 1% higher |
| From 80 °C up | never slower than the laptop's own curve: 66% at 80 °C to 100% at 100 °C, also between two points |
| First and last point | fixed, and not part of the saved data |

- The backend has one way to make a curve that can be sent, and it checks all of this. Editor, profiles, rules and
  imported files go through it.
- The curve table is read before each write, and nothing is sent to a table the app does not know. It is read again
  afterwards: if the laptop did not keep the curve, the fans go to Automatic and the app says so.
- While Custom is on, the 90 °C warning works even if it is off in Settings.

## 3. Sent again when the laptop forgets it
The laptop goes back to its own curve by itself. The app now sends power mode, curve and fan mode in this order at start,
after waking, after a charger change and **after every power mode change**, also with Fn+3.

## 4. Profiles (Modes page)
- Up to 10 named profiles. Each holds power mode, fan mode with its curve, keyboard light and refresh rate. Something
  that was never chosen is left alone.
- Apply, save the current settings into it, rename, delete. The tray panel has a list too.
- "In use" is worked out by comparing, so it is right after a change by hand.
- A profile with Power saving shows the same warning as the mode itself.

## 5. Rules (Modes page, "Switch by itself")
- One profile each for plugged in, on battery, and battery below 10 to 50%.
- A rule acts once when the source changes, after it stayed the same for 3 s. What is changed by hand stays until then.
  Low battery acts once, until the charger is back.
- Windows asks for permission when a rule switches the NVIDIA GPU. Keys keep working meanwhile. Without permission the
  power mode stays and everything else is still set.
- A popup names the profile. Nothing runs while the old app runs.

## 6. Fixed on the way
- After a change of power mode, Custom fans were not sent again, although the old app does that.
- A light change in the tray panel was not shown in an open main window.

## 7. What the app now sends
| Action | How |
|---|---|
| Fan curve | `SetDCHU_Data(14)`, 256 bytes, the first 32 as the old app sends them; the answer is 20 |
| Profiles and rules | only the writes that already existed |

A unit test compares our bytes with a write of the old app recorded in the Windows log.

## 8. Tried on the laptop (1 January 2027)
| What | Result |
|---|---|
| Built-in curve in Quiet, Entertainment, Performance | the same in all three. Power saving not read |
| The laptop's own curve sent back | accepted, reads back equal |
| Stronger curve (70% at 50 °C, 90% at 80 °C) | kept; both fans sped up |
| Automatic while the stronger curve was stored | fans went back to about the built-in speeds within 16 s |
| Mode change between Entertainment and Performance | the curve stayed; with Custom on it was still there after the app sent it again |
| A curve of 59% at 75 °C and 60% at 80 °C, which was allowed at first, with processor and NVIDIA GPU loaded | GPU 88 °C and CPU 87 °C within 3 minutes, too close to 90 °C. **So the limit was raised from 60% to 66%** |
| Two profiles applied in turn | power mode, fan mode, curve, light and refresh rate all changed |
| Charger rule, at a start with "on battery" as the last known source | applied its profile by itself |

Restored afterwards: the laptop's own curve, Automatic, Performance.

## 9. Checked without the laptop
43 backend tests and 12 UI tests. On sample data, 32 checks in the release build: drag, arrow keys, numbers, Undo,
Apply, an unsafe curve refused, profiles (save, same name, apply, save into, rename, delete, ten at most), rules with a short
loss of power, battery, low battery and charger, the tray panel, backups with a good and an unsafe curve, and a small
window in both themes.

## 10. Measured on the release build
| What | Measured | Budget |
|---|---|---|
| Tray with Custom fans on, private working set | 5.8 MB | 40 MB |
| Tray with Custom fans on, CPU (all threads, 30 s) | 0.087% | 0.5% |
| Installer | 2.34 MiB | 15 MB |

## 11. Decisions
- **Only the two movable points are saved.** The fixed ones are added when the bytes are made, so no file, profile or
  rule can change them.
- **When hot, the laptop's own curve is the lower limit.** The first limit, 60% at 80 °C, was a guess from the plan. The heat
  test showed it was too weak.
- **The old app's "reset" command (`121` sub 34) is not used.** What it does is only a guess. Reset writes the known curve.
- **Trust the read-back, not the answer.** Command 14 answers 20 instead of its own number.
- **Rules have a thread of their own.** A Windows permission question can stay open for a minute, and keys must not wait.
- **A change by hand wins** until the power source changes. Editing a rule does not switch anything.
- **While a rule's profile sets the refresh rate, "Follow the charger" keeps out of it.**
- **No new packages.** The chart is plain SVG.

## 12. Fixed after the review of all phases
| Phase | What was wrong | Now |
|---|---|---|
| 1 | After the window was minimised, the temperature chart drew a straight line over the time without readings | a gap of more than 10 s stays a gap |
| 1 | CPU and GPU on the dials were hard to read in the light theme | darker, above 4.5:1 |
| 2 | Power saving chosen before the first reading arrived skipped the warning | it asks unless the laptop is known not to have the switch |
| 2 | A switch of the GPU that took over a minute was reported with an old reason; two at once could overlap | says that it takes longer; the old reason is removed first; one at a time |
| 2 | A theme chosen while the settings were still loading was put back | the new choice stays |
| 2 | A settings file that could not be read was lost at the next change | kept as `config.broken.json` |
| 2 | Nothing showed that a change was on its way | the pointer shows it |
| 3 | Breathing looked "off" before it was ever chosen | Off and On, with none marked until chosen |
| 3 | Light changes could mix with those of a profile or of waking up | sent under the same lock |
| 4 | Airplane mode could turn on a radio remembered from an earlier time | the list is emptied when it goes off |
| 4 | Two popups at the same moment could leave one on the screen | made one after the other |
| 4 | "Follow the charger" on the Modes page kept its old position after an import | all settings come from one reader, which also saves two requests per change |
| 4 | "Restore settings after sleep" did not say that it covers the charger too | it does |
| 5 | A rule that became due while the old app ran was lost | it waits until the old app is closed |
| 5 | When the curve failed after a mode change, another warning could hide that the fans went to Automatic | every failure is reported, the fans first in a profile |
| 5 | Turning on "Follow the charger" changed the refresh rate although a rule sets it | the rule wins there too |
| 5 | The profile list in the tray panel kept a choice that was cancelled | goes back to the one in use |
| 5 | Screen readers were told every point goes from 0 to 100% | the range that is allowed |
| 1 | In the search window, screen readers did not hear the marked line, and the arrow keys could move it out of sight | both work |
| 2 | The warning before Power saving was not read out with its title; "Turn NVIDIA on" was only 28 px high | read out; 32 px |
| 4 | A backup with a charge limit that starts above its stop was accepted | refused |
| 4 | A file too big to be a backup was refused only after the question | refused at once |
| 4 | A switch without a reading sounded "off" to screen readers; the mode popup was pale in the light theme | says "No data"; uses the theme's own colour |
| 4 | A popup within a minute of the last one kept the old theme after a switch | follows at once |
| 2 | Without a choice the app started dark, whatever Windows uses | follows the Windows theme, as the owner asked; a saved choice stays |
| 5 | A profile with own colours but without their values left the colour editor on older ones | the editor shows the colours sent |

Checked with 44 backend and 13 UI tests and on sample data in the release build. Not tried on the laptop: the GPU switch
taking over a minute, and airplane mode after this change. The Windows theme as default and the popup following a theme
switch passed the type check and unit tests only; they were not tried in the running app.

## Facts corrected or learned
- Command 14 answers 20 when it worked.
- The third fan, which this laptop does not have, gets `00 03 00 05` and a last slope of 40. The notes said zero.
- Quiet, Entertainment and Performance have the same built-in curve, and changing between the last two keeps a written one.
- Byte 14 of the curve table reads 2 or 8; its meaning is unknown.
- While the window is minimised the shown readings pause. The 90 °C warning has its own reading every 5 s.

## Not yet checked
- A long load with the new limit. From 80 °C up it is the same as the laptop's own curve, so it cools no worse there.
- Curve and Custom after sleep and after a restart (ticked in the phase list at the owner's request).
- Rules with the plug really pulled, low battery, the Windows permission question and answering "No".
- The 90 °C warning on the laptop with Custom on.

## Where the code is
| File | What |
|---|---|
| `src-tauri/src/curve.rs` | limits, bytes, reading back |
| `src-tauri/src/profiles.rs`, `rules.rs` | profiles and the choice of a rule; the thread that applies it |
| `src-tauri/src/ipc.rs` | `send_fans`, `apply` |
| `src/routes/cooling/CurveEditor.svelte`, `src/lib/curve.ts` | the editor and the same limits for its points |
| `src/routes/modes/Profiles.svelte`, `src/lib/profiles.ts` | the two cards and "In use" |

## Not in this phase
Switching profile when a program starts, global shortcuts, and the external mouse and keyboard (phase 6).
