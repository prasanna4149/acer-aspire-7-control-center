# Plan: better cooling

Written on 2 January 2027, after the owner said the fans do not cool enough. **Nothing here is changed or tested yet.**

## What we know

| Fact | Where from |
|---|---|
| The temperatures shown are right, within 1 to 3 °C | compared with HWiNFO, [sensors and fans](../hardware/sensors-and-fans.md) |
| The fans stayed at their slowest (about 2,100 rpm) with the processor at 63 to 70 °C for about 6 minutes | saved history of 2 January; the fan mode at that moment is not recorded |
| The laptop's own curve has the processor fan at only 50% at 60 °C and 66% at 80 °C | read from the laptop |
| With both fans at full, a heavy load still took the processor to 98 °C | [phases](phases.md), N6 |
| Custom mode follows a written curve | tested on 1 January |

So there are two problems. The fans speed up late, which a better curve can fix. Under heavy load the processor makes
more heat than the fans remove, which no curve can fix: then the processor must use less power.

## Steps

### Measured on 2 January 2027
Heavy processor load (no GPU load) in Performance, fans on Automatic, charger in. The owner stopped it after
220 seconds of load, so Custom, Maximum and boost off were not measured.

| After the load starts | Processor | Processor fan | Power | Clock |
|---|---|---|---|---|
| 10 s | 94 °C | 78% | 60 W | 4.3 GHz |
| 20 s | 98 °C | 100% | 60 W | 4.3 GHz |
| 220 s | 98 °C | 100% (5,500 rpm) | 53 W | 4.0 GHz |

So under heavy load the Automatic mode already runs the fans at full within 20 seconds, and the processor still sits
at its heat limit. **No fan curve can fix this**: less processor power can (boost off, or step 5). A better curve can
only help in light and medium use, which is still to be measured.

### Boost off, the same day
The same load for 3 minutes, boost off, fans on Automatic.

| After 3 minutes | Processor | Processor fan | Power | Clock |
|---|---|---|---|---|
| boost on | 98 °C | 100% | 53 W | 4.0 GHz |
| boost off | 61 °C | 54% | 19 W | 2.2 GHz |

**Boost off solves the heat.** The price is speed: the clock under full load is a little over half. The temperature
still rose slowly at the end (59 °C at 1 minute, 61 °C at 3). It is a switch on the Modes page already, so step 5 is
not needed unless something between the two is wanted.

To run it again: charger in, app closed, in `src-tauri`, copy `../vendor/InsydeDCHU.dll` next to the test program, then
`cargo test --release cooling_measurement -- --ignored --nocapture` (`CC_LOAD_S=180` for a short run).

- [ ] **1. Measure.** The same heavy load for 10 minutes each in Automatic, Custom (curve below) and Maximum, in
  Performance mode. Record temperatures, fan speed, processor watts and clock. Also once at rest and in light use.
- [x] **2. Measure with processor boost off**, which the app can already switch. Note how much speed is lost.
- [ ] **3. Choose curves** from the numbers, and the noise the owner accepts. Still open: light and medium use was not
  measured.
- [x] **4. Put them in the app** as ready choices: Quiet, Balanced, Cool (on the Cooling page). They were chosen inside
  the safety limits, **not from measurements**, and not yet tried on the laptop.
- [ ] **5. Only if still too hot:** lower the processor's power when it passes a set temperature.

Curve to start from, inside the app's safety limits:

| Fan | at 45 °C | at 55 °C | at 75 °C | at 100 °C |
|---|---|---|---|---|
| Processor | 28% | 55% | 90% | 100% |
| Graphics | 28% | 60% | 90% | 100% |

Check the laptop itself too: blocked air vents, dust in the fans and old thermal paste raise temperatures, and no
software changes that.
