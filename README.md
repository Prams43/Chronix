<p align="center">
  <img src="assets/chronix-icon.svg" width="92" height="92" alt="Chronix logo" />
</p>

<h1 align="center">Chronix</h1>

<p align="center">
  <strong>Ultra-lightweight, 100% native Rust instant replay, live input overlay &amp; VALORANT auto-clipper for Windows.</strong><br />
  No ads. No watermarks. No accounts. No Electron bloat. Free &amp; Open Source (MIT).
</p>

<p align="center">
  <a href="https://github.com/Prams43/Chronix/releases/latest">
    <img src="https://img.shields.io/github/v/release/Prams43/Chronix?style=flat-square&color=DC2626&label=Release" alt="Latest Release" />
  </a>
  <a href="https://github.com/Prams43/Chronix/releases">
    <img src="https://img.shields.io/github/downloads/Prams43/Chronix/total?style=flat-square&color=1f252c&label=Downloads" alt="Total Downloads" />
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-16181d?style=flat-square" alt="Windows 10/11" />
  <img src="https://img.shields.io/badge/Engine-100%25%20Native%20Rust-16181d?style=flat-square" alt="100% Native Rust" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-16181d?style=flat-square" alt="MIT License" />
  </a>
</p>

<p align="center">
  <a href="https://github.com/Prams43/Chronix/releases/latest"><strong>Download Latest Release (v0.2.0)</strong></a>
  &nbsp;|&nbsp;
  <a href="https://github.com/Prams43/Chronix/releases">All Releases</a>
</p>

<p align="center">
  <img src="assets/chronix-home.png" alt="Chronix Instant Replay Deck" width="880" />
</p>

---

## Download &amp; Install

