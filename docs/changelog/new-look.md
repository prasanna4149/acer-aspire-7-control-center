# New look (1 January 2027)

**Goal:** the same app, but modern, calm and a little bit gaming. Every page was designed again.
**Nothing the app can do has changed.** `src-tauri` is untouched: no new command to the laptop, no other setting, no new right.

## 1. The idea
- One loud thing per page, its hero, in the colour of the power mode. Everything else is quiet.
- Three surfaces instead of many frames and raised keys. Lines divide, cards group.
- The slanted cut of the logo marks two things only: what is chosen, and how full something is.
- A narrow number font, Barlow Semi Condensed, so large numbers fit.

The rules are in [DESIGN.md](../design/DESIGN.md), written again. The owner's first design file is unchanged; it is where this started.

## 2. Page by page
| Screen | Before | Now |
|---|---|---|
| **Home** | three views of the laptop (Laptop, Exploded, Thermal), four raised mode keys, two cards of readings | one opened-up laptop on a lit floor in front of the name of the power mode, one slanted mode bar, gauges with fans, one chart, quick tiles, and a strip with battery, memory, light and profile |
| **Modes** | four equal cards | the mode as a large word over its waves, and a bar with speed, noise and NVIDIA for all four. Profiles and rules side by side |
| **Cooling** | chart and model first, curve below | the fan curve first, with guide lines to both scales. Both fans on the right |
| **Lighting** | model and a list of settings | the keyboard fills the page and lights it in its own colour. Slanted swatches; everything visible without scrolling at 1440 x 900 |
| **Battery** | 100 cells | a very large level and one slanted meter with the start and stop of charging. Light runs through it while charging |
| **Devices** | model and facts | mouse and keyboard on the same lit floor as the laptop, facts in one line |
| **System** | cards with small drawings | both chips large with their readings, the rest as one table |
| **Settings** | cards with icons, a switch for "follow Windows" | two columns, theme as Dark, Light or Windows |
| **Tray panel** | modes in two rows, two numbers | small gauges, the slanted bar, all choices in one look |
| **Popups** | icon and text | icon in its light, slanted pieces for the keyboard light level |
| **First run** | text | the laptop opens up, then what was found |
| **Search, questions** | each its own kind of window | one kind. Cancel has the focus |

## 3. The laptop model
- One model instead of three, drawn again by our own code. No photos, nothing from the vendor.
- Real size (359.5 x 238 x 22.7 mm), brushed black metal, finer keys, a recessed board, copper pipes, light on the edges and a faint mirror image.
- It shows live data: chips glow with their temperature, fans turn and air leaves at the real speed, the chip is dark when the NVIDIA GPU is
  asleep or off, and keys have the chosen colour and level.
- Labels say what stands nowhere else on Home: keyboard colour, chip names with load, battery health, memory type.
- Ports, vents and a few keys are a best guess and have no names.

## 4. The chart
- Switches between **temperature** and **load**. Load was recorded before but never shown.
- A smooth line that never goes above or below the real readings. Gaps stay gaps.
- The scale follows the temperatures, so the line fills the card. 90 °C is marked when it is in sight.
- Last value at the end of each line; highest and average of the chosen time below.

## 5. Movement
| When | What |
|---|---|
| The app opens | the laptop opens up, gauges fill, numbers run up, the word rises. 1.1 s, once |
| The power mode changes | colours blend, a ring of light runs over the floor, the word and the mark move |
| The page changes | a short slide; the mark in the sidebar glides |
| Always on Home | fans and air at the real speed, the floor breathes |
| The pointer is over the laptop | it leans up to 4 degrees |

Everything stops when another window is in front and with "reduce motion". On battery the breathing floor and the leaning stop too.

## 6. Also better
- Questions about deleting, saving over a profile and importing are part of the app, no longer grey browser boxes.
- In a choice, the arrow keys only move the focus. Nothing is sent to the laptop before Enter or Space.
- Behind another window nothing blends any more, so the new look costs hardly more there than the old one.
- The battery stands once on Home, not three times.

## 7. Measured on the release build
On sample data at 1440 x 900, old and new look measured in the same way.

| What | Old look | New look | Limit |
|---|---|---|---|
| Home in front, processor | 28% of one thread | 33% of one thread | 50% |
| Home behind another window | about 2% of one thread | 2 to 3% | |
| Memory, window open | 179 MB | 184 MB | 200 MB |
| Fonts in the app | 115 KB | 120 KB | |

This processor has 12 threads, so 50% of one is about 4% of the whole processor.

## 8. Checked
| What | Result |
|---|---|
| Types and lint | no errors or warnings in 441 files; `clippy` and `cargo fmt` clean |
| Unit tests | 15 for the interface, 44 for the backend |
| The built app on sample data | 50 checks: curve, profiles, rules, charger, low battery, import and export, popups, tray panel, search, themes |
| Keyboard | every control on all eight pages reached with Tab, each with a name and a visible focus |
| Contrast | from the colour values, both themes and all modes: text 4.5:1 or more; only hints on a control with the pointer on it have 4.4:1 |
| Movement | stands still behind another window and with "reduce motion"; no endless CSS animation |
| Pictures, looked at one by one | all pages, both themes, all modes on Home; 1920 x 1040, 1440 x 900, 1280 x 720, 1024 x 680 and 125% |
| Odd states | no data, GPU asleep or off, no mode or colour chosen, old app running, keys not watched, 0 and 10 profiles, long names, charging, low battery, over 90 °C |

Checks of the built app ran on a hidden desktop with sample data. No setting of the laptop was touched.

## 9. Decisions
- **No blur.** WebView2 runs here without a graphics process, so the processor would pay for every blurred point. Light is a gradient.
- **No endless CSS animations.** They run 144 times a second on this screen. One clock with 15 steps a second moves everything.
- **Three layers for the laptop:** what stands still, what turns, what lies over it. Only the small middle one is drawn at each step.
- **One laptop, not three views.** The open one shows the most, and the heat view became part of it.
- **The Cooling page has no big word,** because the fan curve is what one goes there for.
- **No new packages.**

## 10. Removed
Laptop and Thermal views, `Facts.svelte`, the small System drawings, DM Mono, the old colour names and styles, and texts that were no longer used.

## Not yet checked
- The new look for some hours on the laptop itself with live readings.
- Windows high contrast, and WebView2 versions older than the one on this laptop. An older one shows the Windows list for choices.

## Where the code is
| File | What |
|---|---|
| `src/lib/styles/tokens.css`, `base.css` | colours, sizes, shared styles |
| `src/lib/art/models/` | the 3D models |
| `src/lib/art/spin.svelte.ts` | the one clock |
| `src/lib/art/Word.svelte`, `Glide.svelte`, `opening.ts` | the large word, running numbers, the start |
| `src/lib/components/` | shared parts: `ModeBar`, `Segment`, `Meter`, `Stat`, `Tile`, `Dialog`, `PageHead`, `TempChart` |
| `src/routes/` | one folder per page |
| `src/flyout/`, `src/popup/` | tray panel and popups |
