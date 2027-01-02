# Documentation

The [0.4.2 release notes](releases/0.4.2.md) cover user changes. See the [changelog](../CHANGELOG.md) for implementation details and the [R1 through R5 roadmap](../Acer-Aspire-7-Control-Center-Roadmap.md) for test evidence.

| Folder | What is in it |
|---|---|
| [product/](product/) | [What to build](product/features.md), [roadmap](product/roadmap.md), [phases and progress](product/phases.md), [what comes next](product/next.md), [better cooling](product/cooling.md), [old app checklist](product/old-app-checklist.md) |
| engineering/ | [Tech stack](engineering/tech-stack.md), [architecture](engineering/architecture.md), [conventions](engineering/conventions.md), [testing and safety](engineering/testing-and-safety.md), [releasing](engineering/releasing.md) |
| releases/ | What is new, one file per version, and the [install steps](releases/install.md) |
| design/ | [The owner's design](design/Aspire-7-Control-Center.html) (reference, open in a browser), [design system](design/DESIGN.md), [screens](design/screens.md) |
| [hardware/](hardware/README.md) | How to control the laptop |
| [laptop/](laptop/) | [Specifications](laptop/specs.md), [capabilities](laptop/capabilities.md) |
| [devices/](devices/external-mouse-and-keyboard.md) | External mouse and keyboard |
| images/ | Pictures for the README, on sample data. `social-preview.png` is the picture GitHub shows when the repository is shared |
| data/ | Raw readings from the laptop and devices. Only on the owner's laptop, not in git. Links to it do not work on GitHub |

## Keeping it tidy
- One topic per file, in the folder that matches it. Add new files to the table that lists them.
- Mark how a fact is known: [log], [tested], [code] or [guess].
- When a test changes a fact, edit the line that states it instead of adding a note at the end.
