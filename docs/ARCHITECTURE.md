# Kiến trúc Audio Keep-Alive v1.0.0

> Tài liệu kỹ thuật chi tiết (tiếng Việt). Một số định danh thiết bị và đường dẫn cá nhân đã được ẩn danh trước khi công bố.


Tài liệu này mô tả hệ thống đang chạy tại `C:\path\to\audio-keep-alive` (Rust + GPUI, Windows 11 x64). Mục tiêu: giữ một thiết bị âm thanh đầu ra (đặc biệt là loa/tai nghe Bluetooth A2DP) luôn có tín hiệu đầu vào để firmware không tắt nguồn vì không có audio.

## 1. Phạm vi và nguyên tắc thiết kế

- **Một tiến trình desktop duy nhất**, không service, không driver, không cài đặt hệ thống, không cần quyền Admin.
- **Không độc quyền thiết bị**: WASAPI shared mode, nên Chrome/YouTube/Spotify vẫn phát bình thường và app không thay đổi thiết bị mặc định hay âm lượng.
- **Tín hiệu gần như im lặng**: một vòng 1 giây gồm 18 kHz ở -60 dBFS cộng 1 kHz ở -78 dBFS (profile `Ultrasonic`, đã kiểm chứng trên LG SP2). Có thể đổi profile trong `settings.json` (`AudibleGuard`, `Silence`).
- **Tự phục hồi**: mất endpoint thì dừng stream, chuyển sang `Waiting`; endpoint trở lại thì tự mở lại stream. Mở thất bại thì thử lại với backoff 0.5 → 1 → 2 → 4 → 5 giây.
- **Quan sát được từ mã nguồn**: mọi hành động UI, scan, chuyển trạng thái engine, mở/đóng stream, lỗi và heartbeat đều ghi log có cấu trúc. Xem [LOGGING.md](LOGGING.md).
- **Không telemetry, không kết nối mạng**; toàn bộ dữ liệu nằm trong thư mục dự án.

## 2. Sơ đồ khối

```
┌───────────────────────────── GPUI UI thread ─────────────────────────────┐
│  main.rs / AppView                                                        │
│  - 4 trạng thái giao diện: TẮT, ĐANG GIỮ KẾT NỐI, ĐANG CHỜ, LỖI/QUÉT    │
│  - nút Bật/Tắt, chọn thiết bị, Quét lại, menu, titlebar                   │
│  - nhận AppEvent qua pump 150 ms; gửi lệnh qua mpsc                       │
└───────────────┬───────────────────────────────────────────▲──────────────┘
                │ ScanCommand                                │ AppEvent::Devices
                ▼                                           │
┌──────────────────────── device-scanner thread ─────────────┴──────────────┐
│  scanner.rs: quét thủ công (UI) / tự động mỗi 5 s (tạm dừng khi ẩn)       │
│  devices.rs: đọc registry + Core Audio, ghép endpoint ↔ Bluetooth MAC      │
└────────────────────────────────────────────────────────────────────────────┘
                │ EngineCommand::Start/Stop/Shutdown       ▲ AppEvent::Engine
                ▼                                           │
┌──────────────────────── keepalive-engine thread ──────────┴──────────────┐
│  engine.rs: state machine Off/Starting/Running/Waiting/Error               │
│  - poll endpoint 1 s (registry-only), vòng lặp 80 ms, snapshot UI 1 s       │
│  - heartbeat 60 s; UI không vẽ lại khi cửa sổ ẩn/thu nhỏ                  │
│  audio.rs: WasapiStream (shared mode) + Waveform 1 s                       │
└────────────────────────────────────────────────────────────────────────────┘
                │
                ▼
        Windows Core Audio ──► Bluetooth A2DP ──► loa/tai nghe
```

Các kênh đều là `std::sync::mpsc`:

| Kênh | Kiểu | Hướng |
| --- | --- | --- |
| `scan_tx` / `ScanCommand` | `Scan { seq, reason }` | UI → scanner |
| `engine_tx` / `EngineCommand` | `Start { device, profile }`, `Stop`, `Shutdown` | UI → engine |
| `incoming` / `AppEvent` | `Devices { seq, manual, reason, result, duration_ms }`, `Engine(EngineSnapshot)`, `Tray(TrayAction)` | workers → UI |

UI không gọi API WASAPI trực tiếp; engine sở hữu `WasapiStream` và vòng đời stream. Scanner và engine chạy thread riêng nên thao tác registry/COM hoặc chờ thiết bị không làm treo giao diện.

Ngoài ba khối trên còn có thread **`system-tray`** (`src/tray.rs`): sở hữu cửa sổ ẩn `AudioKeepAliveTrayWindow` (icon + callback chuột) và cửa sổ popup layered `AudioKeepAliveTrayMenu` (menu chuột phải tự vẽ bằng GDI+). Thread này gửi `AppEvent::Tray(TrayAction)` lên UI cho Mở/Ẩn/Thoát/bật-tắt autostart/mở log/ghi chẩn đoán; xem mục 15.2 và 17.

## 3. Các module

| File | Trách nhiệm |
| --- | --- |
| `src/main.rs` | `AppView`, render giao diện Sáng/Tối, nút chuyển theme có animation, titlebar logo mới + caption 34 px, xử lý click, menu/dropdown, chính sách ẩn xuống tray khi đóng/thu nhỏ, pump chỉ xử lý khi có sự kiện, trim working set lúc khởi động, CLI `--scan`, khởi tạo/kết thúc. |
| `src/theme.rs` | `ThemeMode`, `Palette` `LIGHT`/`DARK`, ánh xạ `WindowAppearance` → theme, `Palette::lerp`/`lerp_color` cho animation 220 ms, kích thước cửa sổ 560×360. |
| `src/icons.rs` | Icon SVG nội tuyến (bluetooth, loa, tai nghe, play/pause/stop, refresh, menu, check, sun/moon…), tô màu theo ngữ cảnh; `icon()` có căn dọc quang học 1.5 px cho icon đứng trước chữ, `icon_centered()` cho nút min/close. |
| `src/logging.rs` | Logger có cấu trúc: JSONL + text, session, seq, flush từng dòng, xoay vòng, mirror ra console khi bật. |
| `src/settings.rs` | `AppSettings`, `SignalProfile`, đường dẫn `app_home`, đọc/ghi settings nguyên tử, log lỗi cấu hình. |
| `src/devices.rs` | Quét `MMDevices\Audio\Render` + `Enum\BTHENUM` + `BTHPORT`; phân loại loa/tai nghe, lọc điện thoại, ánh xạ MAC ↔ endpoint, chẩn đoán powercfg, resolve endpoint đang hoạt động. `read_render_endpoints(true)` cho UI (đủ tên/mặc định/sample rate); `read_render_endpoints(false)` cho engine (chỉ registry: DeviceState + interface path/MAC, không gọi Core Audio). |
| `src/audio.rs` | COM khởi tạo, đọc endpoint mặc định, probe sample rate, tạo `Waveform`, mở/ghi/dừng `WasapiStream`, đo CPU tiến trình. |
| `src/engine.rs` | State machine, poll thiết bị nhẹ mỗi 1 s, vòng lặp 80 ms, backoff, reconnect, snapshot cho UI mỗi 1 s và log chuyển trạng thái. |
| `src/scanner.rs` | Thread quét; manual luôn báo kết quả + giữ trạng thái “Đang quét” tối thiểu 320 ms; auto mỗi 5 s, bỏ qua khi cửa sổ không active, chỉ báo khi danh sách thiết bị đổi. |
| `src/events.rs` | `AppEvent` (Devices/Engine/Tray) và `TrayAction {Show, Hide, Quit, ToggleAutostart, OpenLogs, WriteDiagnostics}`. |
| `src/tray.rs` | Thread tray Win32: cửa sổ ẩn `AudioKeepAliveTrayWindow`, `Shell_NotifyIconW` (resource icon ID 1), callback → `AppEvent::Tray`; menu chuột phải tự vẽ bằng GDI+ (`AudioKeepAliveTrayMenu`, WS_EX_LAYERED, theo theme Windows, fallback menu gốc); thêm/gỡ icon theo autostart, xử lý Explorer restart. |
| `src/winutil.rs` | Single-instance mutex, autostart HKCU Run, mở Sound Settings/thư mục log, ẩn/hiện/foreground cửa sổ chính (`ShowWindow`), `main_window_active()` (visible && !iconic), `trim_working_set()` (SetProcessWorkingSetSize), bo góc + viền DWM sáng/tối, hộp thoại “đang chạy”. |
| `build.rs`, `assets/` | Sinh và nhúng icon resource ID 1 (`assets/audio-keep-alive.ico`) vào exe bằng `embed-resource`; nguồn là `logo.png` + `scripts/make_icon.py`. |

## 4. Luồng khởi động và kết thúc

### Khởi động

