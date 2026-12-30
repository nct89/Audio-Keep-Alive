<div align="center">
  <img src="docs/screenshots/readme-banner-en.png" alt="Audio Keep-Alive — Keep Bluetooth speakers &amp; headphones awake">
  <p>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust"></a>
    <a href="#installation"><img src="https://img.shields.io/badge/Windows-11-0078D6?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 11"></a>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><img src="https://img.shields.io/badge/release-v1.0.1-0D7BD9?style=flat-square" alt="v1.0.1"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blueviolet?style=flat-square" alt="AGPL-3.0-or-later"></a>
  </p>
  <p>
    <a href="README.md">Tiếng Việt</a> · <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><b>Download</b></a> ·
    <a href="#video-demo">Video demo</a> ·
    <a href="#features">Features</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#usage">Usage</a> ·
    <a href="#performance">Performance</a> ·
    <a href="#troubleshooting">Troubleshooting</a>
  </p>
</div>

**Audio Keep-Alive** is a lightweight **Windows 11 Fluent Design** desktop app written in **Rust + GPUI**. Many Bluetooth soundbars and headphones power off automatically after a period without audio input (for example, the LG SP2 turns off after 15 minutes). Audio Keep-Alive plays a **WASAPI shared-mode** stream (`48 kHz` stereo 32-bit float, `18 kHz @ −60 dBFS + 1 kHz @ −78 dBFS`) to your chosen output so it stays awake — without playing music, taking exclusive audio control, or changing your default device or volume.

