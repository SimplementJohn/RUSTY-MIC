<div align="center">

<img src="crates/app/assets/icon/rusty-mic-256.png" alt="RUSTY-MIC logo" width="120">

# RUSTY-MIC

**Filters your microphone and gives the result to a virtual one, for Discord, Teams, OBS and any other program.**

[![Test](https://github.com/SimplementJohn/RUSTY-MIC/actions/workflows/test.yml/badge.svg)](https://github.com/SimplementJohn/RUSTY-MIC/actions/workflows/test.yml)
[![Release](https://img.shields.io/github/v/release/SimplementJohn/RUSTY-MIC)](https://github.com/SimplementJohn/RUSTY-MIC/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-2ea043)](LICENSE)

[Download](#download) · [What it needs](#what-it-needs) · [Updates](#updates) · [Your data](#your-data) · [Limitations](#limitations) · [Build](#build-from-source) · [Roadmap](ROADMAP.md) · [Français](README.fr.md)

</div>

![The window, with made-up devices](docs/images/window.png)

> [!WARNING]
> **Status: early.** This is version 0.3. The sound arrives about 135 ms late, more than we want: see [Limitations](#limitations). [Say what goes wrong](https://github.com/SimplementJohn/RUSTY-MIC/issues).

- **Filters as in OBS**: noise suppression (RNNoise), 3-band equalizer, compressor, expander, limiter. In any order, each one on or off.
- **Presets**: eight to start with, and your own. Save, rename, duplicate, import, export: each one is a small JSON file.
- **You see your voice**: a curve of the last seconds, green, yellow or red, with the decibels. An "i" beside every setting says what it does.
- **Always at hand**: close the window, and a small one stays in the corner with the curve, the preset and the mute button. The filters go on. It can be hidden, or turned off in the menu of the icon near the clock.
- **For each microphone** its own filters.
- **Private**: the sound never leaves your computer. No account, no telemetry.

![The small window near the clock](docs/images/panel.png)

## Download

For Windows 11, 64 bits (x64). Everything is in the [latest release](https://github.com/SimplementJohn/RUSTY-MIC/releases/latest):

| File | What it does |
|---|---|
| **`windows-x64-setup.exe`** | Installs RUSTY-MIC |
| `windows-x64.exe` | Portable: runs as it is, without installing anything |

Start the `setup.exe` and follow the window. It needs no administrator rights. RUSTY-MIC is then in the Start menu and in the installed apps of Windows, where you can uninstall it. Your settings and presets stay.

Both files are the same program. For scripts: `--install --quiet`, and `--uninstall --quiet`, which leaves the virtual microphone its name.

The program has no Authenticode signature: Windows may show "Windows protected your PC" at the first start. [Verify the download](#verify-a-download) first.

## What it needs

Windows accepts a virtual microphone only from a signed driver. RUSTY-MIC uses [VB-CABLE](https://vb-audio.com/Cable/) (www.vb-cable.com), a donationware by VB-Audio: all participations are welcome, and professional use takes a license. Install it as administrator, then restart Windows.

RUSTY-MIC can then name the virtual microphone after yours, such as "Rusty - Studio One". Windows asks for the rights of an administrator for that. Choose this microphone in your other programs.

## Updates

RUSTY-MIC looks for a new version on GitHub, shortly after the start and then every few hours. **Automatic updates** in the menu of the icon near the clock turns this off, and **Check for updates** there looks at once.

An update is installed only when it is signed by this project. It runs from the next start on, or at once with **Restart**. The program never restarts by itself: you may be speaking.

### Verify a download

Every file is built by GitHub from the tagged source, with an attestation:

```sh
gh attestation verify rusty-mic-<version>-windows-x64.exe --repo SimplementJohn/RUSTY-MIC
```

Or compare its checksum with the line in `SHA256SUMS`: `Get-FileHash <file>`. More in [SECURITY.md](SECURITY.md).

## Your data

The sound stays in the memory of your computer. It is never recorded, written to a file or sent. The only network access of the program is GitHub, for updates.

| What | Where |
|---|---|
| Settings | `%APPDATA%\Rusty Mic\settings.json` |
| Your presets | `%APPDATA%\Rusty Mic\presets` |

## Limitations

- **The sound is late**: about 135 ms, measured with VB-CABLE, which takes 58 of them. Noise suppression adds about 20 ms. The goal is less than 40 ms.
- RNNoise removes a fan well, and a perfectly even hiss badly.
- Not tried yet: two hours without a pause, a microphone that is unplugged, sleep, the comparison with the sound of OBS, and Windows 10.
- No ARM64 version.

What comes next is in [ROADMAP.md](ROADMAP.md).

## Build from source

With [Rust](https://rustup.rs) and the [Build Tools for Visual Studio](https://visualstudio.microsoft.com/downloads/) with "Desktop development with C++":

```powershell
git clone https://github.com/SimplementJohn/RUSTY-MIC
cd RUSTY-MIC
cargo run --release -p app
```

With `-- --demo` at the end it shows made-up devices. The everyday commands and the map of the code are in [AGENTS.md](AGENTS.md), and the reasons behind the main choices in [docs/decisions](docs/decisions/README.md).

## Contributing

Issues and pull requests are welcome, in English or in French. Start with [CONTRIBUTING.md](CONTRIBUTING.md), then [GUARDRAILS.md](GUARDRAILS.md).

## License

[MIT](LICENSE). Parts of other projects: [NOTICE](NOTICE). Each release has the licenses of everything in the program in its `THIRD_PARTY_LICENSES` file.
