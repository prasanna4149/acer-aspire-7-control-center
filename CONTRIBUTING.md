# Contributing

Thank you for helping. Bug reports from other owners of the Acer Aspire A715-79G are especially useful.

## Report a problem or an idea
[Open an issue](https://github.com/prasanna4149/acer-aspire-7-control-center/issues/new/choose) and fill in the form. Remove serial numbers and your
user name from logs and pictures first. Report security problems [privately](SECURITY.md).

## Change the code
1. For anything bigger than a small fix, open an issue first, so that no work is lost.
2. Set up the project as in the [README](README.md#build-it-yourself). `CC_MOCK=1` runs it on sample data, on any Windows 11 computer.
3. Make a branch, change one thing, and open a pull request to `main`.

Run these before you open it:

| Where | Commands |
|---|---|
| project folder | `npm run check`, `npm test`, `npm run build` |
| `src-tauri` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |

## Rules for this project
- **Hardware:** read [testing and safety](docs/engineering/testing-and-safety.md) before you write to the laptop or the mouse. Never
  send unknown commands. Say in the pull request what you tried on real hardware and what you did not.
- **Vendor files:** never add DLLs, drivers, images or code from Acer, Clevo or other makers.
- **Design:** follow [DESIGN.md](docs/design/DESIGN.md). Code style is in [conventions](docs/engineering/conventions.md).
- **Docs:** if your change makes a document wrong, correct it in the same pull request.

Your contribution is shared under the [licence of this project](README.md#licence), GPL-3.0 with its additional permission.
Everyone here follows the [code of conduct](CODE_OF_CONDUCT.md).
