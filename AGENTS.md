# AGENTS.md

RUSTY-MIC: filters a microphone and gives the result to a virtual one, in Rust with GPUI and WASAPI. For Windows. The window looks like the filters of OBS, and the program stays near the clock.

## Read first

- `GUARDRAILS.md`: what must never happen to the sound or the presets of a user. It wins over everything else.
- `docs/decisions`: why VB-CABLE, and why these filters.

## Commands

| Task | Command |
|---|---|
| Run with made-up devices | `cargo run -p app -- --demo`, `--demo=panel` for the small window, `--demo=update` for a new version, `--demo=setup` and `--demo=uninstall` for the setup |
| Install and uninstall without a window | `rusty-mic.exe --install --quiet`, `--uninstall --quiet`. `--quit` ends the running copy |
| Run | `cargo run -p app`, with `--tray` for the icon only |
| Build the program into `build/rusty-mic-<version>.exe` | `powershell -ExecutionPolicy Bypass -File scripts/build.ps1` |
| Format | `cargo fmt` |
| Lint, as in CI | `cargo clippy --workspace --all-targets -- -D warnings` |
| Test one crate | `cargo test -p <crate> <filter>` |
| Test everything | `cargo t` |
| Dependencies | `cargo deny --locked check licenses sources advisories` |
| Notices of the dependencies, as in CI | `python .github/scripts/third_party_licenses.py --check` |
| CI scripts | `cd .github/scripts && python -m unittest` |
| Is a pull request ready for review | `python .github/scripts/pr_gate.py --dry-run <PR number>`. It wants a Summary, Tests, and a screenshot for a change of the code in `crates/ui/`. The labels `gate: no visual` and `gate: skip` are for maintainers only |
| Devices, levels and gaps, without a window | `cargo run -p audio --example probe -- <part of the microphone's name> <seconds>` |
| How late the sound is, with a cable | `cargo run --release -p audio --example latency -- <microphone> <seconds>` |
| How late VB-CABLE is by itself (plays a soft noise into it) | `cargo run --release -p audio --example cable` |
| Icons | `python scripts/make-icons.py` |
| Picture of a window | `powershell -ExecutionPolicy Bypass -File scripts/window-shot.ps1 -Exe <rusty-mic.exe> -Out <shot.png> -Arguments "--demo" -WaitSeconds 3` |

If the repository is on a network drive, set `CARGO_TARGET_DIR` to a local folder.

## Rules

- Comments and code in English. Comments say why, not what.
- Every text the user sees goes through `win::i18n::tr(french, english)`.
- Colours are named in `crates/ui/src/theme.rs` only.
- `unsafe` lives in `crates/win`, always with a `SAFETY` comment.
- The threads of the sound never wait, allocate, or write a file. A new chain is built elsewhere and swapped in.
- A procedure of a Windows message never uses GPUI: it sends to `crates/app/src/mailbox.rs`.
- Tests write in temporary folders only, never in the folder of the user's own settings.
- No placeholder: a feature that is not there is not shown.

## Where a change lives

| Change | Place |
|---|---|
| Command line, windows, icon near the clock and its menu | `crates/app` |
| Main window | `crates/ui/src/view.rs`; the list in `filters.rs`, the settings of a filter in `controls.rs`, the sound as a curve in `curve.rs`, the tiles at the bottom in `tile.rs`, the explanations in `info.rs`, the pictograms in `icons.rs` |
| Small window | `crates/ui/src/panel.rs` |
| What both windows show, the choice of the user | `crates/ui/src/model.rs`, kept by `settings.rs` |
| A filter: its sound | `crates/dsp/src/dynamics.rs`, `equalizer.rs`, `noise.rs` |
| A filter: its numbers, their ends and first values | `crates/dsp/src/filter.rs`. The interface follows by itself |
| Presets of the program, and files of those of the user | `crates/dsp/src/preset.rs`, `store.rs` |
| Finding devices and the cable | `crates/audio/src/devices.rs` |
| Threads of the sound, starting again | `crates/audio/src/engine.rs`, `streams.rs` |
| Clocks that differ, delay | `crates/audio/src/feeder.rs` |
| Finding, checking and downloading updates | `crates/updater`; when it looks and what the window says in `crates/ui/src/updates.rs` |
| Setup and uninstallation: the steps, their window | `crates/app/src/setup.rs`, `wizard.rs`; files and registry in `crates/win/src/install.rs` |
| Name of the cable, start with Windows, tray, one instance | `crates/win` |
| Release, its files and its signature | `.github/workflows/build.yml`; what it signs is `message` in `crates/updater/src/signature.rs` |

## Crate layers

| Layer | Crates | May use |
|---|---|---|
| Program | `app` | everything below |
| Views | `ui` | the base |
| Sound | `audio` | `dsp`, `win` |
| Base | `dsp`, `updater`, `win` | none of ours |

GPUI is used only in `app` and `ui`.

## Before a commit

1. Run the format, lint and test commands above.
2. Title: `type(scope): message`, from the user's view.
3. Say what ran and what did not. Never write that something works if you did not run it.
4. A visible change gets a look at a picture taken with `--demo`.
5. Bring `JOURNAL.md` up to date.
