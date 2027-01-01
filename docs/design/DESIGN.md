# Design system

The reference is the owner's design, [Aspire-7-Control-Center.html](Aspire-7-Control-Center.html): open it
in a browser. It is an interactive demo with sample values. When this text and that file differ on looks,
the file wins, except for the changes listed in section 14. Screen by screen: [screens.md](screens.md).

## 1. Idea
A calm workbench around the real laptop. The centre is a 3D model that can be turned, pulled apart and
inspected. Cool, near-black surfaces hold it; one accent colour comes from the power mode; numbers are
large and bold.

Principles:
1. **Status first.** Temperatures, fans and battery are readable in one glance.
2. **One click for daily things.** Power mode and fans are on Home, never in a sub-menu.
3. **Show only what exists.** No controls for features the laptop does not have.
4. **Honest state.** Show the value read from the laptop. A control that does not work yet is visibly
   off and says when it comes. Drawings are illustrations, not exact views.
5. **One main picture per page.**
6. **Alive but calm.** Motion shows state: fans turn at their real speed, slowed down.

## 2. Colour
Dark is the default. Light is a full second theme. "Follow the Windows theme" is a choice in Settings.
All values live in `src/lib/styles/tokens.css`, with the same names as in the reference file.

### Surfaces and text
| Token | Dark | Light | Use |
|---|---|---|---|
| `--bg` | `#0D0F13` | `#F3F4F7` | window |
| `--side` | `#14161B` | `#EEEFF2` | title bar, sidebar, mode deck |
| `--work` | `#101217` | `#E5E7EB` | behind the 3D models |
| `--panel` | `#181A20` | `#FDFDFE` | cards |
| `--metal` | `#25272E` | `#FCFCFD` | raised keys: mode buttons, part buttons |
| `--well` | `#101115` | `#F3F4F7` | sunken parts |
| `--raised` | `#202126` | `#EAECEF` | hover, buttons, empty battery cells |
| `--elevated` | `#292A30` | `#FFFFFF` | button hover |
| `--line` | white 8% | `#141823` 11% | hairlines |
| `--edge` | white 14% | `#141823` 18% | stronger lines, chart grid |
| `--shine` | white 7% | white 71% | light on the top edge |
| `--shade` | black 47% | `#131820` 14% | shadow under raised keys |
| `--text` | `#F5F5F7` | `#1A1B20` | values, headings |
| `--sub` | `#B7B8C1` | `#44464F` | labels |
| `--muted` | `#93949F` | `#5E626E` | hints, units |

### Accent (follows the power mode)
| Mode | Dark | Light |
|---|---|---|
| Quiet | `#60C6FF` | `#006AA6` |
| Power Saving | `#52D99D` | `#08784A` |
| Entertainment | `#B19BFF` | `#6F4CC1` |
| Performance (default) | `#FF8149` | `#B2430F` |

Text on the accent (`--on`): `#190B05` in dark, white in light.

### Data colours (fixed)
CPU orange `#FF8346` (light `#E95F20`). GPU blue `#67C4FF` (light `#007BBD`). They stay the same in every
mode and always come with the words CPU and GPU.

### Status
`--ok` `#63D8A3`, `--warn` `#F2B84B`, `--crit` `#FF6B64` (light: `#0A7549`, `#8A5A00`, `#C62828`).
Always with a word. Temperature: below 75 °C normal, 75 to 89 warn, 90 and above critical.

### Part colours (inspecting one part)
CPU `#FF864B`, GPU `#65C3FF`, Cooling `#5BC5FF`, Memory `#61D8BB`, Battery `#55DCA7`, Keyboard `#FFA568`.

### Measured
- Text: `--sub` is at least 7.6:1 and `--muted` at least 4.9:1 on `--bg`, `--panel` and `--raised` in both
  themes. Text on the accents is at least 5:1.
- The CPU and GPU pair stays apart for colour-blind viewers in both themes, and is at least 3:1 on cards.

## 3. Type
Three bundled fonts, all under the SIL Open Font License. The licence is in `src/lib/fonts/OFL.txt` and is
installed with the app; keep it there.

