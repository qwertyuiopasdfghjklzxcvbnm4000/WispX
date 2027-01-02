# WispX

[![Build](https://github.com/qwertyuiopasdfghjklzxcvbnm4000/WispX/actions/workflows/build.yml/badge.svg)](https://github.com/qwertyuiopasdfghjklzxcvbnm4000/WispX/actions/workflows/build.yml)
[![Release](https://img.shields.io/github/v/release/qwertyuiopasdfghjklzxcvbnm4000/WispX)](https://github.com/qwertyuiopasdfghjklzxcvbnm4000/WispX/releases/latest)

Private push-to-talk dictation for Windows and Linux. Hold **Ctrl + Win**, speak, let go. Your words are typed at the cursor.

**Listen** turns a meeting, call or video playing on your computer into a transcript and notes.

Everything runs on your computer. There is no account, no telemetry, and once you have a speech model, no internet connection needed. WispX is free software under the [GNU GPL, version 3 or later](LICENSE).

<p align="center"><img src="docs/images/pill.png" alt="The WispX recording pill" width="172"></p>

## Install

- **Windows 10/11:** download `WispX.exe` from the [latest release](https://github.com/qwertyuiopasdfghjklzxcvbnm4000/WispX/releases/latest) and run it. If SmartScreen warns, click **More info → Run anyway**.
- **Linux:** unpack `WispX-linux-x86_64.tar.gz` somewhere permanent and run `WispX`. Run `WispX --diagnose` if something doesn't work.

The first time you start it, WispX offers to download a speech model (190 MB). That is the only setup. The downloads include the speech engine, [whisper.cpp](https://github.com/ggml-org/whisper.cpp). It uses your graphics card through Vulkan when your driver supports it, and your processor when it doesn't.

On NixOS (x86_64 or aarch64), run WispX from a local checkout with its libraries and tools included.

```sh
nix run .
```

Install it to your profile to get the `WispX` and `wispx` commands.

```sh
nix profile add .#wispx
```

An installed WispX uses the launcher from your profile, while `nix run` adds one for your user. `WispX --uninstall` (`nix run . -- --uninstall` without a profile install) removes that launcher and the sign-in entry but keeps your settings. Run it before `nix profile remove wispx`.

The package includes whisper.cpp with Vulkan. The host system must provide the audio server and desktop portals.

If you build WispX yourself, put `whisper-cli` from whisper.cpp 1.9 or newer on your `PATH`, or see [Build](#build).

## Speech models

**Preferences → Models** lists what you can install. You can pause a download and pick it up later, even after a restart. WispX checks each download against a known SHA-256 before it installs it.

| Model | Size | Languages | Good for |
| --- | --- | --- | --- |
| Tiny | 78 MB | Many | Older computers |
| Base | 148 MB | Many | Quick, clear speech |
| Base English | 60 MB | English | The smallest download |
| **Small** | 190 MB | Many | The best place to start |
| Small English | 190 MB | English | Small, tuned for English |
| Large Turbo | 574 MB | Many | High accuracy, best with a graphics card |
| Large | 1.1 GB | Many | Difficult audio, slow without a graphics card |

They are OpenAI's Whisper models in GGML format, [published by whisper.cpp](https://huggingface.co/ggerganov/whisper.cpp) under the MIT license. **Import…** adds your own GGML model (`.bin`). WispX tries it out, then keeps its own copy and leaves your file alone. It can't check where your own file came from.

Models live in `%LOCALAPPDATA%\WispX\models` on Windows and `~/.local/share/WispX/models` on Linux.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/models-dark.png">
    <img src="docs/images/models-light.png" alt="The Models page, with one model in use and others ready to download" width="720">
  </picture>
</p>

## On this computer or ChatGPT

WispX works on your computer unless you choose **ChatGPT** in **Preferences → Transcription**.

| | On this computer | ChatGPT |
| --- | --- | --- |
| Dictation and Listen transcripts | Yes | Yes |
| Your dictionary | Yes | Yes |
| Listen notes | Key moments, quoted from the transcript | Written summary, decisions and action items |
| Clean-up of filler words and corrections | No | Yes |
| Uses text near your cursor | No | Yes, if you allow it |
| Needs an account | No | [Codex](https://openai.com/codex/) signed in with ChatGPT |
| Your audio and text | Stay on your computer | Sent to ChatGPT |

WispX never switches between them by itself. If something fails on your computer, it tells you instead of trying the cloud. A recording keeps the setting it started with, and you can't change it until that recording is finished.

## Use

| Keys | Action |
| --- | --- |
| Hold **Ctrl + Win** | Record, type on release |
| **Ctrl + Win**, then **Space** | Hands-free, press Ctrl + Win to finish |
| **Esc** | Cancel |
| **Ctrl + Shift + F8** | Listen: start, or stop and write notes |

Wayland/Plasma defaults: **Ctrl + Meta + D**, **Ctrl + Meta + Space**, **Ctrl + Meta + Backspace**.

Click the tray icon, or launch WispX again, to open its window:

- **Dictate:** whether WispX is ready, what it's doing, and your last dictation
- **Listen:** turn computer audio into a transcript and notes
- **History:** search and copy the last 30 days, kept on this PC (off by default)
- **Stats:** word counts and speed
- **Preferences:** speech models, microphone, language, dictionary, shortcuts, sounds and startup

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/dictate-dark.png">
    <img src="docs/images/dictate-light.png" alt="The Dictate page, ready to record, with the last dictation and the current setup" width="720">
  </picture>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/notes-dark.png">
    <img src="docs/images/notes-light.png" alt="Listen notes with key moments quoted from the transcript" width="720">
  </picture>
</p>

## Good to know

- In its local mode, WispX uses the internet only to download a model you asked for.
- On this computer, your dictionary corrects the spelling of finished text. whisper.cpp never sees it.
- Can't type into apps running as administrator.
- Uninstalling on Windows deletes your settings, statistics and speech models. Saved dictation history stays in `%LOCALAPPDATA%\WispX`. On Linux, delete `~/.config/WispX` and `~/.local/share/WispX` yourself.

If you choose ChatGPT:

- It uses ChatGPT's private transcription endpoint, which can change without notice and may go against OpenAI's terms.
- ChatGPT keeps audio for 30 days.
- Listen sends long recordings as many requests. Rate limits on the private endpoints are unknown.

## Build

```sh
cargo build --release
cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked
```

Requires Rust 1.92+. Linux also needs `libasound2-dev pkg-config` (or your distro's equivalent).

`bash scripts/build-engine.sh linux target/release/engine` builds the bundled speech engine next to WispX. Use `windows` and set `WISPX_ENGINE_DIR` to its output to build it into `WispX.exe`. It needs `gcc`, `g++` and `make` (and MinGW for Windows), and downloads pinned copies of whisper.cpp and the Vulkan SDK.

- `bash scripts/options-tour.sh` renders every page in light and dark with sample data, in a private X server.
- `python3 scripts/licenses.py` updates the license files after a dependency changes. CI fails when they're out of date.
- `bash scripts/source-archive.sh OUT.tar.gz` packs the complete source, with every dependency, after the speech engine is built.
- `bash scripts/linux-local.sh MODEL.bin SPEECH.wav` dictates and listens for real on a private display and sound server with the network cut off.
- `WispX --transcribe SPEECH.wav` prints a 16 kHz mono recording as text with your settings (Linux).

## License

WispX is free software: you can use it, study it, change it and share it under the [GNU General Public License](LICENSE), version 3 or any later version. It comes with no warranty. Copyright belongs to the WispX contributors.

Each release includes `WispX-source.tar.gz`, the complete source for its programs: WispX, every Rust crate, whisper.cpp and the Vulkan and SPIR-V headers.

WispX builds on other people's work, all of it under licenses that fit the GPL:

- [`licenses/INVENTORY.md`](licenses/INVENTORY.md) lists every dependency, its version, its license and where it's used.
- [`licenses/THIRD-PARTY.txt`](licenses/THIRD-PARTY.txt) has the copyright notices and license texts. They're also built into WispX: choose **Preferences → App → Licenses**, or run `WispX --export-licenses DIR`.

Speech recognition is [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (MIT), running OpenAI's [Whisper](https://github.com/openai/whisper) models (MIT). The window is built with [iced](https://iced.rs) (MIT). Its typefaces are [Hanken Grotesk](https://github.com/marcologous/hanken-grotesk) and [Newsreader](https://github.com/productiontype/Newsreader), both under the SIL Open Font License.