1. `main()` khởi tạo logger vào `<app_home>\logs`; ghi `logging_started` rồi `app_boot` (version, exe, cwd, args, `console`, log_dir).
2. Nếu có `--scan`: quét, ghi `logs\scan-latest.json`, log `cli_scan`, in JSON nếu có console, ghi `app_exit reason=cli_scan`, thoát. Không mở cửa sổ, không cần single-instance.
3. Nếu không phải `--scan`: giành named mutex `Local\AudioKeepAlive.GPUI`. Nếu đã có instance: log `second_instance_blocked`, hiện hộp thoại và thoát.
4. `application().run(...)`: đăng ký `on_window_closed` → nếu không còn cửa sổ thì log `window_closed`, `app_exit reason=window_closed`, `cx.quit()`.
5. Mở cửa sổ không resize, kích thước cố định 560×360, titlebar trong suốt; tạo `AppView`.
6. `AppView::new`:
   - đọc `settings.json` (`settings_loaded` / `settings_default` / lỗi tương ứng);
   - đọc `window.appearance()` của GPUI → `ThemeMode` ban đầu; ghi `theme_initial`; đăng ký `observe_window_appearance` để tự đổi theme khi Windows đổi và ghi `theme_changed source=system`;
   - tạo các kênh, spawn scanner + engine, spawn thread tray (`tray::spawn(events_tx, autostart)`) — icon tray chỉ bật khi autostart đang bật;
   - đặt `phase=Starting` nếu settings `enabled=true`, `auto_start_pending=enabled`;
   - bắt đầu `pump(cx)` (chỉ gọi `this.update` khi có event; tick rỗng 150 ms không đánh thức foreground) và gửi scan khởi động (`reason="startup"`);
   - đăng ký `on_window_should_close` để Alt+F4/WM_CLOSE ẩn xuống tray khi autostart bật (trừ khi đang thoát chủ động);
   - ghi `app_view_ready`.
   - spawn thread `startup-trim`: sau 10 giây, **chỉ khi cửa sổ đang active**, gọi `trim_working_set()` (giảm working set sau lần render đầu); không trim nếu cửa sổ đang minimized.
7. `apply_round_corners()` gọi `DwmSetWindowAttribute(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND)`, log `window_corners_applied`; cửa sổ được kích hoạt.
8. Nếu app được Windows khởi động với `--autostart` **và** autostart còn bật: sau khi tạo cửa sổ, gọi `ShowWindow(SW_HIDE)` + log `started_hidden_to_tray`; không activate. Icon tray (đã thêm ở bước 6) là lối vào cửa sổ. Trường hợp mở bình thường: `cx.activate(true)`.
9. Scan khởi động trả về: nếu `auto_start_pending` và có thiết bị, `auto_start_resume` → gửi `EngineCommand::Start`. Nếu không còn thiết bị nào, log `auto_start_no_device` và tắt.

Khi cửa sổ bị thu nhỏ, app vẫn chạy (engine/scanner là thread riêng). Nút X/Alt+F4: nếu **Khởi động cùng Windows đang bật** thì chỉ ẩn cửa sổ xuống tray (tiến trình, engine, stream vẫn chạy); nếu autostart tắt thì thoát app. Nút **thu nhỏ `—`**: khi autostart bật cũng gọi `hide_main_window()` và ẩn xuống tray (`window_hidden_to_tray reason=window_minimize_autostart`); khi autostart tắt thì `window.minimize_window()` xuống taskbar như bình thường. Thoát hẳn luôn dùng **Menu → Thoát** hoặc menu tray → **Thoát** (xem mục 15).

### Kết thúc

- **Đóng cửa sổ khi autostart TẮT**: `ui_action action=window_close (hide_to_tray=false)` → `window.remove_window()` → `window_closed` → `tray::shutdown` → `app_exit reason=window_closed` → GPUI quit → kênh engine/scanner đóng. Engine log `engine_command_channel_closed`, `stream_stopped reason=channel_closed`, `engine_thread_exit`; scanner `scanner_thread_exit`; cuối cùng `app_exit reason=event_loop_returned`.
- **Đóng cửa sổ / Alt+F4 khi autostart BẬT**: không đóng; `window_hidden_to_tray` + `ShowWindow(SW_HIDE)`. Chỉ ẩn, stream/heartbeat tiếp tục.
- **Menu → Thoát hoặc tray → Thoát**: `on_quit` đặt `ALLOW_CLOSE=true`, ghi `ui_action action=quit`, `EngineCommand::Shutdown`, `tray::shutdown` (gỡ icon), `cx.quit()`. Engine log `engine_command_shutdown`, `stream_stopped reason=shutdown`, `tray_icon_removed`, `app_exit reason=event_loop_returned`.
- `Drop` của `WasapiStream` dừng và giải phóng `IAudioClient`; không có tiến trình con nào được để lại.

## 5. Phát hiện thiết bị (`devices.rs`)

### Nguồn dữ liệu

1. **MMDevices** `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\MMDevices\Audio\Render\<guid>`:
   - `DeviceState` (bit 0 = active), `Properties` (`DESC`, `DEVICE_NAME`, `FRIENDLY_NAME`, device interface path…);
   - endpoint id dựng theo dạng `{0.0.0.00000000}.{guid}`;
   - `GET` sample rate mix format qua WASAPI nếu endpoint active;
   - default endpoint lấy từ `IMMDeviceEnumerator::GetDefaultAudioEndpoint(eRender, eMultimedia)`.
2. **Bluetooth đã ghép** `HKLM\SYSTEM\CurrentControlSet\Enum\BTHENUM\DEV_*`: lấy FriendlyName, ContainerID. MAC nằm trong tên khóa/instance.
3. **Class of Device** `HKLM\SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices\<mac>\COD`.
4. **Ghép nối**: MAC được tách từ device interface path (`BTHENUM\{0000110B-…}\…&<MAC>_…`). Đây là khóa nối giữa registry Bluetooth và endpoint âm thanh.

### Phân loại và lọc

- Endpoint profile: `A2DP` nếu path chứa service UUID `0000110B`; `HFP` nếu `0000111E`/tên `Headset`; còn lại `Bluetooth`; không phải Bluetooth là `WASAPI`.
- Thiết bị Bluetooth được liệt kê **kể cả khi đang tắt** (paired) nếu là thiết bị audio: COD major class Audio/Video (major 4: loa, tai nghe, soundbar…) **hoặc** có endpoint A2DP. Điện thoại đã ghép (major class 2, chỉ có endpoint HFP) bị lọc khỏi danh sách đích.
- Với mỗi MAC, chọn endpoint tốt nhất theo thứ tự ưu tiên: active → A2DP → tên giống output (không phải “Headset”/“Hands-Free”) → default. Nhờ vậy trên Windows 11 (A2DP/HFP hợp nhất) endpoint A2DP được ưu tiên.
- Thiết bị Bluetooth đang active nhưng không có trong `Enum\BTHENUM` vẫn được thêm (fallback). Output không Bluetooth chỉ hiển thị khi đang active (`id = ep:<guid>`, profile `WASAPI`).
- Danh sách được sắp xếp: đang kết nối → mặc định → Bluetooth → tên.

### Thiết bị trên máy này (tại thời điểm bàn giao)

| Tên | Loại | Trạng thái | Profile | Sample rate | MAC |
| --- | --- | --- | --- | --- | --- |
| LG SP2(B2) | Loa Bluetooth | Đã kết nối, mặc định | A2DP | 48 kHz | `A1B2C3D4E5F6` |
| HUAWEI FreeBuds SE 4 ANC | Tai nghe Bluetooth | Đã ghép, chưa kết nối | A2DP | — | `112233445566` |
| Soundcore R100 | Tai nghe Bluetooth | Đã ghép, chưa kết nối | A2DP | — | `665544332211` |

Điện thoại đã ghép (chỉ có HFP) đã được lọc đúng. Kết quả quét có thể xem ở `logs\scan-latest.json` hoặc `logs\events.jsonl` (`cli_scan`, `scan_finished`).

`resolve_active_endpoint(&AudioDevice)` chạy trên engine mỗi **1 giây** với `read_render_endpoints(false)` — chỉ đọc registry (DeviceState, interface path, MAC), không gọi `default_render_endpoint_id()`, không probe mix rate, không đọc tên: đọc lại endpoint đang active của đúng thiết bị đã chọn (không tự chuyển sang thiết bị khác). Nhờ đó engine phát hiện thiết bị mất và quay lại mà gần như không tốn CPU. (UI scanner vẫn dùng bản đầy đủ `true`.) Vì bản nhẹ không probe mix rate, `stream_open_attempt.sample_rate` có thể là `null`; `stream_started` vẫn ghi sample rate thật từ stream.

## 6. Tín hiệu và luồng WASAPI (`audio.rs`)

### Waveform

- Cố định 48 kHz, stereo, IEEE float 32-bit; tạo sẵn 1 giây mẫu, lặp vòng.
- Profile `Ultrasonic` (mặc định): 18 kHz @ -60 dBFS + 1 kHz @ -78 dBFS. Peak khoảng 0.0011 (≈ -59.2 dBFS), gần như không nghe thấy.
- Profile `AudibleGuard`: 18 kHz @ -60 dBFS + 1 kHz @ -66 dBFS (dùng khi firmware bỏ qua siêu âm).
- Profile `Silence`: toàn số 0 (dành cho thiết bị chỉ cần stream A2DP active).
- Đơn vị dBFS đổi sang biên độ bằng `10^(dB/20)`. Test đơn vị kiểm tra peak, mức “nghe được” tương đối và silence.