Grab the latest Windows 10/11 (64-bit) build from [**GitHub Releases (v0.2.0)**](https://github.com/Prams43/Chronix/releases/latest):

| Package | Direct Download | Best For |
| --- | --- | --- |
| **Windows Installer** | [`Chronix-0.2.0-Setup.exe`](https://github.com/Prams43/Chronix/releases/download/v0.2.0/Chronix-0.2.0-Setup.exe) | Recommended: Start Menu + Desktop shortcuts, Uninstaller, and auto-closes older versions on upgrade |
| **Portable Executable** | [`Chronix.exe`](https://github.com/Prams43/Chronix/releases/download/v0.2.0/Chronix.exe) | Zero installation: double-click and run anywhere |

> **Note on Windows SmartScreen:** Because this open-source binary is not code-signed yet, Windows may show a SmartScreen prompt on first launch. Click **More info**, then **Run anyway** (or build directly from source below).

### Quick Start

1. Open **Chronix** and choose your lookback duration (`30 s` to `5 min`, default `3 min`).
2. Optional: open **Overlay** to enable the hidden keyboard &amp; mouse input overlay (invisible while playing, automatically baked into your saved MP4 clips), mix any of **10 keyboard styles** with any of **10 mouse styles**, and set size, opacity, and video position.
3. Go to **Games &amp; Hotkeys** to record any custom keybind (keyboard combo or side mouse button like `Mouse4` / `Mouse5`) and add any game executable (such as `VALORANT-Win64-Shipping.exe` or `PointBlank.exe`).
4. Click **Gaming Mode** (or close the window) to minimize Chronix to the Windows System Tray with **0 MB UI RAM**.
5. Launch your game. Recording starts automatically in RAM. Press your custom hotkey anytime to save the last 3 minutes, or let **Auto-Clip** stitch your VALORANT kills into a single match highlight reel automatically.

---

## Why Chronix?

Most game clippers ship heavy Electron wrappers, telemetry, ad networks, or CPU-heavy FFmpeg capture loops. **Chronix** uses a 100% native Windows Rust capture pipeline (DXGI + D3D11 + Media Foundation + WASAPI + Raw Input + pure-Rust MP4 muxer) paired with a zero-RAM-UI Tauri v2 frontend.

| Measured Footprint (1080p 60 fps, 12 Mbps, RTX 3060 / Iris Xe) | Chronix (Gaming Mode) |
| --- | --- |
| **CPU Usage** | ~0.2% |
| **SSD / Disk Writes while Playing** | 0 MB/s (RAM Ring Buffer) |
| **UI RAM when Closed to Tray** | 0 MB (WebView2 destroyed completely) |
| **Anti-Cheat Compatibility** | 100% Vanguard-Safe (DXGI + Raw Input + passive read-only pixel &amp; log detection) |

## Features

- **Hidden Recording-Only GPU Input Overlay (10 Keyboard x 10 Mouse Styles):**
  - **100% clean gameplay screen:** Nothing appears on your monitor while playing. Chronix renders anti-aliased **Direct2D + DirectWrite** vector overlays straight onto a GPU texture and composites it into the recorded NV12 frames (`D3D11 VideoProcessor` Stream 1), so it only appears inside your saved `.mp4` replays and auto-clip reels (even in Exclusive Fullscreen games, with 0 MB extra UI RAM).
  - Shows pressed FPS keys (crisp ALL CAPS), mouse clicks (`LMB`, `RMB`, `MMB`, `Mouse4`, `Mouse5`), scroll wheel direction, and a **live mouse movement direction radar** powered by native Windows Raw Input (`RIDEV_INPUTSINK`).
  - **100 Custom Mix-and-Match Combinations:** Pick independently from **10 Keyboard Themes** (`Slant Wire`, `Tactile 3D`, `Chronix Crimson`, `Minimal Ghost`, `Arcade Contrast`, `Panda Ceramic`, `Solar Chalk`, `Obsidian Gold`, `Venom Matrix`, `Arctic Cyan`) and **10 Mouse Models** (`Tapered Wire`, `Ergo 3D`, `Chronix Taper`, `Ghost Ergo`, `Arcade L/R`, `ATK F1`, `Scyrox V8`, `WLMouse Beast X`, `Razer DeathAdder`, `G Pro Superlight`).
  - Customize **size (`50%` to `160%`)**, **opacity (`35%` to `100%`)**, **video corner position**, full FPS vs compact WASD keys, and keyboard/mouse/radar toggles with an interactive real-time preview.
- **RAM Ring Buffer (15 s to 10 min lookback):** Continuously buffers encoded H.264/HEVC video and AAC audio in RAM with **zero disk writes** until you save.
- **Universal Custom Keybind Recorder &amp; Conflict-Free Hotkey Engine:**
  - Record any custom keyboard shortcut (`Ctrl/Alt/Shift/Win` + `A-Z`, `0-9`, `F1-F24`, `Numpad`, punctuation, navigation) or side mouse buttons (`Mouse4`, `Mouse5`, `MiddleMouse`).
  - Passive native Win32 key polling eliminates `already registered` conflicts and works reliably inside Administrator fullscreen games like **Point Blank** and **VALORANT**.
- **Single-Instance Guard &amp; Native WASAPI Save Chime:** Re-launching `Chronix.exe` wakes the existing tray window instead of duplicating processes, and every saved replay plays a crisp native WASAPI two-tone chime even when Windows System Sounds is muted.
- **100% Native Windows Capture Pipeline (Up to 2K 1440p @ 90 fps + True BT.709 Colors):**
  - **DXGI Zero-Copy + Windows Graphics Capture (WGC Game Window & Monitor):** Switch freely between ultra-fast DXGI display capture and Microsoft WGC direct game window capture (immune to AMD iGPU + NVIDIA RTX hybrid/Optimus desktop-behind-game bugs).
  - **Independent Quality Controls:** Mix any resolution (`720p`, `1080p`, `2K 1440p`, `Native`), frame rate (`30`, `60`, `90 fps`), and custom bitrate (`4` to `80 Mbps`) freely.
  - **Accurate BT.709 Color Conversion:** Explicitly locks sRGB Full-Range to BT.709 Studio NV12 and disables GPU auto-contrast filters so NVIDIA RTX & AMD recordings match your live screen brightness 1:1.
  - **Stretched Resolution Support:** Automatically scales 4:3 / 5:4 stretched gameplay (e.g., `1440x1080`, `1280x960`) to full 16:9 with zero black bars.
  - **Windows Media Foundation Hardware Encoder** (Intel QuickSync, NVIDIA NVENC, AMD AMF, H.264 Level 5.2 / HEVC).
  - **Native Windows WASAPI Audio** for game/desktop audio + microphone with automatic device recovery and drift-free A/V sync.
- **VALORANT Auto-Clip (Vanguard-Safe):**
  - Passively detects kills from GPU-cropped top-right killfeed pixels (zero DLL injection, zero process memory reading).
  - **Match Highlight Reel Mode:** Automatically stitches every kill from a Deathmatch or Competitive match into **one combined highlight MP4** when the match ends, or saves each kill individually.
- **Zero-RAM Gaming Mode (System Tray):** Closing the window destroys the WebView2 UI process completely while the lightweight Rust recorder stays active in the background.
- **Built-in Clips Library, Quick Editor &amp; Recycle Bin Safety:**
  - Play clips, perform lossless trims, compress under 10 MB for Discord, and export 9:16 vertical videos for TikTok/Reels/Shorts.
  - **Recycle Bin vs Permanent Delete Toggle:** Safely move deleted clips to the Windows Recycle Bin by default (via native Win32 Shell `SHFileOperationW`), or flip the toggle on for instant permanent deletion.
  - Fast batch management with multi-select (`Select all` + `Shift+Click`), **Move to Recycle Bin / Delete permanently**, and **Recycle all / Delete all**.

<details>
<summary>More screenshots (Overlay, Clips, Auto-Clip, Hotkeys)</summary>

![Chronix GPU Input Overlay 10x10 Mix and Match](assets/chronix-overlay.png)

![Chronix Clips Library &amp; Recycle Bin Toggle](assets/chronix-clips.png)

![Chronix VALORANT Auto-Clip](assets/chronix-autoclip.png)

![Chronix Games &amp; Custom Keybind Recorder](assets/chronix-hotkeys.png)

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
                   Passive Win32 Keybind / Auto-Clip / Match-End Trigger ---------+
                                                                                  v
                                                                   Pure-Rust MP4 Writer (.mp4)

Windows Raw Input (RIDEV_INPUTSINK) + Direct2D/DirectWrite GPU Renderer --> D3D11 Stream 1 Composite (in video only)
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