| Use | Font | Size | Weight |
|---|---|---|---|
| Laptop name on Home | Manrope | 27 to 40 px, by window width | 700 |
| Page title | Manrope | 27 px | 700 |
| Card title | Manrope | 16 px | 700 |
| Readings | Manrope | 19 to 50 px | 700 |
| Battery level | Manrope | 64 to 96 px | 700 |
| Body and controls | Inter | 12 to 13 px | 400, 700 for values |
| Sidebar labels | Inter | 11 px | 400, 700 when active |
| Model number, zoom, part name | DM Mono | 11 to 13 px | 400 |

- Titles are set tight (-0.03 to -0.056em). Body is -0.015em.
- Changing numbers use tabular figures.
- Capitals only for CPU, GPU, RPM and similar short forms.
- Only the 400 and 700 weights of Inter are bundled. Do not use other weights.

## 4. Space, shape, depth
- Gap between cards 14 to 24, card padding 18 to 22 (11 to 21 in the Home side column).
- Radius: cards 13, buttons and raised keys 9 to 11, small controls 6 to 8.
- Cards: hairline, 1 px light on the top edge, a barely visible diagonal sheen.
- Raised keys (power modes, parts) look like physical keys: light top edge, dark lower edge, soft shadow.
- Behind 3D models: a fine dot grid that fades to the edges, and a faint accent glow.
- Blur only behind the search window.

## 5. Motion
| What | Timing |
|---|---|
| Hover, press, colour | 200 ms |
| Page entry | 360 ms fade, 5 px rise |
| Laptop opening and closing | 600 ms, slowing down at the end |
| Fans | turn with the real rpm, about 390 times slower |
| Air in the Thermal view | always moving |

3D models and fan icons move in about 15 steps a second (`steps` in `lib/art/spin.svelte.ts`), and are still otherwise.
Do not use endless CSS animations for them: those run at the screen's rate and cost several times more.
All movement stops when the window is not in front, and with "reduce motion" on in Windows.

## 6. Icons
Lucide, 1.75 px stroke (1.4 for the window buttons). 21 px in the sidebar, 17 px in card titles, 15 to 16 px in
buttons. The reference file has its own drawings of the same icons. An icon without a word needs a tooltip
and a name for screen readers.

The logo is a slanted mark in the accent colour (`src/lib/art/Logo.svelte`). The program icon is the same mark in
orange on a dark tile (`src-tauri/app-icon.svg`). After changing it, run `npx tauri icon src-tauri/app-icon.svg -o <temp folder>`
and copy `32x32.png`, `128x128.png` and `icon.ico` to `src-tauri/icons`.

## 7. Layout
- Window: 1440 x 900 reference, checked at 1280 x 720 and at the 1024 x 680 minimum. Own title bar.
- Title bar, 47 px high (42 in short windows): logo and name, search in the centre, then notices,
  battery, theme and window buttons.
- Sidebar, 84 px wide (72 in narrow windows): icon above label. Settings sits at the bottom.
- Home fills the window and does not scroll: workbench, then a side column of 303 to 405 px.
- Other pages: back arrow and title, then cards, at most 1510 px wide. They scroll if they must.

