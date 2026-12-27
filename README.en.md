<div align="center">
  <img src="docs/screenshots/app-icon.png" width="96" alt="Audio Keep-Alive">
  <h1>Audio Keep-Alive</h1>
  <p><strong>Keep Bluetooth speakers and headphones awake with a nearly silent audio stream.</strong></p>
  <p>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust"></a>
    <a href="#installation"><img src="https://img.shields.io/badge/Windows-11-0078D6?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 11"></a>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><img src="https://img.shields.io/badge/version-v1.0.0-0D7BD9?style=flat-square" alt="v1.0.0"></a>
    <a href="#installation"><img src="https://img.shields.io/badge/portable_exe-5.6_MB-2A955D?style=flat-square" alt="5.6 MB"></a>
    <a href="#testing-and-limitations"><img src="https://img.shields.io/badge/tests-14_passing-2A955D?style=flat-square" alt="14 tests"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blueviolet?style=flat-square" alt="AGPL-3.0-or-later"></a>
  </p>
  <p>
    <a href="README.md">Tiếng Việt</a> · <strong>English</strong> · <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><b>Download release</b></a> ·
    <a href="#why">Why?</a> ·
    <a href="#features">Features</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#usage">Usage</a> ·
    <a href="#performance">Performance</a> ·
    <a href="#architecture">Architecture</a> ·
    <a href="#logging-and-troubleshooting">Logging</a> ·
    <a href="#testing-and-limitations">Testing</a> ·
    <a href="#contributing">Contributing</a>
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/hero-dark.png" alt="Audio Keep-Alive — dark theme and tray menu">
</p>

**Audio Keep-Alive** is a **Windows 11** desktop app written in **Rust + GPUI**. When nothing is playing, many Bluetooth speakers and headphones power off after a period without input (for example, the LG SP2 turns itself off after 15 minutes). Audio Keep-Alive keeps a **nearly silent WASAPI shared-mode stream** playing to the output you choose, so the device stays awake — without opening music, taking exclusive control of audio, or changing the default device or system volume.

