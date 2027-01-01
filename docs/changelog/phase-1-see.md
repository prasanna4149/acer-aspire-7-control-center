# Phase 1: See (31 December 2026)

**Goal:** show everything the laptop can tell, and **write nothing**.

## 1. Reading the firmware
- Loads `InsydeDCHU.dll` from next to the program, by full path.
- **One thread** owns the DLL and answers one request at a time, with a **5 second time limit**.
- Commands are enums, so no other number can reach the firmware:
  `GetDCHU_Data_Buffer(12)` (sensors) and `SetDCHU_DataEx(4, [8 or 30])` (capabilities, charge limit).
- Decoding is done in pure functions with unit tests on recorded readings.
- `CC_MOCK=1` replays recorded readings, so the app runs and is tested without touching the laptop.

## 2. Reading Windows (no admin rights)
| Reading | Source |
|---|---|
| CPU load and clock | Performance counters |
| Memory used, slots and sticks | Windows and the firmware memory table |
| Battery level, voltage, power, design and full capacity | The battery driver |
| Drive temperature, wear and health | NVMe health log |
| Display size and refresh rate | Display settings |
| Graphics chips, driver versions, power state | Device manager |
| NVIDIA temperature, load, clock, power, memory | NVML |

**Letting the NVIDIA GPU sleep:** its power state is checked first, which does not wake it. While it sleeps the
driver is not asked at all. After 5 idle readings the app rests for 30 s.

## 3. Screens
- **Home:** 3D laptop that can be turned, with Laptop, Exploded and Thermal views and clickable parts;
  CPU and GPU dials; temperature chart of 1, 5, 15 or 30 minutes; fan speed and duty; memory, GPU and battery power.
- **System:** processor, graphics, memory, drives, display, battery, and "Copy details".
- **Modes, Cooling, Lighting, Battery, Devices:** what can be read; controls that come later are switched off.
- **Settings:** dark, light, or follow Windows.
- **Everywhere:** custom title bar, side bar, control search (Ctrl + K), notices for "Old app is running" and
  "Sample readings".

## 4. Keeping it light
- The web view runs without a GPU process (`--disable-gpu`).
- Only the fans are redrawn for each animation step, with one clock of 15 steps a second.
- Sensors are read every second in front, every third second behind other windows, and not when minimized.

## 5. Verified on the laptop
| Check | Result |
|---|---|
| CPU temperature against Windows' thermal zone | within 1 °C, at rest and at 50% load |
| CPU temperature against HWiNFO 8.70 | within 1 to 3 °C, idle and at 100% load |
| NVIDIA readings against `nvidia-smi` | match |
| "Asleep" without waking the GPU | watched for 42 s with the real GPU asleep |
| Memory with the window open | 163 MB (target under 200 MB) |
| CPU, Home in front | 26 to 30% of one thread |
| CPU, window behind others | 3 to 4% of one thread |
| Installer size | 2.15 MiB |

Checks: `npm run check` with no errors or warnings, 7 UI tests, `cargo fmt` and `clippy` clean,
10 backend tests.

## Known gaps at the end of phase 1
- Nothing can be changed from the app.
- The laptop reports neither its power mode nor its keyboard colour, so neither is shown.
- The installer was built but not test-installed.
