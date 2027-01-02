# Acer Aspire 7 Control Center — Engineering review and implementation roadmap

[Repository](https://github.com/prasanna4149/acer-aspire-7-control-center) · [Reviewed snapshot](https://github.com/prasanna4149/acer-aspire-7-control-center/tree/2a59a32e2f5480351b862fd231e02ae4f8109061) · Windows · Acer Aspire A715-79G

**Status for 0.4.2** R1 through R5 have passed automated checks. [Laptop checks](docs/engineering/testing-and-safety.md#042-laptop-checks) remain open. The findings below describe the reviewed snapshot.

**Original priority.** Make temperature readings trustworthy before using them for more automation. Then address firmware recovery, GPU switching and partial profile changes. The strongest new product feature is a session report that explains performance drops using measured data.

This is a static source review and proposed backlog. The original review did not run tests or exercise physical hardware. Recheck each finding against the current checkout. Unchecked tasks are proposals. Hardware support, estimates and symptom frequency remain unverified.

## Starter prompt for Claude Code or Codex

> Read this roadmap, repository instructions and the current source. Record the checkout SHA and inspect the diff from the reviewed snapshot for the affected files. Implement R1 first as a focused change. Trace both foreground and tray paths. Write regression tests before changing behavior. Use mocks for hardware failures. Preserve existing model restrictions, thermal protections and sleep recovery. If R1 is already covered, show the tests and identify the next open task. Run applicable checks and report changed files, results, skipped checks, remaining hardware validation and rollback steps. Leave unrelated work untouched. Do not publish a release or run real hardware write tests as part of this task.

## 1. Existing implementation to preserve

| Area | Existing code and behavior |
| --- | --- |
| Desktop | Tauri, Rust, Svelte and TypeScript. Main window, tray, flyout, shortcuts, notifications, overlay and interactive hardware models |
| Firmware | InsydeDCHU DLL, ACPI driver packaging, serialized firmware access, mock backend and model-gated firmware writes |
| Power | Quiet, Entertainment, Performance and Power Saving, CPU boost settings, NVIDIA switching, per-app GPU preference and refresh-rate control |
| Cooling | Automatic, maximum and custom curves, curve validation and readback, timed full speed, heat warnings and optional heat rescue |
| Battery | Charging thresholds, one-time full charge, health history and runtime estimates |
| Profiles | Saved settings, ordered rules for charger, battery, low charge, program, time, external display and sustained heat |
| Devices | Laptop keyboard lighting and effects. GM320 DPI, polling, macros, buttons, profiles and RGB. MK1200 Mini information and Windows key repeat |
| Monitoring | CPU and GPU telemetry, temperature, power, fan speeds, 30 minutes of memory history and seven days of minute summaries |
| Maintenance | Settings import/export, crash recovery, local problem report, optional release checks and installer workflow |

The installer includes vendor components. Validate clean installation and upgrade behavior before promising independence from the original software. External keyboard lighting control needs separate protocol evidence.

## 2. Reliability backlog

P0 means potential loss of work, loss of hardware visibility or an unintended system change. P1 means reliability and maintainability work needed before expanding automation. Source links refer to the reviewed snapshot.

### R1 · P0 · Validate sensor readings before using them

[Decoder](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/firmware/decode.rs#L23-L40) · [Polling](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/live.rs#L169-L242) · [Missing readings](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/heat.rs#L16-L28)

A successful DLL response currently produces a reading even when the payload is empty. The missing-temperature check uses the presence of that reading. An all-zero response can therefore appear cool and reset the failure counter.

- [x] Separate transport success from sensor validity. Represent unavailable, stale and valid measurements explicitly.
- [x] Document per-channel rules using known device behavior and fixtures. Distinguish a sleeping GPU from an unreadable CPU. Zero fan RPM alone can be legitimate.
- [x] Use one validation path for the main window, tray, overlay, history, heat rules and lighting. Preserve valid hot readings when another channel is unavailable.
- [x] Keep the existing startup and wake grace period. After repeated missing required readings, use the existing automatic-fan fallback for custom curves. Report a failed fallback accurately.
- [x] Never count missing readings as evidence that the machine cooled down. Avoid recording fabricated zeroes or repeating old values as fresh samples.

| Regression fixture | Expected result |
| --- | --- |
| Valid CPU, sleeping GPU | CPU remains visible and participates in heat protection. GPU shows unavailable |
| Successful all-zero blocks after settling | Missing-read counter advances. A custom curve triggers fallback at the existing threshold |
| Valid hot CPU and invalid GPU | Hot reading reaches rescue logic when enabled |
| Failed read during wake grace | No premature missing-temperature warning |
| Rescue active, then invalid data | Missing data alone cannot establish cooling |
| Automatic fallback rejected | UI reports the failure and recovery remains eligible for retry |
| Valid data returns | Freshness recovers and the consecutive-failure counter resets |

**Done when** the tests exercise watched and tray behavior and the UI, charts and protection logic agree on which values are usable.

#### R1 implementation record · 2 January 2027

The checkout matched `2a59a32e2f5480351b862fd231e02ae4f8109061` with no tracked differences. Both poll paths previously treated successful empty blocks as valid, and sleeping GPU data could reach heat protection. See the [sensor policy](docs/hardware/sensors-and-fans.md#r1-validation-policy).

- Rust changes under `src-tauri/src` cover `firmware/{decode,mock}.rs`, `live.rs`, `heat.rs`, `history.rs`, `effects.rs`, `ipc.rs`, `ipc/automatic.rs`, `when.rs`, `overlay.rs` and `tray.rs`.
- Frontend changes cover `src/lib/{ipc,strings}.ts`, `src/lib/stores/{history,history.test,live.svelte}.ts`, `src/routes/cooling/CurveEditor.svelte` and `src/routes/home/{LaptopModel,PartPanel}.svelte`.
- Passed npm ci with audit and funding output disabled, Svelte checks, 38 frontend tests, production build, Rust formatting, locked Clippy with warnings denied, 223 Rust tests and Git whitespace checks. Mock fixtures simulate both polling cadences, rejection and retry, and supported and unsupported models.
- Skipped 18 ignored tests, interactive desktop runs, missing-driver and upgrade scenarios, physical writes and release operations. Verify the temperature bounds, sleeping GPU behavior, AC/battery, resume, tray and clean exit on the target A715-79G separately.
- No storage migration or new data sharing. Old history is preserved as recorded. Deploy Rust and UI together because temperature fields are nullable. To roll back, rebuild both from the SHA above in a separate checkout. Keep existing settings and history. Check the saved fan choice after a fallback.

### R2 · P0 · Recover from stalled firmware calls

[Queue](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/firmware/queue.rs#L80-L160) · [DLL adapter](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/firmware/real.rs#L50-L106)

At the reviewed snapshot the caller had a five-second timeout, but the only worker could remain inside the DLL and initialization ran just once.

- [x] Add bounded retry for startup failure, queue health, last successful read time and a disconnected state.
- [x] Preserve the distinction between a dropped queued request and an in-flight request with an unknown outcome.
- [x] Prototype a supervised, single-owner firmware helper with a narrow typed command interface. Keep model checks inside the hardware boundary. Prevent overlapping writers.
- [x] On failure, suspend writes, reconnect with backoff and reconcile readable state. Never blindly replay uncertain writes. If exclusive ownership cannot be established, stay degraded and guide recovery.

**Done when** delayed calls, hangs, load failures and a late reply cannot freeze the UI, duplicate a write or produce a false success. Demonstrate recovery with a fake worker before testing a real DLL.

### R3 · P0 · Protect active GPU workloads

[Switch path](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/ipc.rs#L428-L468) · [GPU processes](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/gpu.rs#L99-L115)

- [x] Centralize checks for manual actions, shortcuts, Fn keys, profiles and automatic rules. When the GPU is awake, refresh workload information before disabling it.
- [x] Defer unattended GPU-off actions if busy or unknown. Show the reason, allow cancellation and re-evaluate whether the rule still applies before retrying.
- [x] For manual switching, show affected applications and obtain explicit confirmation when work may be lost.
- [x] Replace the fixed 1.5-second wait with bounded acknowledgement that monitoring has released the driver. Preserve existing switch locks.

**Done when** busy, idle, unknown, cancelled, permission-denied and expired-rule cases pass. A cancelled request cannot execute later. Monitoring resumes after failure.

#### R2 and R3 implementation record · 2 January 2027

Base checkout `2a59a32e2f5480351b862fd231e02ae4f8109061` with the local R1 changes preserved. The checkboxes record software implementation and automated coverage. Physical validation remains open.

**R2.** The desktop uses an unelevated child with inherited pipes. It rechecks the model and accepts typed requests only. The child has a four-second response deadline inside the five-second caller timeout. The queue retries startup twice, then reconnects with increasing delays capped at 30 seconds. Old queued requests expire. The previous child must exit before replacement, and Windows mutexes protect ownership and serialize DLL calls with the GPU helper. If ownership or readback fails, writes stay paused. Recovery checks capabilities and, on supported models, the fan table, charging limits and key locks. A matching readback describes observed state only. Modes without readback remain uncertain after a timeout.

**R3.** Desktop, tray, shortcuts and Fn actions use a native confirmation with fresh workload information. The driver must acknowledge release within five seconds. Rules defer the entire profile before making changes when GPU use is busy or unknown. The main window and flyout offer cancellation. Every 30 seconds the rules loop can retry if the winner, inputs, settings and pending ID still agree. Rules never prompt for elevation. Program names and PIDs in the warning stay local and are excluded from the retry log.

**Affected files.** Under `src-tauri/src`, R2 changes `firmware/{commands,mod,owner,queue,real}.rs` and `curve.rs`. R3 changes `gpu.rs`, `gpu_switch.rs`, `ipc.rs`, `quick.rs`, `rules.rs`, `when.rs` and `os/{ask,devices}.rs`. Both use `live.rs`, `main.rs` and `os/nvidia_power.rs`. The process test is `src-tauri/tests/firmware_owner.rs`. UI changes cover `src/lib/ipc.ts`, `src/lib/stores/controls.svelte.ts`, `src/lib/components/Notice.svelte`, `src/flyout/Flyout.svelte` and `src/routes/battery/GpuApps.svelte`.

**Evidence.** Passed Svelte checks, 38 frontend tests, the frontend build, Cargo formatting, locked Clippy with warnings denied, 237 Rust unit tests, one Rust integration test and Git whitespace checks. The compiled helper was also exercised directly with both mock models. Fixtures cover delayed replies, dropped and uncertain requests, failed initialization, exclusive replacement, readback, unknown and busy workloads, cancellation during inspection, expiry, driver release timeout and permission denial.

**Open validation.** The 18 ignored tests stayed disabled. No physical writes, real DLL fault injection, release packaging, upgrade or interactive Windows GPU switching were performed. Verify the installed helper, driver versions, AC and battery, sleep and wake, tray, UAC, an active workload and clean shutdown on the A715-79G. GPU activity can change between the final process check and Windows disabling the device.

**Rollback.** Exit Control Center and wait for helpers to close. Restore the pre-R2 source including R1 and rebuild the desktop and UI together. No migration is needed. Pending GPU requests are in memory only. The base SHA alone predates R1.

### R4 · P0 · Make partial profile application recoverable

[Profile application](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/ipc.rs#L652-L715) · [Rule restoration](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/rules.rs)

- [x] Preflight permissions, device availability, valid curves and display modes. Capture previous values where reliable.
- [x] Return a result for each component. Distinguish applied, verified, skipped, failed and unknown.
- [x] Restore reversible changes when safe. Preserve manual overrides, thermal rescue and pending charging-limit restoration. Offer retry for failed components.
- [x] Persist enough recovery information to handle interrupted application. Avoid claiming atomicity across Windows, firmware and USB devices.

**Done when** injected failure at each step produces an accurate summary and restart does not replay destructive changes or undo newer user choices.

#### R4 implementation record · 2 January 2027

Base checkout `2a59a32e2f5480351b862fd231e02ae4f8109061` with local R1 through R3 changes preserved. Previously, one combined error could hide partial changes and rule retries could resend successful components.

**Behavior.** Preflight checks model restrictions, GPU permission paths, firmware availability, curves, display modes, charging thresholds and mouse availability as applicable. The actual GPU permission and workload checks run before other changes. The Modes page reports each requested component as applied, verified, skipped, failed, unknown or restored. A failed preflight sends no changes. A later failure stops remaining work except for cooling needed after a power change.

**Recovery boundaries.** Brightness, refresh rate and charging limits can be restored when the observed value still matches this attempt. Other changes can remain applied. Never assume the GPU, power, keyboard, boost, fan or mouse settings reverted. Profile application preserves thermal rescue and a pending one-time full charge. Saved manual profiles can retry known failures during the same session if settings still agree. After failed preflight the entire profile can be retried because no changes were made. The only automatic profile retry is a still-valid GPU deferral before any profile settings were sent.

**Storage and restart.** The latest attempt is saved locally beside the settings in `config.profile.json` or `config-sample.profile.json`. It includes the profile name, component results, diagnostic text and relevant prior display and charging values. Dismiss the report in Modes to remove the record. Retry commands are never restored from disk. An interrupted attempt is flagged for review at startup. Existing settings and rule files need no migration.

**Files.** Backend changes are in `src-tauri/src/ipc/application.rs`, `ipc/automatic.rs`, `ipc.rs`, `config.rs`, `live.rs`, `main.rs`, `rules.rs`, `os/boost.rs` and `os/display.rs` under the same source root. Frontend changes cover `src/lib/ipc.ts`, `profiles.ts`, `profiles.test.ts`, `stores/{controls,settings}.svelte.ts`, `components/Notice.svelte` and `src/routes/modes/Profiles.svelte`.

**Verification.** Passed 243 Rust unit tests, one compiled helper integration test, 39 frontend tests, Svelte checks, production frontend build, Cargo formatting, locked Clippy with warnings denied and Git whitespace checks. The mock matrix injects rejection at each of nine steps. Additional fixtures cover journal failure, restart, prior values, newer choices, thermal rescue, pending charge restoration, disconnected mice and a fan retry without another power write. Repeat the focused suite with `cargo test --locked --bin control-center ipc::application` from `src-tauri`.

**Still unverified.** The 18 ignored tests were skipped. No real hardware writes, interactive desktop validation, forced physical power loss, installer upgrade or release tests were run. Verify UAC, NVIDIA workloads, AC and battery, sleep and resume, display changes and mouse removal on the A715-79G before release.

**Rollback.** Review any partial changes in Modes and record outstanding settings before closing the app. Rebuild both UI and backend from the pre-R4 source with R1 through R3 preserved. Earlier builds ignore the separate journal. Reverting software does not undo device changes. Next is R5, verifying the original utility before closing it.

### R5 · P0 · Verify the original utility before closing it

[Process matching](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/os/process.rs#L25-L43)

- [x] Replace filename-only termination with verification of the expected installation path and trusted identity. Verify the same process handle used for action.
- [x] Prefer graceful shutdown. If identity is uncertain, leave the process alone and explain the conflict.

**Done when** an unrelated executable with the same name, an inaccessible process and a process that exits during inspection are all handled safely.

**Implemented 2 Jan 2027.** Base `2a59a32e2f5480351b862fd231e02ae4f8109061` with R1 through R4 preserved. Updated `src-tauri/Cargo.toml`, `src-tauri/src/{os/process.rs,os/process/utility.rs,live.rs}`, `src/lib/{ipc.ts,strings.ts,components/Notice.svelte,components/Welcome.svelte}`, `src/flyout/Flyout.svelte`, architecture and hardware key documentation.

**Behavior and privacy.** The watcher requires CLEVO's package family, Store origin and exact manifest path under the registered installation. It holds the same process handle through the window owner and liveness checks. Only a recognized laptop with the setting enabled outside sample mode may request WM_CLOSE. Unverified matches are left alone with a warning. There is no forced termination. Paths and process IDs stay local to inspection and in-memory tracking. The UI receives a status and generic notice.

**Verification.** Read-only Windows queries confirmed the installed Store package and manifest. Five new tests cover mismatched identity and path, denied access, exit during inspection, repeated polls, PID reuse and graceful requests. Run `cargo test --locked --bin control-center os::process::utility` from `src-tauri`. Passed 248 Rust unit tests, one integration test, 39 frontend tests, formatting, locked Clippy with warnings denied, Svelte checks, production frontend build and Git whitespace checks.

**Still unverified.** Skipped 18 ignored tests. No live close requests or hardware writes. Check actual exit behavior, sign-in, unlock and upgrades on the laptop before release.

**Rollback.** Disable "Old Control Center off" before restoring pre-R5 sources because older code can terminate by filename. Rebuild both backend and UI. No configuration migration is needed.

## 3. Product roadmap

### Phase sequence

Effort ranges are preliminary estimates for one experienced full-time developer. Driver research, hardware availability and compatibility testing can materially extend them. Each phase has an independently demonstrable outcome.

| Phase | Scope | Estimate | Exit demonstration |
| --- | --- | --- | --- |
| 1 | R1–R5 reliability | 1–2 weeks | Inject failures and show safe recovery or an explicit degraded state |
| 2 | Telemetry and history | 1–2 weeks | Import existing history, restart and query a session without data loss |
| 3 | Gaming and performance analysis | 2–4 weeks | Reproduce a frame-time spike and inspect aligned measurements |
| 4 | Adaptive cooling | 2–4 weeks | Replay thermal traces and verify fallback on missing inputs |
| 5 | Advanced automation | 2–3 weeks | Preview and execute overlapping rules with predictable restoration |
| 6 | Battery and diagnostics | 2–3 weeks | Produce a local report with explicit unavailable measurements |
| 7 | Peripheral adapters | 3–5 weeks | Hot-plug known and unknown devices without unintended writes |
| 8 | Dashboard and usability | 1–2 weeks | Complete key workflows with keyboard navigation and clear recovery |

### Phase 3 · Telemetry foundation

- [ ] Extend [history](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/history.rs) with sessions, profile changes, power-source transitions, throttle reasons, sensor quality and recovery events.
- [ ] Evaluate SQLite for indexed session queries. If adopted, version the schema, make CSV import idempotent, preserve the source until verified and support bounded retention, export and deletion.
- [ ] Align samples with monotonic time within sessions and wall time for display. Mark gaps after sleep. Keep high-frequency frame data separate from minute aggregates.
- [ ] Benchmark CPU, memory, disk writes and GPU wakeups with the window open, minimized and in the tray. Keep detailed app activity local and opt-in.

### Phase 4 · Performance Doctor and profile benchmarks

- [ ] Capture FPS, frame times, 1% and 0.1% lows, stutters, VRAM budget, RAM pressure, per-core CPU load, power and available throttle reasons. Document the sampling method and minimum sample count.
- [ ] Add game detection, session start/stop, overlay layouts, monitor selection, post-game reports and profile comparisons.
- [ ] Correlate stutters with measured memory pressure, clock changes, power limits and thermal events. Show supporting timestamps, confidence and alternative explanations. Return insufficient evidence when appropriate.
- [ ] Compare matched workloads across profiles using median performance, frame-time consistency, peak temperature and performance per watt. Identify estimated values and missing power channels.
- [ ] Extend existing GPU preferences and boost controls with separate AC/battery CPU policies, frequency limits, process priority and affinity where supported. Gate CPU/GPU power limits on verified interfaces, bounds and restoration tests.

**Example output with synthetic data**

> A frame-time spike at 08:42 coincided with 96% RAM use and 98% VRAM budget use. No thermal throttle event was recorded. Memory pressure is a possible contributor. Repeat the same scene with lower textures and compare frame times.

### Phase 5 · Adaptive cooling

- [ ] Build read-only fan response charts before enabling control. Compare commanded duty with measured RPM, allowing spin-up time and legitimate fan-stop behavior.
- [ ] Detect sustained fan stalls and cooling degradation under comparable load. Account for missing ambient-temperature measurements.
- [ ] Add opt-in target-temperature control, workload-aware curves, hysteresis, ramp smoothing and quiet RPM targets. Keep firmware safety behavior and validated curve constraints authoritative.
- [ ] Add a cooling benchmark and thermal headroom estimate where reliable limits are known. Never present RPM as measured sound pressure.
- [ ] Test oscillation, sustained load, a sleeping GPU, lost sensors, mode changes, resume, shutdown and manual override. Never delay emergency cooling for smoothing.

### Phase 6 · Automation engine

[Current conditions](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src-tauri/src/when.rs) · [Existing rule UI](https://github.com/prasanna4149/acer-aspire-7-control-center/blob/2a59a32/src/routes/modes/Rules.svelte)

- [ ] Add AND, OR, NOT, cooldowns, delayed actions and compound profiles. Preserve current ordered first-match behavior for existing configurations.
- [ ] Add a rule simulator showing matching conditions, the winner, conflicts, pending actions and restoration. Include pause, temporary manual override and a local execution history.
- [ ] Evaluate USB, Bluetooth, Wi-Fi, lid, fullscreen, utilization, idle, headphones and monitor-layout triggers. Handle unknown inputs explicitly.
- [ ] Test overlapping rules, midnight boundaries, disconnected peripherals, process relaunches, rapid charger changes and a manual choice during a pending action.

| Scenario | Conditions | Actions |
| --- | --- | --- |
| Gaming | Selected game running AND AC connected AND battery above 30% | Performance profile, validated fan curve, highest supported display rate, mouse preset and FPS overlay |
| Night | After 23:00 and before the configured morning cutoff AND no game active | Quiet profile and reduced screen and keyboard brightness |
| Low battery | On battery AND charge below configured threshold | Apply battery settings and defer GPU-off while workloads remain active |

### Phase 7 · Battery and hardware health

- [ ] Extend health history with cycle counts where available, wear trend, discharge wattage, charge sessions, workload-based runtime prediction and idle/sleep drain analysis.
- [ ] Add scheduled charging and a ready-by target using observed charge rates. Preserve the user's limit through unplugging, missed schedules, crashes and restarts.
- [ ] Add application energy estimates and charger performance only where measurement quality supports them.
- [ ] Build a read-only diagnostic sweep covering fan response, battery, SSD SMART, memory, GPU, driver dependencies, firmware capabilities, sleep, startup impact and hardware changes.
- [ ] Extend the existing redacted problem report with evidence, severity, recommended actions and a health timeline. Keep active benchmarks separately opt-in. Unknown data must never count as a successful test.

### Phase 8 · Peripherals and compatibility

- [ ] Define adapters for discovery, identity, capabilities, validation, readback, apply and restoration. Migrate the existing GM320 implementation first.
- [ ] Add device configuration backups, hot-plug profiles, keyboard testing, key remapping, per-app bindings, mouse polling and double-click tests.
- [ ] Explore headset, controller and monitor adapters, DDC/CI brightness, synchronized lighting and latency measurements only where supported.
- [ ] Use a model-specific capability registry. Preserve the existing A715-79G gate. Require evidence per device and firmware revision before enabling new writes. Unknown devices remain read-only.

### Phase 9 · Dashboard and interaction

- [ ] Add rearrangeable widgets, compact monitoring, detachable charts, historical comparisons and per-monitor overlay placement.
- [ ] Add global settings search, basic and advanced views, profile comparison, notification history and an interactive diagnostics screen.
- [ ] Show data age, active rule, last applied profile, pending changes, partial failures and recovery actions. Provide a preview before restoring known-good settings.
- [ ] Validate keyboard navigation, scaling, reduced motion, readable contrast and behavior with missing sensors or disconnected displays.

## 4. Proposed architecture

Keep Rust, Tauri and Svelte. Start with logical module boundaries. The firmware worker is the first candidate for process isolation. A permanently elevated desktop service is unnecessary for the initial work.

- **Desktop and tray** submit identical typed intents through Tauri IPC.
- **Control layer** validates capabilities, resolves conflicts, records outcomes and coordinates recovery.
- **Automation** evaluates rules and submits intents through the same control layer.
- **Telemetry** coordinates sampling, freshness and history without making UI rendering responsible for thermal protection.
- **Hardware adapters** isolate ACPI, NVIDIA, Windows and USB HID behavior. Preserve single-writer ownership.
- **Local storage** keeps preferences, recovery records and bounded measurement history separate.

## 5. Verification and delivery

Check the current package scripts and workflow first. Run applicable commands in a Windows development environment with the repository toolchain. The following mirrors the reviewed release checks.

```powershell
npm ci
npm run check
npm test
npm run build
Push-Location src-tauri
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
Pop-Location
```

Use the repository's mock modes for normal and unsupported-model scenarios. Confirm how the current checkout handles each path before running it. Keep ignored real-hardware tests out of routine CI.

| Environment | Required evidence |
| --- | --- |
| Mock supported model | Expected commands, error handling, fallback and recovery |
| Mock unsupported model | No model-specific firmware writes |
| Windows without required dependencies | Actionable degraded state and responsive interface |
| Physical A715-79G | Separately recorded driver versions, AC/battery, sleep/wake, tray, clean exit and restoration |
| Upgrade | Existing profiles, rules, history and pending recovery state survive migration |

### Completion checklist for each change

- [ ] Record task ID, checkout SHA, affected files and observed behavior.
- [ ] Include a regression fixture or a repeatable before/after demonstration.
- [ ] Report executed checks separately from skipped or unavailable checks.
- [ ] Document compatibility, migration, privacy impact and rollback where applicable.
- [ ] Mark hardware-dependent claims unverified until tested on the target machine.
- [ ] Summarize remaining risks and the next independently implementable task.