- **Download:** [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (~5.6 MB, portable, no installation)
- **Platform:** Windows 11 64-bit · **Built with:** Rust (GPUI) · **License:** AGPL-3.0-or-later · **Version:** v1.0.0
- **Deep dives:** [Architecture](docs/ARCHITECTURE.md) · [Logging](docs/LOGGING.md) · [Test report](docs/TEST-REPORT.md) *(in Vietnamese)*

## Why

- Many soundbars and Bluetooth speakers have a firmware idle timer: with no audio input for X minutes they power off. Windows exposes no standard API or AVRCP command to disable that timer.
- The app opens a **48 kHz stereo 32-bit float WASAPI shared-mode stream** carrying **18 kHz at −60 dBFS + 1 kHz at −78 dBFS** (the `Ultrasonic` profile). The signal is almost inaudible but is enough for the audio/Bluetooth stack to treat the output as active.
- Because it uses shared mode, music and video from other apps keep playing normally. The app **never** calls `SetDefaultEndpoint`, never changes volume or mute, never uses exclusive mode and never opens a microphone.
- The app cannot prevent power-off caused by an empty battery, charging case, wear detection, the physical power button, PC sleep or firmware ignoring the signal — see [Testing and limitations](#testing-and-limitations).

## Features

- **Device discovery:** reads render endpoints and paired Bluetooth devices, joins them by MAC address and filters out HFP-only phones; paired-but-off audio devices are still listed so you can pick them in advance.
- **Four clear states:** OFF, KEEP-ALIVE ON, WAITING and SCANNING/ERROR.
- **Self-healing:** lost endpoint → WAITING → reopens automatically when the device returns; open failures retry with 0.5 → 1 → 2 → 4 → 5 second backoff.
- **Nearly silent signal:** `Ultrasonic` by default; switch to `AudibleGuard` or `Silence` in `settings.json`.
- **GPUI interface:** 560×360 window, aligned logo/titlebar, device dropdown and menu; the **Light/Dark** switch animates over 220 ms and follows Windows by default.
- **Matching tray menu:** a GDI+ popup in the same style as the in-window Menu (header, icons, check mark, hover, rounded corners, shadow) that follows Windows Light/Dark mode.
- **Tray + Start with Windows:** the tray icon appears only while autostart is enabled; `--autostart` starts hidden in the tray; with autostart on, both `×` and `—` hide to the tray; reopen from the tray icon or desktop shortcut.
- **Lean resource usage:** 80 ms engine loop, 1-second registry-only endpoint watch, 5-second auto-scan paused while hidden, no UI repaint while hidden, working-set trim on hide/startup; release uses `opt-level="z"`, full LTO and `panic="abort"`.
- **Small footprint:** one portable `.exe` of ~5.6 MB; no installer, service or driver, no Administrator rights, no network access and no telemetry.
- **Structured logs:** JSONL + text, 5 MB rotation, 60-second heartbeat, system diagnostics, and `--scan` / `--console` CLI modes.

<p align="center">
  <img src="docs/screenshots/feature-states.png" alt="Four states: OFF, KEEP-ALIVE ON, WAITING FOR DEVICE, SCANNING">
</p>

## Screenshots

Real screenshots from the app (the UI is currently in Vietnamese); the hero above and the images below are mockups composed from actual captures.

| Dark theme | Light theme |
|:---:|:---:|
| <img src="docs/screenshots/02-running.png" alt="Keep-alive running — dark"> | <img src="docs/screenshots/07-light.png" alt="Keep-alive running — light"> |
| <img src="docs/screenshots/05-devices.png" alt="Device dropdown — dark"> | <img src="docs/screenshots/08-light-devices.png" alt="Device dropdown — light"> |
| <img src="docs/screenshots/06-menu.png" alt="In-window menu — dark"> | <img src="docs/screenshots/09-tray-menu-dark.png" alt="Tray menu — dark"> |
| <img src="docs/screenshots/10-tray-menu-light.png" alt="Tray menu — light"> | <img src="docs/screenshots/app-icon.png" width="128" alt="App icon"> |

<p align="center">
  <img src="docs/screenshots/hero-light.png" alt="Audio Keep-Alive — light theme and tray menu">
</p>

| Icon | Sizes | On the taskbar |
|:---:|:---:|:---:|
| <img src="docs/screenshots/app-icon.png" width="96" alt="App icon"> | <img src="docs/screenshots/icon-sizes.png" width="300" alt="Icon sizes"> | <img src="docs/screenshots/taskbar-icon.png" alt="Taskbar icon"> |

## Installation

### Download the release (recommended)

1. You need **Windows 11 64-bit** and an active audio output (Bluetooth A2DP or wired speaker).
2. Download [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (~5.6 MB) or open the [Releases page](https://github.com/nct89/Audio-Keep-Alive/releases/latest).
3. Put the file in any folder and run it. No installer and no Administrator rights are required.
4. The release is **unsigned**, so Windows SmartScreen may warn you. Choose **More info → Run anyway** if you downloaded it from this repository's official Releases page.

In portable mode, `settings.json` and the `logs\` folder are created next to the executable (if the folder is writable). If you place the exe in a read-only location such as `Program Files`, set the `AUDIO_KEEP_ALIVE_HOME` environment variable to a writable folder.

### Build from source

Requirements: **Rust stable (MSVC)**, Visual Studio Build Tools + Windows SDK 10, Windows 11 x64. Tested with Rust 1.97.1.

```powershell
git clone https://github.com/nct89/Audio-Keep-Alive.git
cd Audio-Keep-Alive

cargo test --bin AudioKeepAlive
cargo build --release --bin AudioKeepAlive
.\target\release\AudioKeepAlive.exe
```

Or use the bundled script (test + build + copy to `dist\AudioKeepAlive.exe`):

```powershell
pwsh -File scripts\build.ps1
```

- `scripts\make_icon.py` regenerates the icon set from `logo.png` (needs Python + Pillow).
- `scripts\log-report.ps1` summarises the latest log session for troubleshooting.
- When building from source, runtime data defaults to the repository folder (which is git-ignored); set `AUDIO_KEEP_ALIVE_HOME` to store it elsewhere.

## Usage

1. Start the app. In **THIẾT BỊ ÂM THANH** (audio device), pick the target speaker/headphones; click **Quét lại** (rescan) if you just turned a device on.
2. Click **Bật giữ kết nối** (start keep-alive). A green header means the stream is active; an amber header means waiting for the device, scanning, opening the stream or reporting an error.
3. Click **Tắt giữ kết nối** (stop) to end the stream while keeping the app open.
4. Switch appearance with **Sáng/Tối** (Light/Dark) in the titlebar. This applies to the current session; the next launch — or the next Windows theme change — follows the system again.
5. **Minimize/Close:**
   - With **Start with Windows** enabled, both `—` and `×` (and Alt+F4) **hide the window to the tray**; keep-alive keeps running.
   - With it disabled, `—` minimizes to the taskbar and `×`/Alt+F4 exits.
6. **Quit completely:** **Menu → Thoát** (Quit) or right-click the tray icon → **Thoát**. With autostart on, `×` only hides to the tray.

### Tray and tray menu

- The tray icon appears only while **Start with Windows** is enabled; it may live in the hidden-icons overflow `▲` next to the clock.
- **Left-click** the tray icon to restore the window. **Right-click** to open the custom menu: **Mở Audio Keep-Alive, Ẩn xuống tray, Khởi động cùng Windows, Mở thư mục log, Ghi chẩn đoán & mở log, Thoát**.
- The tray menu matches the in-window Menu and always picks **Windows Light/Dark** (`AppsUseLightTheme`); it is independent of the window's manual Light/Dark switch.
- Menu controls: hover with the mouse; `↑`/`↓`/`Tab` to move; `Enter` to activate; `Esc` or click outside to dismiss.
- If the app is already running (even hidden), launching the shortcut/exe again wakes the existing window instead of starting a second instance.

### Command line and data files

| Command | Purpose |
| --- | --- |
| `AudioKeepAlive.exe` | Start normally (single instance). |
| `AudioKeepAlive.exe --autostart` | Used by the `HKCU\...\Run` value; with autostart enabled, starts hidden in the tray and resumes keep-alive. |
| `AudioKeepAlive.exe --scan` | Scan devices, write `logs\scan-latest.json` + `cli_scan`, print JSON when a console is available, then exit. |
| `AudioKeepAlive.exe --console` | Mirror logs to a terminal when launched from one (the release is a GUI-subsystem app). |
| `AudioKeepAlive.exe --console --scan` | Combine text logs and JSON output in a terminal. |

Data is stored under `AUDIO_KEEP_ALIVE_HOME` if set; otherwise in the compile-time project folder if it still exists, then in the executable's folder. Main files: `settings.json`, `logs\events.jsonl`, `logs\audio-keepalive.log`, `logs\scan-latest.json`. **Nothing is uploaded anywhere.**

### Disable autostart / uninstall

- Disable autostart: **Menu → Khởi động cùng Windows** (uncheck), or delete the `AudioKeepAlive` value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- Quit the app, delete the shortcut (if any) and the folder containing the exe/data. The app creates no service, driver or Programs & Features entry.

## Performance

Measured on one Windows 11 PC (14 logical CPUs) with an LG SP2 A2DP output at 48 kHz, before and after the optimisation pass:

| Metric | Before | Optimised |
| --- | --- | --- |
| Executable size | 12.0 MB | **5.6 MB** (−53%) |
| Working set, window visible and idle | 85.8 MB | **13–17 MB** after showing (may reach ~24–25 MB after dragging the window around) |
| Working set, hidden in tray | 85.7 MB | **4–6 MB** |
| Private commit | 64.1 MB | **63–65 MB** (the GPUI + Direct3D/GPU stack floor) |
| CPU, hidden in tray | ~1.0% of one core | **~0.3–0.6%** of one core (≈ 0.02–0.04% of total CPU on 14 threads) |
| CPU, window visible and idle | 1.09% of one core | **~0–2.3%** of one core; varies with load, sometimes 0% when covered |

- **Most efficient setup:** keep **Start with Windows** enabled, then close the window with `×` or `—` so the app lives in the tray. To release everything, choose **Menu → Thoát**.
- **Private commit ~63 MB** is baseline memory for GPUI + Direct3D; reducing it significantly would require replacing the UI stack. Working set (resident RAM) is where the biggest savings are.
- CPU measurements fluctuate with system load and interaction; continuously dragging the window can raise CPU temporarily. The tray menu only renders when opened (GDI+ is initialised on first use), adds ~40 KB to the exe and runs no timer while closed.
- **Size-optimized build:** the release uses `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`, `strip = true` — the executable drops from 10.6 MB (opt-level 3/thin LTO) to **5.6 MB** (−47%). The trade-off is that an unexpected panic aborts immediately instead of unwinding; features and RAM/CPU behaviour are unchanged.
- Raw measurements, noise and caveats: [TEST-REPORT.md](docs/TEST-REPORT.md) sections 11–13 *(Vietnamese)*.

## Architecture

```mermaid
flowchart LR
    UI["GPUI · main.rs<br/>4 states · menu · titlebar"]
    SC["scanner.rs<br/>device scan"]
    DV["devices.rs<br/>registry + Core Audio"]
    EN["engine.rs<br/>state machine · reconnect"]
    TR["tray.rs<br/>Win32 tray · GDI+ menu"]
    W["Windows Core Audio<br/>WASAPI shared 48 kHz"]
    BT["A2DP · speaker / headphones"]

    UI <-->|ScanCommand / AppEvent| SC
    SC --> DV
    UI <-->|EngineCommand / AppEvent| EN
    EN --> DV
    EN --> W --> BT
    UI <-->|AppEvent::Tray| TR
```

- **`engine.rs`** owns the 48 kHz stereo 32-bit float WASAPI shared-mode stream with a 200 ms buffer; an 80 ms loop feeds a looping 1-second waveform; the endpoint is checked every second using registry only; UI snapshots are sent once per second and heartbeats logged every 60 seconds.
- **`scanner.rs`** auto-scans every 5 seconds while the window is visible and pauses while hidden/minimized; **`devices.rs`** reads `MMDevices\Audio\Render`, `Enum\BTHENUM`, `BTHPORT`, joins entries by Bluetooth MAC and filters HFP-only phones.
- **`tray.rs`** runs its own thread and owns the tray icon (`Shell_NotifyIconW`) plus a GDI+ layered popup (palette from `theme.rs`, theme read from Windows). If the renderer fails, it falls back to the native Win32 menu.
- **`main.rs` / `theme.rs` / `icons.rs`** render the GPUI interface, the four states, the 220 ms Light/Dark animation and inline SVG icons.
- **`audio.rs`** reads the default endpoint, probes the mix format, builds the waveform and measures process CPU; **`logging.rs`** writes JSONL + text with rotation; **`winutil.rs`** handles autostart, single-instance, DWM, show/hide.
- No network code, no service, no driver: everything runs in one desktop process.

Full details: [ARCHITECTURE.md](docs/ARCHITECTURE.md) *(Vietnamese)*.

## Logging and troubleshooting

- **Menu → Ghi chẩn đoán & mở log** (or the tray menu) writes a `diagnostic_snapshot` and opens the log folder. **Menu → Mở thư mục log** opens it directly.
- JSONL log: `logs\events.jsonl`; text log: `logs\audio-keepalive.log`; latest scan: `logs\scan-latest.json`.
- Quick summary of a session in PowerShell:

```powershell
.\scripts\log-report.ps1
Get-Content .\logs\events.jsonl -Encoding UTF8 |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Select-Object -Last 20 ts,event,phase,detail,error |
  Format-Table -Wrap
```

| Symptom | What to do |
| --- | --- |
| Speaker still turns off | Check that Windows is not **Muted** and volume > 0; the firmware may ignore ultrasound — try `AudibleGuard` in `settings.json`; make sure the app is running and the PC is not asleep. |
| No tray icon | Enable **Menu → Khởi động cùng Windows**; on Windows 11 it often lives in the hidden-icons overflow `▲`. |
| `×` does not exit | Expected when autostart is on (`×` hides to tray). Use **Menu → Thoát** or tray menu → **Thoát**. |
| Launch says the app is already running | Only one instance is allowed; the existing window is woken, even if hidden. |
| SmartScreen warning | The release is unsigned; choose **More info → Run anyway** if downloaded from the official Releases page. |
| Speaker still turns off after exiting the app | The stream stops when the app exits; keep it in the tray instead of quitting to keep the device awake. |

Before posting logs to GitHub Issues, redact device names, MAC addresses, endpoint IDs or personal paths if you do not want them public. Full log reference: [LOGGING.md](docs/LOGGING.md) *(Vietnamese)*.

## Testing and limitations

- **14/14 unit tests pass** (`cargo test --bin AudioKeepAlive`), release builds with 0 warnings and full LTO + `opt-level="z"` + `panic="abort"`; verified on Windows 11 x64. The release uses `panic="abort"` (an unexpected panic stops the app immediately) and passed GUI/tray/stream smoke tests.
- Verified on a real **LG SP2(B2)** A2DP 48 kHz speaker: all four states, dropdown/menu, tray, autostart, Light/Dark themes and the custom tray menu; real 48 kHz WASAPI stream; 15–31 minute soaks on earlier builds with 0 errors or lost connections. Detailed report (Vietnamese, sanitized): [TEST-REPORT.md](docs/TEST-REPORT.md).
- **Every device behaves differently:** the idle timer lives in each speaker's/headphone's firmware. The app only keeps the input stream alive; it cannot prevent power-off from low battery, charging case, wear detection, the physical power button, PC sleep/hibernate, or firmware that ignores the signal.
- **Not fully verified:** other TWS models, other DPI/monitor setups, Windows 10, high-contrast modes/screen readers; the release is unsigned. Test on your own device before relying on it.

## Privacy

- **No network, telemetry, analytics or auto-update.** The app only reads/writes local data.
- It reads audio/Bluetooth registry keys and the Windows theme; it only writes `HKCU\...\Run\AudioKeepAlive` when you enable **Start with Windows**. No Administrator rights, no default-device or system-volume changes.
- Logs and `settings.json` stay on your machine and may contain device names, MAC addresses and endpoint IDs. This repository contains no `settings.json`, logs or real device data; some identifiers in the docs have been redacted.
- Nothing is sent anywhere; redact identifying details if you share logs.

## Contributing

- Bugs and feature requests: open [GitHub Issues](https://github.com/nct89/Audio-Keep-Alive/issues) with the app version, expected behaviour and a redacted log excerpt.
- Pull requests are welcome: run `cargo test --bin AudioKeepAlive` before submitting; keep changes focused, do not add telemetry/network access and do not commit personal data or real logs.
- The UI is currently Vietnamese-only; i18n, documentation and testing on other devices are all appreciated.
- By submitting a pull request, you agree to license your contribution under AGPL-3.0-or-later.

## License

[GNU Affero General Public License v3.0 or later (AGPL-3.0-or-later)](LICENSE) © 2026 nct89.

This is open-source software under AGPL-3.0-or-later. You may use, modify and distribute it — including commercially — provided you comply with AGPL: if you distribute modified versions or make the software available over a network, you must provide the corresponding source under AGPL. If you do not agree to these terms, you may not use the software. Full text: [LICENSE](LICENSE); copyright notice: [NOTICE](NOTICE).

## Credits

- UI: [GPUI](https://gpui.rs) (`gpui-x` 0.2.6); Windows API: [`windows`](https://crates.io/crates/windows) 0.62.2; registry: [`winreg`](https://crates.io/crates/winreg) 0.56.
- Logo and icon provided by the project owner; the `.ico` set is generated from `logo.png` by `scripts/make_icon.py`.
- The layout is inspired by **Defender Control v2.1** (layout/states only; no code or assets from that app are used and there is no Windows Defender disabling feature). The Light/Dark switch is inspired by a Fluent Design pattern.
- LG, HUAWEI, Soundcore and other product names are trademarks of their respective owners; this project is not affiliated with them.

<p align="center">
  <a href="https://github.com/nct89/Audio-Keep-Alive">GitHub</a> ·
  <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest">Releases</a> ·
  <a href="https://github.com/nct89/Audio-Keep-Alive/issues">Issues</a> ·
  <a href="LICENSE">AGPL-3.0-or-later</a>
</p>
