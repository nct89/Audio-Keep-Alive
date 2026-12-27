<div align="center">
  <img src="docs/screenshots/app-icon.png" width="96" alt="Audio Keep-Alive">
  <h1>Audio Keep-Alive</h1>
  <p><strong>用几乎无声的音频流，让蓝牙音箱和耳机保持在线。</strong></p>
  <p>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust"></a>
    <a href="#安装"><img src="https://img.shields.io/badge/Windows-11-0078D6?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 11"></a>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><img src="https://img.shields.io/badge/version-v1.0.0-0D7BD9?style=flat-square" alt="v1.0.0"></a>
    <a href="#安装"><img src="https://img.shields.io/badge/portable_exe-5.6_MB-2A955D?style=flat-square" alt="5.6 MB"></a>
    <a href="#测试与限制"><img src="https://img.shields.io/badge/tests-14_passing-2A955D?style=flat-square" alt="14 tests"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blueviolet?style=flat-square" alt="AGPL-3.0-or-later"></a>
  </p>
  <p>
    <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <strong>简体中文</strong>
  </p>
  <p>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><b>下载发布版</b></a> ·
    <a href="#为什么">为什么？</a> ·
    <a href="#功能">功能</a> ·
    <a href="#界面截图">界面截图</a> ·
    <a href="#安装">安装</a> ·
    <a href="#使用方法">使用方法</a> ·
    <a href="#性能">性能</a> ·
    <a href="#架构">架构</a> ·
    <a href="#日志与排查">日志</a> ·
    <a href="#测试与限制">测试</a> ·
    <a href="#参与贡献">参与贡献</a>
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/hero-dark.png" alt="Audio Keep-Alive — 深色主题和托盘菜单">
</p>

**Audio Keep-Alive** 是一款用 **Rust + GPUI** 编写的 **Windows 11** 桌面应用。没有播放音乐或视频时，许多蓝牙音箱和耳机在一段时间没有输入信号后会自动关机（例如 LG SP2 在 15 分钟后自动关机）。Audio Keep-Alive 会向所选输出设备发送一条**几乎无声的 WASAPI 共享模式音频流**，让设备保持唤醒——不需要打开音乐，不独占音频，也不会更改默认设备或系统音量。

