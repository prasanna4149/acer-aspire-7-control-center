# Sensors and fans

## Sensors: `GetDCHU_Data_Buffer(12)` [code]

| Item | Fan 1 (CPU) | Fan 2 (GPU) | Fan 3 |
|---|---|---|---|
| Fan speed raw (big-endian) | bytes 2-3 | 4-5 | 6-7 |
| Fan duty (0-255) | 16 | 19 | 22 |
| Temperature (°C) | 18 | 21 | 24 |

- RPM = `2156220 / raw`, and 0 when raw is 0.
- The old app adjusts the CPU temperature for certain CPU model names. This laptop needs no adjustment: byte 18 is
  within 1 to 3 °C of the processor's own sensor in HWiNFO 8.70, idle and at 100% load, and within 1 °C of the
  Windows thermal zone `\_TZ.TZ0`. [tested 31 Dec 2026]
- At 100% load the processor stayed at 15 W and 58 °C in the power mode that was active then, so do not use a rising
  temperature as a sign that reading works. Which mode it was is not known. [tested]
- One read takes 50 to 100 ms and keeps a processor core busy, so read once a second at most. [tested]
- This laptop reports 2 fans. [log]
- The GPU temperature here is about 3 °C above NVIDIA's own (54 against 51 °C at the same moment). The app
  shows this one, because the fans follow it. [tested]

### R1 validation policy

The recorded mock block gives 55 °C and 46 °C. The accepted interval of 1–125 °C
is a software plausibility check, still to be verified on hardware. Zero and
out-of-range bytes are unavailable independently. A sleeping or disabled GPU
can retain an old temperature, so its byte is ignored. An unknown GPU state
does not establish sleep. CPU temperature is always required.

An empty reply, including a header without usable temperatures or any speed
or duty data, provides no RPM evidence. Otherwise a zero tachometer count
remains a valid stop. Unchanged readings alone do not indicate stale data.

Either valid hot chip can trigger protection. Ending rescue or a heat rule
requires complete readings. Five consecutive incomplete reads after settling
trigger the warning and an Automatic request for Custom. If rejected, Custom
remains eligible every 15 additional misses. Full speed takes precedence.
The watched UI expires samples after five seconds. History uses collection
time, including when a window opens from the tray.

## Fan curve

### Read: `GetDCHU_Data_Buffer(13)` [log]
Byte 12 = fan count (2). Byte 14 reads 2 or 8; its meaning is unknown.

| Fan | T1, D1 | T2, D2 | T3, D3 | T4, D4 |
|---|---|---|---|---|
| CPU | 16, 17 | 18, 19 | 20, 21 | 22, 23 |
| GPU | 24, 25 | 26, 27 | 28, 29 | 30, 31 |

T is °C, D is duty 0-255. Values on this laptop:
CPU 45/28%, 60/50%, 80/66%, 100/100%. GPU 45/28%, 60/58%, 80/66%, 99/100%. The laptop's own D2 is `7f` (CPU) and
`93` (GPU); after the old app wrote the same curve it reads `80` and `94`. Bytes 32-37 belong to a third fan.

### Write: `SetDCHU_Data(14, buf256)` [log, formula matches the logged bytes]
Only points 2 and 3 can be edited. **The answer is 20 when it worked**, not 14 like other commands. [log]

| Bytes | Content |
|---|---|
| 2-5 | CPU: T2, D2, T3, D3 |
| 6-9 | GPU: T2, D2, T3, D3 |
| 14-19 | CPU: slopes 1-2, 2-3, 3-4 (16-bit big-endian) |
| 20-25 | GPU slopes |
| 10-13 | Fan 3, which this laptop does not have: `00 03 00 05` |
| 26-31 | Fan 3 slopes: `00 00 00 00 00 28` |

`slope = round((D%next - D%) / (Tnext - T) * 2.55 * 16)`, with D in percent and T4 = 100 for both fans.
The old app sent these 32 bytes for the laptop's own curve; the rest of the block was zero:
`00 00 3c 80 50 a8 3c 94 50 a8 00 03 00 05 00 3c 00 21 00 45 00 52 00 10 00 45 00 00 00 00 00 28`. [log]

Written from the new app on 1 Jan 2027 [tested]: the answer is 20 and the curve reads back at once. Quiet, Entertainment
and Performance have the same built-in curve. A change between Entertainment and Performance did not reset a written
curve within 5 s. After a restart, and after sleep in the log, the laptop's own curve is back. The app sends the curve
again after each of these anyway.
Both fans follow the curve between the points (CPU 71 °C gave 55%, GPU 59 °C gave 42%, as calculated). The CPU fan takes
up to half a minute to get there, the GPU fan is faster. Automatic with a stronger curve stored went back to about the
built-in speed (GPU 58% at 59 °C) within 16 s; this was watched once, for 20 s.

**Safety:** a bad curve can overheat the laptop. The app's limits are in
[testing-and-safety.md](../engineering/testing-and-safety.md).

## Fan mode: command `121` sub 1

0 = Automatic, 1 = Maximum, 6 = Custom [log]. The old app offers only these three on this laptop (screenshot).
All three were written from the new app on 1 Jan 2027 [tested]: Maximum gave 100% duty and about 5,400 rpm,
Automatic came back within 20 s, and Custom followed the stored CPU curve (44% at 56 °C).

Sub 14 is the extra duty offset in Automatic in the old code, sent as `round(255 × percent)`. Here it is
accepted but changes nothing: duty stayed at 28% with 40% and 100%, at rest and at full load, also after sending
Automatic again (1 Jan 2027, old app running). The new app does not offer it.
