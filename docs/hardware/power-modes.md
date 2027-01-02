# Power modes

Command `121` sub 25: 0 = Quiet, 1 = Power Saving, 2 = Performance, 3 = Entertainment [log].

The old app also sends extra flags on sub 25 in some cases (`0x40`, `0x80`) [code], and re-applies its panel
refresh rate setting [log]. It did **not** change the Windows power mode when going through all four modes on
1 Jan 2027 [tested].

## Mode key (Fn+3), logged test

Event `Arg001^89`. The order seen: Entertainment → Power Saving → Quiet → Performance. The app keeps the order itself: on each event it reads the current mode, picks the next and sends `121` sub 25. Order in the new app: Quiet, Power saving, Entertainment, Performance. Power saving is skipped if the NVIDIA GPU cannot be switched without a question.

| Change to | Sent | Also done by the old app |
|---|---|---|
| Power Saving | 25 = 1 | turns NVIDIA power off (`SetNVDIAPower=False`, `NVPCF OFF`, command 4 sub 34 offset 0) and ignores the mode key for about 12 s |
| Quiet | 25 = 0 | turns it back on (`SetNVDIAPower=True`, `NVPCF ON`, sub 34 offset 1) |
| Performance | 25 = 2 | nothing extra |

The old app also applies its screen refresh rate setting after each mode change.

## What the new app does
Sends sub 25 without extra flags, then sets the Windows power mode: Quiet and Power Saving = best power
efficiency, Entertainment = balanced, Performance = best performance. This pairing is our own choice; the old
app leaves the Windows power mode alone. The old app also sends command 4 functions 25 and 1 (raw EC) around a mode
change, seen once on 1 Jan 2027; the new app sends neither, and they are not needed
for the effect below.

Measured on 1 Jan 2027, on the charger, all threads busy, about 35 s per mode [tested]:

| Mode | CPU clock after it settles |
|---|---|
| Quiet, Power Saving | about 1.97 GHz (this is the 15 W limit seen before) |
| Entertainment, Performance | about 2.95 GHz, the highest seen |

A change takes 10 to 20 s to show. Going back to Quiet lowers the clock again.

Measured again on 2 Jan 2027 with the watts Windows counts (`\Energy Meter(RAPL_Package0_PKG)\Power`), on the charger, all threads busy,
35 s per mode, boost on [tested]:

| Mode | First 15 s | After 20 s |
|---|---|---|
| Quiet | 27 to 30 W, 2.7 to 2.87 GHz, 64 to 67 °C | **about 15 W**, 1.35 GHz, 58 °C |
| Performance | 31 to 33 W, 2.96 GHz | the same, up to 73 °C; no limit seen |

- The load Windows reports falls to about 61% in Quiet although every thread is busy, because it also counts the low clock.
- The Windows counter "% Performance Limit" says 90% with flags 2 in both modes and at rest. It is of no use here.
- Power Saving was not measured with watts, so the app names a limit only in Quiet.

## Processor boost
Windows setting `PERFBOOSTMODE` in the power plan: 2 ("Aggressive") on the charger and on battery here. The three Windows power modes do
not set it, so a value in the plan works in all of them [tested]. A normal user may change it. The app turns it off in Quiet and Power
Saving unless the user chooses otherwise; this is our own choice, and the old app does not touch it.

## NVIDIA GPU in Power Saving

The old app asks first: "Applications using the Nvidia GPU will be shut down in Power Saving Mode."
Capability byte 19 bit 6 ("NVIDIA power off") is set here.

Watched on 1 Jan 2027 while the owner pressed Fn+3 [tested]:

| Step | Off | On |
|---|---|---|
| 1 | log `SetNVDIAPower=False` (no device change seen) | log `SetNVDIAPower=True` |
| 2 | `ACPI\NVDA0820` (NVIDIA Platform Controllers) disabled | command 4 function 34, value 1 |
| 3 | command 4 function 34, value 0 | `ACPI\NVDA0820` enabled |
| Result | the GPU, its HD audio and its audio controller leave the PCI bus (not disabled: gone) | all come back within about 5 s |

The GPU display device itself is not disabled. What `SetNVDIAPower` does is not known.

Since version 0.3.0 a Windows task does this without asking for permission each time.

The new app does steps 2 and 3 only, in that order, and it works: off took about 5 s, on about 6 s
(1 Jan 2027, old app running) [tested]. Step 1 is not needed for that. The disable is not kept after a restart;
whether the firmware keeps its value after a restart is not tested.
