# Laptop specifications (read from the machine, 31 Dec 2026)

| Item | Value |
|---|---|
| Model | Acer Aspire A715-79G |
| BIOS | 1.14RA1 |
| OS | Windows 11 Home Single Language, build 26300 |
| CPU | Intel Core 5 210H, 8 cores (4 fast, 4 efficient), 12 threads, 2.2 GHz base |
| GPUs | NVIDIA GeForce RTX 4050 Laptop (driver 32.0.15.7693), Intel Graphics (32.0.101.7092) |
| Display | Panel CMN1521, 1920x1080, 60-144 Hz, driven by the Intel GPU |
| RAM | 8 GB SK Hynix + 16 GB, both 3200 MT/s |
| Storage | Samsung MZVL2512 512 GB SSD, BIWIN AP823 512 GB SSD |
| Battery | Full charge capacity 36,313 mWh |
| Built-in keyboard | PS/2, 3-zone RGB (type 6) |
| Touchpad | FTCS1000, I2C HID, VID 2808 PID 0101 |
| Firmware devices | `ACPI\CLV0001` (Insyde), `ACPI\CLV0002` (Clevo) |

## RAM
2 slots, both used, up to 64 GB. DDR4, 3200 MT/s, 1.2 V.

| Slot | Size | Maker, part number |
|---|---|---|
| ChannelA DIMM0 (controller 0) | 8 GB | SK Hynix HMAA1GS6CJR6N-XN |
| ChannelA DIMM0 (controller 1) | 16 GB | 0x0CAB B44ASAG53222B-HC05 |

## SSDs (both NVMe, reporting Healthy)
| Drive | Firmware |
|---|---|
| Samsung MZVL2512HCJQ, 477 GB | GXA7402Q |
| BIWIN AP823, 477 GB | K.3.6.01 |

Read from the NVMe health log on 31 Dec 2026. It needs no admin rights (`IOCTL_STORAGE_QUERY_PROPERTY`,
property 50, log page 2):

| Drive | Temperature | Wear | Written | Power-on hours |
|---|---|---|---|---|
| Samsung | 48 °C | 10% | 48.5 TB | 3979 |
| BIWIN | 42 °C | 2% | 5.2 TB | 98 |

`Get-StorageReliabilityCounter` needs admin and wrongly reports 0 wear and no hours, so do not use it.

The SD card is not NVMe and has no such log. The app lists NVMe drives only.

## Battery (Li-ion)
Design 52,514 mWh, full charge 36,313 mWh (about 69%), 15.8 V, cycle count reports 0.
Readable without admin from `root\wmi`: `BatteryStatus` (voltage, charge and discharge rate,
remaining capacity, charging state), `BatteryFullChargedCapacity`, `BatteryCycleCount`.
`BatteryStaticData` fails here. The app asks the battery driver directly
(`IOCTL_BATTERY_QUERY_INFORMATION`), which gives design and full capacity without admin.

Raw output: `../data/laptop/ram-ssd-battery.txt`.

Fans, sensors, power modes and keyboard lighting: see [the hardware docs](../hardware/README.md).
