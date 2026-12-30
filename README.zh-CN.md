<div align="center">
  <img src="docs/screenshots/readme-banner-zh.png" alt="Audio Keep-Alive — 让蓝牙音箱与耳机保持在线">
  <p>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust"></a>
    <a href="#安装"><img src="https://img.shields.io/badge/Windows-11-0078D6?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 11"></a>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><img src="https://img.shields.io/badge/release-v1.0.1-0D7BD9?style=flat-square" alt="v1.0.1"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blueviolet?style=flat-square" alt="AGPL-3.0-or-later"></a>
  </p>
  <p>
    <a href="README.md">Tiếng Việt</a> · <a href="README.en.md">English</a> · <strong>简体中文</strong>
  </p>
  <p>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><b>下载</b></a> ·
    <a href="#视频演示">视频演示</a> ·
    <a href="#功能特性">功能特性</a> ·
    <a href="#界面截图">界面截图</a> ·
    <a href="#安装">安装</a> ·
    <a href="#使用方法">使用方法</a> ·
    <a href="#性能">性能</a> ·
    <a href="#常见问题">常见问题</a>
  </p>
</div>

**Audio Keep-Alive** 是一款采用 **Windows 11 Fluent Design** 风格、以 **Rust + GPUI** 编写的轻量级桌面应用。许多蓝牙回音壁和耳机在一段时间内没有音频输入就会自动关机（例如 LG SP2 在 15 分钟后自动断电）。本应用会向所选输出设备持续发送一条 **WASAPI 共享模式** 音频流（`48 kHz` 立体声 32 位浮点，`18 kHz @ −60 dBFS + 1 kHz @ −78 dBFS`），让设备保持唤醒——无需播放音乐，不独占音频，也不更改默认设备或系统音量。

