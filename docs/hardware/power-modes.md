# Power modes

Command `121` sub 25: 0 = Quiet, 1 = Power Saving, 2 = Performance, 3 = Entertainment [log].

The old app also sends extra flags on sub 25 in some cases (`0x40`, `0x80`) [code], and sets the Windows
power mode and panel refresh rate alongside it [log].

## Mode key (Fn+3), logged test

Event `Arg001^89`. The order seen: Entertainment → Power Saving → Quiet → Performance. The app keeps the order itself: on each event it reads the current mode, picks the next and sends `121` sub 25.

| Change to | Sent | Also done by the old app |
|---|---|---|
| Power Saving | 25 = 1 | turns NVIDIA power off (`SetNVDIAPower=False`, `NVPCF OFF`, command 4 sub 34 offset 0) and ignores the mode key for about 12 s |
| Quiet | 25 = 0 | turns it back on (`SetNVDIAPower=True`, `NVPCF ON`, sub 34 offset 1) |
| Performance | 25 = 2 | nothing extra |

The old app also applies its screen refresh rate setting after each mode change.

## NVIDIA GPU in Power Saving

The old app asks first: "Applications using the Nvidia GPU will be shut down in Power Saving Mode."
Capability byte 19 bit 6 ("NVIDIA power off") is set here. How the GPU is turned off has not been traced.
