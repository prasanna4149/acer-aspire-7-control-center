# Version 0.4.1: ready fan curves, cooling measured

2 January 2027.

## 1. In the app
- Quiet, Balanced and Cool curves in the curve editor (`src/lib/curve.ts`). A choice only draws the curve; "Apply" sends it,
  through the same safety limits as any other curve.

## 2. Installer
- A build on a computer with the vendor files in `vendor/` now packs `InsydeDCHU.dll` and the two driver packages. On this
  laptop model it installs the drivers when one is missing. The owner has permission to ship the files.
- The files are not in git, so **the installer built on GitHub does not contain them** and still needs the old Control Center.
  See [releasing](../engineering/releasing.md).

## 3. Cooling
- Measured under heavy processor load, boost on and off. Numbers and what is still open: [cooling.md](../product/cooling.md).
- A hardware test for such a measurement: `cooling_measurement` in `src-tauri/src/ipc.rs`. It only runs when asked for.

## 4. Checks
- The automatic checks of the interface and the backend pass.
- The installer was built with the files, and its contents were listed.

## Not tried
- The installer with the vendor files was not installed anywhere, and never on a Windows without the old software.
- The ready curves were not looked at in the running app or applied on the laptop.
