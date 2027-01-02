# 0.4.2 reliability changes

[Release notes](../releases/0.4.2.md) · [Engineering roadmap](../../Acer-Aspire-7-Control-Center-Roadmap.md) · [Validation checklist](../engineering/testing-and-safety.md#042-laptop-checks)

## R1. Temperature readings

Foreground and tray polling use the [same validity rules](../hardware/sensors-and-fans.md#r1-validation-policy). The CPU and GPU are checked separately. A valid hot channel still counts. Missing data cannot confirm cooling. Zero fan speed alone can be valid. History, lighting, overlays and fan protection use the validated readings.

## R2. Firmware recovery

A child process owns the vendor DLL. The parent limits response time and expires old work. A replacement waits for the previous owner to exit. Recovery reads back supported settings before allowing more writes. A timeout never triggers a replay of the uncertain command.

## R3. NVIDIA workloads

Manual requests show fresh workload information. A rule waits before changing any part of its profile if GPU use is busy or unknown. Cancellation, a changed rule or changed inputs invalidate pending work. A new workload can still start after the final check.

## R4. Profile recovery

Preflight checks run before changes. A later failure stops remaining steps except necessary cooling after a power change. Restoration is limited to brightness, refresh rate and charging limits when current values still match the attempt. The latest report survives a restart. Dismissing it removes the local record. Restarting never restores a retry command.

## R5. Original utility

The app checks the running process against the CLEVO Store family, Store origin and registered executable path before requesting a graceful exit. A same-name executable alone cannot authorize shutdown. The existing startup block for AddFn.exe is unchanged.

## Verification and rollback

The Windows test run passed 248 Rust unit tests, one helper integration test and 39 frontend tests. The 18 ignored tests stayed disabled. Package identity was checked read-only. Live device behavior and installer upgrades remain open.

Before downgrading, review partial changes in Modes and disable **Old Control Center off**. Older builds can close a process based on its name alone. Exit the app and wait for its helpers to stop. Restoring the previous software does not reverse device changes.
