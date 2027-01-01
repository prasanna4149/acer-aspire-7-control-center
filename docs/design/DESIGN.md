# Design system

How the app looks and moves, and why. **This text is the rule.** The owner's first design,
[Aspire-7-Control-Center.html](Aspire-7-Control-Center.html), is where it started: the 3D laptop, the accent that follows the
power mode, both themes. The new look went further, so where they differ, this text wins. Screen by screen:
[screens.md](screens.md).

## 1. Idea
Half calm studio, half gaming laptop. Dark, quiet surfaces; one real laptop, lit from below; and one loud thing per page, in
the colour of the power mode.

1. **One hero per page.** Everything else is quiet.
2. **Status first.** Temperatures, fans and battery are readable in one glance.
3. **One click for daily things.** Power mode and quick controls are on Home.
4. **Say it once.** A fact stands in one place on a page.
5. **Show only what exists.** No controls for features the laptop does not have.
6. **Honest state.** Show what was read or chosen. What the laptop does not report stays unmarked until it is chosen.
7. **Movement shows state,** and stops when nobody looks.

## 2. Colour
The app follows the Windows theme until another is chosen. Light is a full second theme. All values are in
`src/lib/styles/tokens.css`; this is what they are for.

| Token | Use |
|---|---|
| `--bg`, `--panel`, `--raised` | the three surfaces: window, card, control |
| `--elevated` | a control with the pointer on it |
| `--well` | cut into a card: choices, the curve |
| `--card`, `--lift` | a card and its light from above |
| `--line`, `--edge` | thin lines, grid lines |
| `--text`, `--sub`, `--muted` | values, labels, hints |
| `--cpu`, `--gpu` | orange and blue, the same in every mode, always with the word |
| `--ok`, `--warn`, `--crit` | status, always with a word. 75 to 89 °C warns, 90 and above is critical |
| `--rail` | the empty part of meters and switches |
| `--accent`, `--on` | colour of the power mode, and text on it |

| Mode | Dark | Light |
|---|---|---|
| Quiet | `#60C6FF` | `#006AA6` |
| Power saving | `#52D99D` | `#08784A` |
| Entertainment | `#B19BFF` | `#6F4CC1` |
| Performance, and before one is chosen | `#FF8149` | `#B2430F` |

- `--accent` is a registered colour, so it blends in 500 ms on the whole window when the mode changes.
- Lighting is the exception: its stage glows in the colour of the keyboard.
- **Measured** on window, card and control, both themes: `--text` 12:1 or more, `--sub` 7:1, `--muted` 5:1, text on the accent
  5.5:1, the accent itself 4.5:1. The lowest is `--muted` in dark on a control with the pointer on it: 4.4:1.

## 3. Type
Three bundled fonts under the SIL Open Font License. `src/lib/fonts/OFL.txt` is installed with the app; keep it there.

| Use | Font | Size |
|---|---|---|
| Heroes (mode, battery level), all numbers and facts | Barlow Semi Condensed 600 (`--font-num`, `.num`) | 16 to 44 px, heroes by window size |
| Titles | Manrope 700 | 28 page, 16 card, 14 small |
| Everything else | Inter 400, 700 | 14, 13, 12 px |

- Sizes: 12, 13, 14, 16, 20, 28, and heroes. Only chart scales are 11.
- Numbers have tabular figures, so they do not jump. Units are smaller and quieter.
- Only these weights are bundled.

## 4. Shape and space
- Corners: card 16, control 10, small 6.
- Gap 16, card padding 20; 12 and 16 in small windows.
- **The slanted cut of the logo** marks only two things: what is chosen, and how full something is. Nothing else is slanted.
- No blur. WebView2 runs here without a graphics process, so a blur is worked out by the processor. Light is a gradient.
- No box inside a box. Lines divide; cards group.

## 5. Movement
| What | How |
|---|---|
| Press, hover, entry | 120, 150, 220 ms, only `transform`, `opacity` and colour |
| App opens | once, 1.1 s: the laptop opens up, gauges fill, numbers run up, the word rises letter by letter |
| Power mode changes | colours blend, a ring of light runs over the floor, the new word comes in, the mark glides |
| Page changes | short slide and fade; the mark in the sidebar glides |
| Always on Home | fans and air at the real speed, slowed down; the floor breathes, one breath in 6 s |
| Pointer over the laptop | it leans up to 4 degrees |
| Values change | numbers run, meters glide |

**One clock.** Everything that goes on and on uses `steps()` in `lib/art/spin.svelte.ts`, about 15 steps a second. Endless CSS
animations run at the screen's rate, 144 times a second here, and cost several times more: do not use them.

| Then | This stops |
|---|---|
| another window is in front, or "reduce motion" is on | everything |
| on battery | what is only there to look good (`idleSteps`): breathing floor, leaning |