- **Download:** [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (~5.6 MB, portable, no installer)
- **Technical docs *(Vietnamese)*:** [Architecture](docs/ARCHITECTURE.md) · [Logging](docs/LOGGING.md) · [Test report](docs/TEST-REPORT.md)

## Video demo

<p align="center">
  <a href="https://github.com/nct89/Audio-Keep-Alive/blob/main/docs/demo/AudioKeepAlive-Showcase-28s.mp4">
    <img src="docs/screenshots/demo-preview.gif" alt="Audio Keep-Alive 28-second showcase demo">
  </a>
  <br>
  <sub>▶ <a href="https://github.com/nct89/Audio-Keep-Alive/blob/main/docs/demo/AudioKeepAlive-Showcase-28s.mp4"><b>Watch the full 28-second showcase video (60fps · with soundtrack &amp; click SFX)</b></a></sub>
</p>

## Features

- **Smart device discovery:** Joins Core Audio render endpoints with paired Bluetooth devices by MAC address, filters out HFP-only phones, and lists powered-off paired devices so you can pre-select them.
- **Four clear states & 24/7 self-healing:** `OFF`, `KEEP-ALIVE ON`, `WAITING`, and `SCANNING / ERROR`. Automatically waits when a device disconnects and reopens the stream with exponential backoff (`0.5 → 5 s`, capped at `30 s` on persistent failures).
- **Configurable signal profile:** Defaults to `Ultrasonic` (virtually inaudible); switch to `AudibleGuard` or `Silence` in `settings.json`.
- **Windows 11 Fluent UI + compact tray menu:** `560×312` window with a layered `36 px` titlebar, flush `46×36 px` caption buttons, uniform `32 px` controls, and smooth `220 ms` Light/Dark switching synced to Windows. The custom GDI+ tray popup (`258×246`, header-free) matches Windows Light/Dark mode and auto-recovers if Explorer restarts.
- **Ultra-lean & built for multi-week uptime:** Single portable `.exe` (~5.6 MB), no Administrator rights, no services/drivers, zero network/telemetry; `0 wake/s` when OFF, `0 UI wake/s` & `4–6 MB RAM` in the tray, and live `5 MB` runtime log rotation.

## Screenshots

<p align="center">
  <img src="docs/screenshots/hero-dark.png" alt="Audio Keep-Alive — Windows 11 dark theme and tray menu">
</p>

<p align="center">
  <img src="docs/screenshots/feature-states.png" alt="Four states: OFF, KEEP-ALIVE ON, WAITING FOR DEVICE, SCANNING">
</p>

| Dark theme | Light theme |
|:---:|:---:|
| <img src="docs/screenshots/02-running.png" alt="Keep-alive running — dark"> | <img src="docs/screenshots/07-light.png" alt="Keep-alive running — light"> |

<details>
<summary>More screenshots (device dropdown, menus, tray, light hero)</summary>

| | |
|:---:|:---:|
| <img src="docs/screenshots/05-devices.png" alt="Device dropdown — dark"> | <img src="docs/screenshots/08-light-devices.png" alt="Device dropdown — light"> |
| <img src="docs/screenshots/06-menu.png" alt="In-window menu — dark"> | <img src="docs/screenshots/09-tray-menu-dark.png" alt="Tray menu — dark"> |
| <img src="docs/screenshots/10-tray-menu-light.png" alt="Tray menu — light"> | <img src="docs/screenshots/taskbar-icon.png" alt="Taskbar icon"> |

<p align="center">
  <img src="docs/screenshots/hero-light.png" alt="Audio Keep-Alive — Windows 11 light theme and tray menu">
</p>

</details>

## Installation

### Download release (recommended)

1. Requires **Windows 11 64-bit** and an audio output device (Bluetooth A2DP or wired speaker).
2. Download [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (or visit [Releases](https://github.com/nct89/Audio-Keep-Alive/releases/latest)) and run it from any folder.
3. Because the release is unsigned, Windows SmartScreen may warn you — choose **More info → Run anyway** when downloading from this repository's official Releases page.
4. `settings.json` and `logs\` are created next to the `.exe`. If placed in a read-only folder (e.g. `Program Files`), set `AUDIO_KEEP_ALIVE_HOME` to a writable directory.

### Build from source

Requires **Rust stable (MSVC)** and Visual Studio Build Tools + Windows SDK 10.

```powershell
git clone https://github.com/nct89/Audio-Keep-Alive.git
cd Audio-Keep-Alive
cargo test --bin AudioKeepAlive
cargo build --release --bin AudioKeepAlive
.\target\release\AudioKeepAlive.exe
```

Or run `pwsh -File scripts\build.ps1` to run all tests (`16/16`), build, and copy to `dist\AudioKeepAlive.exe`.

## Usage

*(The app UI is currently in Vietnamese.)*

1. Pick your speaker/headphones under **THIẾT BỊ ÂM THANH** (click **Quét lại** if you just powered it on), then click **Bật giữ kết nối**.
2. Click **Tắt giữ kết nối** to stop the stream; use the **Sáng/Tối** titlebar switch to preview Light/Dark mode for the current session.
3. **Start with Windows & System Tray:**
   - Toggle via **Menu → Khởi động cùng Windows** (writes `HKCU\...\Run`, no Admin needed). The tray icon appears only while enabled (often inside the Windows 11 `▲` overflow area).
   - When enabled, `—`, `×`, and `Alt+F4` **hide the window to the tray** while keeping the stream active. Use **Menu → Thoát** or tray right-click → **Thoát** to exit completely.
   - When disabled, `—` minimizes to the taskbar and `×` exits.
   - Left-click the tray icon (or launch the shortcut again) to restore the hidden window; only one instance runs at a time.
4. **Uninstall:** Uncheck **Khởi động cùng Windows**, quit the app, and delete the folder containing the `.exe` and data files.

<details>
<summary>CLI flags & log inspection</summary>

| Command | Purpose |
| --- | --- |
| `AudioKeepAlive.exe --autostart` | Starts hidden in the tray and resumes keep-alive (used by Windows Run). |
| `AudioKeepAlive.exe --scan` | Scans devices, writes `logs\scan-latest.json`, prints JSON if a console is attached, then exits. |
| `AudioKeepAlive.exe --console` | Mirrors logs to the current terminal (combinable with `--scan`). |

Open logs from **Menu → Mở thư mục log** or capture a diagnostic snapshot via **Menu → Ghi chẩn đoán & mở log**. Summarise the latest session in PowerShell:

```powershell
.\scripts\log-report.ps1
```

See [docs/LOGGING.md](docs/LOGGING.md) for full event documentation.

</details>

## Performance

Measured on Windows 11 (14 logical CPUs) with an LG SP2 A2DP 48 kHz speaker:

| Metric | Before | Optimised (`v1.0.1`) |
| --- | --- | --- |
| Executable size | 12.0 MB | **~5.6 MB** |
| Working set (window visible, idle) | 85.8 MB | **13–17 MB** |
| Working set (hidden in tray) | 85.7 MB | **4–6 MB** |
| Private commit | 64.1 MB | **63–65 MB** *(GPUI + Direct3D baseline)* |
| UI / Engine wakeups when OFF | ~19.2 / sec | **0 / sec** |
| CPU (hidden in tray, streaming) | ~1.0% of 1 core | **~0.3–0.6%** of 1 core *(0 UI wakeups/s)* |

> **Tip:** Enable **Start with Windows** and hide to the tray (`×` / `—`) for ~4–6 MB resident RAM and near-zero CPU usage. Full details: [ARCHITECTURE.md](docs/ARCHITECTURE.md) · [TEST-REPORT.md](docs/TEST-REPORT.md).

## Architecture

```mermaid
flowchart LR
    UI["GPUI · main.rs"] <--> SC["scanner.rs"] --> DV["devices.rs"]
    UI <--> EN["engine.rs"] --> DV
    EN --> W["WASAPI 48 kHz"] --> BT["A2DP · Speaker/Headset"]
    UI <--> TR["tray.rs · GDI+"]
```

## Troubleshooting

| Symptom | Fix |
| --- | --- |
| Speaker still powers off | Ensure Windows is not **Muted**, volume > 0, and the PC is not sleeping; try setting `signal_profile` to `audible_guard` in `settings.json`. |
| Tray icon not visible | Enable **Menu → Khởi động cùng Windows** and check the `▲` overflow tray. |
| Clicking `×` does not exit | Expected while autostart is enabled (`×` hides to tray). Use **Menu → Thoát** or tray menu → **Thoát**. |

## Limitations & Privacy

- **Hardware limits:** The app only keeps an input audio stream alive; it cannot prevent shutdown from a depleted battery, charging case, wear detection, PC sleep/hibernate, or firmware that ignores the signal. Verified on **LG SP2(B2)** A2DP 48 kHz — test on your own hardware before relying on it.
- **Privacy:** Zero network access, telemetry, analytics, or auto-updates. Settings and logs remain local (redact device names, MAC addresses, or personal paths before sharing logs in GitHub Issues).

## Contributing & License

- Issues / PRs: [GitHub Issues](https://github.com/nct89/Audio-Keep-Alive/issues). Run `cargo test --bin AudioKeepAlive` before submitting; do not commit personal data or real logs.
- License: [AGPL-3.0-or-later](LICENSE) © 2026 nct89 (see [NOTICE](NOTICE)).