### `WasapiStream`

1. `CoCreateInstance(MMDeviceEnumerator)` → `GetDevice(endpoint_id)` → `Activate<IAudioClient>`.
2. `Initialize` shared mode, định dạng float 48 kHz stereo, `AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY`, buffer 2.000.000 đơn vị 100 ns = 200 ms.
3. `GetBufferSize` → `GetService<IAudioRenderClient>`; ghi đầy buffer ban đầu rồi `Start`.
4. Mỗi vòng lặp **80 ms**, `write_available()` lấy số frame trống và ghi tiếp mẫu waveform tuần hoàn; 80 ms vẫn còn >100 ms dư trong buffer 200 ms nhưng giảm số lần đánh thức xuống 12,5 lần/giây (trước 50 lần/giây). Không giữ khóa nào khi gọi UI.
5. `Drop` gọi `Stop` và giải phóng. Không gọi `SetDefaultEndpoint`, không gọi `SetMasterVolumeLevel`, không mở exclusive, không thu âm.

Vì dùng shared mode, âm thanh của ứng dụng khác vẫn hòa trộn bình thường; app chỉ thêm một nguồn gần như im lặng.

### Đo CPU

`GetProcessTimes(GetCurrentProcess())` lấy tổng user + kernel time; engine lấy mẫu mỗi giây và tính `cpu_percent` = delta CPU / delta wall × 100 (phần trăm một nhân logic). Giá trị này là toàn tiến trình (UI + các thread), hiển thị trên UI và ghi vào `heartbeat`.

## 7. State machine của engine (`engine.rs`)

Trạng thái: `Off`, `Starting`, `Running`, `Waiting`, `Error`. Hằng số thời gian: vòng lặp **80 ms**; probe endpoint **1 s** (registry-only); snapshot UI 1 s; heartbeat 60 s; backoff mở stream 0.5 s ×2 tối đa 5 s. Khi `enabled`, mỗi vòng lặp gọi `tick_io`; snapshot/heartbeat chỉ gửi/ghi theo mốc thời gian. Khi ẩn/thu nhỏ, engine vẫn chạy và stream vẫn ghi đều; chỉ UI là không vẽ lại.

| Sự kiện | Từ trạng thái | Xử lý | Log chính |
| --- | --- | --- | --- |
| `Start` thiết bị đang kết nối | Off/Waiting/Error | `Starting`, thử mở stream | `engine_command_start`, `engine_phase`, `stream_open_attempt` |
| `Start` thiết bị chưa kết nối | Off/Running/Waiting | `Waiting`, giữ target; chờ endpoint | `engine_command_start`, `engine_phase` (`waiting`) |
| Mở stream thành công lần đầu | Starting | `Running`, bắt đầu đếm uptime/frame | `stream_started`, `engine_phase` (`running`) |
| Mở stream thành công sau lần đầu | Starting/Waiting/Error | `Running`, `reconnects += 1` | `stream_reconnected`, `engine_phase` |
| Mở thất bại | Starting | `Error`, backoff tăng gấp đôi (tối đa 5 s), tự thử lại | `stream_open_failed`, `engine_phase` (`error`) |
| Probe không thấy endpoint khi đang chạy | Running | Dừng stream, `Waiting`, chờ thiết bị quay lại | `device_lost`, `stream_stopped reason=device_lost`, `engine_phase` |
| Probe không thấy endpoint khi chưa chạy | Starting/Error | `Waiting` và chờ | `engine_waiting`, `engine_phase` |
| Endpoint đổi id (cùng thiết bị) | Running | Dừng stream cũ, mở lại endpoint mới | `stream_endpoint_changed`, `stream_stopped reason=endpoint_changed` |
| Ghi buffer lỗi | Running | Dừng stream, `Waiting`, thử lại | `stream_write_failed`, `stream_stopped reason=write_error` |
| `Stop` | bất kỳ | Dừng stream, `target=None`, `Off` | `engine_command_stop`, `stream_stopped reason=user_stop`, `engine_phase` (`off`) |
| `Start` đổi thiết bị khi đang chạy | Running/Waiting | Dừng stream cũ (`switch_target`), reset bộ đếm, bắt đầu target mới | `engine_command_start`, `stream_stopped`, `engine_phase` |
| `Shutdown` | bất kỳ | Dừng stream, thoát thread | `engine_command_shutdown`, `stream_stopped reason=shutdown`, `engine_thread_exit` |
| Kênh lệnh đóng | bất kỳ | Dừng stream, thoát thread | `engine_command_channel_closed`, `stream_stopped reason=channel_closed`, `engine_thread_exit` |
| Hết vòng lặp runner | bất kỳ | Dọn stream nếu còn | `stream_stopped reason=runner_exit` |

Các điểm quan trọng:

- Khi đổi target, engine reset `frames_written`, `reconnects`, `ever_started`; khi cùng target/profile đang chạy mà nhận `Start` lần nữa thì không mở lại stream.
- `stream_reconnected` chỉ xuất hiện khi stream đã từng mở thành công trước đó và được mở lại; `reconnects` đếm số lần đó.
- `Waiting` không có nghĩa là thoát: engine vẫn poll 1 s/lần cho tới khi thiết bị được bật lại, hoặc người dùng bấm Tắt/đổi thiết bị.
- Không có watchdog tự kill tiến trình; mọi lỗi được ghi log và engine tự thử lại hoặc chờ.
- Thông tin cho UI được gửi qua `EngineSnapshot` (phase, detail, device, endpoint, uptime, waiting_secs, frames_written, reconnects, cpu_percent, profile) mỗi giây hoặc ngay khi phase/detail đổi.

## 8. Quét thiết bị (`scanner.rs`)

- Manual: gửi `ScanCommand::Scan { seq, reason }` (startup hoặc người dùng bấm **Quét lại**). Scanner log `scan_started`, quét, giữ trạng thái “Đang quét” tối thiểu 320 ms (sleep trên thread nền), ghi `scan_finished` với duration/device list, gửi kết quả kèm `seq` để UI bỏ qua kết quả cũ.
- Auto: `recv_timeout(5 s)`; quét mỗi **5 s** khi `winutil::main_window_active()` (visible && !iconic). Nếu cửa sổ ẩn tray hoặc minimized thì bỏ qua tick auto (không quét, không log, không gửi event); tick kế tiếp sau khi hiện lại sẽ quét. Manual luôn chạy ngay. So sánh digest JSON của danh sách thiết bị với lần trước; chỉ khi khác mới ghi `scan_auto_changed` và gửi `AppEvent::Devices`. Không spam log khi không có thay đổi.
- Scan lỗi: manual luôn log `scan_failed`, tự động chỉ log lần đầu/lỗi khác lần trước; UI hiện thông báo lỗi và dừng trạng thái quét.
- Nếu thiết bị đang chọn biến mất khỏi danh sách: UI ghi `scan_selection_reconcile`; nếu đang bật thì log `selected_device_missing`, tắt keep-alive, xin lỗi người dùng và chọn fallback (ưu tiên Bluetooth đang kết nối/mặc định, sau đó thiết bị đầu tiên). Nếu không còn thiết bị nào, app về TẮT.

## 9. Giao diện và trạng thái UI (`main.rs`, `theme.rs`)

Cửa sổ 560×360 px (100% DPI), không resize, custom titlebar 50 px; nút thu nhỏ/đóng rộng 34 px, có hit-test chuẩn (`WindowControlArea::Min/Close`) và fallback `on_click`; góc bo bằng DWM trên Windows 11. Các lớp `deferred` dùng cho dropdown/menu; lớp phủ toàn cửa sổ nhận click ra ngoài để đóng overlay.

`ViewMode` được suy ra theo thứ tự ưu tiên:

1. `Scanning`: đang có scan manual → header cam “Đang quét thiết bị âm thanh…”, badge “ĐANG QUÉT”, combo “Đang tìm thiết bị…”;
2. `Off`: chưa bật → header đỏ hồng, nút **Bật giữ kết nối** xanh dương;
3. `Running`: engine `Running` → header xanh lá, badge “ĐANG GIỮ KẾT NỐI”, nút **Tắt giữ kết nối** xanh dương, dòng trạng thái có đồng hồ uptime, profile, CPU;
4. `Waiting` / `Error` (khi đang bật): header cam, badge tương ứng, dòng trạng thái hiển thị lý do và thời gian chờ.

Hàng chọn thiết bị hiển thị icon Bluetooth, tên, loại, trạng thái kết nối, mũi tên mở dropdown; dòng dưới hiển thị `Mặc định/Chờ kết nối · A2DP · WASAPI 48 kHz`. Dropdown dùng đúng chiều rộng ô chọn (`DEVICE_SELECTOR_W` = 394 px tại 100% DPI) và cùng mép trái, không đè nút **Quét lại**. Nút **Quét lại** gửi scan manual. Hai nút chính đổi enable theo trạng thái. Hàng dưới: **Mở cài đặt âm thanh** (`ms-settings:sound`) và **Menu**: Khởi động cùng Windows (checkbox), Ghi chẩn đoán & mở log, Mở thư mục log, Thoát. Thông báo ngắn (status_notice) hiển thị phản hồi thao tác.