## 8. Components
| Component | Spec | File |
|---|---|---|
| Laptop model | turn by dragging or arrow keys, zoom 60 to 200%, three views, labels, click a part | `routes/home/LaptopModel` |
| Turntable | shared base of every 3D model | `lib/art/Turntable` |
| Label on the model | name and value, thin line, coloured dot; hidden while zoomed in | `routes/home/LaptopModel` |
| View switch, small choices | sunken bar, the chosen item looks raised | `.segment` in `base.css` |
| Mode deck | four raised keys with line art in the mode colour | `routes/home/ModeDeck` |
| Dial | 55 ticks over 252 degrees, lit up to the temperature | `lib/art/Dial` |
| Rotor | 17 blades, ring of 64 ticks lit up to the duty | `lib/art/Rotor` |
| Temperature chart | 2.15 px lines, soft fill, end dot, 1, 5, 15 or 30 minutes, tooltip | `lib/components/TempChart` |
| Card | icon and title, optional text or control on the right | `lib/components/Card` |
| Rows, Facts | name and value pairs, as a list or in a line | `lib/components/Rows`, `Facts` |
| Part panel | part colour, large value, table, button to its page | `routes/home/PartPanel` |
| Battery cells | 100 cells, a line where charging stops | `routes/battery` |
| Switch | 34 x 19 | `routes/settings` |
| Search | Ctrl K; pages and laptop parts; arrows and Enter | `lib/components/Palette` |
| "Comes later" line | info icon and one sentence naming the phase | `lib/components/Later` |
| Curve editor | part colours, points of 15 px with a 36 px reach, red area for what is not allowed | `routes/cooling/CurveEditor` |
| Profiles and rules | rows of name, summary and actions; lists for the rules | `routes/modes/Profiles` |

Planned, as in the reference file: device settings (phase 6).

## 9. 3D models
Drawn with our own code on a 2D canvas, without a 3D library: `src/lib/art/models/`.

| File | Job |
|---|---|
| `pen.ts` | small drawing helpers |
| `textures.ts` | surfaces of the laptop, drawn once and kept |
| `scene.ts` | camera and the laptop, cooling and keyboard scenes |
| `parts.ts` | chip, memory and battery on their own |
| `devices.ts` | external mouse and keyboard |

- Material colours are fixed in these files and are the same in both themes. Only the accent, the
  keyboard colour and the shadow change.
- What the models show from real data: fan speed, chip heat (Thermal view), battery level, sleeping GPU.
- Keys are neutral white until the app sets the colour itself, because the laptop does not report it.

## 10. States
| State | Treatment |
|---|---|
| Hover | surface one step lighter |
| Pressed | scale 0.98 |
| Focus | 2 px accent ring, 2 px away |
| Not built yet | control at 72%, not clickable, with a line that names the phase |
| Applying | control shows progress until the value is read back |
| Failed | control returns to the real value; a message says what happened and what to do |
| No data | "No data", never 0 |
| NVIDIA GPU off | "Asleep" in place of every GPU reading; the chip on the model goes dark |
| Old app running | amber dot and "Old app is running" in the title bar, reason in the tooltip |

## 11. Charts
- One measure per chart. CPU and GPU keep their colours everywhere.
- A missing reading is a gap in the line.
- Hover shows the values and the time.

## 12. Accessibility
- Everything works with the keyboard, also turning the models; focus order follows reading order.
- Every control and model has a name for screen readers. Label, part table and page show the same facts as text.
- Respect "reduce motion". Windows high contrast is not checked yet.
- Click targets are at least 32 x 32, except the small arrow on the Home fan card (24 x 24).

## 13. Writing
Short, plain words. Name the thing, then the effect. All text is in `src/lib/strings.ts`.
- Good: "Turns off the NVIDIA GPU. Apps using it will close."
- Good: "Couldn't set the fan mode. The laptop is still on Automatic."
- Avoid: "Oops! Something went wrong."

## 14. Where the app differs from the reference file
| Reference file | App | Why |
|---|---|---|
| Sample values | live readings | it is the real app |
| 0% drive wear | the measured wear | the drives report 10% and 2% |
| Mode buttons, fan modes, quick controls work | mode buttons are off; the others are left out until built | nothing is written to the laptop yet |
| Quick controls card on Home | Readings card until phase 4 | the switches do not exist yet |
| Tray page in the sidebar | no page | the tray gets a real flyout in phase 4 |
| "Preview" mark | "Old app is running" or "Sample readings" | same place, real meaning |
| Chip blocks on System pulse | still, with uneven brightness | the pulse shows nothing and used a third of a processor core |
| Orange keys at start | neutral white | the real colour is not known |
| `--faint` text colour | not used, `--muted` instead | too weak for small text (4:1 or less) |
| Light theme `--muted`, `--accent`, `--ok` | slightly darker | readable at small sizes |
| Layout for phones | left out | the window is at least 1024 px wide |