- **下载：**[`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe)（约 5.6 MB，便携单文件，免安装）
- **技术文档 *(越南语)*：**[架构](docs/ARCHITECTURE.md) · [日志](docs/LOGGING.md) · [测试报告](docs/TEST-REPORT.md)

## 视频演示

<p align="center">
  <a href="https://github.com/nct89/Audio-Keep-Alive/blob/main/docs/demo/AudioKeepAlive-Showcase-28s.mp4">
    <img src="docs/screenshots/demo-preview.gif" alt="Audio Keep-Alive 28 秒演示视频">
  </a>
  <br>
  <sub>▶ <a href="https://github.com/nct89/Audio-Keep-Alive/blob/main/docs/demo/AudioKeepAlive-Showcase-28s.mp4"><b>观看完整 28 秒演示视频（60fps · 含配乐与鼠标点击音效）</b></a></sub>
</p>

## 功能特性

- **自动识别设备：**按 MAC 地址合并 Core Audio 渲染端点与已配对蓝牙设备，过滤仅含 HFP 的手机，并列出当前关机的已配对设备供提前选择。
- **四种状态与 24/7 自动恢复：**`关闭`、`保持连接`、`等待设备`、`扫描/错误`。设备断连时自动进入等待，并在恢复后以指数退避（`0.5 → 5 秒`，持续失败上限 `30 秒`）自动重连。
- **信号配置可选：**默认 `Ultrasonic`（几乎不可闻）；可在 `settings.json` 中切换 `AudibleGuard` 或 `Silence`。
- **Windows 11 Fluent 界面与紧凑托盘：**`560×312` 窗口配 `36 px` 分层标题栏、贴边 `46×36 px` 窗口控制按钮、统一 `32 px` 控件高度及 `220 ms` 浅色/深色平滑切换。GDI+ 自绘托盘菜单（`258×246`，去冗余标题）自动跟随 Windows 主题，并在资源管理器重启后自动恢复图标。
- **轻量、适合多周连续运行：**单个 `.exe`（约 5.6 MB），无需管理员权限，无服务/驱动，零联网/遥测；关闭时 `0 次唤醒/秒`，隐藏到托盘时 UI `0 次唤醒/秒`、内存 `4–6 MB`，支持运行中 `5 MB` 自动日志轮转。

## 界面截图

<p align="center">
  <img src="docs/screenshots/hero-dark.png" alt="Audio Keep-Alive — Windows 11 深色主题与托盘菜单">
</p>

<p align="center">
  <img src="docs/screenshots/feature-states.png" alt="四种状态：关闭、保持连接、等待设备、扫描中">
</p>

| 深色主题 | 浅色主题 |
|:---:|:---:|
| <img src="docs/screenshots/02-running.png" alt="保持连接 — 深色"> | <img src="docs/screenshots/07-light.png" alt="保持连接 — 浅色"> |

<details>
<summary>查看更多截图（设备列表、菜单、托盘、浅色总览）</summary>

| | |
|:---:|:---:|
| <img src="docs/screenshots/05-devices.png" alt="设备下拉框 — 深色"> | <img src="docs/screenshots/08-light-devices.png" alt="设备下拉框 — 浅色"> |
| <img src="docs/screenshots/06-menu.png" alt="窗口菜单 — 深色"> | <img src="docs/screenshots/09-tray-menu-dark.png" alt="托盘菜单 — 深色"> |
| <img src="docs/screenshots/10-tray-menu-light.png" alt="托盘菜单 — 浅色"> | <img src="docs/screenshots/taskbar-icon.png" alt="任务栏图标"> |

<p align="center">
  <img src="docs/screenshots/hero-light.png" alt="Audio Keep-Alive — Windows 11 浅色主题与托盘菜单">
</p>

</details>

## 安装

### 下载发布版（推荐）

1. 需要 **Windows 11 64 位** 及音频输出设备（蓝牙 A2DP 或有线音箱）。
2. 下载 [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe)（或前往 [Releases](https://github.com/nct89/Audio-Keep-Alive/releases/latest)），放入任意目录直接运行。
3. 发布版未签名，Windows SmartScreen 可能提示警告——若从本仓库官方 Releases 下载，选择 **更多信息 → 仍要运行** 即可。
4. `settings.json` 与 `logs\` 默认生成在 `.exe` 同目录；若放在只读目录（如 `Program Files`），请设置环境变量 `AUDIO_KEEP_ALIVE_HOME` 指向可写目录。

### 从源码构建

需要 **Rust stable（MSVC）** 以及 Visual Studio Build Tools + Windows SDK 10。

```powershell
git clone https://github.com/nct89/Audio-Keep-Alive.git
cd Audio-Keep-Alive
cargo test --bin AudioKeepAlive
cargo build --release --bin AudioKeepAlive
.\target\release\AudioKeepAlive.exe
```

也可以运行 `pwsh -File scripts\build.ps1` 自动完成测试（`16/16`）、构建并输出到 `dist\AudioKeepAlive.exe`。

## 使用方法

*（当前应用界面为越南语。）*

1. 在 **THIẾT BỊ ÂM THANH** 中选择目标音箱/耳机（刚开启设备可点 **Quét lại** 刷新），再点击 **Bật giữ kết nối**。
2. 点击 **Tắt giữ kết nối** 停止音频流；标题栏 **Sáng/Tối** 按钮可为当前会话切换浅色/深色主题。
3. **随 Windows 启动与系统托盘：**
   - 在 **Menu → Khởi động cùng Windows** 开关（写入 `HKCU\...\Run`，无需管理员权限）。托盘图标仅在开启此项时显示（常位于 Windows 11 右下角 `▲` 折叠区）。
   - 开启时，点击 `—`、`×` 或 `Alt+F4` 都会**隐藏到托盘**并保持音频流运行；彻底退出请使用 **Menu → Thoát** 或右键托盘图标 → **Thoát**。
   - 关闭时，`—` 最小化到任务栏，`×` 直接退出。
   - 左键点击托盘图标（或再次运行快捷方式）即可唤醒隐藏窗口；应用始终单实例运行。
4. **卸载：**取消勾选 **Khởi động cùng Windows**，彻底退出应用并删除 `.exe` 及数据目录即可。

<details>
<summary>命令行参数（CLI）与日志查看</summary>

| 命令 | 作用 |
| --- | --- |
| `AudioKeepAlive.exe --autostart` | 启动时隐藏到托盘并恢复保持连接（供 Windows Run 调用）。 |
| `AudioKeepAlive.exe --scan` | 扫描设备、写入 `logs\scan-latest.json`，有控制台时输出 JSON 后退出。 |
| `AudioKeepAlive.exe --console` | 将日志同步输出到当前终端（可与 `--scan` 组合）。 |

可通过 **Menu → Mở thư mục log** 打开日志目录，或通过 **Menu → Ghi chẩn đoán & mở log** 写入诊断快照。使用 PowerShell 快速汇总最近日志：

```powershell
.\scripts\log-report.ps1
```

完整日志格式参见 [docs/LOGGING.md](docs/LOGGING.md)。

</details>

## 性能

在 Windows 11（14 逻辑线程）与 LG SP2 A2DP 48 kHz 音箱上的实测对比：

| 指标 | 优化前 | 优化后 (`v1.0.1`) |
| --- | --- | --- |
| exe 体积 | 12.0 MB | **约 5.6 MB** |
| 工作集（窗口可见、空闲） | 85.8 MB | **13–17 MB** |
| 工作集（隐藏到托盘） | 85.7 MB | **4–6 MB** |
| 私有提交 | 64.1 MB | **63–65 MB** *(GPUI + Direct3D 基础内存)* |
| 关闭时的 UI / 引擎唤醒次数 | 约 19.2 次/秒 | **0 次/秒** |
| CPU（隐藏到托盘、运行中） | 约 1.0% 单核 | **约 0.3–0.6%** 单核 *(UI 0 次唤醒/秒)* |

> **建议：**开启 **随 Windows 启动** 并隐藏到托盘（`×` / `—`），可长期保持 4–6 MB 驻留内存与极低 CPU 占用。详情见 [ARCHITECTURE.md](docs/ARCHITECTURE.md) · [TEST-REPORT.md](docs/TEST-REPORT.md)。

## 架构概览

```mermaid
flowchart LR
    UI["GPUI · main.rs"] <--> SC["scanner.rs"] --> DV["devices.rs"]
    UI <--> EN["engine.rs"] --> DV
    EN --> W["WASAPI 48 kHz"] --> BT["A2DP · 音箱/耳机"]
    UI <--> TR["tray.rs · GDI+"]
```

## 常见问题

| 现象 | 处理方法 |
| --- | --- |
| 音箱仍自动关机 | 确认 Windows 未**静音**、音量 > 0 且电脑未休眠；可在 `settings.json` 中将 `signal_profile` 改为 `audible_guard`。 |
| 找不到托盘图标 | 开启 **Menu → Khởi động cùng Windows**，并查看时钟旁的 `▲` 隐藏图标区。 |
| 点 `×` 无法退出 | 开启自启动时属于正常行为（`×` 隐藏到托盘）；请使用 **Menu → Thoát** 或托盘右键 → **Thoát**。 |

## 限制与隐私

- **硬件限制：**应用仅保持音频输入流活跃，无法防止因电量耗尽、放回充电盒、佩戴检测、电脑睡眠/休眠或固件忽略信号造成的关机。已在 **LG SP2(B2)** A2DP 48 kHz 上实测验证，请先在你的设备上确认效果。
- **隐私：**零联网、无遥测、无统计、无自动更新。设置与日志仅存本地（在 GitHub Issues 分享日志前请自行遮盖设备名、MAC 地址或个人路径）。

## 参与贡献与许可证

- 反馈与 PR：[GitHub Issues](https://github.com/nct89/Audio-Keep-Alive/issues)。提交 PR 前请运行 `cargo test --bin AudioKeepAlive`，不要提交个人数据或真实日志。
- 许可证：[AGPL-3.0-or-later](LICENSE) © 2026 nct89（另见 [NOTICE](NOTICE)）。
