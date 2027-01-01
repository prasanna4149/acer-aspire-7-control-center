# Phase 3: Light and battery (1 January 2027)

**Goal:** colours, brightness, sleep and the charge limit work.

## 1. Keyboard light
- Nine colour choices on the Lighting page: Ember, Ocean, Violet, Rose, Amber, Mint, White, Tricolour and Custom,
  with one colour picker for each of the three zones (command `103` sub 240, 241, 242).
- Brightness Off and 1 to 4 (sub 244), with the light on/off word (sub 224).
- Breathing with command `4` function 63, shown only when the laptop reports support.
- Sleep timer: Off, 30 s, 1, 5 or 15 minutes (command `121` sub 24).
- "Restore colours at start-up": sends the keep-colour setting (`121` sub 30), and the app sends the saved light
  when it opens. It does not while the old app runs.
- The keyboard and laptop pictures take the chosen colours and brightness.
- The laptop cannot report its light, so nothing is marked until it is chosen.

## 2. Charge limit
- Full charge, Recommended (70 to 80%) and Custom with the laptop's own allowed values (function 31).
- Only allowed values with the start below the stop are sent. The limit is read back after each change.
- The Battery page draws the start to stop range over the cells.

## 3. Under the hood
- Changing the brightness never changes the colour. Choosing a colour also turns the light on, unless it was set to off.
- The mock firmware remembers the charge limit written to it. Sample runs use `config-sample.json`.
- Older `config.json` files still load.

## 4. Tried on the laptop

| What | Result |
|---|---|
| Brightness 1 to 4, off and on | as expected |
| Eight ready-made colours and three zone colours | as expected |
| Breathing on and off | pulses, then the colours return |
| Sleep timer 30 s | dark after 30 s, a key wakes it |
| Custom 60 to 90, then Full, then 70 to 80 | read back each time; with Full the battery started charging |
| Colour kept from power-on | setting sent and accepted; not watched at a power-on (closed at the owner's request) |

Afterwards: blue at level 1, breathing and sleep timer off, charge limit 70 to 80%.

Measured on the release build: 164 MB private working set (target 200 MB), about 30% of one thread with the
window open (phase 2: 35%). 20 backend tests and 7 UI tests pass.

## Corrected facts
- Command `103` sub 224 is the light on/off word, not "custom effect setup".
- The old app switches breathing with function 63, not with the `0x1002A000` effect value.

## Not in this phase
Keyboard light keys, popups, applying settings again after sleep, start with Windows (phase 4).