Các thao tác UI đều log `ui_action` với action tương ứng: `start_keepalive`, `stop_keepalive`, `device_selected`, `scan_clicked`, `theme_selected`, `open_sound_settings`, `open_log_folder`, `toggle_autostart`, `write_diagnostics`, `quit`, `window_minimize`, `window_close`.

## 10. Lưu trữ và đường dẫn

`settings::app_home()` trả về, theo thứ tự:

1. biến môi trường `AUDIO_KEEP_ALIVE_HOME` nếu có;
2. `CARGO_MANIFEST_DIR` (đường dẫn biên dịch: `C:\path\to\audio-keep-alive`) nếu thư mục tồn tại;
3. thư mục chứa exe.

Trên máy này: `<project>\settings.json`, `<project>\logs\events.jsonl`, `<project>\logs\audio-keepalive.log`, `<project>\logs\scan-latest.json`.

`settings.json`:

```json
{
  "selected_device_id": "bt:A1B2C3D4E5F6",
  "selected_device_name": "LG SP2(B2)",
  "selected_endpoint_id": "{0.0.0.00000000}.{11111111-2222-3333-4444-555555555555}",
  "selected_bt_address": "A1B2C3D4E5F6",
  "enabled": true,
  "signal_profile": "ultrasonic"
}
```

- `enabled=true` là trạng thái người dùng mong muốn; lần mở sau app tự khởi động lại keep-alive (`auto_start_pending` → `auto_start_resume`).
- Ghi nguyên tử: ghi file tạm `.json.tmp` rồi `fs::rename` đè file thật.
- Nếu JSON hỏng: log `settings_corrupt`, sao chép file lỗi thành `settings.json.corrupt` rồi dùng mặc định (chi tiết trong `src/settings.rs`).
- `signal_profile`: `ultrasonic` (mặc định), `audible_guard`, `silence` (serde snake_case).
- Không có UI đổi profile trong bản 1.0.0; sửa `settings.json` khi app đã tắt nếu cần.

## 11. Autostart, single-instance, bo góc

- **Autostart**: `winutil::set_autostart` ghi/xóa `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AudioKeepAlive` với lệnh `"<exe hiện tại>" --autostart`. Không cần Admin; thao tác này không bị Windows Task Scheduler chặn. Khi Windows gọi `--autostart` và autostart còn bật, app **ẩn sẵn xuống tray** (mục 15.2); mở bằng shortcut không có `--autostart` thì cửa sổ hiện bình thường. Mặc định tắt khi cài mới; trên máy này, người dùng đã bật autostart lúc 11:10:41 (trỏ tới `dist\AudioKeepAlive.exe`).
- **Single-instance**: mutex đặt tên `Local\AudioKeepAlive.GPUI`, giữ đến khi event loop kết thúc. Instance thứ hai (không phải `--autostart`) gọi `winutil::show_main_window()` để đánh thức cửa sổ hiện có — kể cả đang ẩn dưới tray — rồi ghi `second_instance_focus_existing` + `app_exit reason=second_instance` và thoát. Chỉ khi không tìm thấy cửa sổ (race lúc khởi động) mới fallback `second_instance_blocked` + MessageBox. Instance `--autostart` gọi trùng chỉ ghi `second_instance_ignored`.
- **Bo góc**: gọi sau `open_window`; nếu API không hỗ trợ thì bỏ qua (cửa sổ vuông), không ảnh hưởng chức năng. Ảnh chụp PrintWindow có viền đen 8 px ngoài client area — ảnh tài liệu đã được crop đúng 560×360.

## 12. Giới hạn và quyết định đã biết

- Chỉ chống tắt do **bộ đếm không có audio** ở firmware (LG SP2: 15 phút). Không chống được: hộp sạc/tai nghe tháo khỏi tai, hết pin, bấm nút nguồn, cảm biến wear, firmware bỏ qua tín hiệu, PC ngủ/hibernate, hoặc Bluetooth radio bị tắt.
- Nếu Windows **Mute** hoặc volume = 0, mixer có thể triệt tiêu tín hiệu trước khi ra thiết bị; khi đó loa vẫn có thể tự tắt. Không dùng Mute; giảm volume thay thế. Bản 1.0.0 chưa đọc/không cảnh báo trạng thái mute.
- App không tự bật Bluetooth, không tự kết nối lại thiết bị ở tầng OS; nó giữ stream và chờ endpoint trở lại. Nếu Bluetooth bị ngắt ở tầng OS và không tự reconnect, cần bật lại thiết bị/kết nối trong Windows.
- Chọn tai nghe TWS đang tắt: app ở `Waiting`; khi tai nghe được bật và Windows kết nối, app tự mở stream. Hành vi tắt khi vào hộp/không đeo tai không thể khắc phục từ PC.
- **Đóng cửa sổ:** khi autostart tắt, nút ×/Alt+F4 thoát app; khi autostart bật, ×/Alt+F4 chỉ ẩn xuống tray (stream vẫn chạy). Tray icon chỉ có khi autostart bật; muốn chạy nền lâu dài dùng autostart. Thoát hẳn bằng Menu → Thoát hoặc tray → Thoát. Icon tray có thể nằm trong mục ẩn ▲ của taskbar. Không có service.
- **Tray:** menu chuột phải là popup tự vẽ bằng GDI+ cùng phong cách Menu trong cửa sổ chính, tự theo Sáng/Tối của Windows (mục 17); fallback `TrackPopupMenu` gốc nếu renderer lỗi. Các lệnh menu đã được kiểm qua callback + PostMessage (chưa dùng chuột thật để mở vùng tray ẩn). Ẩn/hiện/khôi phục cửa sổ dùng `ShowWindow` trên HWND tìm theo class/title.
- `--console` chỉ in ra console nếu tiến trình được khởi chạy từ terminal có console; bản release là Windows GUI subsystem nên không tự mở console.
- WASAPI shared mode 48 kHz stereo: nếu endpoint không chấp nhận định dạng này dù đã bật auto-convert, `stream_open_failed` ghi rõ lỗi HRESULT. Khi đó thử đổi thiết bị mặc định hoặc kiểm tra driver.
- App không can thiệp power settings. Máy hiện đặt AC sleep = Never từ phần khảo sát trước; menu chẩn đoán ghi lại `powercfg` để đối chiếu sau này.
- Không có UI đổi profile/ngôn ngữ; giao diện tiếng Việt cố định.
- **Giao diện Sáng/Tối:** bấm tay chỉ đổi cho phiên hiện tại và không ghi vào `settings.json`; khi Windows đổi giao diện hoặc mở lại app, app theo hệ thống. Tự đổi live dựa trên observer appearance của GPUI (Windows gửi `WM_SETTINGCHANGE`/`ImmersiveColorSet`); đã xác minh khởi động theo Windows Tối và đổi tay cả hai chiều, chưa kích hoạt thay đổi theme Windows thật trong lúc test.
- **Icon:** dùng một biến thể tile sáng cắt từ `logo.png` cho cả desktop và taskbar (không đổi theo theme). Taskbar/Alt-Tab dùng icon resource ID 1 của exe do GPUI nạp; shortcut desktop trỏ tới exe. Resource, kích thước ICO, class icon và ảnh crop taskbar đã được kiểm tra; chưa chụp trực tiếp desktop shortcut để đối chiếu bằng mắt.

## 13. Tham chiếu nhanh

- Hướng dẫn log & điều tra bug: [LOGGING.md](LOGGING.md)
- Kết quả kiểm thử thực tế: [TEST-REPORT.md](TEST-REPORT.md)
- Tổng quan sử dụng: [../README.md](../README.md)
- Build lại: `scripts\build.ps1`; tóm tắt log: `scripts\log-report.ps1`.

## 14. Giao diện Sáng/Tối, icon & shortcut (cập nhật 27/12/2026)

### 14.1. Theme theo Windows + nút chuyển trên titlebar

