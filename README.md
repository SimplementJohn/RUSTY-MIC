# RUSTY-MIC

Filters your microphone and gives the result to a virtual one, for Discord, Teams, OBS and any other program. Written in Rust, for Windows.

![The window, with made-up devices](docs/images/window.png)

> **Status: early.** There is no release yet. The way through the virtual microphone has not been tried on a real computer: see [ROADMAP.md](ROADMAP.md).

- **Filters as in OBS**: noise suppression (RNNoise), 3-band equalizer, compressor, expander, limiter. In any order, each one on or off.
- **Presets**: seven to start with, and your own. Save, rename, duplicate, import, export: each one is a small JSON file.
- **Near the clock**: closing the window leaves the filters running. A click on the icon shows the levels, the preset and the mute button.
- **For each microphone** its own filters.
- **No network**: the program connects to nothing.

## What it needs

Windows accepts a virtual microphone only from a signed driver. RUSTY-MIC uses [VB-CABLE](https://vb-audio.com/Cable/) (www.vb-cable.com), a donationware by VB-Audio: all participations are welcome, and professional use takes a license. Install it as administrator, then restart Windows.

RUSTY-MIC can then name the virtual microphone after yours, such as "Rusty Studio One". Choose that one in your other programs.

## Build from source

With [Rust](https://rustup.rs) and the C++ Build Tools of Visual Studio:

```powershell
cargo run --release -p app
```

The everyday commands and the map of the code are in [AGENTS.md](AGENTS.md).

## Where things are

| What | Where |
|---|---|
| Settings | `%APPDATA%\Rusty Mic\settings.json` |
| Your presets | `%APPDATA%\Rusty Mic\presets` |

## License

[MIT](LICENSE). Parts of other projects: [NOTICE](NOTICE).