- **下载：**[`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe)（约 5.6 MB，便携版，无需安装）
- **平台：**Windows 11 64 位 · **技术栈：**Rust (GPUI) · **许可证：**AGPL-3.0-or-later · **版本：**v1.0.0
- **详细文档：**[架构](docs/ARCHITECTURE.md) · [日志](docs/LOGGING.md) · [测试报告](docs/TEST-REPORT.md) *(越南语)*

## 为什么

- 许多回音壁和蓝牙音箱的固件带有空闲计时器：连续 X 分钟没有音频输入就自动断电。Windows 没有标准 API 或 AVRCP 指令可以关闭这个计时器。
- 应用会打开一条 **48 kHz、立体声、32 位浮点的 WASAPI 共享模式音频流**，播放 **18 kHz @ −60 dBFS + 1 kHz @ −78 dBFS** 的信号（`Ultrasonic` 配置）。该信号几乎听不见，但足以让音频/蓝牙层认为设备正在播放。
- 因为使用共享模式，其他应用的音乐和视频仍可正常播放。应用**不会**调用 `SetDefaultEndpoint`，不会更改音量或静音，不会使用独占模式，也不会打开麦克风。
- 应用无法阻止因电量耗尽、充电盒、佩戴检测、实体电源键、电脑睡眠或固件忽略信号而导致的关机——详见[测试与限制](#测试与限制)。

## 功能

- **自动发现设备：**读取渲染端点和已配对的蓝牙设备，按 MAC 地址合并，并过滤只有 HFP 的手机；已配对但暂时关闭的设备也会列出，方便提前选择。
- **四种清晰状态：**OFF（关闭）、KEEP-ALIVE ON（保持连接）、WAITING（等待设备）、SCANNING/ERROR（扫描/错误）。
- **自动恢复：**端点丢失 → 等待 → 设备回来后自动重新打开；打开失败时按 0.5 → 1 → 2 → 4 → 5 秒退避重试。
- **几乎无声的信号：**默认 `Ultrasonic`；可在 `settings.json` 中改用 `AudibleGuard` 或 `Silence`。
- **GPUI 界面：**560×360 窗口、对齐的 Logo/标题栏、设备下拉框和菜单；**浅色/深色**按钮带 220 ms 动画，默认跟随 Windows。
- **风格一致的托盘菜单：**用 GDI+ 绘制的弹出菜单，与窗口内菜单同款（标题、图标、勾选、悬停、圆角、阴影），并跟随 Windows 的浅色/深色模式。
- **托盘 + 随 Windows 启动：**只有开启自启动时才显示托盘图标；用 `--autostart` 启动时会直接隐藏到托盘；开启自启动后，`×` 和 `—` 都会隐藏到托盘；可通过托盘图标或桌面快捷方式重新打开。
- **资源占用低：**引擎循环 80 ms，每秒仅用注册表检查端点，自动扫描每 5 秒一次且隐藏时暂停，隐藏时不重绘 UI，隐藏/启动时裁剪工作集；发布版使用 `opt-level="z"`、完整 LTO 和 `panic="abort"`。
- **轻量：**单个便携 `.exe`，约 5.6 MB；无安装程序、无服务/驱动、不需要管理员权限、不联网、无遥测。
- **结构化日志：**JSONL + 文本、5 MB 轮转、每 60 秒心跳、系统诊断信息，以及 `--scan` / `--console` 命令行模式。

<p align="center">
  <img src="docs/screenshots/feature-states.png" alt="四种状态：OFF、KEEP-ALIVE ON、WAITING FOR DEVICE、SCANNING">
</p>

## 界面截图

以下均为应用的真实截图（当前界面语言为越南语）；顶部主视觉和下方图片由真实截图合成。

| 深色主题 | 浅色主题 |
|:---:|:---:|
| <img src="docs/screenshots/02-running.png" alt="正在保持连接 — 深色"> | <img src="docs/screenshots/07-light.png" alt="正在保持连接 — 浅色"> |
| <img src="docs/screenshots/05-devices.png" alt="设备下拉框 — 深色"> | <img src="docs/screenshots/08-light-devices.png" alt="设备下拉框 — 浅色"> |
| <img src="docs/screenshots/06-menu.png" alt="窗口内菜单 — 深色"> | <img src="docs/screenshots/09-tray-menu-dark.png" alt="托盘菜单 — 深色"> |
| <img src="docs/screenshots/10-tray-menu-light.png" alt="托盘菜单 — 浅色"> | <img src="docs/screenshots/app-icon.png" width="128" alt="应用图标"> |

<p align="center">
  <img src="docs/screenshots/hero-light.png" alt="Audio Keep-Alive — 浅色主题和托盘菜单">
</p>

| 图标 | 尺寸 | 任务栏 |
|:---:|:---:|:---:|
| <img src="docs/screenshots/app-icon.png" width="96" alt="应用图标"> | <img src="docs/screenshots/icon-sizes.png" width="300" alt="图标尺寸"> | <img src="docs/screenshots/taskbar-icon.png" alt="任务栏图标"> |

## 安装

### 下载发布版（推荐）

1. 需要 **Windows 11 64 位**，以及一个正在使用的音频输出设备（蓝牙 A2DP 或有线音箱）。
2. 下载 [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe)（约 5.6 MB），或打开 [Releases 页面](https://github.com/nct89/Audio-Keep-Alive/releases/latest)。
3. 将文件放到任意文件夹直接运行。无需安装程序，也不需要管理员权限。
4. 发布版**没有代码签名**，Windows SmartScreen 可能会提示。如果你是从本仓库的官方 Releases 页面下载的，选择 **更多信息 → 仍要运行** 即可。

便携模式下，`settings.json` 和 `logs\` 文件夹会创建在 exe 所在目录（需要该目录可写）。如果把 exe 放在 `Program Files` 等只读位置，请把环境变量 `AUDIO_KEEP_ALIVE_HOME` 指向可写文件夹。

### 从源码构建

需要：**Rust stable（MSVC）**、Visual Studio Build Tools + Windows SDK 10、Windows 11 x64。已在 Rust 1.97.1 上测试。

```powershell
git clone https://github.com/nct89/Audio-Keep-Alive.git
cd Audio-Keep-Alive

cargo test --bin AudioKeepAlive
cargo build --release --bin AudioKeepAlive
.\target\release\AudioKeepAlive.exe
```

也可以使用自带脚本（测试 + 构建 + 复制到 `dist\AudioKeepAlive.exe`）：

```powershell
pwsh -File scripts\build.ps1
```

- `scripts\make_icon.py` 从 `logo.png` 重新生成图标集（需要 Python + Pillow）。
- `scripts\log-report.ps1` 汇总最近一次日志会话，便于排查问题。
- 从源码构建时，运行数据默认保存在仓库目录（已在 `.gitignore` 中忽略）；可设置 `AUDIO_KEEP_ALIVE_HOME` 改到其他位置。

## 使用方法

1. 启动应用。在 **THIẾT BỊ ÂM THANH**（音频设备）中选择目标音箱/耳机；如果刚开启设备，请点击 **Quét lại**（重新扫描）。
2. 点击 **Bật giữ kết nối**（开始保持连接）。绿色标题表示正在保持；琥珀色标题表示正在等待设备、扫描、打开音频流或出错。
3. 点击 **Tắt giữ kết nối**（停止）可停止音频流，同时保持应用打开。
4. 使用标题栏中的 **Sáng/Tối**（浅色/深色）切换外观。该选择只对当前会话生效；下次启动或 Windows 更改主题后会重新跟随系统。
5. **最小化/关闭：**
   - 开启 **Khởi động cùng Windows**（随 Windows 启动）时，`—` 和 `×`（以及 Alt+F4）都会**隐藏窗口到托盘**，保持连接继续运行。
   - 关闭该选项时，`—` 最小化到任务栏，`×`/Alt+F4 退出应用。
6. **完全退出：**使用 **Menu → Thoát**（退出）或右键托盘图标 → **Thoát**。开启自启动时，`×` 只会隐藏到托盘。

### 托盘和托盘菜单

- 只有在开启 **随 Windows 启动** 时才显示托盘图标；图标可能位于时钟旁隐藏图标区 `▲` 中。
- **左键**托盘图标：恢复窗口。**右键**：打开自绘菜单，包含 **Mở Audio Keep-Alive（打开）、Ẩn xuống tray（隐藏到托盘）、Khởi động cùng Windows（随 Windows 启动）、Mở thư mục log（打开日志文件夹）、Ghi chẩn đoán & mở log（写入诊断并打开日志）、Thoát（退出）**。
- 托盘菜单与窗口内菜单风格一致，并始终根据 **Windows 的浅色/深色**（`AppsUseLightTheme`）切换；它不受窗口内手动浅色/深色切换影响。
- 菜单操作：鼠标悬停；`↑`/`↓`/`Tab` 选择；`Enter` 执行；`Esc` 或点击外部关闭。
- 如果应用已在运行（即使隐藏），再次运行快捷方式或 exe 会唤醒已有窗口，而不是启动第二个实例。

### 命令行和数据文件

| 命令 | 作用 |
| --- | --- |
| `AudioKeepAlive.exe` | 正常启动（单实例）。 |
| `AudioKeepAlive.exe --autostart` | 供 `HKCU\...\Run` 调用；若自启动已开启，则启动时隐藏到托盘并恢复保持连接。 |
| `AudioKeepAlive.exe --scan` | 扫描设备，写入 `logs\scan-latest.json` + `cli_scan`，有控制台时输出 JSON，然后退出。 |
| `AudioKeepAlive.exe --console` | 从终端启动时把日志同时输出到终端（发布版是 GUI 子系统程序）。 |
| `AudioKeepAlive.exe --console --scan` | 同时在终端输出文本日志和 JSON。 |

数据保存在 `AUDIO_KEEP_ALIVE_HOME`（如果设置）；否则优先使用编译时的项目目录（如果仍存在），再退回 exe 所在目录。主要文件：`settings.json`、`logs\events.jsonl`、`logs\audio-keepalive.log`、`logs\scan-latest.json`。**不会向网络发送任何数据。**

### 关闭自启动 / 卸载

- 关闭自启动：**Menu → Khởi động cùng Windows**（取消勾选），或删除 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` 下的 `AudioKeepAlive` 值。
- 退出应用，删除快捷方式（如有）以及 exe/数据所在文件夹。应用不会创建服务、驱动或“程序和功能”条目。

## 性能

在一台 Windows 11 电脑（14 个逻辑 CPU）上使用 LG SP2 A2DP 48 kHz 输出测量，对比优化前后：

| 指标 | 优化前 | 优化后 |
| --- | --- | --- |
| exe 体积 | 12.0 MB | **5.6 MB**（−53%） |
| 窗口显示且空闲时的工作集 | 85.8 MB | 刚显示时 **13–17 MB**（反复拖动窗口后可能约 24–25 MB） |
| 隐藏到托盘时的工作集 | 85.7 MB | **4–6 MB** |
| 私有提交 | 64.1 MB | **63–65 MB**（GPUI + Direct3D/GPU 栈的下限） |
| 隐藏到托盘时的 CPU | 约 1.0% 单核 | **约 0.3–0.6%** 单核（14 线程下约占总 CPU 的 0.02–0.04%） |
| 窗口显示且空闲时的 CPU | 1.09% 单核 | **约 0–2.3%** 单核；随负载波动，被遮挡时有时为 0% |

- **最省资源的方式：**开启 **随 Windows 启动**，然后用 `×` 或 `—` 关闭窗口，让应用留在托盘。需要彻底释放时使用 **Menu → Thoát**。
- **私有提交约 63 MB** 是 GPUI + Direct3D 的基础开销；要进一步大幅降低需要更换 UI 技术栈。工作集（实际驻留内存）才是本次降幅最大的部分。
- CPU 测量会随系统负载和操作明显波动；持续拖动窗口会让 CPU 暂时升高。托盘菜单只在打开时绘制（首次使用时初始化 GDI+），只让 exe 增加约 40 KB，关闭后不运行计时器。
- **体积优化：**发布版使用 `opt-level = "z"`、`lto = "fat"`、`panic = "abort"`、`strip = true`，exe 从 10.6 MB（opt-level 3/thin LTO）降至 **5.6 MB**（−47%）。代价是发生意外 panic 时立即中止而不是 unwind；功能和内存/CPU 行为不变。
- 原始测量、噪声和限制：[TEST-REPORT.md](docs/TEST-REPORT.md) 第 11–13 节 *(越南语)*。

## 架构

```mermaid
flowchart LR
    UI["GPUI · main.rs<br/>4 种状态 · 菜单 · 标题栏"]
    SC["scanner.rs<br/>设备扫描"]
    DV["devices.rs<br/>注册表 + Core Audio"]
    EN["engine.rs<br/>状态机 · 重连"]
    TR["tray.rs<br/>Win32 托盘 · GDI+ 菜单"]
    W["Windows Core Audio<br/>WASAPI 共享模式 48 kHz"]
    BT["A2DP · 音箱/耳机"]

    UI <-->|ScanCommand / AppEvent| SC
    SC --> DV
    UI <-->|EngineCommand / AppEvent| EN
    EN --> DV
    EN --> W --> BT
    UI <-->|AppEvent::Tray| TR
```

- **`engine.rs`** 持有一条 WASAPI 共享模式 48 kHz 立体声 32 位浮点流，缓冲区 200 ms；80 ms 循环写入循环播放的 1 秒波形；每秒只用注册表检查端点；每秒发送一次 UI 快照，每 60 秒记录心跳。
- **`scanner.rs`** 在窗口可见时每 5 秒自动扫描，隐藏/最小化时暂停；**`devices.rs`** 读取 `MMDevices\Audio\Render`、`Enum\BTHENUM`、`BTHPORT`，按蓝牙 MAC 合并，并过滤仅支持 HFP 的手机。
- **`tray.rs`** 使用独立线程，负责托盘图标（`Shell_NotifyIconW`）和 GDI+ 分层弹出菜单（调色板来自 `theme.rs`，主题从 Windows 读取）。如果绘制失败，会退回原生 Win32 菜单。
- **`main.rs` / `theme.rs` / `icons.rs`** 负责 GPUI 界面、四种状态、220 ms 浅色/深色动画和内联 SVG 图标。
- **`audio.rs`** 读取默认端点、探测混音格式、生成波形并统计进程 CPU；**`logging.rs`** 写 JSONL + 文本并轮转；**`winutil.rs`** 处理自启动、单实例、DWM、显示/隐藏窗口。
- 没有网络代码、没有服务、没有驱动：所有功能都在一个桌面进程中完成。

完整细节：[ARCHITECTURE.md](docs/ARCHITECTURE.md) *(越南语)*。

## 日志与排查

- **Menu → Ghi chẩn đoán & mở log**（或托盘菜单）会写入 `diagnostic_snapshot` 并打开日志文件夹。**Menu → Mở thư mục log** 可直接打开。
- JSONL 日志：`logs\events.jsonl`；文本日志：`logs\audio-keepalive.log`；最近一次扫描：`logs\scan-latest.json`。
- 在 PowerShell 中快速汇总一次会话：

```powershell
.\scripts\log-report.ps1
Get-Content .\logs\events.jsonl -Encoding UTF8 |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Select-Object -Last 20 ts,event,phase,detail,error |
  Format-Table -Wrap
```

| 现象 | 处理方法 |
| --- | --- |
| 音箱仍然自动关机 | 检查 Windows 是否静音、音量是否大于 0；固件可能忽略超声波——可尝试 `settings.json` 中的 `AudibleGuard`；确认应用正在运行且电脑没有睡眠。 |
| 没有托盘图标 | 开启 **Menu → Khởi động cùng Windows**；Windows 11 中图标通常位于隐藏图标区 `▲`。 |
| 点 `×` 不退出 | 开启自启动时这是正常行为（`×` 隐藏到托盘）。使用 **Menu → Thoát** 或托盘菜单 → **Thoát**。 |
| 启动时提示应用已在运行 | 应用只允许单实例；已有窗口（即使隐藏）会被唤醒。 |
| SmartScreen 警告 | 发布版未签名；如果是从官方 Releases 页面下载，选择 **更多信息 → 仍要运行**。 |
| 退出应用后音箱关机 | 退出应用会停止音频流；需要继续唤醒时请隐藏到托盘而不是退出。 |

在 GitHub Issues 发布日志前，如果不想公开设备名、MAC 地址、端点 ID 或个人路径，请先删除或遮盖。完整日志事件说明：[LOGGING.md](docs/LOGGING.md) *(越南语)*。

## 测试与限制

- **14/14 单元测试通过**（`cargo test --bin AudioKeepAlive`），发布版 0 警告，使用完整 LTO + `opt-level="z"` + `panic="abort"`；在 Windows 11 x64 上验证。发布版使用 `panic="abort"`（意外 panic 时应用立即停止），并已通过 GUI/托盘/音频流冒烟测试。
- 已在真实 **LG SP2(B2)** A2DP 48 kHz 音箱上验证：四种状态、下拉框/菜单、托盘、自启动、浅色/深色主题和自绘托盘菜单；真实 48 kHz WASAPI 流；较早版本连续运行 15–31 分钟，0 错误/0 断连。详细报告（越南语，已匿名化）：[TEST-REPORT.md](docs/TEST-REPORT.md)。
- **不同设备行为不同：**空闲计时器位于各音箱/耳机固件中。应用只负责保持输入音频流，无法阻止低电量、充电盒、佩戴检测、实体电源键、电脑睡眠/休眠或固件忽略信号造成的关机。
- **尚未完整验证：**其他 TWS 型号、其他 DPI/多显示器配置、Windows 10、高对比度模式/屏幕阅读器；发布版未签名。请先在自己的设备上测试后再长期依赖。

## 隐私与权限

- **没有网络、遥测、统计或自动更新。**应用只读写本地数据。
- 应用读取音频/蓝牙注册表项和 Windows 主题；只有在你开启 **随 Windows 启动** 时才写入 `HKCU\...\Run\AudioKeepAlive`。不需要管理员权限，不修改默认设备或系统音量。
- 日志和 `settings.json` 保存在你的电脑上，可能包含设备名、MAC 地址和端点 ID。本仓库不包含 `settings.json`、日志或真实设备数据；文档中的部分标识已做匿名化处理。
- 不会向外发送任何数据；分享日志时请自行遮盖识别信息。

## 参与贡献

- 错误报告和功能建议：请在 [GitHub Issues](https://github.com/nct89/Audio-Keep-Alive/issues) 提交，并附上版本、预期行为和已遮盖敏感信息的日志片段。
- 欢迎 Pull Request：提交前请运行 `cargo test --bin AudioKeepAlive`；保持改动聚焦，不要加入遥测/网络访问，也不要把个人数据或真实日志提交到仓库。
- 当前界面仅支持越南语；欢迎改进国际化、文档以及在其他设备上的测试。
- 提交 Pull Request 即表示你同意以 AGPL-3.0-or-later 许可你的贡献。

## 许可证

[GNU Affero 通用公共许可证第 3 版或更新版本（AGPL-3.0-or-later）](LICENSE) © 2026 nct89。

本软件是依据 AGPL-3.0-or-later 发布的开源软件。你可以使用、修改和分发（包括商业用途），但必须遵守 AGPL：如果你分发修改版本或通过网络提供本软件，必须按照 AGPL 公开相应的源代码。如果你不同意这些条款，则不得使用本软件。完整文本见 [LICENSE](LICENSE)；版权声明见 [NOTICE](NOTICE)。

## 致谢

- 界面：[GPUI](https://gpui.rs)（`gpui-x` 0.2.6）；Windows API：[`windows`](https://crates.io/crates/windows) 0.62.2；注册表：[`winreg`](https://crates.io/crates/winreg) 0.56。
- Logo 和图标由项目所有者提供；`.ico` 图标集由 `scripts/make_icon.py` 从 `logo.png` 生成。
- 界面布局参考 **Defender Control v2.1**（仅布局/状态设计，未使用其代码或资源，也不包含关闭 Windows Defender 的功能）。浅色/深色开关参考 Fluent Design 样式。
- LG、HUAWEI、Soundcore 等产品名称是其各自所有者的商标；本项目与这些厂商无关。

<p align="center">
  <a href="https://github.com/nct89/Audio-Keep-Alive">GitHub</a> ·
  <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest">Releases</a> ·
  <a href="https://github.com/nct89/Audio-Keep-Alive/issues">Issues</a> ·
  <a href="LICENSE">AGPL-3.0-or-later</a>
</p>