**Budget:** Home in front under 50% of one processor thread, memory under 200 MB. Measured values are in
[the changelog](../changelog/new-look.md).

## 6. Icons and logo
Lucide, 1.75 px stroke (1.4 for the window buttons). An icon without a word has a tooltip and a name for screen readers.

The logo is a slanted mark in the accent colour (`lib/art/Logo.svelte`). The program icon is the same mark in orange on a dark
tile (`src-tauri/app-icon.svg`). After changing it, run `npx tauri icon src-tauri/app-icon.svg -o <temp folder>` and copy
`32x32.png`, `128x128.png` and `icon.ico` to `src-tauri/icons`.

## 7. Layout
- 1440 x 900 is the reference. Checked at 1920 x 1040, 1280 x 720, 1152 x 720 at 125%, and the 1024 x 680 minimum.
- Own title bar, 48 px (42 in low windows): logo, search, notices, battery (not on Home, which shows it), theme, window buttons.
- Sidebar, 88 px (76 in narrow windows): icon above label, Settings at the bottom.
- Home never scrolls. Other pages have a title with their state, the hero, then cards, and scroll if they must.

## 8. Parts
Use these before making a new one.

| Part | For | File in `src/` |
|---|---|---|
| `PageHead` | title, state in words, a control on the right | `lib/components` |
| `Card` | title, optional text or control on the right | `lib/components` |
| `ModeBar` | the slanted bar of four modes; `facts` adds speed, noise, NVIDIA | `lib/components` |
| `Segment` | one choice out of a few; `null` marks nothing; arrow keys only move the focus | `lib/components` |
| `Toggle`, `Tile` | on or off, as a row or a lit tile | `lib/components` |
| `Meter` | how full, in slanted pieces; `flow` while filling up | `lib/components` |
| `Slider` | a number on a line with a slanted handle; the value always stands beside it | `lib/components` |
| `Stat`, `Rows` | a number with its name; a list of them | `lib/components` |
| `Dialog` | every question and message. Cancel has the focus. Never use `confirm()` | `lib/components` |
| `TempChart`, `TempCard` | temperature or load over time; gauges, fans and chart | `lib/components` |
| `Dial` | temperature on an arc of 250 degrees | `lib/art` |
| `Word`, `Glide` | the big word; a number that runs to its value | `lib/art` |
| `Turntable` | base of every 3D model: turn, zoom, arrow keys, leaning | `lib/art` |
| `CurveEditor`, `Profiles` | fan curve; profiles and rules | `routes` |

## 9. 3D models
Drawn by our own code on a 2D canvas, without a 3D library or photos: `src/lib/art/models/`.

| File | Job |
|---|---|
| `textures.ts` | surfaces, drawn once per look and kept |
| `scene.ts` | camera, laptop, cooling and keyboard |
| `parts.ts`, `devices.ts` | chip, memory, battery; external mouse and keyboard |
| `pen.ts` | small drawing helpers |

- **One laptop,** always opened up. It has the real size (359.5 x 238 x 22.7 mm) and names the chips of this laptop.
- **From real data:** fan speed and air, warmth of the chips, a dark chip when the NVIDIA GPU is asleep or off, keyboard
  colour and level, battery level. Neutral white keys until a colour is chosen.
- Ports, vents and a few keys are a best guess, drawn plain and without names.
- The model has three layers: what stands still, what turns, and what lies over it. A chip's warmth changes in steps of 3
  degrees, because each change draws the still layer again.

## 10. Charts
- One measure per chart: temperature or load, never both.
- The line is smooth but never goes above or below the real readings. A missing reading is a gap.
- The scale follows the temperatures; load is always 0 to 100%. A line marks 90 °C when it is in sight.
- The last value stands at the end of the line, the highest and the average below. Hover shows values and time.

## 11. States
| State | Treatment |
|---|---|
| Hover, pressed | one surface lighter; scale 0.98 |
| Focus | 2 px ring in the accent, 2 px away |
| Applying | "progress" pointer until the value is read back |
| Failed | the control goes back; a message says what happened and what to do |
| No data | "No data", never 0 |
| Not chosen yet | nothing is marked |
| NVIDIA GPU off | "Asleep" or "Off" instead of its readings, and a dark chip |
| Old app running | dot and "Old app is running" in the title bar, and a line on the pages it affects |

## 12. Accessibility
- Everything works with the keyboard, also turning the models and the curve. Focus follows reading order.
- Every control and model has a name. What a picture shows also stands as text.
- Colour is never the only sign. Click targets are at least 32 x 32.
- "Reduce motion" is respected. Windows high contrast is not checked yet.

## 13. Writing
Short, plain words. Name the thing, then the effect. All text is in `src/lib/strings.ts`.
- Good: "Turns off the NVIDIA GPU. Apps using it will close."
- Good: "Couldn't set the fan mode. The laptop is still on Automatic."
- Avoid: "Oops! Something went wrong."
