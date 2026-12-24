<p align="center">
  <img src="assets/chronix-icon.svg" width="92" height="92" alt="Chronix logo" />
</p>

<h1 align="center">Chronix</h1>

<p align="center">
  <strong>Ultra-lightweight, 100% native Rust instant replay &amp; VALORANT auto-clipper for Windows.</strong><br />
  No ads. No watermarks. No accounts. No Electron bloat. Free &amp; Open Source (MIT).
</p>

<p align="center">
  <a href="https://github.com/Prams43/Chronix/releases/latest">
    <img src="https://img.shields.io/github/v/release/Prams43/Chronix?style=flat-square&color=DC2626&label=Release" alt="Latest Release" />
  </a>
  <a href="https://github.com/Prams43/Chronix/releases">
    <img src="https://img.shields.io/github/downloads/Prams43/Chronix/total?style=flat-square&color=272523&label=Downloads" alt="Total Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-1c1b19?style=flat-square" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Engine-100%25%20Native%20Rust-1c1b19?style=flat-square" alt="100% Native Rust" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-1c1b19?style=flat-square" alt="MIT License" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/Prams43/Chronix/releases/download/v0.1.0/Chronix-0.1.0-Setup.exe"><strong>Download Installer (3.36 MB)</strong></a>
  &nbsp;|&nbsp;
  <a href="https://github.com/Prams43/Chronix/releases/download/v0.1.0/Chronix.exe"><strong>Download Portable (12.23 MB)</strong></a>
  &nbsp;|&nbsp;
  <a href="https://github.com/Prams43/Chronix/releases/tag/v0.1.0">Release Notes (v0.1.0)</a>
</p>

<p align="center">
  <img src="assets/chronix-home.png" alt="Chronix Instant Replay Deck" width="880" />
</p>

---

## Download &amp; Install

Grab the latest Windows 10/11 (64-bit) build from [**Chronix v0.1.0**](https://github.com/Prams43/Chronix/releases/tag/v0.1.0):

| Package | Size | Direct Download | Best For |
| --- | --- | --- | --- |
| **Windows Installer** | 3.36 MB | [`Chronix-0.1.0-Setup.exe`](https://github.com/Prams43/Chronix/releases/download/v0.1.0/Chronix-0.1.0-Setup.exe) | Recommended: adds Start Menu shortcut, Desktop shortcut, and Uninstaller |
| **Portable Executable** | 12.23 MB | [`Chronix.exe`](https://github.com/Prams43/Chronix/releases/download/v0.1.0/Chronix.exe) | Zero installation: double-click and run anywhere |

> **Note on Windows SmartScreen:** Because this open-source binary is not code-signed yet, Windows may show a SmartScreen prompt on first launch. Click **More info**, then **Run anyway** (or build directly from source below).

### Quick Start

1. Open **Chronix** and choose your lookback duration (`30 sec` to `5 min`, default `3 min`).
2. Click **Gaming Mode** (or close the window) to minimize Chronix to the Windows System Tray with **0 MB UI RAM**.
3. Launch **VALORANT** (or any watched game). Recording starts automatically in RAM. Press **`Alt+F8`** anytime to save the last 3 minutes, or let **Auto-Clip** stitch your kills into a single match highlight reel automatically.

---

## Why Chronix?

Most game clippers ship heavy Electron wrappers, telemetry, ad networks, or CPU-heavy FFmpeg capture loops. **Chronix** uses a 100% native Windows Rust capture pipeline (DXGI + D3D11 + Media Foundation + WASAPI + pure-Rust MP4 muxer) paired with a zero-RAM-UI Tauri v2 frontend.

| Measured Footprint (1080p 60 FPS, 12 Mbps, RTX 3060 / Iris Xe) | Chronix (Gaming Mode) |
| --- | --- |
| **CPU Usage** | ~0.2% |
| **SSD / Disk Writes while Playing** | 0 MB/s (RAM Ring Buffer) |
| **UI RAM when Closed to Tray** | 0 MB (WebView2 destroyed completely) |
| **Installer / Portable Binary Size** | 3.36 MB Installer / 12.23 MB Portable |
| **Anti-Cheat Compatibility** | 100% Vanguard-Safe (DXGI + passive read-only pixel &amp; log detection) |

## Features

- **RAM Ring Buffer (15 sec to 10 min lookback):** Continuously buffers encoded H.264/HEVC video and AAC audio in RAM with **zero disk writes** until you save.
- **Instant Save via Global Hotkey (`Alt+F8`):** Writes your last 30 seconds to 10 minutes to MP4 in milliseconds using a pure-Rust MP4 writer, with no re-encoding and no FFmpeg required for recording.
- **100% Native Windows Capture Pipeline:**
  - **DXGI Desktop Duplication + D3D11 VideoProcessor** for zero-copy GPU BGRA-to-NV12 conversion.
  - **Stretched Resolution Support:** Automatically scales 4:3 / 5:4 stretched gameplay (e.g., `1440x1080`, `1280x960`) to full 16:9 with zero black bars.
  - **Windows Media Foundation Hardware Encoder** (Intel QuickSync, NVIDIA NVENC, AMD AMF).
  - **Native Windows WASAPI Audio** for game/desktop audio + microphone with automatic device recovery and drift-free A/V sync.
- **VALORANT Auto-Clip (Vanguard-Safe):**
  - Passively detects kills from GPU-cropped top-right killfeed pixels (zero DLL injection, zero process memory reading).
  - **Match Highlight Reel Mode:** Automatically stitches every kill from a Deathmatch or Competitive match into **one combined highlight MP4** when the match ends, or saves each kill individually.
- **Zero-RAM Gaming Mode (System Tray):** Closing the window destroys the WebView2 UI process completely while the lightweight Rust recorder stays active in the background.
- **Auto-Start on Game Launch:** Automatically starts recording when VALORANT, CS2, Apex Legends, League of Legends, Overwatch 2, or any custom `.exe` launches, and stops cleanly when you close the game.
- **Built-in Clips Library &amp; Quick Editor:** Play clips, perform lossless trims, compress under 10 MB for Discord, or export 9:16 vertical videos for TikTok/Reels/Shorts.

<details>
<summary>More screenshots</summary>

![Chronix VALORANT Auto-Clip](assets/chronix-autoclip.png)

</details>

## Architecture

```text
DXGI Desktop Duplication --> D3D11 VideoProcessor (BGRA -> NV12 + 16:9 Stretch)
                                   |
                                   +--> Media Foundation H.264/HEVC GPU Encoder --+
                                   +--> 6.6 Hz Killfeed ROI Pixel Detector        |
                                                                                  v
Native WASAPI Audio (Game + Mic) --> Media Foundation AAC-LC Encoder --> RAM Ring Buffer
                                                                                  |
                              Global Hotkey / Auto-Clip / Match-End Trigger ------+
                                                                                  v
                                                                   Pure-Rust MP4 Writer (.mp4)
```

## Build from Source

### Prerequisites (Windows 10/11)
- [Rust](https://rustup.rs/) (stable toolchain)
- [Node.js](https://nodejs.org/) (v18+)
- [Microsoft Visual Studio C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)

### Commands

```powershell
# Clone repository
git clone https://github.com/Prams43/Chronix.git
cd Chronix

# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev
# or: .\dev.ps1

# Build optimized release binary & Windows installer
npm run tauri build
# or: .\build.ps1
```

## Contributing

Issues, bug reports, and pull requests are welcome! Feel free to open an issue if you want to request support for another game or report a hardware encoder quirk.

## License

[MIT License](LICENSE): free to use, modify, and distribute.
