# Nhật ký sự kiện & điều tra lỗi

> Tài liệu kỹ thuật chi tiết (tiếng Việt). Một số định danh thiết bị và đường dẫn cá nhân đã được ẩn danh trước khi công bố.


Audio Keep-Alive ghi log **từ trong mã nguồn** tại mọi điểm quan trọng: vòng đời ứng dụng, thao tác người dùng, quét thiết bị, lệnh điều khiển engine, mở/ghi/dừng luồng WASAPI, mất thiết bị, thử lại, reconnect, heartbeat và chẩn đoán hệ thống. Không cần bật chế độ debug để có log vận hành.

Mã nguồn logger: `src/logging.rs`. Nơi gọi log nằm ngay tại nơi xử lý sự kiện (`main.rs`, `engine.rs`, `scanner.rs`, `devices.rs`, `settings.rs`, `winutil.rs`), nên đọc code là thấy log tương ứng.

## 1. Vị trí file

Trên máy này, mọi file nằm trong `C:\path\to\audio-keep-alive\logs\`:

| File | Nội dung |
| --- | --- |
| `logs\events.jsonl` | **Nguồn sự thật**: mỗi dòng một JSON object, dễ lọc/parse tự động. |
| `logs\audio-keepalive.log` | Cùng dữ liệu, định dạng text dễ đọc; có dòng phân cách `===== Audio Keep-Alive session … =====` mỗi lần khởi động. |
| `logs\scan-latest.json` | Kết quả lần chạy `AudioKeepAlive.exe --scan` gần nhất (ghi đè mỗi lần quét CLI). |

Đường dẫn gốc do `settings::app_home()` quyết định: biến môi trường `AUDIO_KEEP_ALIVE_HOME` → thư mục mã nguồn lúc biên dịch (`CARGO_MANIFEST_DIR`, tức `C:\path\to\audio-keep-alive`) → thư mục chứa exe. Trên bản triển khai này, đổi tên/di chuyển thư mục dự án vẫn dùng đường dẫn cũ đã biên dịch nếu thư mục đó còn tồn tại; muốn đổi nơi lưu log, đặt `AUDIO_KEEP_ALIVE_HOME` trước khi chạy hoặc build lại.

Menu **Ghi chẩn đoán & mở log** không tạo file riêng: nó ghi một sự kiện `diagnostic_snapshot` (kèm trạng thái engine, danh sách thiết bị, powercfg, đường dẫn) vào hai file log, sau đó mở thư mục log. Muốn gửi log khi báo lỗi, gửi `events.jsonl`, `audio-keepalive.log` (và `settings.json` nếu tiện).

## 2. Định dạng JSONL

Mỗi dòng trong `events.jsonl` có các trường chung:

| Trường | Kiểu | Ý nghĩa |
| --- | --- | --- |
| `ts` | string | Thời gian địa phương, RFC 3339, độ chính xác mili giây, có offset (máy này `+07:00`). Ví dụ `2026-12-27T10:52:23.481+07:00`. |
| `level` | string | `INFO`, `WARN`, `ERROR`; `DEBUG` chỉ xuất hiện ở bản debug. |
| `event` | string | Tên sự kiện ổn định (snake_case), dùng để lọc. |
| `session` | string | Mã phiên chạy `YYYYMMDD-HHMMSS-PID`, ví dụ `20261227-105212-35376`. Mỗi lần khởi động tiến trình (kể cả `--scan`) là một session mới. |
| `seq` | number | Số thứ tự sự kiện trong session, bắt đầu từ 0 (`logging_started`), tăng đều 1 cho mỗi sự kiện. Dùng để phát hiện thiếu/trùng dòng hoặc sắp xếp. |
| `pid` | number | PID tiến trình. |

Sau 6 trường chung là các trường riêng của từng sự kiện (phẳng, không lồng trong `data`, trừ các object như `devices`, `engine`, `power`). Tên trường thống nhất: `device_id` (`bt:<MAC>` / `ep:<guid>`), `device_name`, `endpoint_id`, `profile` (`"Ultrasonic"`, `"AudibleGuard"`, `"Silence"`), `frames_written`, `uptime_secs`, `waiting_secs`, `reconnects`, `cpu_percent` (phần trăm một nhân logic, toàn tiến trình), `error`, `reason`…

6 trường chung là **của logger** và không thể bị sự kiện ghi đè. Cụ thể: số thứ tự của lệnh quét được ghi bằng `scan_seq` (không phải `seq`); nếu một sự kiện tương lai vô tình truyền trùng tên `ts/level/event/session/seq/pid`, logger giữ nguyên trường chung và lưu giá trị sự kiện dưới dạng `field_<tên>` (ví dụ `field_seq`). Trong log hiện tại, `seq` vì vậy luôn duy nhất và tăng đều; `scan_seq` là số hiệu của yêu cầu quét (startup = 1, mỗi lần bấm **Quét lại** tăng thêm 1).

Ví dụ thực tế:

```json
{"ts":"2026-12-27T10:52:23.481+07:00","level":"INFO","event":"stream_started","session":"20261227-105212-35376","seq":13,"pid":35376,"device_id":"bt:A1B2C3D4E5F6","device_name":"LG SP2(B2)","endpoint_id":"{0.0.0.00000000}.{11111111-2222-3333-4444-555555555555}","sample_rate":48000,"channels":2,"buffer_frames":9600,"profile":"Ultrasonic","reconnects":0}
```

Định dạng text tương ứng:

```text
2026-12-27T10:52:23.481+07:00 INFO  [20261227-105212-35376#13] stream_started buffer_frames=9600 channels=2 device_id="bt:A1B2C3D4E5F6" ... sample_rate=48000
```

Ghi log đồng bộ, `flush()` từng dòng vào cả hai file ngay khi sự kiện xảy ra. Vì vậy nếu tiến trình bị kill/crash, các sự kiện đã ghi vẫn còn trên đĩa; sự kiện cuối cùng thường cho biết nó đang làm gì.

### Cấp độ & khác biệt debug/release

- `INFO`: mốc vận hành bình thường (khởi động, scan, lệnh, chuyển phase, stream, heartbeat, autostart, exit…).
- `WARN`: tình huống bất thường nhưng app vẫn tiếp tục (`device_lost`, `stream_endpoint_changed`, `bt_registry_unavailable`, `settings_corrupt`, `scan_selection_reconcile` khi mất thiết bị…).
- `ERROR`: thao tác thất bại (`stream_open_failed`, `stream_write_failed`, `scan_failed`, `settings_save_failed`, `autostart_change_failed`…).
- `DEBUG`: chỉ ghi khi build debug (`cfg!(debug_assertions)`). Hiện có `settings_saved` và `ui_overlay`. **Bản release không ghi DEBUG**, nên đừng kỳ vọng thấy `settings_saved`/`ui_overlay` trong log production; thay đổi cấu hình vẫn suy ra được từ `ui_action`, `settings_loaded` và `scan_selection_reconcile`.

`app_boot` ghi rõ `"console": true/false` và `"exe"` để biết lần chạy đó có mirror ra console không và chạy bản nào.

## 3. Vòng đời file & xoay vòng

- Logger mở file ở chế độ append; nhiều session nối tiếp nhau trong cùng file.
- Khi khởi tạo (mỗi lần chạy app/`--scan`), nếu `events.jsonl` hoặc `audio-keepalive.log` **đã lớn hơn 5.000.000 byte**, file đó được đổi tên thành `<tên>.prev` (bản `.prev` cũ bị xoá) rồi mới mở file mới. File `events.jsonl.prev` và `audio-keepalive.log.prev` tồn tại song song.
- Việc kiểm tra kích thước chỉ xảy ra lúc khởi động: một tiến trình chạy rất lâu có thể vượt 5 MB cho tới lần khởi động kế tiếp. Tần suất log thấp (heartbeat 60 giây/lần, scan tự động chỉ log khi danh sách đổi) nên thực tế rất lâu mới đạt ngưỡng; khi cần điều tra dài ngày, có thể tự lưu bản sao.
- `--scan` ghi file đè nên `logs\scan-latest.json` mỗi lần chạy; không xoay vòng.
- Nếu thư mục log không tạo được/không ghi được (quyền, ổ đĩa đầy), `logging::init` thất bại và logger bị tắt; app vẫn chạy nhưng không có log. Khi đó kiểm tra quyền ghi `C:\path\to\audio-keep-alive\logs` hoặc đặt `AUDIO_KEEP_ALIVE_HOME` sang nơi ghi được.
- Log có thể chứa tên thiết bị Bluetooth và địa chỉ MAC, nhưng không có nội dung âm thanh, không telemetry, không gửi ra mạng.

## 4. Danh mục sự kiện

### 4.1. Vòng đời & hạ tầng

| Sự kiện | Cấp | Trường chính / ý nghĩa |
| --- | --- | --- |
| `logging_started` | INFO | `log_dir`, `events_path`, `text_path`. Luôn là sự kiện đầu tiên của session. |
| `app_boot` | INFO | `version`, `exe`, `cwd`, `manifest_dir`, `log_dir`, `console`, `args`, `os`. |
| `app_view_ready` | INFO | `from_autostart`, `enabled_from_settings`, `selected_device_id/name`, `autostart_enabled`, `signal_profile`, `log_dir`, `log_dir_exists`. |
| `theme_initial` | INFO | `mode` (`light`/`dark`), `source: "system"`, `system_appearance` (giá trị `WindowAppearance` của GPUI). Ghi ngay khi tạo `AppView`; đây là giao diện app chọn theo Windows lúc mở. |
| `theme_changed` | INFO | `from`, `to` (`light`/`dark`), `source` (`system` khi Windows đổi giao diện, `manual` khi bấm nút Sáng/Tối). Chỉ ghi khi theme thực sự đổi; đổi theme cũng cập nhật viền DWM. Animation 220 ms chạy sau sự kiện này (không ghi log từng frame). |
| `window_corners_applied` | INFO | `rounded: true`. Gọi DWM sau khi tạo cửa sổ. |
| `window_closed` | INFO | Cửa sổ bị đóng; nếu không còn cửa sổ thì quit. |
| `app_exit` | INFO | `reason`: `window_closed`, `event_loop_returned`, `cli_scan` (kèm `code`), `second_instance`. Là sự kiện cuối khi thoát bình thường. |
| `second_instance_focus_existing` | INFO | Mở app lần hai khi đã có instance: instance mới gọi `ShowWindow`/foreground cửa sổ hiện có (kể cả đang ẩn dưới tray) rồi thoát. |
| `second_instance_ignored` | INFO | Instance thứ hai mang `--autostart` (Windows Run gọi trùng) — bỏ qua, không mở cửa sổ. |
| `second_instance_blocked` | WARN | Fallback: không tìm thấy cửa sổ hiện có để đánh thức; hiện MessageBox rồi thoát. |
| `window_hidden_to_tray` | INFO | Cửa sổ ẩn xuống tray: `reason` = `window_close_autostart` (bấm X khi autostart bật), `window_minimize_autostart` (bấm `—` khi autostart bật), hoặc `os_close_request` (Alt+F4/WM_CLOSE khi autostart bật), `hidden`. Engine/stream vẫn chạy; working set được trim. |
| `started_hidden_to_tray` | INFO | Khởi động bằng `--autostart` khi autostart còn bật: cửa sổ tự ẩn; `hidden`, `autostart`. |
| `tray_ready` | INFO | Thread tray đã tạo cửa sổ ẩn; `icon_visible` cho biết icon có đang bật không. |
| `tray_icon_added` | INFO | `Shell_NotifyIconW(NIM_ADD)` thành công (icon xuất hiện ở khay hệ thống). |
| `tray_icon_removed` | INFO | Icon tray đã bị gỡ (`NIM_DELETE`) khi tắt autostart hoặc thoát. |
| `tray_icon_add_failed` | WARN | `Shell_NotifyIconW(NIM_ADD)` thất bại. |
| `tray_error` | WARN | Lỗi tray/menu; `error`, thêm `context` khi lỗi menu (`menu_render`, `menu_hover`, `menu_keyboard`, `menu_theme`, `show_menu`). Nếu `show_menu` lỗi, app quay về menu Win32 gốc. |
| `tray_icon_changed` | INFO | UI yêu cầu bật/tắt icon tray (theo autostart); `visible`. |
| `tray_menu_opened` | INFO | Menu tray tự vẽ vừa mở: `theme` (`dark`/`light` theo `AppsUseLightTheme`), `autostart` (trạng thái dấu check). Ghi trước khi menu nhận thao tác. |
| `tray_action` | INFO | Hành động từ tray: `action`: `show` (kèm `shown`), `hide` (kèm `hidden`), `quit`, `toggle_autostart`, `open_log_folder`, `write_diagnostics`. Các hành động từ menu tray tự vẽ (trừ `quit`/`show`/`hide`) đi tiếp qua `ui_action`/`autostart_changed` tương ứng như Menu trong cửa sổ chính. |
| `scanner_thread_started` / `scanner_thread_exit` | INFO | Vòng đời thread quét. |
| `engine_thread_started` | INFO | `profile_default: "Ultrasonic"`; COM được khởi tạo trước đó. |
| `engine_thread_exit` | INFO | Thread engine kết thúc (sau khi dọn stream). |
| `engine_command_channel_closed` | INFO | UI đóng kênh lệnh (thường do thoát app); engine dừng stream rồi thoát. |
| `open_sound_settings_failed` | ERROR | `error`; không mở được `ms-settings:sound`. |
| `open_log_folder_failed` | ERROR | `error`; không mở được thư mục log. |
| `ui_select_missing_device` | WARN | Chọn một id không còn trong danh sách (UI). |
| `ui_devices_error` | WARN | `scan_seq`, `manual`, `reason`, `error` khi scanner trả lỗi. |
| `auto_start_no_device` | WARN | Settings `enabled=true` lúc khởi động nhưng không còn thiết bị nào để tự bật. |
| `auto_start_resume` | INFO | Khôi phục tự động sau khởi động: `device_id/name`, `connected`, `endpoint_id`, `bt_address`. |
| `scan_selection_reconcile` | INFO | Thiết bị đang chọn không còn trong kết quả quét: `reason`, `previous`, `fallback`, `lost_selected`, `enabled`, `auto_start_pending`. |
| `selected_device_missing` | WARN | Thiết bị đang chọn biến mất khi đang bật/chờ tự bật; app tắt keep-alive, chọn fallback. Kèm `previous`, `reason`. |

### 4.2. Thao tác người dùng & cấu hình

| Sự kiện | Cấp | Trường chính / ý nghĩa |
| --- | --- | --- |
| `ui_action` | INFO | `action` + chi tiết theo hành động (xem bảng dưới). |
| `ui_overlay` | DEBUG | `overlay`: `devices` hoặc `menu`; chỉ bản debug. |
| `diagnostic_snapshot` | INFO | `action:"user_requested"`, `version`, `enabled`, `autostart`, `selected_id`, `devices`, `engine`, `last_scan_duration_ms`, `power` (`active_scheme`, `usb_selective_suspend`, `sleep_after`), `settings_path`, `log_paths`. |
| `autostart_changed` | INFO | `enabled`, `command`; sau khi ghi/xoá HKCU Run thành công. |
| `autostart_change_failed` | ERROR | `error`; không ghi được registry autostart. |
| `settings_loaded` | INFO | `path`, `selected_device_id/name`, `enabled`, `signal_profile`. |
| `settings_default` | INFO | `path`, `reason:"not_found"`; lần chạy đầu chưa có file cấu hình. |
| `settings_corrupt` | WARN | `path`, `error`, `backup` (`settings.json.corrupt`); app dùng mặc định, giữ bản sao file hỏng. |
| `settings_read_failed` | WARN | `path`, `error`; lỗi đọc (không phải do chưa có file). |
| `settings_saved` | DEBUG | `path`, `selected_device_id/name`, `enabled`, `signal_profile`; chỉ bản debug. |
| `settings_save_failed` | ERROR | `error`; ghi cấu hình thất bại. |

Các giá trị `ui_action.action` hiện có:

| `action` | Trường thêm | Khi nào |
| --- | --- | --- |
| `start_keepalive` | `device_id`, `device_name`, `connected`, `endpoint_id`, `bt_address`, `profile` | Bấm **Bật giữ kết nối**. |
| `stop_keepalive` | `device_id`, `uptime_secs`, `waiting_secs`, `frames_written`, `reconnects` | Bấm **Tắt giữ kết nối**. |
| `device_selected` | `device_id`, `device_name`, `connected`, `was_enabled` | Chọn thiết bị khác trong dropdown. |
| `scan_clicked` | `scan_seq`, `selected_device_id`, `enabled` | Bấm **Quét lại**. |
| `theme_selected` | `requested` (`light`/`dark`), `current` | Bấm **Sáng** hoặc **Tối** trên titlebar; nếu khác theme hiện tại thì tiếp theo là `theme_changed source=manual`. |
| `open_sound_settings` | — | Bấm **Mở cài đặt âm thanh**. |
| `open_log_folder` | `log_dir` | Menu → Mở thư mục log. |
| `toggle_autostart` | `requested`, `exe` | Menu → Khởi động cùng Windows; bật/tắt kèm `tray_icon_changed` và `tray_icon_added`/`tray_icon_removed`. |
| `write_diagnostics` | — | Menu → Ghi chẩn đoán & mở log (sau `diagnostic_snapshot`). |
| `quit` | `enabled`, `phase`, `frames_written` | Menu → Thoát. |
| `window_minimize` | `autostart`, `hide_to_tray` | Nút thu nhỏ. Khi autostart bật: `hide_to_tray=true` ⇒ ẩn xuống tray (`window_hidden_to_tray reason=window_minimize_autostart`), không minimized. Khi tắt: `hide_to_tray=false` ⇒ thu nhỏ xuống taskbar. |
| `window_close` | `enabled`, `autostart`, `hide_to_tray` | Nút đóng cửa sổ. `hide_to_tray=true` khi autostart bật ⇒ ẩn xuống tray (`window_hidden_to_tray`), không thoát. |

### 4.3. Quét & CLI

| Sự kiện | Cấp | Trường chính / ý kiến |
| --- | --- | --- |
| `scan_started` | INFO | `scan_seq`, `reason` (`startup`, `manual`), `manual: true`. Chỉ scan thủ công mới log bắt đầu. |
| `scan_finished` | INFO | `scan_seq`, `reason`, `duration_ms` (bao gồm thời gian giữ trạng thái tối thiểu ~320 ms), `device_count`, `connected_count`, `bluetooth_count`, `default_endpoint_id`, `devices` (rút gọn từng thiết bị). Auto-scan chạy mỗi 5 s khi cửa sổ active; tạm dừng khi ẩn tray/thu nhỏ. |
| `scan_auto_changed` | INFO | `duration_ms`, `device_count`, `devices`; chỉ xuất hiện khi danh sách thiết bị thay đổi so với lần auto trước (bật/tắt thiết bị, đổi mặc định…). Lưu ý: do auto-scan tạm dừng khi ẩn/thu nhỏ, thay đổi thiết bị lúc ẩn có thể được ghi nhận ở lần quét kế tiếp sau khi mở cửa sổ. |
| `scan_failed` | ERROR | `scan_seq`, `reason`, `error`, `duration_ms`; auto chỉ log khi lỗi mới/khác lỗi trước. |
| `bt_registry_unavailable` | WARN | Không đọc được registry Bluetooth (vẫn có thể còn endpoint audio); kèm `error`. |
| `cli_scan` | INFO | Lần chạy `--scan`: `device_count`, `duration_ms`, `scan_path`, `devices` (đầy đủ). |
| `cli_scan_failed` | ERROR | `error`; quét CLI thất bại. |
| `cli_scan_write_failed` | ERROR | `path`, `error`; không ghi được `scan-latest.json` (JSON vẫn có thể in ra stdout và nằm trong `cli_scan`). |

`devices` trong log scan gồm: `id`, `name`, `kind`, `connected`, `default`, `endpoint_id`, `bt_address`, `profile`, `sample_rate`. (`cli_scan`/`scan-latest.json` dùng cấu trúc đầy đủ của `ScanResult`, có thêm `is_bluetooth`, `endpoint_guid`, `container_id`, `default_endpoint_id`, `active_endpoints`, `paired_bluetooth`.)

### 4.4. Engine & stream

| Sự kiện | Cấp | Trường chính / ý nghĩa |
| --- | --- | --- |
| `engine_command_start` | INFO | `device_id/name`, `connected`, `bt_address`, `endpoint_id`, `profile`, `target_changed`, `profile_changed`, `was_running`. Mọi lệnh Start từ UI (kể cả auto-resume). |
| `engine_command_stop` | INFO | `device_id`, `frames_written`, `uptime_secs` của lần chạy hiện tại. |
| `engine_command_shutdown` | INFO | Lệnh thoát từ menu. |
| `engine_phase` | INFO | `from`, `to` (`off`, `starting`, `running`, `waiting`, `error`), `detail`, `device_id/name`, `endpoint_id`, `reconnects`, `frames_written`. Chỉ ghi khi phase hoặc detail thay đổi. |
| `stream_open_attempt` | INFO | `device_id/name`, `endpoint_id`, `sample_rate`, `profile`, `attempt` (bắt đầu từ 1), `backoff_ms` (thời gian chờ trước lần thử này). Từ bản tối ưu hiệu năng, probe endpoint của engine chỉ đọc registry nên `sample_rate` có thể là `null`; `stream_started` vẫn ghi sample rate thật. |
| `stream_started` | INFO | Mở stream thành công **lần đầu** của target hiện tại: `endpoint_id`, `sample_rate`, `channels`, `buffer_frames` (9600 với 200 ms @ 48 kHz), `profile`, `reconnects`. |
| `stream_reconnected` | INFO | Mở lại thành công sau lần đầu (sau `device_lost`, lỗi ghi, hoặc lỗi mở trước đó): cùng trường như `stream_started`; `reconnects` tăng. |
| `stream_open_failed` | ERROR | `device_id`, `endpoint_id`, `error` (HRESULT/mô tả), `attempt`, `next_retry_ms`, `profile`. Engine chuyển `Error` và tự thử lại. |
| `stream_write_failed` | ERROR | `device_id`, `endpoint_id`, `error`, `frames_written`; sau đó `stream_stopped reason=write_error`. |
| `stream_stopped` | INFO | `reason`, `endpoint_id`, `frames_written`, `uptime_secs`. `reason` ∈ `user_stop`, `switch_target`, `profile_changed`, `endpoint_changed`, `device_lost`, `write_error`, `shutdown`, `channel_closed`, `runner_exit`. |
| `stream_endpoint_changed` | WARN | `device_id`, `old_endpoint`, `new_endpoint`; cùng thiết bị nhưng endpoint đổi (ví dụ A2DP/HFP). Stream cũ dừng, mở lại endpoint mới. |
| `device_lost` | WARN | `device_id/name`, `bt_address`, `endpoint_id`, `frames_written`; endpoint không còn active khi đang chạy. Tiếp theo là `stream_stopped reason=device_lost`, `engine_phase running→waiting`, `engine_waiting`. |
| `engine_waiting` | INFO | `device_id/name`, `bt_address`; engine bắt đầu chờ thiết bị quay lại (ghi sau `engine_phase` → `waiting`). |
| `heartbeat` | INFO | Mỗi 60 giây kể từ khi engine khởi động (nếu đang bật): `phase`, `device_id/name`, `endpoint_id`, `uptime_secs`, `waiting_secs`, `frames_written`, `reconnects`, `cpu_percent`, `profile`. Không ghi khi đã TẮT. Heartbeat đầu tiên có thể xuất hiện trước 60 giây sau `stream_started` (vì tính từ lúc engine thread chạy). `cpu_percent` được làm tròn 0,1 nhưng do kiểu `f32` khi serialize có thể hiện `4.599999904632568`; đọc xấp xỉ là 4,6 %. |

Ghi chú về `detail` trong `engine_phase` (tiếng Việt, hiển thị trên UI):

- `Đang mở luồng âm thanh...`
- `Thiết bị chưa kết nối — sẽ tự bật khi thiết bị quay lại`
- `Luồng âm thanh tạm dừng — đang thử mở lại`
- `Không thể mở luồng âm thanh: <error>`

Thứ tự điển hình khi mất rồi có lại thiết bị:

```text
device_lost (WARN) → stream_stopped reason=device_lost → engine_phase running→waiting
→ engine_waiting → (mỗi 60 s: heartbeat phase=waiting, waiting_secs tăng)
→ stream_open_attempt → stream_reconnected → engine_phase waiting→running
→ (mỗi 60 s: heartbeat phase=running, reconnects tăng)
```

## 5. Quy trình điều tra bug

### Bước 0 — Thu thập

1. Ghi lại thời điểm lỗi (giờ máy) và thao tác vừa làm.
2. Nếu app còn chạy: mở **Menu → Ghi chẩn đoán & mở log** để chốt `diagnostic_snapshot` và mở thư mục log.
3. Sao chép `logs\events.jsonl`, `logs\audio-keepalive.log`, `settings.json` (và `logs\scan-latest.json` nếu lỗi liên quan nhận diện thiết bị).
4. Nếu app đã bị kill/crash: file log vẫn còn nhờ flush từng dòng; tìm session cuối qua `app_boot`.

Bộ lọc nhanh (PowerShell, chạy tại `C:\path\to\audio-keep-alive`):

```powershell
# 1) Tóm tắt session app mới nhất (bỏ qua session --scan ngắn): heartbeat, cảnh báo/lỗi, lệnh gần nhất
.\scripts\log-report.ps1

# 1b) Chỉ định một session cụ thể (ví dụ session soak cũ)
.\scripts\log-report.ps1 -Session 20261227-105212-35376

# 2) Toàn bộ sự kiện của session mới nhất (bỏ DEBUG nếu có)
$events = Get-Content .\logs\events.jsonl -Encoding UTF8 | ForEach-Object { $_ | ConvertFrom-Json }
$session = ($events | Where-Object event -eq 'app_boot' | Select-Object -Last 1).session
$events | Where-Object session -eq $session | Where-Object level -ne 'DEBUG' |
  Select-Object seq,ts,level,event,phase,detail,device_name,error |
  Format-Table -Wrap -AutoSize

# 3) Mọi WARN/ERROR của 5 session gần nhất
$events | Where-Object level -in 'WARN','ERROR' | Select-Object -Last 40 ts,level,event,device_name,error | Format-Table -Wrap

# 4) Tốc độ ghi frame giữa 2 heartbeat liên tiếp
$hb = $events | Where-Object event -eq 'heartbeat' | Select-Object -Last 2
if ($hb.Count -eq 2) {
  $seconds = ([datetime]$hb[1].ts - [datetime]$hb[0].ts).TotalSeconds
  $fps = ($hb[1].frames_written - $hb[0].frames_written) / $seconds
  "fps=$([math]::Round($fps,1))  uptime=$($hb[1].uptime_secs)s  reconnects=$($hb[1].reconnects)"
}
```

Gợi ý: dán `$session` và khoảng thời gian lỗi vào báo cáo; đính kèm các dòng từ `ui_action` ngay trước lỗi tới sự kiện cuối cùng.

### Bước 1 — Xác định app có đang "giữ" không

Chuỗi thành công tối thiểu:

```text
logging_started → app_boot → settings_loaded → app_view_ready → scanner_thread_started
→ scan_started/scan_finished → engine_thread_started → ui_action start_keepalive
→ engine_command_start → engine_phase off→starting → stream_open_attempt
→ stream_started → engine_phase starting→running → heartbeat (mỗi 60 s)
```

Dấu hiệu khỏe mạnh:

- `heartbeat.phase = "running"`, `frames_written` tăng khoảng **2.880.000 frame/phút** (48.000 frame/s × 2 kênh; mỗi frame = 1 mẫu mỗi kênh), `reconnects` ổn định, `uptime_secs` tăng.
- `cpu_percent` thường dưới vài phần trăm một nhân (số đo thực tế trong [TEST-REPORT.md](TEST-REPORT.md)).
- Không có `device_lost`/`stream_stopped` ngoài dự kiến.

Nếu `frames_written` không tăng giữa hai heartbeat: tìm `stream_open_failed`, `stream_write_failed`, `stream_stopped`, `device_lost` ngay trước đó.

### Bước 2 — Các kịch bản thường gặp

**A. Bấm Bật nhưng không vào `running`**

- Không thấy `ui_action action=start_keepalive`: click không tới app / đang bận overlay / app không phản hồi (kiểm tra `app_boot` còn sống, heartbeat gần nhất). Đây là lỗi UI/tiến trình, không phải audio.
- Có `start_keepalive` nhưng không có `engine_command_start`: kiểm tra `ui_select_missing_device` hoặc trạng thái `scanning`/thiết bị không tồn tại.
- Có `engine_command_start`, chọn thiết bị chưa kết nối: bình thường sẽ thấy `engine_phase → waiting`, `engine_waiting`, heartbeat `waiting`; chờ tới khi thiết bị được bật.
- Có `stream_open_failed`: đọc `error`, `attempt`, `next_retry_ms`. Thử lại tăng dần 0.5 → 1 → 2 → 4 → 5 s. Nếu endpoint active nhưng HRESULT lỗi liên tục, kiểm tra driver/định dạng mặc định, thử bật lại Bluetooth hoặc chọn thiết bị khác. Ghi lại `scan_finished.devices` để xác nhận endpoint đúng.
- `engine_phase` kẹt `starting`: tìm `stream_open_attempt` cuối; xem có `stream_open_failed`/`stream_started` sau đó không. Nếu không có gì trong > 10 s, engine có thể bị treo trong lời gọi COM (hiếm); lấy last-gasp từ log và khởi động lại app.

**B. Loa ngắt kết nối / tự tắt sau một khoảng**

1. Lấy `device_lost.ts` (hoặc thời điểm mất trong `stream_stopped`) và `stream_started`/`stream_reconnected` gần nhất trước đó. Nếu khoảng cách xấp xỉ **15 phút** và vài giây, đó là timer firmware LG SP2. Kiểm tra xem trước đó `heartbeat.frames_written` có tăng đều và `phase=running` không.
2. Nếu frame vẫn tăng tới sát lúc mất (app đã gửi tín hiệu liên tục) nhưng loa vẫn tắt: tín hiệu có thể bị mute/volume 0, bị firmware bỏ qua, hoặc thiết bị tắt vì lý do khác (hết pin, hộp sạc, nút nguồn, khoảng cách). Thử tăng âm lượng khỏi 0 (không Mute), thử profile `AudibleGuard`, và kiểm tra log Bluetooth của Windows.
3. Nếu frame **không** tăng hoặc có `stream_stopped`/`stream_write_failed` ngay trước `device_lost`: lỗi ở phía stream/driver/endpoint, không phải firmware bỏ qua tín hiệu. Xem chi tiết lỗi và các lần `stream_open_attempt` sau đó.
4. Nếu app không có bất kỳ log nào sau thời điểm X: tiến trình đã chết hoặc bị treo. Tìm `app_exit`/`window_closed`/`engine_command_shutdown`/`engine_command_channel_closed`. Không có `app_exit` + không có sự kiện sau X → crash/kill/suspend. Đối chiếu Windows Event Log (Application, System) và lịch sử ngủ/nguồn; log không thể ghi khi máy ngủ.
5. Nếu `device_lost` rồi không có `stream_reconnected`: xem các `stream_open_attempt`/`stream_open_failed` và `engine_phase waiting`; nếu không có `stream_open_attempt` nào sau khi loa bật lại, nghĩa là Windows chưa đưa endpoint về trạng thái active (lỗi tầng Bluetooth/OS, không phải engine). Đối chiếu danh sách thiết bị (`scan_auto_changed`/`scan_finished`) và Bluetooth trong Windows.

**C. Tự kết nối lại (reconnect)**

Trình tự mong đợi sau khi endpoint trở lại: `stream_open_attempt → stream_reconnected → engine_phase waiting→running`; `reconnects` tăng 1; heartbeat `running` kế tiếp có `reconnects` mới. Nếu thấy `stream_reconnected` nhưng loa vẫn tắt, quay lại B. Nếu `stream_open_failed` lặp lại, đọc error/HRESULT.

**D. App tự thoát / đóng cửa sổ / ẩn xuống tray**

- **Ẩn xuống tray (không thoát):** khi **Khởi động cùng Windows đang bật**, `ui_action action=window_close` có `hide_to_tray=true` + `window_hidden_to_tray reason=window_close_autostart`; nút `—` → `ui_action action=window_minimize` (`hide_to_tray=true`) + `window_hidden_to_tray reason=window_minimize_autostart`; hoặc Alt+F4/WM_CLOSE → `window_hidden_to_tray reason=os_close_request`. Tiến trình vẫn sống, `heartbeat`/`stream_*` tiếp tục; cửa sổ không còn visible. Mở lại bằng chuột trái icon tray (`tray_action action=show`), shortcut desktop (`second_instance_focus_existing`) hoặc tray → **Mở Audio Keep-Alive**.
- **Thoát thật:** `ui_action action=quit` (Menu → Thoát) hoặc `tray_action action=quit` (menu tray → Thoát) + `engine_command_shutdown` + `stream_stopped reason=shutdown` + `tray_icon_removed` + `app_exit reason=event_loop_returned`. Nếu thoát bằng `×`/Alt+F4 khi autostart **tắt**: `window_closed` + `app_exit reason=window_closed` + `app_exit reason=event_loop_returned`.
- `ui_action action=quit` + `engine_command_shutdown`: menu Thoát.
- `second_instance_focus_existing` (instance mới; cửa sổ cũ được `ShowWindow` ngầm, không log trong session cũ): mở app lần hai khi instance cũ đang ẩn/đang chạy; session mới ghi `app_exit reason=second_instance` rồi thoát.
- `started_hidden_to_tray` + `tray_icon_added` + `tray_ready icon_visible=true`: app được Windows khởi động qua `--autostart` và ẩn sẵn dưới tray.
- `second_instance_blocked`: fallback khi không tìm thấy cửa sổ cũ để đánh thức.
- Không có `app_exit` nào: crash/bị kill/mất điện/ngủ. Xem sự kiện cuối và Windows Event Log.

**E. Quét thiết bị sai / thiếu**

- Chạy `dist\AudioKeepAlive.exe --scan` (hoặc bản debug) rồi xem `logs\scan-latest.json` và `cli_scan`.
- Thiết bị Bluetooth chỉ xuất hiện nếu đã ghép trong Windows và có COD Audio/Video hoặc endpoint A2DP. Điện thoại chỉ có HFP sẽ bị lọc.
- Thiết bị chưa ghép/đang ở chế độ pairing sẽ không có trong registry → không hiện. Ghép trong Windows Settings trước, bấm **Quét lại**.
- Lỗi đọc registry: tìm `bt_registry_unavailable`; nếu không có endpoint render nào, `scan_failed`/`cli_scan_failed` kèm error.
- `scan_auto_changed` chỉ log khi danh sách đổi; nếu không thấy dòng này khi bật/tắt loa, có thể auto scan đang lỗi hoặc endpoint vẫn active trong registry (kiểm tra `scan_auto_changed.devices`).

**F. Không mở được log / thiếu file**

- Kiểm tra `app_boot.log_dir` và `log_dir_exists`; nếu log_dir không tồn tại hoặc không ghi được, logger tắt. Kiểm tra quyền thư mục, ổ đĩa, phần mềm bảo vệ.
- Nếu chỉ thiếu `settings_saved`/`ui_overlay`: bình thường với bản release (DEBUG bị tắt).
- `events.jsonl.prev`/`audio-keepalive.log.prev` là log của chu kỳ trước khi xoay vòng.

**G. Tìm nguyên nhân tầng hệ điều hành**

Sự kiện của app không thấy được lý do Windows ngắt Bluetooth/A2DP. Khi cần, đối chiếu thêm:

```powershell
Get-WinEvent -FilterHashtable @{LogName='System'; StartTime=(Get-Date).AddHours(-2); Level=1,2,3} |
  Where-Object { $_.ProviderName -match 'Bluetooth|BTH|Kernel-PnP|Power|Audio' } |
  Select-Object -First 40 TimeCreated,ProviderName,Id,LevelDisplayName,Message | Format-List
```

(Chọn khoảng thời gian quanh `device_lost`; tên provider/event ID tùy driver máy.) `diagnostic_snapshot.power` đã ghi sẵn active scheme, USB selective suspend và sleep-after để đối chiếu.

**H. Giao diện Sáng/Tối không như mong đợi**

- Mở app: `theme_initial.mode` phải khớp giao diện Windows (máy này lúc kiểm thử: Windows đang Tối ⇒ `theme_initial mode="dark" source="system"`). Nếu Windows đang tối mà app ra sáng, kiểm tra `theme_initial.system_appearance`, `ui_action` có `theme_selected` gần đó không, và xem có app nào gọi đổi theme ngay sau khi mở không.
- Bấm nút trên titlebar: phải thấy `ui_action action=theme_selected`, rồi (nếu đổi) `theme_changed from=… to=… source="manual"`. Bấm lại cùng phía đang chọn chỉ ghi `ui_action`, không có `theme_changed`.
- Windows đổi giao diện khi app đang mở: GPUI gửi callback appearance; app ghi `theme_changed ... source="system"` và nút chuyển về đúng phía Windows. Lựa chọn thủ công trước đó bị thay bằng theme của hệ thống ở lần đổi kế tiếp; khởi động lại app cũng luôn bắt đầu từ `theme_initial` theo Windows.
- Lựa chọn thủ công không ghi vào `settings.json` (không có trường theme); nếu cần app luôn theo Windows, chỉ cần mở lại hoặc để Windows đổi theme.

**I. Tray / xung đột giữa ẩn xuống tray và thoát**

- Không thấy icon tray: kiểm tra **Menu → Khởi động cùng Windows** có đang bật không (icon tray chỉ tồn tại khi bật); xem `tray_ready`, `tray_icon_added`, `tray_icon_changed`, `tray_icon_add_failed`, `tray_error`. Trên Windows 11 icon mới thường nằm trong mục ẩn `▲` cạnh đồng hồ.
- Menu tray không hiện đúng giao diện/theme: menu tự vẽ ghi `tray_menu_opened` kèm `theme` (`dark`/`light`). Nếu có `tray_error` với `context=menu_render`/`show_menu`, app đã quay về menu Win32 gốc. Theme menu lấy từ `AppsUseLightTheme` của Windows (không theo nút Sáng/Tối thủ công trong cửa sổ); biến QA `AUDIO_KEEP_ALIVE_TRAY_THEME=light|dark` chỉ dùng khi kiểm thử.
- Bấm `×` (hoặc `—`) mà app không thoát/mất khỏi taskbar: bình thường khi autostart đang bật — tìm `window_hidden_to_tray`; muốn thoát thật dùng **Menu → Thoát** hoặc menu chuột phải icon tray → **Thoát**. Muốn `×` thoát như cũ và `—` thu nhỏ xuống taskbar: tắt **Khởi động cùng Windows** trước.
- App vẫn chạy sau khi đóng cửa sổ và không tìm lại được: launch lại shortcut/exe lần nữa — instance mới sẽ gọi `ShowWindow` cho cửa sổ cũ (`second_instance_focus_existing`) rồi thoát; nếu có `second_instance_blocked` nghĩa là chưa tìm thấy cửa sổ cũ (thử lại sau vài giây).
- Thoát xong còn icon tray: tìm `tray_icon_removed` / `app_exit`; nếu crash/kill có thể icon tồn tại tới khi rê chuột; chạy lại app hoặc tray → Thoát để dọn. Kiểm tra `tray_action quit`, `tray_icon_removed`.
- `--autostart` mà cửa sổ vẫn hiện: xem `started_hidden_to_tray`; điều kiện là cả tham số `--autostart` **và** giá trị Run còn tồn tại (`autostart_enabled`). Nếu Run đã bị xóa nhưng app vẫn được gọi `--autostart`, app không ẩn và icon tray tắt.

## 6. Chế độ dòng lệnh

| Lệnh | Tác dụng |
| --- | --- |
| `dist\AudioKeepAlive.exe` | Chạy app bình thường (GUI, một instance). |
| `dist\AudioKeepAlive.exe --autostart` | Dùng bởi HKCU Run. Nếu Khởi động cùng Windows vẫn bật: app ẩn cửa sổ xuống tray (`started_hidden_to_tray`) và vẫn giữ kết nối; nếu Run đã bị xóa, app mở cửa sổ bình thường. |
| `dist\AudioKeepAlive.exe --scan` | Quét thiết bị, ghi `logs\scan-latest.json` + `cli_scan`, in JSON ra stdout nếu có, thoát. Không cần instance đang chạy; vẫn ghi log session riêng. |
| `dist\AudioKeepAlive.exe --console` | Bật mirror log ra stdout. Chỉ thấy nếu chạy từ terminal có console (app là GUI subsystem, không tự mở console); bản debug luôn bật console. |
| `--console --scan` | Kết hợp: log text + JSON ra terminal khi chạy từ terminal. |

Bản release không mở cửa sổ console. Bản debug (`cargo run --bin AudioKeepAlive`) mở console và ghi thêm DEBUG; dùng bản debug để tái hiện lỗi UI chi tiết nếu cần, nhưng nhớ rằng `settings.json` và log dùng chung thư mục dự án.

Vì bản release là ứng dụng GUI, PowerShell có thể trả về trước khi tiến trình `--scan` kịp in. Muốn nhận stdout/xem log console một cách chắc chắn, dùng:

```powershell
cd C:\path\to\audio-keep-alive
Start-Process -FilePath .\dist\AudioKeepAlive.exe -ArgumentList '--console','--scan' `
  -WorkingDirectory (Get-Location) -Wait -RedirectStandardOutput .\logs\scan-console.txt -RedirectStandardError .\logs\scan-console.err
Get-Content .\logs\scan-console.txt
```

File này chỉ là bản sao console của một lần quét; nguồn sự thật vẫn là `events.jsonl` và `logs\scan-latest.json`.

## 7. Giới hạn của log

- Không log nội dung âm thanh, không log mức âm lượng/mute (bản 1.0.0 chưa đọc các giá trị này). Vì vậy không thể kết luận hệ thống đang Mute chỉ từ log; hãy kiểm tra Windows Sound.
- `heartbeat` đo CPU toàn tiến trình (không tách theo thread) và là giá trị gần đúng; lần đầu sau khởi động thường cao hơn do UI/tính toán khởi tạo.
- Log không có timestamp đơn điệu (wall clock); nếu đồng hồ hệ thống bị chỉnh, tính khoảng thời gian bằng `uptime_secs`/`waiting_secs` thay vì `ts`.
- Khi máy ngủ/hibernate hoặc tiến trình bị treo cứng, không có sự kiện nào được ghi trong khoảng đó; khoảng trống > 60 giây giữa hai heartbeat là dấu hiệu cần kiểm tra.
- File log xoay vòng chỉ ở lần khởi động kế tiếp (xem mục 3); log cũ có thể bị xoá khi đã có `.prev` và file hiện tại > 5 MB. Sao lưu trước khi chạy lại app nếu cần giữ bằng chứng.
- `--scan`/CLI ghi `app_exit reason=cli_scan` và một session riêng; đừng nhầm session ngắn này với session của app đang chạy khi lọc log.

## 8. Liên kết mã nguồn

- Logger & schema: `src/logging.rs` (hàm `init`, `write_line`, `info/warn/error/debug`).
- Sự kiện UI, autostart, chẩn đoán, CLI, vòng đời: `src/main.rs`.
- Chuyển phase/stream/reconnect/heartbeat: `src/engine.rs`.
- Scan & lỗi quét: `src/scanner.rs`; nhận diện thiết bị: `src/devices.rs`.
- Settings: `src/settings.rs`; autostart/bo góc/mở thư mục: `src/winutil.rs`.
- Kiến trúc tổng thể: [ARCHITECTURE.md](ARCHITECTURE.md); kết quả kiểm thử: [TEST-REPORT.md](TEST-REPORT.md).