- `theme.rs` định nghĩa `ThemeMode { Light, Dark }` và hai `Palette` đầy đủ (`LIGHT`, `DARK`). Toàn bộ màu của UI (nền, chữ, viền, header trạng thái, menu, dropdown, nút, icon, toggle) lấy từ `self.palette()` theo `AppView.theme_mode`; bảng Sáng giữ nguyên màu thiết kế cũ, bảng Tối dùng nền than ấm `#181816`/`#242321`, chữ sáng và xanh accent sáng hơn để đủ tương phản.
- **Nguồn theme ban đầu:** `window.appearance()` của GPUI. Trên Windows, gpui-x đọc màu foreground của `UISettings`; foreground sáng ⇒ Windows đang Tối. `AppView::new` đổi sang `ThemeMode`, ghi `theme_initial` và đăng ký `cx.observe_window_appearance(window, …)`; khi Windows đổi giao diện, gpui-x xử lý `WM_SETTINGCHANGE` với `ImmersiveColorSet`, cập nhật appearance, gọi observer; app gọi `apply_theme(mode, "system")`, ghi `theme_changed … source="system"` và render lại. GPUI cũng tự đổi viền DWM theo appearance hệ thống.
- **Animation 220 ms:** `apply_theme` lưu palette hiện tại + vị trí pill hiện tại, đặt mục tiêu mới rồi chạy task foreground 16 ms/lần (`background_executor().timer`). Mỗi frame: smoothstep(t) → `Palette::lerp` cho toàn bộ màu (nền, chữ, header, nút, menu, dropdown, icon) và nội suy `theme_toggle_pos` (0=Sáng, 1=Tối). Viên xanh của nút Sáng/Tối trượt ngang 54 px; chữ/icon hai nhãn đổi màu dần theo vị trí; đổi theme giữa lúc đang animation sẽ bắt đầu lại từ trạng thái blend hiện tại (generation counter hủy task cũ). Khi xong, palette đặt đúng bảng đích.
- **Nút Sáng/Tối:** nằm trên titlebar, ngay trước nút thu nhỏ/đóng, là pill **114×28 px** (track bo tròn 14, viền 1, padding 2, hai đoạn 54×22 bo tròn 11, viên chọn 54×22) với icon `sun`/`moon` và nhãn **Sáng**/**Tối**. Titlebar cao **50 px** nên pill có lề trên/dưới **11 px**; body `pt` 4 px, cửa sổ cao 360 px nên vùng nội dung phía dưới vẫn đủ chỗ như trước. Viên xanh dùng `toggle_selected_bg`; màu icon/chữ hai phía nội suy giữa `toggle_selected_fg` và `toggle_idle_fg`. Trạng thái chọn luôn phản ánh theme hiện tại, nên khi Windows Tối thì mặc định **Tối** được chọn và ngược lại.
- **Bấm tay:** mỗi đoạn có `id` riêng (`theme-light-btn`, `theme-dark-btn`) và `on_click` gọi `on_select_theme(target, cx)` → ghi `ui_action action=theme_selected requested=… current=…`; nếu theme đổi thì `apply_theme(..., "manual")` ghi `theme_changed`, gọi `winutil::apply_dwm_dark_mode(effective)` để viền DWM khớp theme đang xem, rồi `cx.notify()`. Lựa chọn tay không lưu vào settings; lần Windows đổi theme kế tiếp hoặc lần mở app sau sẽ theo hệ thống.

### 14.2. Icon từ logo.png → desktop & taskbar

- `scripts/make_icon.py` (Pillow) cắt phần tile logo vuông từ `logo.png` 2048×2048: crop `(346, 346, 1701, 1701)`, bo góc bán kính tương đương tile gốc, thêm bóng đổ mềm, xuất master 1024 px trong suốt (`assets/audio-keep-alive.png`), preview (`assets/audio-keep-alive-512.png`) và ICO nhiều kích thước 16, 20, 24, 32, 40, 48, 64, 128, 256 px (`assets/audio-keep-alive.ico`). Nền ngoài và sparkle của ảnh gốc bị loại bỏ; phần tile giữ nguyên gradient/bars.
- `assets/audio-keep-alive.rc` khai báo `1 ICON "audio-keep-alive.ico"`. `build.rs` gọi `embed_resource::compile(..., ParamsIncludeDirs(&["assets"]))` (build-dependency `embed-resource 3.0.12`) và truyền file `.lib` chứa resource cho linker. Vì vậy icon nằm trong PE resource ID 1.
- GPUI Windows (`gpui-x-windows`) khi đăng ký window class gọi `LoadImageW(module, resource ID 1, IMAGE_ICON, …)` và gán `hIcon`/`hIconSm`; nhờ đó **taskbar, Alt-Tab và icon cửa sổ** dùng logo mới. Explorer lấy icon từ resource của exe cho file và shortcut.
- Shortcut desktop được tạo (target `dist\AudioKeepAlive.exe`, `IconLocation` = exe,0, working dir project): `C:\Users\<user>\Desktop\Audio Keep-Alive.lnk`. Shortcut không cần file `.ico` rời vì icon lấy từ exe.
- Build lại icon sau khi đổi `logo.png`: chạy `python scripts\make_icon.py` rồi build release; `build.rs` tự nhúng lại. `dist\AudioKeepAlive.exe` hiện dùng icon mới.

### 14.3. Bằng chứng kiểm tra

- Windows lúc kiểm thử ở chế độ Tối (`AppsUseLightTheme=0`, `SystemUsesLightTheme=0`): log khởi động ghi `theme_initial mode="dark" source="system"`; ảnh `02-running.png` là giao diện Tối mặc định. Bấm **Sáng** rồi **Tối** sinh `ui_action theme_selected` + `theme_changed source="manual"`; ảnh `07-light.png`, `08-light-devices.png` là giao diện Sáng; sau đó app trở lại Tối.
- Build release có icon: `ExtractIconExW` thấy 1 icon group; .NET `ExtractAssociatedIcon(exe)` trả icon 32×32; `GetClassLongPtrW(GCLP_HICON/GCLP_HICONSM)` trên cửa sổ app khác 0; ICO có đủ 9 kích thước. Ảnh crop từ taskbar (`PrintWindow` của `Shell_TrayWnd`) cho thấy icon tile trắng/4 thanh xanh mới hiển thị (`docs/screenshots/taskbar-icon.png`). Shortcut desktop tồn tại, target/icon trỏ đúng exe.
- Ảnh giao diện Tối cho đủ trạng thái: `01-off.png`, `02-running.png`, `03-waiting.png`, `04-scanning.png`, `05-devices.png`, `06-menu.png`; giao diện Sáng: `07-light.png`, `08-light-devices.png`; icon: `app-icon.png`, `icon-sizes.png`. Chi tiết kiểm thử: [TEST-REPORT.md](TEST-REPORT.md) mục 9.

## 15. Cập nhật 27/12/2026 (lần 2): căn chỉnh UI + tray khi khởi động cùng Windows

### 15.1. Titlebar, logo, khoảng cách & căn chỉnh icon/chữ

- **Titlebar:** sau điều chỉnh cuối, cao **50 px**; body `pt` 4 px; cửa sổ **560×360** (tăng +8 px so với bản đầu) để nội dung bên dưới vẫn đủ chỗ. Nút **Sáng/Tối** 114×28 px đặt giữa theo chiều dọc (lề trên/dưới **11 px**), nằm ngang trước nút thu nhỏ/đóng. (Bản trung gian trước đó dùng titlebar 42 px / pill 30 px / lề 6 px; người dùng thấy vẫn sát viền trên nên đã tăng tiếp.)
- **Logo trái tiêu đề:** dựng bằng GPUI (không phụ thuộc file ảnh lúc chạy): tile trắng 22×22 px bo góc 5.6, viền mảnh, 4 thanh xanh bo tròn (2 thanh ngắn, 2 thanh cao, xanh dương → xanh cyan), giống logo tile đã cắt làm icon; dịch xuống 1 px để quang trục với dòng chữ.
- **Nút thu nhỏ/đóng:** mỗi nút rộng 34 px (trước 44 px) ⇒ tâm hai nút cách nhau 34 px thay vì 44 px; icon 15 px dùng `icon_centered` để không bị lệch do bù trừ icon-chữ.
- **Icon trước văn bản:** `icons::icon()` dịch xuống 1.5 px (relative top) để bù khoảng descender của hộp chữ; riêng icon `dots` của **Menu** được bù thêm 0.75 px vì ba chấm rất nhỏ/nhẹ. Các icon độc lập (min/close) dùng `icon_centered()`. Đo trên ảnh 560×360: trước khi sửa, tâm icon Menu cao hơn tâm chữ "Menu" 1.5 px, loa cao hơn 1–1.5 px, bluetooth cao hơn 1 px; sau khi sửa, các cặp icon–chữ lệch ≤0.5 px, chấp nhận được ở mức pixel.
- **Animation chuyển theme:** mô tả ở 14.1; thời lượng 220 ms, 16 ms/frame, smoothstep; test đã chụp frame giữa (~70 ms) thấy palette trung gian + viên xanh đang trượt.
- **DWM:** mỗi lần đổi theme gọi `winutil::apply_dwm_dark_mode(effective)` để viền cửa sổ khớp; khi Windows đổi appearance, GPUI cũng tự cấu hình DWM trước khi gọi observer.

### 15.2. Tray & chính sách đóng cửa sổ

- **Thread tray (`src/tray.rs`):** tạo cửa sổ ẩn class `AudioKeepAliveTrayWindow` và cửa sổ menu ẩn `AudioKeepAliveTrayMenu` với message loop riêng. Icon lấy từ resource ID 1 của exe. Callback `WM_APP+1`: chuột trái → `TrayAction::Show` (và đóng menu nếu đang mở); chuột phải → mở **menu GDI+ tự vẽ** (mục 17). `TaskbarCreated` (Explorer restart) → thêm lại icon nếu đang bật. Fallback native dùng `CreatePopupMenu`/`TrackPopupMenu` với ID 1001–1006 nếu renderer lỗi.
- **Icon chỉ tồn tại khi autostart bật:** `tray::spawn(events_tx, autostart)` lúc tạo view; bật/tắt **Khởi động cùng Windows** gọi `tray::set_visible(bool)` → `WM_TRAY_VISIBILITY` → `NIM_ADD`/`NIM_DELETE` + log `tray_icon_added`/`tray_icon_removed`/`tray_icon_changed`. Khi tắt autostart, icon tray biến mất và hành vi đóng cửa sổ trở lại bình thường.
- **Ẩn/hiện:** `winutil::hide_main_window()`/`show_main_window()` tìm cửa sổ chính (`Zed::Window`, tiêu đề `Audio Keep-Alive 1.0`) và gọi `ShowWindow(SW_HIDE)` / `ShowWindow(SW_SHOW)` + `SW_RESTORE` nếu đang minimized + `SetForegroundWindow`. `hide_main_window()` gọi thêm `trim_working_set()` sau khi ẩn. Tray gửi `AppEvent::Tray`; UI thread xử lý Show/Hide/Quit và ghi `tray_action`.
- **Đóng cửa sổ / thu nhỏ:** nút × ghi `ui_action window_close` với `autostart`, `hide_to_tray`. Nếu autostart bật: `ShowWindow(SW_HIDE)` + `window_hidden_to_tray reason=window_close_autostart`, không gọi `remove_window` — stream/engine/tray tiếp tục. Nếu tắt: `window.remove_window()` → `window_closed` → `tray::shutdown` → quit. Ngoài ra `window.on_window_should_close` (Alt+F4 / taskbar Close / WM_CLOSE) chặn đóng khi autostart bật và ẩn xuống tray (`reason=os_close_request`). Cờ `ALLOW_CLOSE` được bật trong `on_quit` để **Menu → Thoát** và tray → **Thoát** đi qua bình thường. Nút **thu nhỏ**: ghi `ui_action window_minimize` kèm `autostart`, `hide_to_tray`; khi autostart bật gọi `hide_main_window()` + `window_hidden_to_tray reason=window_minimize_autostart`; khi tắt gọi `window.minimize_window()`.
- **Thoát thật:** `on_quit` → `ALLOW_CLOSE=true`, `save_settings`, `EngineCommand::Shutdown`, `tray::shutdown` (xóa icon, đóng cửa sổ tray) → `cx.quit()`. Log: `tray_action quit` (nếu từ tray), `ui_action quit`, `engine_command_shutdown`, `stream_stopped reason=shutdown`, `tray_icon_removed`, `app_exit reason=event_loop_returned`.
- **Khởi động cùng Windows:** `main` xác định `start_hidden = --autostart && autostart_enabled()`. Sau khi tạo cửa sổ: nếu `start_hidden` → `hide_main_window()` + `started_hidden_to_tray hidden=true`, không activate; view vẫn chạy, stream tự khôi phục. Nếu người dùng tự mở shortcut (không `--autostart`), cửa sổ hiện bình thường dù autostart đang bật.
- **Instance thứ hai:** nếu cửa sổ cũ tồn tại (kể cả đang ẩn), instance mới gọi `show_main_window()` rồi thoát (`second_instance_focus_existing`, `app_exit second_instance`). Nếu `--autostart` bị gọi trùng → `second_instance_ignored`. Fallback không tìm thấy cửa sổ: `second_instance_blocked` + MessageBox.
- **Chưa kiểm chứng trực tiếp:** click chuột phải thật vào icon tray trong vùng ẩn `▲` để mở menu (test dùng `WM_APP+1` + `WM_RBUTTONUP` gửi tới cửa sổ tray, rồi hover/click/phím qua `PostMessage`); icon tray trong mục ẩn `▲` chưa chụp ảnh; reboot thật/taskbar restart chưa mô phỏng; Alt+F4 được test bằng `WM_CLOSE`. Các điểm này ghi rõ trong [TEST-REPORT.md](TEST-REPORT.md) mục 10/12.

## 16. Tối ưu hiệu năng (27/12/2026)

### 16.1. Thay đổi

- **Engine nhẹ hơn (`engine.rs`, `devices.rs`, `audio.rs`):**
  - Vòng lặp chính `recv_timeout` **20 → 80 ms** (50 → 12,5 lần đánh thức/giây). Buffer WASAPI vẫn 200 ms nên còn >100 ms dư; command UI được xử lý trong tối đa ~80 ms. Không đổi sample rate/buffer/âm thanh.
  - Probe endpoint **500 ms → 1 s**; `resolve_active_endpoint()` dùng `read_render_endpoints(false)`: chỉ đọc registry (`DeviceState`, device interface path, Bluetooth MAC). Bỏ `default_render_endpoint_id()`, `probe_mix_rate()` và đọc tên friendly/desc/kind — đây là các phần tốn COM/Core Audio nhất. UI `scan()` vẫn dùng bản đầy đủ (`true`).
  - Hệ quả log: `stream_open_attempt.sample_rate` có thể `null`; `stream_started` vẫn có sample rate thật; `scan_finished` không đổi.
- **Scanner (`scanner.rs`):** auto-scan **2 → 5 s** và **bỏ qua khi `!winutil::main_window_active()`** (ẩn tray hoặc minimized). Manual scan chạy ngay; khi cửa sổ hiện lại, tick auto kế tiếp cập nhật trong ≤5 s. Startup scan vẫn chạy như trước.
- **UI (`main.rs`):**
  - `AppEvent::Engine`: vẫn cập nhật snapshot nhưng **chỉ `cx.notify()` khi cửa sổ visible && !iconic**; khi ẩn/thu nhỏ GPUI không phải vẽ lại. Khi hiện lại, snapshot kế tiếp (≤1 s) hoặc thao tác show sẽ vẽ UI.
  - Pump event: tick 150 ms rỗng **không còn gọi `this.update`** trên foreground; chỉ khi có `AppEvent` mới vào UI thread.
  - Thread `startup-trim`: sau 10 s, **chỉ trim nếu cửa sổ đang active**.
  - Nút **thu nhỏ** khi autostart bật chuyển sang ẩn tray (xem 15.2/16.3) để tránh trạng thái minimized.
- **Working set (`winutil.rs`):** `trim_working_set()` gọi `SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX)`; được gọi trong `hide_main_window()` (mọi đường ẩn: ×, — khi autostart bật, tray → Ẩn, `--autostart` ẩn lúc mở) và bởi startup-trim. **Không trim khi minimized**. Trim chỉ trả trang cho OS, không mất dữ liệu/không đổi audio; các trang cần thiết sẽ page-in khi hiện lại.
- **Release profile (`Cargo.toml`):** giai đoạn tối ưu hiệu năng dùng `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `debug = false`, `strip = true`; build đầy đủ ~2 phút 22 giây, relink ~31 giây, binary 12.039.168 → 10.593.280 byte (−12,0 %). Bản phát hành cuối dùng thêm tối ưu kích thước: **`opt-level = "z"`, `lto = "fat"`, `panic = "abort"`**, giữ `strip = true`, `codegen-units = 1` → **5.596.160 byte**; chi tiết và đánh đổi ở mục 18.
- **Không đổi:** WASAPI shared 48 kHz, waveform, buffer 200 ms, reconnect/backoff, tray, giao diện, logic điều khiển. Bản tối ưu 28C vẫn **11/11 unit test pass**, release 0 warning; bản menu tray 69131023 sau đó có **14/14** test (mục 17).

### 16.2. Kết quả đo (cùng máy, 14 CPU logic, LG SP2 đang chạy)

| Chỉ số | Baseline B364 (PID 23228) | Bản cuối 28C04A1D (PID 1764) |
| --- | --- | --- |
| Kích thước exe | 12.039.168 byte | **10.593.280 byte** (−12,0 %); bản phát hành cuối 5.596.160 byte — mục 18 |
| Cửa sổ hiện, idle: Working Set | 85,8 MB | **13–17 MB** khi vừa hiện; **24,5 MB** sau khi kéo cửa sổ nhiều |
| Cửa sổ hiện, idle: Private commit | 64,1 MB | **63,1–63,5 MB** |
| Cửa sổ hiện, idle: CPU | 1,09 % một nhân (mẫu 20 s) | **0,10 / 1,15 / 2,29 %** (3 mẫu 15 s lúc mới mở); **2,34 %** (8 s sau tương tác, 13:25:56; heartbeat 1,5 % rồi **0,0 %** lúc 13:26:44); có mẫu 0,0 % khi cửa sổ hiện nhưng không foreground |
| Ẩn tray: Working Set | 85,7 MB | **3,8–6,3 MB** |
| Ẩn tray: Private commit | 63,9 MB | **63,0–63,3 MB** |
| Ẩn tray: CPU | ~1,02 % một nhân | **1,46 / 0,42 / 0,42 / 0,10 %** (4 mẫu 15 s, gồm 1 mẫu ngay sau khi ẩn); mẫu sạch 20 s trên bản liền trước: **0,31 %** |
| Vừa hiện lại từ tray | transient (7,03 % mẫu 15 s) | WS 16,9–17,1 MB; CPU **7,03 %** (mẫu 20 s ngay sau show) rồi dịu dần |

- CPU quy đổi: 2,29 % một nhân ≈ **0,16 % tổng CPU**; 0,42 % ≈ **0,03 % tổng** (14 CPU logic). CPU đo theo `Get-Process.CPU` delta / thời gian; app cũng tự hiển thị `cpu_percent` 1 s/lần.
- Khi ẩn tray, GPU usage của tiến trình = **0 %** (Get-Counter GPU Engine), thread cao nhất chỉ ~0,15 % một nhân.
- **Nhiễu đo:** CPU dao động theo tải máy/desktop; vài mẫu ẩn tray tăng 1,5–2,2 % rồi giảm; mẫu 20 s sạch cho 0,31 %. Working set sau khi trim có thể tăng dần (4 → 6 MB) do trang được nạp lại. Các mẫu 13:20–13:21 bị nhiễu mạnh vì **cửa sổ đang được kéo di chuyển liên tục** (CPU 30–70 % một nhân khi kéo; thả ra về 0 %). Đây là chi phí GPUI repaint khi kéo, không phải chạy nền. Sau khi kéo nhiều, WS lên ~24,5 MB và Private ~65,3 MB; app không trim khi cửa sổ còn hiện.
- **Private commit** gần như không giảm (~63 MB) vì là bộ nhớ commit của GPUI + Direct3D/GPU stack. Nếu muốn giảm sâu hơn phải bỏ GPUI (ví dụ tray-only/Win32 native), đánh đổi toàn bộ giao diện.
- **Task Manager-style:** `Working Set - Private` đo được ~7,0–7,3 MB khi cửa sổ hiện, thấp hơn "Private commit" ở trên; các công cụ khác nhau hiển thị các chỉ số khác nhau. Báo cáo này dùng Working Set (RAM thực sự resident) và Private commit (cam kết bộ nhớ) để minh bạch.
- **Không trim khi minimized:** bản trung gian A8A6 trim ngay khi bấm thu nhỏ → CPU **9,06 %** một nhân do page-fault liên tục (WS 2,9 MB). Bản cuối bỏ trim ở minimize; nếu autostart tắt và người dùng thu nhỏ, app giữ WS bình thường (không trim) để tránh thrash. Khi autostart bật, nút thu nhỏ đi đường ẩn tray nên vẫn được trim an toàn.

### 16.3. Hành vi & khuyến nghị

- Với **Khởi động cùng Windows đang bật** (hiện trạng): `×`, Alt+F4/WM_CLOSE, `—` và tray → Ẩn đều đưa cửa sổ xuống tray; keep-alive/engine vẫn chạy; working set được trim. Mở lại bằng icon tray hoặc shortcut (instance thứ hai đánh thức cửa sổ).
- Với autostart **tắt**: tray không tồn tại; `×`/Alt+F4 thoát app; `—` thu nhỏ xuống taskbar (không trim để tránh page-fault); app vẫn giữ kết nối.
- Muốn giải phóng hoàn toàn RAM/CPU: **Menu → Thoát** hoặc tray → **Thoát** (đồng thời dừng stream).
- Khi cửa sổ hiện và đang được kéo, GPUI repaint liên tục → CPU tăng tạm thời 30–70 % một nhân; không phải mức idle. Nếu cần tối ưu sâu hơn nữa cho trạng thái hiện, hướng khả thi là giảm tần suất snapshot UI (1 s → 2 s) hoặc thay UI GPUI; chưa làm vì giảm trải nghiệm cập nhật uptime/giữ nguyên giao diện.
- **Bản 69131023 (thêm menu tray, mục 17):** exe tăng 40.448 byte so với 28C (10.593.280 → 10.633.728); GDI+ chỉ khởi tạo lần đầu khi mở menu; khi menu đóng không còn timer/capture. Đo nhanh sau khi dùng menu (cùng máy): idle **0,39 %** một nhân, WS 20,5 MB, Private 63,9 MB, 31 thread, 409 handle; chưa đo lại toàn bộ ma trận hiệu năng cho bản này.
- **Bản phát hành v1.0.0 (size-optimized, mục 18):** chuyển release profile sang `opt-level="z"`, `lto="fat"`, `panic="abort"`, giữ `strip`/`codegen-units=1`; exe giảm từ 10.624.512 xuống **5.596.160 byte** (−47,0 %), 14/14 test pass, smoke test GUI/tray/stream đạt. Đổi lại, panic bất ngờ sẽ dừng app ngay thay vì unwind; chưa đo lại toàn bộ ma trận hiệu năng.

Chi tiết kiểm thử và số liệu gốc: [TEST-REPORT.md](TEST-REPORT.md) mục 11. Hướng dẫn sử dụng/tray: [README.md](../README.md).

## 17. Menu tray tự vẽ theo phong cách Menu trong cửa sổ chính (27/12/2026)

### 17.1. Mục tiêu

Thay menu context mặc định của Win32 bằng popup cùng ngôn ngữ thiết kế với `menu_popup()` của GPUI: panel 258 px bo góc, header **Audio Keep-Alive** + dòng **GPUI · Rust · v1.0.0**, icon nét mảnh, dấu check xanh, hàng hover, viền mảnh, bóng mềm; đồng thời **theo chế độ Sáng/Tối của Windows**.

### 17.2. Kiến trúc & renderer

- **Cửa sổ:** thread `system-tray` tạo sẵn cửa sổ ẩn class `AudioKeepAliveTrayMenu` (`WS_POPUP`, `WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`), kích thước 1×1 lúc tạo; mỗi lần mở, cấp phát DIB 32bpp, vẽ nội dung rồi gọi `UpdateLayeredWindow` (alpha premultiplied) để hiện popup với góc bo và bóng trong suốt. Menu không xuất hiện trên taskbar/Alt+Tab.
- **Vẽ bằng GDI+ (`Win32_Graphics_GdiPlus`):** nền `menu_bg`, chữ ClearType (Segoe UI 13.5 px cho hàng, Segoe UI Semibold 13.5 px cho tiêu đề, 11 px cho phụ đề), icon vector tự dựng bằng `GpPath`/`GdipDrawLines`/`GdipDrawArc`/`GdipFillRectangle` (logo 5 thanh, mũi tên xuống, màn hình, thư mục, nhịp activity, nguồn, dấu check). Không dùng ảnh tài nguyên cho icon menu.
- **Hình học logic (100% DPI, nhân theo DPI màn hình):** panel rộng **258**, bo góc **12**, viền **1**, padding **6**, header **58**; mỗi hàng cao **38**, bo **8**, icon 17 px tại x=16, nhãn tại x=42, check 16 px tại x=226; separator 1 px (rộng 238) trong dải 9 px; tổng cao **325** cho 6 hàng + 3 separator. Bóng: offset dọc 4 px, blur 16 px, alpha tối đa 0.32; vùng đệm trong suốt 20 px quanh panel để chứa bóng.
- **Mặt nạ alpha:** SDF bo góc cho panel, viền trong 1 px, bóng ngoài; pixel nền/chữ lấy từ bitmap GDI+ rồi trộn viền và nhân alpha trước khi giao cho `UpdateLayeredWindow`.
- **Bảng màu:** dùng trực tiếp `theme::LIGHT` / `theme::DARK` (cùng field với GPUI): `menu_bg`, `menu_hover`, `menu_separator`, `border`, `text`, `text_strong`, `text_muted`, `text_faint`, `blue`. Không định nghĩa bảng màu riêng cho tray.
- **Nội dung menu (6 hàng):** Mở Audio Keep-Alive (logo) · Ẩn xuống tray (chevron) — separator — Khởi động cùng Windows (monitor, có check xanh) · Mở thư mục log (folder) · Ghi chẩn đoán & mở log (activity) — separator — Thoát (power). Đây là 4 mục của Menu trong cửa sổ chính cộng 2 mục Mở/Ẩn hiện có của tray.

### 17.3. Theme theo Windows

- `tray_theme_is_dark()` đọc `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme` mỗi lần mở (`0` = Tối, khác `0` = Sáng; thiếu khóa → Sáng, cùng mặc định Windows/GPUI). 
- Khi menu đang mở và Windows phát `WM_SETTINGCHANGE`, tray window chuyển tiếp cho menu; menu đọc lại registry, nếu đổi thì vẽ lại cùng vị trí/hover. Khi menu đóng, lần mở sau luôn đọc theme mới.
- **Không** theo nút Sáng/Tối thủ công của cửa sổ chính (nút đó chỉ đổi palette GPUI cho phiên hiện tại); yêu cầu là tray theo hệ thống.
- **QA override:** biến môi trường `AUDIO_KEEP_ALIVE_TRAY_THEME=light|dark` (chỉ dùng khi kiểm thử) ép palette menu tray mà không phải đổi theme Windows. Không đặt biến này trong sử dụng bình thường. Nhờ nó, giao diện Sáng đã được chụp/kiểm tra mà không thay đổi thiết lập hệ thống của người dùng. Test đơn vị kiểm tra ánh xạ giá trị `AppsUseLightTheme`.

### 17.4. Điều khiển, hành động & log

- **Vị trí:** lấy `GetCursorPos`; DPI theo monitor dưới con trỏ (`GetDpiForMonitor`, fallback `GetDpiForSystem`); vùng làm việc `GetMonitorInfoW`. Panel đặt gần con trỏ, ưu tiên phía trên (khi con trỏ nằm trong taskbar/vùng dưới work area), canh phải vào work area, tránh mép màn hình.
- **Chuột:** `WM_MOUSEMOVE` đổi hàng hover (vẽ lại); `WM_LBUTTONDOWN` kích hoạt hàng hoặc đóng nếu bấm ngoài panel; chuột phải đóng; `WM_SETCURSOR` đổi con trỏ bàn tay trên hàng.
- **Bàn phím:** `Esc` đóng; `↑`/`↓`/`Tab` xoay vòng hàng; `Enter` kích hoạt hàng đang chọn.
- **Đóng khi mất focus/bấm ngoài:** `SetForegroundWindow` + `SetCapture`; `WM_ACTIVATE` (`WA_INACTIVE`) và `WM_CAPTURECHANGED` đóng khi menu đã active. Ngoài ra timer 50 ms kiểm tra `GetAsyncKeyState` chuột trái/phải khi menu mở: nếu có nút chuột được nhấn ngoài panel thì đóng (dự phòng trường hợp Windows không cho cấp foreground/capture); timer bị hủy khi menu đóng.
- **Hành động:** `TrayAction` mở rộng `{Show, Hide, Quit, ToggleAutostart, OpenLogs, WriteDiagnostics}`; menu gửi `AppEvent::Tray(action)` lên GPUI. Main xử lý qua các hàm sẵn có `on_toggle_autostart`, `on_open_logs`, `on_write_diagnostics`, `on_quit`; log `tray_action` tương ứng (`show`, `hide`, `quit`, `toggle_autostart`, `open_log_folder`, `write_diagnostics`) rồi các `ui_action`/`autostart_changed` như thao tác từ menu chính.
- **Log:** `tray_menu_opened` (INFO) với `theme` (`dark`/`light`) và `autostart` mỗi lần popup mở; lỗi renderer ghi `tray_error` kèm `context` (`menu_render`, `menu_hover`, `menu_keyboard`, `menu_theme`, `show_menu`). Nếu renderer/menu window không khả dụng, `show_tray_menu` quay về **menu Win32 gốc** (đủ 6 hành động, ID 1001–1006) để tray vẫn dùng được.
- **Đóng menu:** tray trái-click, ẩn tray do tắt autostart (`WM_TRAY_MENU_HIDE`), hoặc app thoát đều đóng popup trước.

### 17.5. Kiểm chứng & giới hạn

- **Unit test:** 14/14 pass, gồm 3 test mới: ánh xạ `AppsUseLightTheme` → Sáng/Tối; chiều cao/đếm hàng-separator; hit-test hàng (bỏ qua separator/ngoài panel). Release 0 warning.
- **Chạy thật:** mở menu qua callback tray (`WM_APP+1` + `WM_RBUTTONUP`); log `tray_menu_opened theme=dark`; chụp ảnh menu Tối và Sáng (mục 12 TEST-REPORT; ảnh `09-tray-menu-dark.png`, `10-tray-menu-light.png`); hover/`↓`/`Enter`/`Esc`/click ngoài/click Ẩn/click Mở/click Thoát qua PostMessage; ẩn/hiện cửa sổ chính và thoát sạch đã được xác nhận qua log.
- **Theme Sáng:** kiểm tra bằng QA override (Windows vẫn Tối) kết hợp đổi app sang Light thủ công để chụp; menu log `theme=light`; chưa bật/tắt theme Windows thật khi menu đang mở nên nhánh `WM_SETTINGCHANGE` live chưa được kích hoạt thực tế (logic đọc lại registry đã có).
- **Chưa kiểm chứng trực tiếp:** click chuột phải thật vào icon tray trong mục ẩn `▲`; hành vi foreground/click-outside bằng chuột thật (test dùng PostMessage + timer dự phòng); fallback native menu chưa được kích hoạt; DPI khác 100 %; high-contrast/screen reader (menu là cửa sổ tự vẽ, không có UIA như menu Win32 gốc).
- **Tài nguyên:** menu chỉ vẽ khi mở; GDI+ khởi tạo lần đầu (thêm thread/hook window nhàn rỗi) và menu window ẩn giữ bitmap layered nhỏ; exe tăng 40.448 byte. Đo nhanh sau dùng menu: idle 0,39 % một nhân, WS 20,5 MB, Private 63,9 MB; chưa benchmark lại toàn bộ (bảng hiệu năng chi tiết vẫn của bản 28C).

### 17.6. File/tài liệu

- Mã: `src/tray.rs` (viết lại menu + renderer + input + fallback), `src/events.rs` (mở rộng `TrayAction`), `src/main.rs` (xử lý 3 action tray mới), `Cargo.toml` (bật feature `Win32_Graphics_Gdi`, `Win32_Graphics_GdiPlus`, `Win32_UI_HiDpi`, `Win32_UI_Input_KeyboardAndMouse`; không thêm crate).
- Ảnh: `docs/screenshots/09-tray-menu-dark.png`, `10-tray-menu-light.png` (298×361, crop từ cửa sổ popup trên nền app; ảnh Sáng chụp bằng QA override).
- Tài liệu: `README.md` (mục Menu tray, ảnh), `docs/ARCHITECTURE.md` (mục 2/3/12/15.2/17), `docs/LOGGING.md` (`tray_menu_opened`, `tray_action`, `tray_error`), `docs/TEST-REPORT.md` (mục 12).

## 18. Tối ưu kích thước bản phát hành (27/12/2026)

### 18.1. Lý do & cấu hình

File release 10,6 MB chủ yếu là mã/dữ liệu của GPUI + wgpu/naga + text/SVG/image/windows-rs được link tĩnh (mã app chỉ ~238 KB; icon 98 KB; không có ảnh mockup trong exe). Sau khi đo, đã thử và áp dụng profile release ưu tiên kích thước:

```toml
[profile.release]
opt-level = "z"
lto = "fat"
codegen-units = 1
debug = false
strip = true
panic = "abort"
```

So với profile trước (`opt-level = 3`, `lto = "thin"`), chỉ đổi 3 thông số: `opt-level`, `lto`, `panic`; mã nguồn, dependency, tính năng và giao diện không đổi.

### 18.2. Kết quả đo

| Chỉ số | Bản thường (`opt-level=3`, thin LTO) | Bản tối ưu kích thước |
| --- | ---: | ---: |
| Kích thước exe | 10.624.512 byte (10,62 MB / 10,13 MiB) | **5.596.160 byte (5,60 MB / 5,34 MiB)** |
| Mức giảm | — | **−4.998.352 byte (−47,0 %)** |
| `.text` (mã máy) | 7.654 KB | **3.797 KB** |
| `.rdata` | 2.229 KB | **1.300 KB** |
| `.pdata` | 226 KB | **101 KB** |
| `.data` / `.rsrc` / `.reloc` | 130 / 98 / 38 KB | 130 / 98 / 38 KB |
| Build sạch | ~2m26s (bản remap) | ~2m14s |
| Debug build (tham khảo) | 28,8 MiB | — |

Hash bản thử ban đầu (build bằng biến môi trường): `D4ACF21D…E181FEFD`; bản release cuối sau khi đưa profile vào `Cargo.toml` (cùng kích thước, timestamp/PE header khác): **`8DBB929F…92B3FD`**, 5.596.160 byte. Release `v1.0.0` đã thay asset cũ 6976… bằng bản này; README/badge ghi ~5,6 MB.

### 18.3. Kiểm chứng

- `cargo test --bin AudioKeepAlive`: **14/14 pass**; release 0 warning. Build release remap không còn username/MAC/endpoint/token trong binary (còn 1 chuỗi đường dẫn dự án build do `CARGO_MANIFEST_DIR` của app_home, không phải thông tin cá nhân).
- `--scan`: exit 0, đủ 3 thiết bị, 8 ms.
- Chạy GUI thật (bản thử 5,6 MB): cửa sổ hiện, tray icon/autostart, menu tray GDI+ mở/đóng với foreground đúng, stream tự mở ~0,8 giây, session audio Active; **26 sự kiện, 0 WARN/ERROR**, thoát sạch.
- Đo nhanh bản thử khi hiện + mở menu tray: WS ~14 MB, Private ~66,5 MB, CPU 8 giây ~0,78 % một nhân; cùng code nên RAM/CPU dự kiến tương đương bản thường.
- **Chưa soak dài** và chưa đo lại toàn bộ ma trận CPU/animation cho bản tối ưu kích thước.

### 18.4. Đánh đổi

- **`panic = "abort"`**: nếu có panic bất ngờ, app dừng ngay thay vì unwind; bình thường không ảnh hưởng. Đây là đánh đổi chính khi chọn bản 5,6 MB.
- **`opt-level = "z"`**: ưu tiên kích thước code; chưa thấy chậm rõ rệt trong smoke test, nhưng chưa benchmark animation/CPU chi tiết.
- **`lto = "fat"`**: build sạch lâu hơn thin LTO; phù hợp release hơn là vòng lặp phát triển.
- Muốn giảm sâu hơn nữa phải cắt dependency của GPUI (image codecs/SVG/wgpu) hoặc đổi UI stack; UPX không được khuyến nghị vì antivirus/SmartScreen.

### 18.5. File/tài liệu

- `Cargo.toml`: profile mới; `README.md`, `README.en.md`, `README.zh-CN.md`: badge/dung lượng/bảng hiệu năng/ghi chú build; `docs/TEST-REPORT.md` mục 13; `docs/ARCHITECTURE.md` mục 16/18; release v1.0.0 (asset + notes). Không đổi mã nguồn chức năng.
