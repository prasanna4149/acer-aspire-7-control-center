# What a control center can read and change on this laptop

**[tested]** = read successfully on this laptop. **[seen]** = the old app did it here (its log).
**[standard]** = ordinary Windows or vendor API, not tried. **[no]** = no known way.

## Firmware, through `../../vendor/InsydeDCHU.dll`
The reads were tested on 31 Dec 2026 **without admin rights** (output in `../data/laptop/dchu-live-reads.txt`).

| What | Call | Status |
|---|---|---|
| CPU and GPU temperature, fan RPM, fan duty | buffer 12 | [tested] 55 °C / 2095 RPM / 28% and 46 °C / 2055 RPM / 28% |
| Fan curve | buffer 13 | [tested] matches the saved curve |
| Battery charge limit (now on: 70-80%) | command 4, function 30; set with command 4 function 31 or 121 sub 40 | [tested] read, writing not tested |
| Supported features | command 4, function 8 | [tested] same bytes as in the log |
| Fan mode, fan curve, power mode | commands 121 and 14 | [seen], writing not tested |
| Keyboard colour, brightness, effects, sleep timer | commands 103 and 121 | [seen], writing not tested |

Byte layouts are in [the hardware docs](../hardware/README.md). Whether writes need admin is not known yet.

## NVIDIA RTX 4050 (NVML library or `nvidia-smi`)
| What | Status |
|---|---|
| Temperature, power draw, clocks, load, memory, P-state | [tested] through `nvidia-smi` |
| Power limit: default 60 W, current and maximum 75 W, minimum 5 W | [tested] read. Changing it is usually blocked on laptops |
| GPU target temperature 82 °C | [tested] read |
| GPU fan speed | [no] through NVIDIA, use buffer 12 |

Reading the GPU often can keep it awake and cost battery. Poll slowly on battery.

## Windows
| What | How | Status |
|---|---|---|
| Screen brightness (0-100) | WMI `WmiMonitorBrightnessMethods` | [tested] read, set is [standard] |
| Refresh rate 60 / 144 Hz | `ChangeDisplaySettingsEx` | [tested] both listed |
| Power mode (efficiency / balanced / performance) | power mode overlay API | [standard] |
| Processor limits, max boost, turbo on/off | `powercfg` processor settings | [standard], current values in `../data/laptop/power.txt` |
| CPU load and clock, RAM, disk, network use | performance counters | [standard] |
| Battery percent, voltage, charge and discharge rate | WMI `root\wmi Battery*` | [standard] |
| Volume, microphone mute | Core Audio | [standard] |
| Wi-Fi, Bluetooth, airplane mode | Windows Radios API | [standard] |
| Touchpad, camera on/off | enable or disable the device (needs admin) | [standard] |
| Windows key lock | low-level keyboard hook | [standard] |
| Screen off | `SC_MONITORPOWER` | [standard] |

## Colour profile (Windows only, no firmware)

Use `mscms.dll`: `InstallColorProfileW`, `ColorProfileAddDisplayAssociation`, `ColorProfileSetDisplayDefaultAssociation`, `ColorProfileRemoveDisplayAssociation` (restore), `ColorProfileGetDisplayDefault`. The old app imports these. A calibrated profile for this panel has to come from somewhere else (for example your own colorimeter).

## Battery health
Designed for 52,514 mWh. It held 36,313 mWh on 31 December 2026 and 34,835 mWh on 1 January 2027: **about 66% of original** (cycle count reports 0,
so the firmware does not track it).

## CPU power
Windows reports the power of the whole processor without a driver or admin rights: counter
`\Energy Meter(RAPL_Package0_PKG)\Power`, in milliwatts. About 9 W with light use, 16 to 22 W under load. [tested]

## Not available, or not known
| What | Why |
|---|---|
| Temperature of each CPU core | Needs a kernel driver |
| CPU overclocking or undervolting | Locked chip |
| GPU switching (MUX) | None found; the screen is wired to the Intel GPU |
| Fn key events without the old service | Not worked out |

## Raw data in `../data/laptop/`
`system`, `devices`, `drivers`, `display`, `power`, `battery`, `nvidia`, `vendor-software`,
`wmi-root-wmi-classes`, `dchu-live-reads`, and `old-app-command-trace` (every hardware command and
key code the old app logged since August).

## Drivers
`../../vendor/drivers/` holds copies of the two installed vendor driver packages (`AcpiBridge`,
`AcpiBridge1`). Keep them: uninstalling the old software may remove the drivers the new app needs.
The `InsydeDCHU.dll` inside those packages is a different build; use `../../vendor/InsydeDCHU.dll`.
