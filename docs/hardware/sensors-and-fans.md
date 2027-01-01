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

## Fan curve

### Read: `GetDCHU_Data_Buffer(13)` [log]
Byte 12 = fan count (2), byte 14 = type (2).

| Fan | T1, D1 | T2, D2 | T3, D3 | T4, D4 |
|---|---|---|---|---|
| CPU | 16, 17 | 18, 19 | 20, 21 | 22, 23 |
| GPU | 24, 25 | 26, 27 | 28, 29 | 30, 31 |

T is °C, D is duty 0-255. Values on this laptop:
CPU 45/28%, 60/50%, 80/66%, 100/100%. GPU 45/28%, 60/58%, 80/66%, ~100/100%.

### Write: `SetDCHU_Data(14, buf256)` [log, formula matches the logged bytes]
Only points 2 and 3 can be edited.

| Bytes | Content |
|---|---|
| 2-5 | CPU: T2, D2, T3, D3 |
| 6-9 | GPU: T2, D2, T3, D3 |
| 14-19 | CPU: slopes 1-2, 2-3, 3-4 (16-bit big-endian) |
| 20-25 | GPU slopes |
| 26-31 | Fan 3 slopes (zero here) |

`slope = round((D%next - D%) / (Tnext - T) * 2.55 * 16)`, with D in percent.
Keep T1 < T2 < T3 < T4 and D rising. The old app forces each point at least 1 above the previous.

**Safety:** a bad curve can overheat the laptop. Clamp input, keep the 100 °C = 100% end point,
and offer "back to Automatic".

## Fan mode: command `121` sub 1

0 = Automatic, 1 = Maximum, 6 = Custom [log]. The old app offers only these three on this laptop (screenshot).
All three were written from the new app on 1 Jan 2027 [tested]: Maximum gave 100% duty and about 5,400 rpm,
Automatic came back within 20 s, and Custom followed the stored CPU curve (44% at 56 °C).

Sub 14 is the extra duty offset in Automatic in the old code, sent as `round(255 × percent)`. Here it is
accepted but changes nothing: duty stayed at 28% with 40% and 100%, at rest and at full load, also after sending
Automatic again (1 Jan 2027, old app running). The new app does not offer it.
