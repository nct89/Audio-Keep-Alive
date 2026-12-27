# Báo cáo kiểm thử — Audio Keep-Alive 1.0.0

> Tài liệu kỹ thuật chi tiết (tiếng Việt). Một số định danh thiết bị và đường dẫn cá nhân đã được ẩn danh trước khi công bố.


- **Ngày:** 27/12/2026 (giờ máy UTC+7).
- **Máy:** Windows 11 PC, Windows 11, màn hình 1920×1080 @ 100%.
- **Thiết bị đích:** LG SP2(B2), Bluetooth A2DP, 48 kHz, đang là thiết bị mặc định (`Speakers (LG SP2(B2))`). Hai thiết bị ghép khác: HUAWEI FreeBuds SE 4 ANC, Soundcore R100 (đều chưa kết nối).
- **Bản đang triển khai:** `dist\AudioKeepAlive.exe`, **5.596.160 byte**, SHA-256 `8DBB929F789E5E7854753B6371C0ED20F7E278054AF813D273E410C33392B3FD` (build lúc 18:49:18: **bản release size-optimized** `opt-level="z"`, `lto="fat"`, `panic="abort"`, `strip`, `codegen-units=1` — mục 13; gồm toàn bộ menu tray/GDI+/AGPL của mục 12). **14/14** unit test, release 0 warning.
- **Bản tối ưu hiệu năng liền trước:** `28C04A1D809626F72C63A09D614BFCDE798E101853DC9FD93F9B617F57A2F7C6` (10.593.280 byte, build 13:15:30: engine/scanner/UI idle/trim working set, nút `—` khi autostart bật cũng ẩn tray, release LTO — mục 11); 11/11 test. Bản này thay B364 về hành vi/hiệu năng nhưng giữ nguyên giao diện.
- **Bản UI B364:** `B36470C2D894797A7AA0614022869D8038A79DAF6613AE648CA5FD7043926055` (12.039.168 byte, build 12:46:12: titlebar 50 px, nút Sáng/Tối 114×28 lề 11 px, cửa sổ 560×360; icon/theme/tray/hook đóng OS — mục 10) — dùng làm **baseline hiệu năng** và nguồn bộ ảnh `01`–`08`; chạy ~15 phút trước khi thay bằng bản tối ưu.
- **Các bản tối ưu trung gian:** A8A6055D (10.591.232 byte, 13:01:06; phát hiện trim khi minimized gây 9,06 % CPU), 9756DA32 (10.591.232 byte, 13:05:33; bỏ trim minimized, thêm guard startup trim), 31BB3150 (10.593.280 byte, 13:11:22; loop 80 ms + minimize→tray), 28C04A1D (10.593.280 byte, 13:15:30; pump bỏ tick rỗng) — tất cả 11/11 test, 0 warning.
- **Các bản menu tray:** `8474A7ECBCF6B63E0694A355F78EE1E3D9A16B9F9CD137B331A3C2D7C385AEFC` (10.635.776 byte, build 13:44:35; menu GDI+ đầu tiên, 14/14 test) và **69131023…DBB4A9A** (10.633.728 byte, build 13:47:13; thêm timer dự phòng đóng khi click ngoài + dịch phụ đề 2 px, 14/14 test) — đều 0 warning.
- **Bản phát hành GitHub (v1.0.0, size-optimized):** **8DBB929F789E5E7854753B6371C0ED20F7E278054AF813D273E410C33392B3FD**, **5.596.160 byte** (5,60 MB / 5,34 MiB), build 18:49:18; profile `opt-level="z"`, `lto="fat"`, `panic="abort"`, `strip=true`, `codegen-units=1`; **14/14 test**, release 0 warning. Đây là bản thay thế asset v1.0.0 cũ `6976…` (10.624.512 byte) trên GitHub; release notes/README/badge đã cập nhật. Bản thử đầu tiên cùng cấu hình (truyền qua biến môi trường) hash `D4ACF21D…E181FEFD`, cùng dung lượng 5.596.160 byte; bản release cuối build lại sau khi đưa profile vào `Cargo.toml` nên hash khác do timestamp/PE header. Chi tiết thí nghiệm ở mục 13.
- **Ảnh dùng cho README GitHub:** `02-running.png` được chụp lại từ bản 69131023 lúc 15:43 (uptime ~1:53, CPU 3,0 %) để thay ảnh cũ CPU 6,1 %; `hero-dark.png`, `hero-light.png`, `feature-states.png` được ghép từ ảnh chụp thật; các ảnh còn lại giữ nguyên từ các bản trước (giao diện tương đương).
- **Bản tray/OS-hook trước đó:** `CDFBF299E6B1A29A72257C4BBD68E0B9DADDF7146C7D313E6A59E9089E696BF0` (12.039.168 byte, build 12:31:06) — chạy **14 phút 49 giây** (39 sự kiện, 0 lỗi), dùng để test ẩn/hiện/thoát tray và `WM_CLOSE`. Trước đó là BD83/A967… (UI/tray, 11.955.712 byte, 12:27:53 / 12:25:11).
- **Bản theme/icon 9BF…:** `9BF73750A97DFB0992B197523E56FA730B92516A39834A9BF021E4A2114DFB95` (12.002.304 byte, build 12:01:23) — chạy **20 phút 36 giây** (session `20261227-120137-26916`, 78 sự kiện, 0 lỗi).
- **Lịch sử soak khác:** 492C… 17 phút 02 giây (build 11:41:01); C15FF… 31 phút 34 giây (build 10:59:08, sửa lỗi `seq`); E91FF… 15 phút 57,5 giây (build 10:51:46, phát hiện lỗi `seq`). Tất cả 0 lỗi/mất kết nối.

## 0. Tóm tắt kết quả

| Hạng mục | Kết quả | Ghi chú |
| --- | --- | --- |
| Build release, cảnh báo biên dịch | **Đạt** | 0 warning ở bản hiện tại; **14/14** unit test pass. |
| Quét thiết bị thật | **Đạt** | Ra đúng LG SP2 + HUAWEI + Soundcore; lọc điện thoại chỉ có HFP. |
| Khởi chạy release không console | **Đạt** | Chỉ có cửa sổ `Zed::Window`; không có cửa sổ console. |
| Giao diện 4 trạng thái + quét + menu | **Đạt** | Ảnh chụp thực tế trong `docs/screenshots/`; cả giao diện Tối và Sáng. |
| Giao diện tự động theo Windows (Sáng/Tối) | **Đạt một phần** | Windows đang Tối ⇒ khởi động `theme_initial mode=dark source=system`; bấm Sáng/Tối đổi toàn UI (`theme_selected`, `theme_changed source=manual`). Chưa kích hoạt thay đổi theme Windows trực tiếp — mục 9. |
| Nút Sáng/Tối nằm ngang trước min/close | **Đạt** | Pill **114×28** trên titlebar 50 px, **lề trên/dưới 11 px**, trước nút thu nhỏ/đóng; click PostMessage hoạt động; ảnh 01–08. |
| Nút Sáng/Tối không còn sát viền trên | **Đạt** | Tăng titlebar 42 → 50 px, pill 30 → 28 px (lề 6 → **11 px**), cửa sổ 352 → 360 px; ảnh đo viên xanh bắt đầu y≈12 px (trước 7 px); kiểm tra ảnh 02/07. |
| Animation chuyển Sáng/Tối | **Đạt** | Cross-fade toàn palette + viên chọn trượt 54 px trong **220 ms**; đã chụp frame giữa (~70 ms) thấy màu trung gian và pill đang trượt; 14 test (có test `Palette::lerp`). |
| Logo bên trái tiêu đề = logo tile mới | **Đạt** | Tile vector 22×22 (nền trắng bo góc + 4 thanh xanh), cùng thiết kế icon; ảnh 01–08. |
| Căn chỉnh icon trước văn bản | **Đạt** | `icons::icon()` bù xuống 1.5 px, riêng `dots` của Menu +0.75 px; đo lại tâm icon–chữ lệch ≤0.5 px (Menu 319.5 vs 320.0; loa 319.0 vs 319.0–321.0; bluetooth 155.5 vs 155.5) — mục 10. |
| Thu gọn khoảng cách thu nhỏ/đóng | **Đạt** | Mỗi nút 44 → **34 px**; tâm hai nút cách nhau 34 px (trước 44 px). |
| Icon desktop & taskbar từ `logo.png` | **Đạt** | ICO 9 kích thước nhúng resource ID 1; `ExtractIconExW`=1 group, `ExtractAssociatedIcon` OK, class icon handles khác 0; ảnh chụp taskbar cho thấy icon mới; tạo shortcut desktop (chưa double-click) — mục 9. |
| Dropdown bằng chiều rộng ô chọn thiết bị | **Đạt** | Sửa 404 → 394 px, dùng chung hằng số `DEVICE_SELECTOR_W`; ảnh `05-devices.png` đã cập nhật (mục 8). |
| Bật / Tắt / đổi thiết bị / chờ / quét lại | **Đạt** | Kiểm chứng bằng thao tác nền + log; xem mục 3. |
| Tray & Khởi động cùng Windows | **Đạt** | Icon tray chỉ có khi autostart bật (`tray_icon_added/changed`); `--autostart` ẩn cửa sổ dưới tray; X/Alt+F4 ẩn xuống tray khi autostart bật; **người dùng đã chuột phải thật vào icon tray mở menu tự vẽ (foreground=AudioKeepAliveTrayMenu) và bấm “Ẩn xuống tray”**; tray trái/phải và menu kiểm thêm qua callback/PostMessage; mở lại bằng shortcut đánh thức cửa sổ; tắt autostart thì gỡ icon. Chưa reboot thật — mục 10, 12. |
| Menu tray tự vẽ giống Menu trong cửa sổ chính | **Đạt** | Popup GDI+ 258×325: header, phụ đề, 6 hàng, 3 separator, icon, check xanh, hover, bo góc/viền/bóng; Tối/Sáng (Sáng chụp qua QA override); `↓`/`Enter`/`Esc`/hover/click ngoài/Ẩn/Mở/Thoát test qua PostMessage; **người dùng đã right-click thật mở menu và click Ẩn thành công**; chưa bật-tắt theme Windows thật khi menu mở; 3 mục autostart/log/diagnostics chưa click — mục 12. |
| Đóng cửa sổ / thoát | **Đạt** | Autostart bật: ×, Alt+F4/WM_CLOSE ẩn xuống tray, stream tiếp tục. Autostart tắt: ×/WM_CLOSE thoát sạch. Menu → Thoát/tray → Thoát thoát sạch, gỡ icon tray. |
| Nút thu nhỏ khi autostart bật | **Đạt** | `—` ghi `window_minimize` (`hide_to_tray=true`) + `window_hidden_to_tray reason=window_minimize_autostart`; cửa sổ ẩn, stream tiếp tục, WS 6,3 MB (mục 11). |
| Luồng WASAPI thực sự active | **Đạt** | Session `AudioKeepAlive.exe` state=Active; 48.000 frame/s. |
| Hiệu năng & bộ nhớ | **Đạt** | Working Set 85,8 → **13–17 MB** khi hiện, **4–6 MB** khi ẩn tray; Private commit ~63 MB (sàn GPUI/D3D); CPU ẩn tray ~**0,3–0,6 %** một nhân; exe 12,0 → **5,6 MB** (−53 %). Chi tiết mục 11, 13. |
| Soak 15+ phút với LG SP2 | **Đạt** | E91FF… 15 phút 57,5 giây; C15FF… **31 phút 34 giây**; 492C… 17 phút 02 giây; **9BF… 20 phút 36 giây**; CDF 14 phút 49 giây; B364 ~15 phút; đều 0 lỗi/mất kết nối. Bản 28C chạy ổn định ~11 phút; bản menu tray 6913… đang chạy; xem 4.1–4.2, 9, 10, 11, 12. |
| Chống tắt loa khi **không có audio nào khác** | **Đạt (kiểm chứng nền tảng)** | Bằng chứng 15 phút là từ prototype Python ngày 25/12; soak hôm nay có Chrome phát audio nên không phải phép thử “im lặng hoàn toàn” — xem mục 4.3. |
| Tự reconnect sau khi loa tắt/bật vật lý | **Chưa kiểm chứng** | State machine có nhánh Waiting→Running; đã thử chọn thiết bị disconnect rồi quay lại, chưa power-cycle LG. |
| Menu chẩn đoán / mở Settings / mở thư mục log | **Đạt một phần** | Người dùng thao tác thật: mở thư mục log (11:10:46) và Sound Settings (11:10:58); log ghi `ui_action`, không có `open_*_failed`. Ghi chẩn đoán chưa click; xem 5.2, 6. |
| Thao tác chuột/bàn phím thật (toàn bộ), kéo titlebar, DPI khác | **Chưa kiểm chứng đầy đủ** | Hầu hết test qua PostMessage/PrintWindow; người dùng đã click thật vài mục menu chính, **chuột phải icon tray thật và click “Ẩn xuống tray” trên menu mới (13:53:55–13:54:06)**. Chưa thử kéo titlebar, phím thật, DPI khác. |

## 1. Build & unit test

Môi trường: Rust 1.97.1 (`rustc` MSVC), Windows SDK 10.0.26100, crate `gpui-x 0.2.6`, `windows 0.62.2`.

```powershell
cargo test --bin AudioKeepAlive
# running 14 tests ... test result: ok. 14 passed; 0 failed

cargo build --release --bin AudioKeepAlive
# Finished `release` profile [optimized] target(s); không có warning
```

14 unit test:

- `devices::tests::parses_bt_mac_from_interface_path`
- `devices::tests::classifies_cod_minor`
- `devices::tests::kind_from_text_names`
- `audio::tests::ultrasonic_wave_is_quiet_and_non_silent`
- `audio::tests::audible_guard_is_a_bit_louder`
- `audio::tests::silence_wave_is_zero`
- `logging::tests::event_fields_cannot_overwrite_envelope_fields` (thêm sau lỗi ở mục 5.1)
- `theme::tests::system_appearance_maps_to_theme_mode`
- `theme::tests::dark_palette_is_dark_and_distinct_from_light`
- `theme::tests::toggle_selected_and_palette_values_are_mode_specific`
- `theme::tests::palette_lerp_hits_both_ends_and_midpoint` (cho animation 220 ms)
- `tray::tests::apps_theme_value_maps_to_light_or_dark` (menu tray Sáng/Tối)
- `tray::tests::tray_menu_layout_matches_main_menu_proportions` (258 px, 6 hàng, 3 separator)
- `tray::tests::tray_menu_hit_testing_skips_separators_and_outside` (hit-test hàng)

Lịch sử build: C15FF… (sửa log) 7/7; 492C… (sửa dropdown) 7/7; 57D0E… (icon + theme, 12.001.280 byte, 11:58:12) 10/10; 9BF… (thêm viền DWM, 12.002.304 byte, 12:01:23) 10/10; 3F5C… (UI animation + căn chỉnh + caption 34 px, 12.024.320 byte, 12:22:05) 11/11; A967… (thêm tray, 11.955.712 byte, 12:25:11) 11/11; BD83… (tinh chỉnh nudge cuối, 11.955.712 byte, 12:27:53) 11/11; CDFBF299…696BF0 (thêm hook đóng OS, 12.039.168 byte, 12:31:06) 11/11; B36470C2…926055 (titlebar 50 px, pill 28 px lề 11 px, cửa sổ 560×360, 12.039.168 byte, 12:46:12) 11/11; A8A6/9756/31BB/28C (tối ưu hiệu năng — mục 11) 11/11; **8474A7EC…85AEFC → 69131023…DBB4A9A** (menu tray GDI+ — mục 12) 14/14. Các lần build/test cuối đều không có dòng `warning:`. (Vài bản build trung gian trong quá trình phát triển có cảnh báo dead-code; đã dọn sạch trước khi build cuối.)

## 2. Quét thiết bị & ánh xạ

Chạy `dist\AudioKeepAlive.exe --scan` (release, không console) và đọc `logs\scan-latest.json`:

- `duration_ms`: 7–13 ms.
- 3 thiết bị:
  - **LG SP2(B2)** — connected=true, default=true, kind=speaker, profile=A2DP, sample_rate=48000, MAC `A1B2C3D4E5F6`, endpoint `{0.0.0.00000000}.{11111111-2222-3333-4444-555555555555}`.
  - **HUAWEI FreeBuds SE 4 ANC** — paired, connected=false, headphones, A2DP, MAC `112233445566`.
  - **Soundcore R100** — paired, connected=false, headphones, A2DP, MAC `665544332211`.
- Điện thoại đã ghép (major class 2, chỉ có HFP) **không xuất hiện** trong danh sách đích.
- `active_endpoints=1`, `default_endpoint_id` trỏ đúng LG SP2. Đối chiếu bằng pycaw: trong các render device chỉ `Speakers (LG SP2(B2))` ở trạng thái Active; khớp với kết quả scan.
- `scan_started`/`scan_finished` thủ công có `duration_ms=320` do app giữ trạng thái “Đang quét” tối thiểu (320 ms) trên thread nền; không ảnh hưởng UI.
- Lỗi quét, registry Bluetooth không đọc được, điện thoại lọt danh sách: **chưa tái hiện** trong lần test này; phần lọc điện thoại đã được kiểm chứng thực tế (bị loại), phần lỗi chỉ rà soát mã.

## 3. Giao diện & tương tác

### 3.1. Phương pháp

CUA xin quyền điều khiển ứng dụng bị timeout, nên không dùng CUA cho app này. Thay vào đó:

- Chụp cửa sổ bằng Win32 `PrintWindow` (hoạt động kể cả khi app bị cửa sổ khác che), crop đúng client area 560×360 (bỏ viền đen 8 px của PrintWindow).
- Gửi click bằng `PostMessage` (`WM_MOUSEMOVE`/`WM_LBUTTONDOWN`/`WM_LBUTTONUP`) tới cửa sổ app, **không** dùng chuột bàn phím thật, không mang cửa sổ lên foreground.
- Đối chiếu từng thao tác với `logs\events.jsonl` và trạng thái UI trong ảnh; kiểm tra cửa sổ bằng `EnumWindows`, `IsIconic`, registry, tiến trình.

Vì vậy các kết quả dưới đây xác nhận logic UI/handler/state engine qua đường thông điệp Windows; không phải bài test “chuột thật” hay hit-test caption thật. Nút thu nhỏ/đóng có cả `WindowControlArea` lẫn fallback `on_click`; fallback đã được kiểm chứng.

### 3.2. Các thao tác đã kiểm chứng (bản debug, trước khi build release)

| Thao tác | Quan sát trong log | Kết quả |
| --- | --- | --- |
| Mở app lần đầu, chưa có settings | `settings_default`, `scan_started/finished`, hiện TẮT | Đạt |
| Bấm **Bật giữ kết nối** | `ui_action action=start_keepalive`, `engine_command_start`, `engine_phase off→starting→running`, `stream_started` (48000 Hz, 2 kênh, buffer 9600 frame), UI xanh “Đang giữ kết nối âm thanh” | Đạt |
| Bấm **Tắt giữ kết nối** | `ui_action action=stop_keepalive`, `engine_command_stop`, `stream_stopped reason=user_stop` (frames_written=4.792.800, uptime=99 s), `engine_phase running→off` | Đạt |
| Chọn HUAWEI (đang tắt) khi ON | `ui_action action=device_selected`, `engine_command_start`, `stream_stopped reason=switch_target`, `engine_phase running→waiting`; header cam “Đang chờ HUAWEI FreeBuds SE 4 ANC...”; dòng trạng thái “Sẽ tự bật lại khi tai nghe quay lại · đã chờ …” | Đạt |
| Chọn lại LG SP2 | `stream_open_attempt`, `stream_started`, `engine_phase starting→running`; UI xanh trở lại | Đạt |
| Bấm **Quét lại** | `ui_action action=scan_clicked`, `scan_started`/`scan_finished reason=manual`, ảnh chụp kịp trạng thái “Đang quét thiết bị âm thanh...” (320 ms) | Đạt |
| Menu → Khởi động cùng Windows (bật) | `ui_action action=toggle_autostart requested=true`, `autostart_changed enabled=true`; registry `HKCU\...\Run\AudioKeepAlive` = `"C:\path\to\audio-keep-alive\target\debug\AudioKeepAlive.exe" --autostart`; menu hiện dấu check | Đạt |
| Menu → Khởi động cùng Windows (tắt) | `autostart_changed enabled=false`; giá trị registry bị xóa | Đạt |
| Thu nhỏ | `ui_action action=window_minimize`; `IsIconic=True`; tiến trình vẫn sống | Đạt |
| Đóng cửa sổ (X) | `ui_action action=window_close`, `window_closed`, `app_exit reason=window_closed`, `engine_command_channel_closed`, `engine_thread_exit`, `scanner_thread_exit`, `app_exit reason=event_loop_returned`; tiến trình biến mất | Đạt |
| Mở lại khi `settings.enabled=true` | `settings_loaded enabled=true`, `auto_start_resume`, stream tự mở, `engine_phase starting→running` | Đạt |
| Thêm/xóa autostart debug | Đã kiểm tra registry; sau test đã tắt hoàn toàn | Đạt |

Ghi chú: khi kiểm tra autostart trên bản debug, giá trị trỏ vào bản debug và đã được xóa cuối test. Bản release bật/tắt autostart lại được kiểm tra ở mục 3.3 (trỏ đúng `dist\AudioKeepAlive.exe`). Bản release không tự bật autostart khi chưa được người dùng bật trong Menu.

### 3.3. Bản C15FF… (kiểm thử UI/log sau khi sửa log)

*Ghi chú: các ảnh trong `docs/screenshots/` hiện được chụp lại từ bản UI B364… (mục 10; giao diện giữ nguyên ở bản tối ưu 28C mục 11). Các dòng dưới đây ghi lại kết quả kiểm thử lịch sử trên bản C15FF…; tên file ảnh được nhắc tới tương ứng với ảnh hiện tại của cùng trạng thái.*

- Khởi chạy 11:08:45 (PID 24116, session `20261227-110845-24116`, exe `dist\AudioKeepAlive.exe`, hash C15FF…); cửa sổ duy nhất `Zed::Window` (không console). `settings_loaded enabled=true` → `auto_start_resume` → `stream_started` lúc 11:08:45.654.
- **Session kiểm thử UI gồm 51 sự kiện, `seq` 0..50 liên tục, 51 giá trị duy nhất, không thiếu** (bằng chứng sửa lỗi mục 5.1). `scan_started`/`scan_finished` startup có `scan_seq=1`; lượt quét tay có `scan_seq=2`.
- **Dừng → Tắt**: `ui_action action=stop_keepalive` (seq 15), `engine_command_stop` (16), `stream_stopped reason=user_stop` (17, frames_written=604.320), `engine_phase running→off` (18). Ảnh `01-off.png` hiện header đỏ “Audio Keep-Alive đang tắt”, nút Bật xanh trở lại.
- **Bật lại**: `ui_action action=start_keepalive` (19), `engine_command_start` (20), `stream_started` lúc 11:08:59.754 (23), `engine_phase starting→running` (24).
- **Quét lại**: `ui_action action=scan_clicked scan_seq=2` (25), `scan_started scan_seq=2` (26), `scan_finished scan_seq=2 reason=manual duration_ms=320` (27). Ảnh `04-scanning.png` (bản B364; mục 9/10) thể hiện đúng header cam “Đang quét thiết bị âm thanh...” và combo “Đang tìm thiết bị...”.
- **Dropdown thiết bị**: ảnh `05-devices.png` hiển thị đủ 3 thiết bị (LG đã kết nối có dấu check; HUAWEI và Soundcore “Chưa kết nối”).
- **Chọn HUAWEI khi ON**: `ui_action device_selected` (28), `engine_command_start` (29), `stream_stopped reason=switch_target` (30, frames 743.520), `engine_phase running→waiting` (31). Ảnh `03-waiting.png`: header cam “Đang chờ HUAWEI FreeBuds SE 4 ANC...”, badge ĐANG CHỜ, dòng “Sẽ tự bật lại khi tai nghe quay lại · đã chờ 00:00:00”.
- **Chọn lại LG**: `ui_action device_selected` (32), `engine_command_start` (33), `engine_phase waiting→starting` (34), `stream_open_attempt` (35), `stream_started` lúc 11:09:17.920 (36), `engine_phase starting→running` (37).
- **Menu + autostart trên bản release**: bật autostart ghi registry `"C:\path\to\audio-keep-alive\dist\AudioKeepAlive.exe" --autostart` (`autostart_changed enabled=true`, seq 39); tắt autostart xóa giá trị registry (`autostart_changed enabled=false`, seq 41). Kết thúc lượt test của mình: registry **không còn** `AudioKeepAlive` (sau đó người dùng bật lại lúc 11:10:41 — xem dưới và mục 7; ảnh `06-menu.png` hiện tại có dấu check do autostart đang ON).
- **Đóng cửa sổ X**: `ui_action window_close` (43), `window_closed` (44), `app_exit reason=window_closed` (45), `scanner_thread_exit` (46), `engine_command_channel_closed` (47), `stream_stopped reason=channel_closed` (48, frames 1.392.000, uptime 29 s), `engine_thread_exit` (49), `app_exit reason=event_loop_returned` (50); tiến trình 24116 thoát.
- **Chạy lại bản C15FF (bàn giao lần đầu)**: 11:09:49, PID 1884, session `20261227-110949-1884`; `settings_loaded enabled=true` → `auto_start_resume` → `stream_started` lúc 11:09:49.657; `seq` 0..14 liên tục, không lỗi/cảnh báo.
- **CLI trên bản C15FF**: `--console --scan` qua `Start-Process -Wait -RedirectStandardOutput` → exit code 0, stdout 3316 byte, stderr rỗng; session CLI `20261227-111010-6924` có 4 sự kiện `seq` 0..3; `scan-latest.json` có 3 thiết bị, LG default/A2DP/48 kHz. Chi tiết log: mục 4.2, 5.3.
- Ghi chú: menu đóng/mở bằng click nền. **Sau đó người dùng đã trực tiếp thao tác trên bản C15FF** (log session bàn giao): bật autostart lúc **11:10:41** (`autostart_changed enabled=true`, registry trỏ tới `dist\AudioKeepAlive.exe`), mở thư mục log lúc **11:10:46** (`ui_action action=open_log_folder`) và mở Sound Settings lúc **11:10:58** (`ui_action action=open_sound_settings`). Không có sự kiện `open_*_failed`; đây là các thao tác chuột thật ngoài phần test PostMessage của mình. Mình không tắt lại autostart của người dùng. `diagnostic_snapshot` vẫn chưa xuất hiện.

### 3.4. Ảnh chụp

Tất cả ảnh giao diện dưới đây được chụp lại từ **bản UI B364…** (mục 10), crop đúng **560×360**, nền đồng nhất, không có cửa sổ desktop khác; giao diện giữ nguyên ở bản tối ưu 28C (mục 11). Sáu ảnh đầu là giao diện **Tối** (Windows hiện đang Tối) — `06-menu.png` có dấu check vì autostart đang bật; `07-light.png` và `08-light-devices.png` là giao diện **Sáng** sau khi bấm nút Sáng. Ảnh đã thể hiện logo tile mới bên trái tiêu đề, titlebar 50 px với nút Sáng/Tối 114×28 (lề trên/dưới 11 px) trước min/close, min/close sát nhau hơn và icon/chữ đã căn lại:

| File | Nội dung |
| --- | --- |
| `01-off.png` | Tối — TẮT, header đỏ, nút Bật xanh. |
| `02-running.png` | Tối — ĐANG GIỮ KẾT NỐI, LG SP2, nút **Tối** đang chọn; logo titlebar 4 thanh xanh, min/close gọn. |
| `03-waiting.png` | Tối — ĐANG CHỜ HUAWEI đang tắt. |
| `04-scanning.png` | Tối — ĐANG QUÉT, combo “Đang tìm thiết bị...”. |
| `05-devices.png` | Tối — dropdown 3 thiết bị (LG có check), rộng đúng bằng ô chọn. |
| `06-menu.png` | Tối — menu; autostart đang bật (check xanh); icon trước chữ đã căn. |
| `07-light.png` | Sáng — ĐANG GIỮ KẾT NỐI, nút **Sáng** đang chọn. |
| `08-light-devices.png` | Sáng — dropdown 3 thiết bị. |
| `app-icon.png` | Icon 256 px cắt từ `logo.png` (nền trong suốt bo góc, bóng mềm). |
| `icon-sizes.png` | Cùng icon ở 16–128 px trên nền tối và sáng. |
| `taskbar-icon.png` | Ảnh crop từ taskbar Windows (PrintWindow) của bản 9BF đang chạy — icon mới hiển thị trên taskbar tối (icon không đổi ở các bản sau). |

Ảnh `07-autostart-on.png` cũ đã bỏ vì menu hiện tại đã có autostart bật (dấu check trong `06-menu.png`). Ngoài bộ ảnh chính, khi test animation đã chụp frame giữa (~70 ms) của cả chiều Tối→Sáng và Sáng→Tối: thấy palette trung gian và viên xanh đang trượt; không đưa các frame nháy này vào bộ ảnh tài liệu. Ảnh chụp **tray icon** trong mục ẩn ▲ chưa có (xem mục 10).

## 4. Kiểm tra giữ kết nối & soak

### 4.1. Bản release chạy soak (hash E91FF…)

- Khởi chạy: 10:52:12; PID 35376; session `20261227-105212-35376`; exe `dist\AudioKeepAlive.exe`; không có cửa sổ console.
- Bấm Start lúc 10:52:23.461; `stream_started` lúc **10:52:23.481** với endpoint LG, 48000 Hz, 2 kênh, buffer 9600 frame, profile `Ultrasonic`.
- Theo dõi tới **11:08:20** (15 phút 57,5 giây kể từ `stream_started`); sau đó đóng cửa sổ để deploy bản C15FF lúc **11:08:42** (stream chạy tổng cộng **979 giây**, `frames_written=47.002.080`, `stream_stopped reason=channel_closed`).

| Thời điểm | `uptime_secs` | `frames_written` | `reconnects` | CPU heartbeat (cửa sổ 1 s) |
| --- | --- | --- | --- | --- |
| 10:53:12 (heartbeat đầu) | 49 | 2.363.040 | 0 | 1,5 % |
| 10:58:12 | 349 | 16.766.400 | 0 | 1,5 % |
| 11:03:12 | 649 | 31.170.240 | 0 | 1,5 % |
| 11:08:12 (heartbeat cuối) | 949 | 45.574.560 | 0 | 9,1 % (*) |

Số liệu tổng hợp: **16 heartbeat**, `frames_written` tăng đều khoảng **2.880.000 frame/phút**; giữa hai heartbeat cuối đo được **48.004,8 frame/s**, trung bình từ `stream_started` tới heartbeat cuối là **48.000,1 frame/s**.

(*) Heartbeat 11:08:12 rơi đúng lúc mình bắt đầu chụp số liệu soak (snapshot + pycaw + đo CPU), nên CPU 1 giây tăng; các heartbeat khác dao động 0–4,6 %. Mẫu 10 giây lúc ~10:58 cho 0,06 s CPU ⇒ **0,63 % một nhân**; mẫu 10 giây lúc 11:08:30 cho 0,109 s ⇒ **1,09 %**.

- Không có `device_lost`, `stream_stopped`, `stream_open_failed`, `stream_write_failed` hay sự kiện WARN/ERROR nào trong session. `reconnects=0`.
- CPU: mẫu 10 giây lúc ~10:58 = 0,06 s CPU ⇒ **0,63 % một nhân logic**; mẫu 10 giây lúc 11:08:30 = 0,109 s ⇒ **1,09 %**. Heartbeat 1 giây dao động 0–9,1 % (9,1 % rơi đúng lúc mình chụp số liệu); con số 10 giây đại diện hơn. Bộ nhớ: Working Set 94,5–95,5 MB, Private 66,4–66,6 MB, 382–383 handle, 26 thread, Responding=True.
- Session âm thanh (pycaw): `AudioKeepAlive.exe` PID 35376 ở trạng thái **Active (state=1)**.
- Thiết bị mặc định lúc kiểm tra: **Speakers (LG SP2(B2))**, volume master 0,1003 (10,03 %), **không mute**. App không gọi API đổi default/volume/mute.
- Lúc kết thúc quan sát (11:08:20–11:08:31), LG SP2 vẫn **Active/đang kết nối**, vẫn là thiết bị mặc định; `stream_stopped` chỉ xuất hiện khi đóng cửa sổ (11:08:42).

### 4.2. Bản C15FF… sau khi deploy (vận hành liên tục 31 phút 34 giây)

- Sau khi deploy lúc 11:08:45 (hash `C15FF094…97D119`, 11.857.920 byte), session kiểm thử UI `20261227-110845-24116` (51 sự kiện, mục 3.3) chạy từ 11:08:45 đến 11:09:46 rồi đóng sạch. Sau đó app chạy lại lúc 11:09:49 (PID 1884, session `20261227-110949-1884`) và tự khôi phục keep-alive (`auto_start_resume`, `stream_started` lúc 11:09:49.657).
- Trong session 1884, người dùng đã trực tiếp dùng app (log ghi nhận): bật autostart lúc 11:10:41, mở thư mục log lúc 11:10:46, mở Sound Settings lúc 11:10:58, bấm **Quét lại** lúc 11:11:39 (`ui_action scan_clicked` → `scan_started`/`scan_finished`). Các thao tác thật này bổ sung bằng chứng cho menu, autostart, mở thư mục log, mở Sound Settings và quét tay.
- **Chạy dài:** session 1884 kéo dài tới **11:41:23** (stream chạy **1.893 giây = 31 phút 34 giây**), tổng cộng **61 sự kiện, `seq` 0..60 liên tục, không thiếu/trùng**. Heartbeat cuối 11:40:49: `uptime_secs=1860`, `frames_written=89.287.200`, `reconnects=0`. Khi đóng để deploy bản dropdown: `stream_stopped reason=channel_closed`, `frames_written=90.910.080`, `uptime_secs=1893`; **0 WARN/ERROR, 0 `device_lost`, 0 lần mất stream, `reconnects=0`**. LG SP2 vẫn Active/mặc định suốt thời gian theo dõi. (Chrome cũng Active ở đầu và cuối giai đoạn này — xem 4.3.)
- Bản C15FF… sau đó được thay bằng bản `492C5054…35E73` chỉ để sửa chiều rộng dropdown (mục 8). Mã engine/audio/log/scanner của hai bản giống hệt nhau; bản mới đang chạy liên tục và được theo dõi tiếp.

### 4.3. Bằng chứng timer 15 phút & giới hạn của soak hôm nay

**Bằng chứng nền tảng (prototype Python, 25/12/2026 — không phải binary này):**

- Windows Audio playback logs cho thấy hai lần loa rời endpoint đúng sau khi stream cuối dừng: 17:29:42 → 17:44:44 (15 phút 01,6 giây) và 19:24:38 → 19:39:40 (15 phút 01,5 giây). Máy không sleep, USB selective suspend tắt, wireless max performance ⇒ bộ đếm 15 phút nằm ở firmware LG SP2.
- Khi prototype phát tín hiệu 18 kHz @ -60 dBFS + 1 kHz @ -78 dBFS (cùng waveform với app này), âm thanh không phải keep-alive cuối cùng dừng lúc 20:21:17; đến 20:37:09 (15 phút 52 giây sau) loa vẫn kết nối, endpoint Active, không có sự kiện ngắt. Prototype chạy liên tục hơn 26 phút. Chi tiết: `<prototype test report>`.

**Soak hôm nay (27/12):**

- Đây là kiểm chứng **độ ổn định của bản GPUI release**: app chạy liên tục, giữ stream 48 kHz thật, không rò/rớt frame, không mất thiết bị, CPU thấp, log đầy đủ.
- **Không phải** phép thử “loa không có bất kỳ audio nào khác”: trong lúc soak, session Chrome đang **Active** và master peak của thiết bị LG dao động **0,0185–0,5165** trong 2 giây đo — tức máy đang phát audio nghe được (Chrome). Vì vậy không thể quy kết việc LG không tắt trong soak này chỉ cho app. Bằng chứng “giữ được qua mốc 15 phút khi không có audio khác” là kết quả prototype ở trên; app dùng cùng endpoint, cùng tần số/mức tín hiệu và cùng chế độ WASAPI shared 48 kHz.
- Bản C15FF… sau đó chạy tiếp tới **31 phút 34 giây** (session 1884) và LG vẫn kết nối suốt; tuy nhiên Chrome lại **Active** lúc bắt đầu (10:58) và lúc kết thúc (11:41:23), nên đây cũng không phải phép thử “im lặng hoàn toàn”. (Chrome từng chuyển Inactive lúc 11:12:59, nhưng không kéo dài liên tục 15 phút.)
- Prototype cũ đã dừng từ ~09:00 (không còn tiến trình Python, không còn shortcut Startup/autostart); kiểm tra trước khi chạy xác nhận không có `keepalive.py` chạy nền hay giá trị Run cũ, nên app này là công cụ giữ kết nối duy nhất của dự án mới.

## 5. Log & khả năng điều tra lỗi

### 5.1. Lỗi phát hiện trong kiểm thử và đã sửa: `seq` của JSONL bị ghi đè

Trong lúc kiểm tra tính liên tục của log, phát hiện `events.jsonl` có **ba dòng cùng `seq=1`** trong session soak (app_boot, scan_started, scan_finished) và thiếu seq 5, 8. Text log cùng thời điểm lại ghi đúng `#5`, `#8`.

- **Nguyên nhân:** `write_line` chèn 6 trường chung (`ts, level, event, session, seq, pid`) rồi mới chèn trường sự kiện. Các sự kiện scan (`scan_started`, `scan_finished`, `scan_failed`, `ui_action scan_clicked`, `ui_devices_error`) truyền một trường riêng cũng tên `seq` (số hiệu lệnh quét), ghi đè `seq` của logger. Text log dùng biến `seq` gốc nên không bị ảnh hưởng — chỉ JSONL sai. Hệ quả: không thể dùng `seq` để sắp xếp/kiểm tra mất sự kiện cho các sự kiện scan.
- **Sửa:** đổi trường số hiệu quét thành `scan_seq` ở `scanner.rs` và `main.rs`; thêm `insert_event_fields` trong `logging.rs` để 6 trường chung **không thể bị ghi đè** (nếu trùng tên, giá trị sự kiện được giữ ở `field_<tên>`); thêm unit test `event_fields_cannot_overwrite_envelope_fields`.
- **Kiểm chứng:** 7/7 unit test pass; build lại release; bản C15FF được kiểm tra liên tục `seq` 0..N duy nhất, tăng đều và có đủ sự kiện scan (`scan_seq`). Chi tiết ở mục 4.2 và 5.3.
- Đây cũng là ví dụ cho thấy log tự kiểm tra được: quy trình `seq` liên tục đã bắt được lỗi instrumentation.

### 5.2. Quan sát được trong log

- Đã thấy **40/65 loại sự kiện** được thiết kế trong các session test (gồm bản debug và release): vòng đời, scan, UI, autostart, settings, theme (`theme_initial`, `theme_changed`, `ui_action theme_selected`), tray (`tray_ready`, `tray_icon_added`, `tray_icon_removed`, `tray_icon_changed`, `tray_action`, `window_hidden_to_tray`, `started_hidden_to_tray`), second-instance, engine start/stop/phase/stream, heartbeat, shutdown. 25 loại còn lại là nhánh lỗi/biên chưa xảy ra (`device_lost`, `stream_open_failed`, `stream_reconnected`, `scan_auto_changed`, `scan_failed`, `settings_corrupt`, `tray_icon_add_failed`, `tray_error`, `second_instance_blocked`, `second_instance_ignored`, `diagnostic_snapshot`…). Danh mục đầy đủ: [LOGGING.md](LOGGING.md).
- Mỗi event có đủ `ts, level, event, session, seq, pid`; heartbeat ghi uptime/frames/reconnects/cpu; `stream_started` ghi sample_rate/channels/buffer_frames; scan ghi danh sách thiết bị; UI action ghi action + tham số; exit ghi lý do.
- Đã kiểm tra `events.jsonl`, `audio-keepalive.log`, `scan-latest.json` đều được tạo/cập nhật; `scripts\log-report.ps1` tóm tắt đúng session (heartbeat, tốc độ frame, cảnh báo, timeline).
- Session `--scan` riêng (`cli_scan`, `app_boot`, `app_exit reason=cli_scan`) hoạt động; `--console --scan` qua `Start-Process -Wait -RedirectStandardOutput` cho exit code 0, stdout 3316 byte gồm text log + JSON, stderr rỗng. Gọi trực tiếp `& exe --scan` từ PowerShell có thể trả về trước khi tiến trình GUI in xong; dùng `Start-Process -Wait` hoặc đọc `scan-latest.json`/`events.jsonl`.
- File log tăng chậm và ổn định; chưa chạm ngưỡng xoay vòng 5 MB nên **cơ chế xoay vòng chưa được kiểm chứng thực tế** (chỉ rà soát mã).
- Mở Settings và mở thư mục log đã được người dùng thao tác thật trên bản C15FF (log `ui_action`, không lỗi — mục 3.3); `diagnostic_snapshot` và `Menu → Thoát` chưa click end-to-end (xem mục 6).

### 5.3. Bằng chứng liên tục `seq` trên bản C15FF và bản hiện tại

- **Session UI `20261227-110845-24116`:** 51 sự kiện, `seq` 0..50, 51 giá trị duy nhất, không thiếu. Các dòng scan:

  ```text
  seq=6  11:08:45.319  scan_started   scan_seq=1 reason=startup
  seq=8  11:08:45.640  scan_finished  scan_seq=1 reason=startup duration_ms=320
  seq=25 11:09:01.309  ui_action      action=scan_clicked scan_seq=2
  seq=26 11:09:01.309  scan_started   scan_seq=2 reason=manual
  seq=27 11:09:01.630  scan_finished  scan_seq=2 reason=manual duration_ms=320
  ```

  `seq` của logger (6, 8, 25, 26, 27) và `scan_seq` (1, 2) không còn giẫm nhau; text log ghi đúng `#6`, `#8`, `#25`… khớp JSONL.
- **Session C15FF `20261227-110949-1884`:** chạy từ 11:09:49 tới 11:41:23; **61 sự kiện, `seq` 0..60**, 61 giá trị duy nhất, không thiếu/trùng qua các mốc kiểm tra (20 sự kiện lúc 11:11:22; 53 sự kiện trước khi đóng; 61 sự kiện sau khi đóng). Thao tác Quét lại của người dùng lúc 11:11:39 sinh `scan_clicked` + `scan_started`/`scan_finished` với `scan_seq` riêng.
- **Session hiện tại (492C) `20261227-114126-10108`:** 15 sự kiện, `seq` 0..14, duy nhất, không thiếu; khởi chạy 11:41:26 sau khi deploy bản dropdown (chi tiết mục 8).
- **Session 9BF `20261227-120137-26916`:** 78 sự kiện, `seq` 0..77, chạy 12:01:37→12:22:13 (20 phút 36 giây), 0 WARN/ERROR; các sự kiện theme/scan/stop/start/đổi thiết bị/heartbeat liên tục, duy nhất.
- **Các session tray/UI (A967):** `20261227-122524-26092`: 33 sự kiện, `seq` 0..32 (X ẩn tray, second instance, tray hide/show/quit, autostart off/on); `20261227-122622-27816`: 35 sự kiện, `seq` 0..34 (khởi động `--autostart` ẩn xuống tray, second instance đánh thức, tray quit). Tất cả `seq` liên tục, duy nhất.
- **Session cuối CDF `20261227-123132-24560`:** các sự kiện `theme_initial`, `tray_icon_added`, `tray_ready`, auto-resume, theme/UI, WM_CLOSE ẩn tray (`window_hidden_to_tray reason=os_close_request`), second-instance đánh thức, tray quit, rồi khởi động lại; `seq` liên tục, duy nhất (số liệu cuối ở mục 7/10).
- **Session CLI `20261227-111010-6924`:** 4 sự kiện, `seq` 0..3, duy nhất; `cli_scan` ghi `device_count=3`, `scan_path` đúng.
- Toàn bộ log sau khi deploy bản C15FF, bản 492C và bản 9BF hiện tại không còn trường hợp trùng/thiếu `seq`; riêng session soak cũ (E91FF…) vẫn giữ nguyên 3 dòng trùng `seq=1` như bằng chứng lịch sử của lỗi đã sửa.

## 6. Giới hạn, rủi ro còn lại & việc chưa kiểm chứng

- **Phép thử firmware 15 phút với bản GPUI này trong điều kiện không có audio khác chưa làm được** vì Chrome đang phát audio; xem 4.3. Bằng chứng timer là từ prototype Python cùng tín hiệu. Nếu muốn kiểm chứng lại tuyệt đối: tắt/pause mọi audio khác (kể cả Chrome) trong ít nhất 16 phút, bật keep-alive trên LG, theo dõi `heartbeat` và việc loa còn kết nối.
- **Chưa power-cycle LG SP2** để thử `device_lost → Waiting → stream_reconnected`. Luồng chuyển sang thiết bị chưa kết nối rồi quay lại đã chạy; nhánh reconnect tự động sau mất endpoint mới chỉ được rà soát mã. Nếu muốn thử: bật lại loa, kiểm tra log có `device_lost`, `engine_waiting`, rồi `stream_reconnected` và `reconnects` tăng.
- **Mở stream khi A2DP/loa đang idle có thể mất ~5 giây** (quan sát trên bản 9BF trong lượt test cuối, khi Chrome không còn phát audio; UI hiện “Đang bật giữ kết nối...” rồi tự vào RUNNING, không có lỗi/backoff). Các lần mở lúc Chrome đang phát chỉ ~20–700 ms. Cần thêm thời gian theo dõi để xác nhận đây là độ trễ đánh thức Bluetooth của Windows/loa; không thấy ảnh hưởng sau khi stream đã chạy (48.000 frame/s đều).
- **Mute/volume 0 không được app phát hiện**; khi đó loa vẫn có thể tự tắt dù app chạy. Log không ghi volume/mute; kiểm tra Windows Sound nếu loa vẫn tắt dù `heartbeat.frames_written` tăng.
- **Tắt do hộp sạc/cảm biến/wear/hết pin/nút nguồn/firmware bỏ qua siêu âm** không chống được; Soundcore R100 và HUAWEI có hành vi firmware riêng. Chỉ LG SP2 được thử với tín hiệu; các thiết bị khác mới chỉ quét/ánh xạ, chưa test stream hay timer.
- **Chưa kiểm chứng đầy đủ thao tác chuột/bàn phím thật, kéo titlebar, focus/blur, DPI >100%, nhiều màn hình, màn hình nhỏ hơn cửa sổ.** Phần lớn test dùng PostMessage/PrintWindow; nút/handler hoạt động qua fallback click. Người dùng đã click thật một số mục menu (bật autostart, mở thư mục log, mở Sound Settings), nhưng chưa có test chuột có kiểm soát cho mọi nút/kéo cửa sổ.
- **Menu → Thoát** chưa click trực tiếp bằng chuột; đường thoát tương đương **tray → Thoát** đã test qua `WM_COMMAND` (cùng gọi `on_quit`, có `ui_action quit`, `engine_command_shutdown`, `tray_icon_removed`, `app_exit`). **Menu → Ghi chẩn đoán & mở log** và `diagnostic_snapshot` vẫn chưa click thực tế; mở thư mục log/Sound Settings đã được người dùng thao tác thật (log `ui_action`, không có `open_*_failed`).
- **Tray:** các callback trái/phải (`WM_APP+1`), `WM_COMMAND` cho Ẩn/Thoát/Mở và menu tray đã được gọi bằng PostMessage; **popup chuột phải** chưa click bằng chuột thật; **icon tray trong mục ẩn ▲** chưa được chụp ảnh; chưa thử **reboot Windows thật** (đã test bằng cách chạy `--autostart` thủ công) và chưa mô phỏng Explorer restart (`TaskbarCreated`). Icon tray chỉ xuất hiện khi autostart bật — đúng thiết kế.
- **Autostart sau khi đăng nhập lại Windows chưa thử thật**; đã kiểm tra registry, bật/tắt và mô phỏng `--autostart` (app ẩn cửa sổ, tray icon bật, keep-alive tự chạy). Autostart hiện **BẬT** do người dùng bật lúc 11:10:41 (xem mục 7).
- **Tự đổi giao diện khi Windows đổi theme đang mở:** đã xác minh khởi động theo Windows (hệ thống đang Tối ⇒ app Tối) và bấm tay Sáng/Tối; chưa trực tiếp gạt giao diện Windows sang Sáng rồi lại Tối để xem app tự theo, vì sẽ thay đổi giao diện hệ thống của người dùng. Cơ chế dùng observer `observe_window_appearance` của GPUI, đã có unit test ánh xạ appearance → ThemeMode.
- **Lựa chọn Sáng/Tối thủ công không được lưu**: mở lại app hoặc lần Windows đổi theme kế tiếp sẽ trở về theo hệ thống. Nếu muốn cố định một theme, cần bổ sung tùy chọn lưu (chưa có).
- **Icon chỉ có một biến thể (tile sáng từ logo.png)** cho cả hai theme; chưa làm biến thể nền tối riêng cho taskbar/desktop. Đã xác minh icon nhúng trong exe, resource group, class icon của cửa sổ, **ảnh chụp taskbar** (icon mới hiển thị) và shortcut desktop; chưa chụp trực tiếp desktop shortcut để đối chiếu bằng mắt.
- **Shortcut desktop** đã tạo ở `C:\Users\<user>\Desktop\Audio Keep-Alive.lnk`; chưa double-click từ desktop để thử mở app (đang có instance chạy nên sẽ bị single-instance chặn).
- **Chưa thử** file settings hỏng, lỗi ghi settings, xoay vòng log, log dir không ghi được, mở stream thất bại (HRESULT lỗi), mất endpoint giữa chừng, quét lỗi, chạy 2 instance. Đây là các nhánh lỗi đã có log/backoff nhưng chưa tái hiện.
- **Chỉ test trên cấu hình máy này** (LG SP2 A2DP 48 kHz, Windows 11 build 28000). Endpoint format khác phụ thuộc `AUTOCONVERTPCM/SRC`; nếu `stream_open_failed` xảy ra, đọc `error`/HRESULT và log scan.
- `--console` bản release không mở console; muốn thấy log console phải chạy từ terminal có stdout và/hoặc dùng `Start-Process -Wait -RedirectStandardOutput` như hướng dẫn.
- App không chống PC sleep/hibernate; máy đang đặt AC sleep = Never. Không thay đổi power settings, không đổi thiết bị mặc định, không can thiệp Bluetooth radio.

## 7. Hiện trạng bàn giao (bản size-optimized 8DBB…, 27/12/2026)

- Bản đang chạy: **8DBB929F…92B3FD** (5.596.160 byte, build 18:49:18, profile `opt-level="z"`/`lto="fat"`/`panic="abort"`), **PID 27128**, session `20261227-185036-27128`, khởi chạy 18:50:36; stream hiện tại mở lúc **18:50:37.139**. **Kiểm tra cuối lúc 18:51:35:** tiến trình còn sống, Responding=True, **cửa sổ chính đang hiện** (560×360 tại 672,332–1248,700; mở để bàn giao, có thể đóng xuống tray), menu tray ẩn, icon tray có (`tray_icon_added`); **19 sự kiện, `seq` 0..18** liên tục, duy nhất; heartbeat 18:51:36 `phase=running`, `uptime_secs=59`, `frames_written=2.862.720`, `reconnects=0`, `cpu_percent≈1,5`; **0 WARN/ERROR, 0 `device_lost`**. Mẫu idle 8 giây: CPU **0,39 %** một nhân; Working Set **13,5 MB** (đã trim sau khởi động), Private 63,2 MB, 398 handle, 29 thread. Trước đó bản thử cùng profile (`D4ACF21D…E181FEFD`, 5.596.160 byte, session `20261227-163555-16252`) đã smoke-test GUI/tray/stream: 26 sự kiện, 0 lỗi, thoát sạch; phiên hiện tại tự khôi phục stream lúc 18:50:37. LG SP2 vẫn **Active/mặc định**, volume 14,02 %, **không mute**; session `AudioKeepAlive.exe` Active. Giao diện **Tối** theo Windows; menu tray Tối.
- Autostart: **BẬT** do người dùng bật lúc 11:10:41; registry = `"C:\path\to\audio-keep-alive\dist\AudioKeepAlive.exe" --autostart`. Hệ quả hiện tại: **×, `—`, Alt+F4/WM_CLOSE đều ẩn xuống tray** (không thoát) để giữ kết nối; thoát hẳn bằng **Menu → Thoát** hoặc menu tray → **Thoát**. Tắt **Khởi động cùng Windows** sẽ gỡ icon tray, × trở lại là thoát app và `—` trở lại thu nhỏ xuống taskbar.
- Icon & shortcut: exe nhúng resource icon ID 1; taskbar icon mới đã được chụp xác nhận; shortcut `C:\Users\<user>\Desktop\Audio Keep-Alive.lnk` trỏ đúng exe, icon lấy từ exe.
- Log của phiên hiện tại và các phiên trước nằm trong `logs\events.jsonl`, `logs\audio-keepalive.log`: soak 16 phút `20261227-105212-35376`; chạy dài 31 phút 34 giây `20261227-110949-1884`; 492C 17 phút 02 giây `20261227-114126-10108`; 9BF 20 phút 36 giây `20261227-120137-26916`; các phiên tray/UI A967 `20261227-122524-26092`, `20261227-122622-27816`; CDF `20261227-123116-32252` (test WM_CLOSE/tray quit) và `20261227-123132-24560` (14 phút 49 giây); B364 `20261227-124623-23228` (89 sự kiện, 0 lỗi, 12:46:23→13:01:17); các bản tối ưu trung gian A8A6 `20261227-130120-24904` (31 sự kiện), 9756 `20261227-130554-28052` (34), 31BB `20261227-131132-31036` (36), 28C `20261227-131544-1764` (32 sự kiện, 0 lỗi); menu tray 8474A7EC `20261227-134446-24284` (31), 69131023 dark `20261227-134727-32056` (33), light QA `20261227-134829-29120` (28), 28C `20261227-134920-8268` (187 sự kiện, 0 lỗi); bản thường 6976 `20261227-163622-26212`; bản size-optimized thử `20261227-163555-16252` (26 sự kiện, 0 lỗi); phiên hiện tại `20261227-185036-27128`.
- Ảnh giao diện: `docs/screenshots/01-off.png` … `08-light-devices.png`, `09-tray-menu-dark.png`, `10-tray-menu-light.png`, `app-icon.png`, `icon-sizes.png`, `taskbar-icon.png`. Tài liệu: [README](../README.md), [ARCHITECTURE](ARCHITECTURE.md), [LOGGING](LOGGING.md).
- Lịch sử bản: E91FF… soak 16 phút → C15FF… sửa log `seq`, chạy 31 phút 34 giây → 492C… sửa dropdown, chạy 17 phút 02 giây → 57D0E/9BF… icon + theme, chạy 20 phút 36 giây → 3F5C… animation/căn chỉnh UI → A967/BD83… tray + nudge cuối → CDF… thêm hook đóng OS, chạy 14 phút 49 giây → B364… titlebar 50 px, nút Sáng/Tối 114×28 lề 11 px, cửa sổ 560×360, chạy ~15 phút → A8A6/9756/31BB/28C… tối ưu hiệu năng, 28C chạy ~11 phút → 8474A7EC → 69131023 menu tray tự vẽ theo theme Windows → 6976 bản release AGPL thường → **8DBB… (hiện tại) size-optimized 5,60 MB**. Các bản đều nằm trong cùng file log.

## 8. Cập nhật sau bàn giao — dropdown bằng chiều rộng ô chọn thiết bị (27/12/2026)

- **Yêu cầu:** thu dropdown thiết bị cho bằng khung ô chọn; trước đây nó rộng hơn ô chọn 10 px và vượt sang phải thêm.
- **Nguyên nhân:** popup đặt cứng `.w(px(404.))`, trong khi hàng thiết bị rộng 512 px (560 − 2×24 padding), trừ gap 10 px và nút **Quét lại** 108 px ⇒ ô chọn thực tế chỉ **394 px**. Popup dư 10 px sang phải (đúng như ảnh người dùng gửi).
- **Sửa trong `src/main.rs`:**
  - Thêm hằng dùng chung: `BODY_PAD_X = 24`, `DEVICE_ROW_GAP = 10`, `SCAN_BTN_W = 108`, `DEVICE_SELECTOR_W = theme::WINDOW_W − BODY_PAD_X×2 − DEVICE_ROW_GAP − SCAN_BTN_W = 394`.
  - `device_selector`: bỏ `.flex_1()`, dùng `.w(px(DEVICE_SELECTOR_W))`.
  - `device_popup`: đổi `.w(px(404.))` → `.w(px(DEVICE_SELECTOR_W))`.
  - Body padding, gap hàng thiết bị và nút **Quét lại** dùng chính các hằng trên, nên nếu sau này đổi kích thước cửa sổ/padding, combo và popup vẫn cùng chiều rộng. Tổng: 394 + 10 + 108 = 512 = 560 − 48.
  - Không thay đổi engine/WASAPI, scanner, settings, logging, autostart hay số phiên bản (vẫn 1.0.0).
- **Build & test:** `cargo test --bin AudioKeepAlive` → 7/7 pass; `cargo build --release --bin AudioKeepAlive` lúc 11:41:01 (5,01 s), 11.857.920 byte, SHA-256 `492C50541712C3D597BD7E3FB54D927084FAE4B8840FCA1A2EB534A335E35E73`, không cảnh báo.
- **Deploy & kiểm tra:**
  - Đóng bản C15FF (PID 1884) lúc 11:41:23: session 1884 kết thúc sạch (61 sự kiện, `seq` 0..60, `stream_stopped reason=channel_closed`, `frames_written=90.910.080`, `uptime_secs=1893`).
  - Copy exe mới vào `dist\` (hash trùng bản build), chạy lại lúc 11:41:26: PID 10108, session `20261227-114126-10108`; `settings_loaded enabled=true` → `auto_start_resume` → `stream_started` lúc 11:41:26.621; 16 sự kiện, `seq` 0..15, 0 lỗi.
  - Mở dropdown bằng thao tác nền và chụp `PrintWindow`: popup bắt đầu cùng mép trái và **kết thúc đúng tại mép phải ô chọn (cùng 394 px)**, không còn vượt quá mép phải ô chọn; đủ 3 thiết bị, tên dài nhất và dấu check không bị cắt. (Dropdown vẫn nổi phía trên vùng nút bên dưới như mọi dropdown — đó là lớp overlay, không phải chiều rộng.) Ảnh mới đã thay vào `docs/screenshots/05-devices.png` (bản hiện tại crop 560×360); sau khi đóng dropdown UI trở lại bình thường.
  - Autostart vẫn BẬT (do người dùng bật trước đó), registry trỏ `dist\AudioKeepAlive.exe --autostart`; LG SP2 vẫn Active/mặc định; app hiện chạy tiếp.

## 9. Cập nhật 27/12/2026 — icon desktop/taskbar, giao diện tự động Sáng/Tối, nút theme trên titlebar

*Ghi chú lịch sử: mục này mô tả bản 9BF… (sau đó được thay bằng bản tray/UI ở mục 10: nút theme đổi sang 114×30 có animation, titlebar 42 px, thêm tray). Các số liệu build/test trong mục 9 là của bản 9BF… tại thời điểm đó.*

### 9.1. Yêu cầu

- Cắt `C:\path\to\audio-keep-alive\logo.png` thành biểu tượng cho **desktop và taskbar**.
- Giao diện **tự động chuyển theo Windows**: Windows Tối ⇒ mặc định nút **Tối** được chọn; Windows Sáng ⇒ mặc định **Sáng**; ngược lại tương ứng.
- Đưa nút chuyển Sáng/Tối lên **nằm ngang trên titlebar, trước nút thu nhỏ/đóng**.

### 9.2. Đã thay đổi

- **Icon (`assets/`, `scripts/make_icon.py`, `build.rs`):**
  - `logo.png` 2048×2048 (tile trắng bo góc với 4 thanh xanh trên nền ấm) → cắt `(346, 346, 1701, 1701)`, bo góc trong suốt bán kính tương đương tile gốc, thêm bóng mềm; tạo master 1024 (`assets/audio-keep-alive.png`) và ICO 9 kích thước **16, 20, 24, 32, 40, 48, 64, 128, 256 px** (`assets/audio-keep-alive.ico`, 98.025 byte). Ảnh nền ngoài/caption/sparkle bị loại.
  - `assets/audio-keep-alive.rc` khai báo `1 ICON "audio-keep-alive.ico"`; `build.rs` dùng `embed-resource 3.0.12` + `RC.EXE` (tìm thấy qua Windows SDK) để nhúng resource vào exe. GPUI Windows nạp resource ID 1 khi đăng ký window class ⇒ icon taskbar/Alt-Tab/cửa sổ; Explorer dùng icon của exe.
  - Tạo shortcut desktop `Audio Keep-Alive.lnk` (target `dist\AudioKeepAlive.exe`, icon lấy từ exe, working dir project) ở `C:\Users\<user>\Desktop`.
- **Theme (`src/theme.rs`, `src/main.rs`, `src/icons.rs`, `src/winutil.rs`):**
  - Thay bảng màu tĩnh bằng `ThemeMode {Light, Dark}` + 2 `Palette` đầy đủ. Mọi màu UI (nền, chữ, header, nút, menu, dropdown, icon, toggle) lấy từ theme; bảng Sáng giữ nguyên màu cũ. Bảng Tối dùng nền than ấm (`#181816`/`#242321`), chữ sáng, xanh accent sáng hơn.
  - Nguồn theme: `window.appearance()` của GPUI (Windows đọc foreground color từ `UISettings`); khởi tạo `theme_mode`, ghi `theme_initial`, đăng ký `cx.observe_window_appearance`. Khi Windows đổi theme, GPUI xử lý `WM_SETTINGCHANGE`/`ImmersiveColorSet` → observer → `apply_theme(mode, "system")` → ghi `theme_changed source="system"`.
  - Nút **Sáng/Tối** trên titlebar (112×28 px, track bo tròn 14, hai đoạn 54×24 bo tròn 12, icon mặt trời/mặt trăng + nhãn) nằm ngay trước nút thu nhỏ/đóng. Đoạn đang chọn có nền xanh, chữ/icon trắng; đoạn kia xám + hover. Trạng thái chọn phản ánh đúng theme hiện tại, nên Windows Tối ⇒ **Tối** được chọn.
  - Click: `on_select_theme` ghi `ui_action action=theme_selected requested=… current=…`; nếu đổi → `theme_changed` (`source=manual`), `winutil::apply_dwm_dark_mode` đổi viền DWM theo theme đang xem, `cx.notify()`. Không ghi lựa chọn vào `settings.json`; Windows đổi theme hoặc mở lại app sẽ theo hệ thống.
  - Không thay đổi engine/WASAPI, scanner, logging envelope (chỉ thêm sự kiện theme), settings, autostart; phiên bản vẫn 1.0.0.

### 9.3. Kiểm chứng

- **Build/test:** `cargo test --bin AudioKeepAlive` → **10/10 pass** (thêm 3 test theme: ánh xạ appearance, palette tối khác sáng, giá trị toggle); `cargo build --release` lúc 12:01:23 → **12.002.304 byte**, SHA-256 `9BF73750A97DFB0992B197523E56FA730B92516A39834A9BF021E4A2114DFB95`, **0 warning**. Bản trước đó (57D0E…, 11:58:12, 12.001.280 byte) cũng 10/10 test.
- **Khởi động theo Windows:** Windows hiện ở chế độ Tối (`AppsUseLightTheme=0`, `SystemUsesLightTheme=0`); session `20261227-120137-26916` ghi `theme_initial mode="dark" source="system"`; ảnh `02-running.png` là giao diện Tối mặc định, nút **Tối** được chọn.
- **Đổi tay:** bấm **Sáng** → `ui_action theme_selected requested="light"` + `theme_changed dark→light source="manual"`; UI chuyển hoàn toàn sang Sáng (ảnh `07-light.png`, `08-light-devices.png`). Bấm **Tối** → `theme_changed light→dark source="manual"`; UI trở lại Tối. Các lần đổi đều có log, không lỗi; nút nằm đúng trước nút thu nhỏ/đóng.
- **Trạng thái UI trên bản B364:** đã chụp lại Tối cho TẮT (`01-off.png`), ĐANG GIỮ (`02-running.png`), ĐANG CHỜ (`03-waiting.png`), ĐANG QUÉT (`04-scanning.png`), dropdown (`05-devices.png`), menu (`06-menu.png`), và Sáng (`07-light.png`, `08-light-devices.png`). Trong lượt test: scan thủ công, chọn HUAWEI (chờ), quay lại LG, Tắt/Bật, đổi theme hai chiều đều hoạt động; log `seq` liên tục, 0 WARN/ERROR.
- **Icon:** ICO có đủ 9 kích thước (kiểm tra bằng Pillow `ico.sizes()`); `ExtractIconExW` trên exe trả **1 icon group**; `ExtractAssociatedIcon` trả icon 32×32; `GetClassLongPtrW(GCLP_HICON)` và `GCLP_HICONSM` của cửa sổ app **khác 0** ⇒ GPUI đã nạp icon resource ID 1. Shortcut desktop đã tạo và kiểm tra `TargetPath`, `IconLocation` trỏ đúng exe. Ảnh crop taskbar (PrintWindow, icon ở vùng thông báo) cho thấy icon tile trắng/4 thanh xanh mới đang hiển thị trên taskbar tối: `docs/screenshots/taskbar-icon.png`.
- **Soak:** bản 492C… chạy **17 phút 02 giây** (11:41:26→11:58:29, 49.095.360 frame, 0 lỗi) trước khi thay bằng bản 9BF. Bản 9BF bắt đầu **12:01:37.334** (`theme_initial dark`), tự khôi phục keep-alive: `auto_start_resume` → `stream_started` lúc **12:01:42.857**; sau lượt test Tắt/Bật, stream hiện tại mở lúc **12:02:07.820** và chạy liên tục tới lúc đóng báo cáo (số liệu ở mục 7).
- **Quan sát thêm về thời gian mở stream:** trong lượt test trên bản 9BF, cả lần auto-start đầu tiên (12:01:37.668→12:01:42.857) và các lần mở lại sau khi quay lại LG (12:01:57.63→12:02:02.69; 12:02:02.72→12:02:07.82) đều mất khoảng **5 giây**; UI hiển thị “Đang bật giữ kết nối...” rồi tự vào RUNNING, không có `stream_open_failed`/backoff. Các lần mở trước đó trong ngày (lúc Chrome đang phát audio) chỉ mất ~20–700 ms. Nhiều khả năng A2DP/loa đang idle (Chrome đã ngừng phát lúc test) nên endpoint cần thời gian đánh thức; đây là hành vi tầng audio/Bluetooth, không phải theme/icon, nhưng nên theo dõi thêm và không nên coi “Đang bật...” kéo dài vài giây là treo.
- **Chưa kiểm chứng:** gạt giao diện Windows trực tiếp khi app đang mở (không muốn đổi theme hệ thống của người dùng trong lúc test); chụp trực tiếp desktop shortcut; double-click shortcut khi app đang chạy (single-instance sẽ chặn); biến thể icon nền tối riêng.

### 9.4. File/tài liệu cập nhật

- Mã nguồn: `src/theme.rs`, `src/main.rs`, `src/icons.rs`, `src/winutil.rs`, `build.rs`, `assets/audio-keep-alive.{ico,rc,png}`, `scripts/make_icon.py`, `Cargo.toml`, `Cargo.lock`.
- Ảnh: `docs/screenshots/{01-off,02-running,03-waiting,04-scanning,05-devices,06-menu,07-light,08-light-devices,app-icon,icon-sizes,taskbar-icon}.png` (bỏ `07-autostart-on.png`).
- Tài liệu: `README.md`, `docs/ARCHITECTURE.md` (mục 14), `docs/LOGGING.md` (sự kiện theme), báo cáo này.

## 10. Cập nhật 27/12/2026 (lần 2) — titlebar/căn chỉnh icon + tray khi khởi động cùng Windows

*Ghi chú lịch sử: mục này mô tả bản UI **B364…** (12.039.168 byte, build 12:46:12). Sau đó bản này được thay bằng bản tối ưu hiệu năng **28C04A1D** (mục 11); giao diện giống hệt nên bộ ảnh 01–08 và các mô tả UI trong mục 10 vẫn đúng. Riêng hành vi nút `—` đã đổi: từ bản 28C, khi autostart bật, `—` cũng ẩn xuống tray (trước đây vẫn thu nhỏ lên taskbar).*

### 10.1. Yêu cầu

1. Icon bên trái tiêu đề phải là logo của icon đã điều chỉnh.
2. Nút Sáng/Tối đang sát viền trên → nâng lên cho thoáng và thêm animation chuyển mượt.
3. Các icon đứng trước văn bản bị lệch lên trên so với chữ (đặc biệt **Menu ⋯**) → căn lại.
4. Khoảng cách nút thu nhỏ/đóng quá thưa → thu gọn.
5. Thêm tính năng chạy dưới tray khi chọn **Khởi động cùng Windows**.

### 10.2. Thay đổi

- **Titlebar (`src/main.rs`):**
  - Sau điều chỉnh bổ sung theo phản hồi người dùng: titlebar **50 px**, pill **28 px** ⇒ **lề trên/dưới 11 px**; cửa sổ tăng lên **560×360** (+8 px) để vùng nội dung bên dưới vẫn đủ chỗ (body `pt` 4 px). Bản trung gian trước đó: titlebar 42 px, pill 30 px, lề 6 px, cửa sổ 560×352.
  - Logo trái tiêu đề dựng bằng GPUI: tile 22×22 nền trắng `#FBFAF7`, viền `#DDD8CF`, bo góc 5.6, 4 thanh xanh bo tròn (2 ngắn, 2 cao, xanh dương → cyan) — đúng logo tile trong icon; dịch xuống 1 px để quang trục với chữ.
  - Nút **Sáng/Tối** 114×28 (border 1, padding 2, hai đoạn 54×22, viên chọn 54×22 bo tròn 11); đặt giữa titlebar 50 px ⇒ lề trên/dưới 11 px. (Trước điều chỉnh: 114×30, titlebar 42 px, lề 6 px.) Nút thu nhỏ/đóng rộng 34 px (trước 44) ⇒ tâm cách nhau 34 px thay vì 44 px; icon min/close dùng `icon_centered`.
  - Overlay bắt click ngoài đổi `top` 36 → 50.
- **Animation 220 ms (`src/theme.rs`, `src/main.rs`):**
  - `Palette::lerp` + `lerp_color` nội suy toàn bộ màu; `theme_toggle_pos` 0 (Sáng) ↔ 1 (Tối). Smoothstep(220 ms), tick 16 ms bằng `background_executor().timer`; generation counter hủy task cũ nếu đổi theme giữa chừng.
  - Viên xanh trượt ngang giữa hai nhãn; màu icon/chữ hai nhãn nội suy giữa `toggle_selected_fg` và `toggle_idle_fg`; trọng lượng chữ chuyển SEMIBOLD theo bên đang chọn. Toàn bộ nền/chữ/header/nút/menu/dropdown cũng cross-fade. DWM frame cập nhật theo theme đích.
- **Căn chỉnh icon/chữ (`src/icons.rs`):** `icons::icon()` thêm `relative().top(1.5 px)`; riêng `dots` thêm 0.75 px; thêm `icon_centered()` (0 px) cho min/close. Bảng đo tâm dọc trên **ảnh cuối 560×360** (các giá trị “Trước” đo trên bản 560×352; hiệu số tương đối không đổi):

  | Cặp | Trước | Sau |
  | --- | --- | --- |
  | Menu chữ / dấu ⋯ | 319.5 / 318.0 (lệch 1.5) | 327.5 / 328.0 (lệch 0.5) |
  | Loa / "Mở cài đặt âm thanh" | 318.0 / 319.0–321.0 | 327.0 / 327.0–329.0 |
  | Bluetooth / tên thiết bị | 154.5 / 155.5 (lệch 1.0) | 163.5 / 163.5 |
  | Play/Pause / nhãn nút | 234.5 / 234.5–236.5 | 243.5 / 242.5–246.0 |
  | Tile logo / tiêu đề "Audio…" | 18.5 / 19.5 (lệch 1.0) | 23.5 / 23.5 |

- **Tray (`src/tray.rs`, `src/events.rs`, `src/winutil.rs`, `src/main.rs`):**
  - Thread `system-tray` sở hữu cửa sổ ẩn class `AudioKeepAliveTrayWindow`; `Shell_NotifyIconW` với icon resource ID 1; tip "Audio Keep-Alive — đang chạy".
  - Icon tray **chỉ bật khi autostart bật**: `tray::spawn(events_tx, autostart)` lúc tạo view; bật/tắt Khởi động cùng Windows gọi `tray::set_visible` → `WM_TRAY_VISIBILITY` → `NIM_ADD`/`NIM_DELETE`.
  - Chuột trái icon tray → `TrayAction::Show`; menu chuột phải: **Mở Audio Keep-Alive** (1001), **Ẩn xuống tray** (1002), **Thoát** (1003); `TaskbarCreated` → thêm lại icon khi Explorer restart. `winutil::show_main_window`/`hide_main_window` dùng `ShowWindow`/`SetForegroundWindow`.
  - **Đóng cửa sổ:** nút × ghi `hide_to_tray`; nếu autostart bật → ẩn xuống tray, không thoát; nếu tắt → thoát như trước. `window.on_window_should_close` xử lý Alt+F4/WM_CLOSE tương tự (ẩn khi autostart bật, trừ khi `ALLOW_CLOSE` do thoát chủ động).
  - **Khởi động cùng Windows:** `--autostart` + autostart còn bật ⇒ `start_hidden=true`; sau khi tạo cửa sổ gọi `hide_main_window()` + `started_hidden_to_tray`, không activate; stream tự khôi phục. Nếu Run đã bị xóa, `--autostart` mở cửa sổ bình thường.
  - **Instance thứ hai:** nếu cửa sổ cũ tồn tại (kể cả ẩn trong tray), gọi `show_main_window()` rồi thoát (`second_instance_focus_existing`); `--autostart` trùng → `second_instance_ignored`; chỉ fallback MessageBox khi không tìm thấy cửa sổ (`second_instance_blocked`).
  - Thêm feature crate `windows`: `Win32_UI_Shell` (Shell_NotifyIconW, NOTIFYICONDATAW), `Win32_System_LibraryLoader` (GetModuleHandleW); `winutil::apply_dwm_dark_mode` đã có từ trước.
  - Không thay đổi engine/WASAPI, scanner, settings, cơ chế log JSONL/seq.

### 10.3. Kiểm chứng

- **Build/test:** `cargo test --bin AudioKeepAlive` → **11/11 pass**; release không cảnh báo; bản B364 **12.039.168 byte**, SHA-256 `B36470C2D894797A7AA0614022869D8038A79DAF6613AE648CA5FD7043926055`, build 12:46:12. (Bản CDF trước điều chỉnh titlebar: 12.039.168 byte, 12:31:06; BD83: 11.955.712 byte, 12:27:53; A967: 12:25:11.)
- **Animation:** click Sáng rồi Tối; chụp frame ~70 ms bằng `PrintWindow` thấy palette trung gian (nền xám trung gian, header nhạt dần) và viên xanh đang ở giữa hành trình; sau 220 ms ảnh settled đúng màu Sáng/Tối. Log: `theme_changed dark→light manual` lúc 12:25:42.213, `light→dark manual` lúc 12:25:42.936 (bản test) và các lần trên bản B364 lúc 12:29:08.128 / 12:29:10.851, không lỗi.
- **Vị trí/kích thước (bản B364):** titlebar 50 px ⇒ pill 28 px có **lề 11 px trên/dưới**; đo trên ảnh, viên xanh bắt đầu ở y≈12 px (bản trước: y≈7 px); nút min/close rộng 34 px, tâm cách 34 px; logo tile 22 px; cửa sổ 560×360; đo bảng ở 10.2. Ảnh chụp `tall-*` cho thấy nút nằm thoáng hơn rõ rệt.
- **Tray/đóng cửa sổ (A967 + CDF):**
  - Autostart bật, mở tay: `tray_ready icon_visible=true`, `tray_icon_added`; cửa sổ hiện bình thường.
  - Bấm ×: `ui_action window_close hide_to_tray=true autostart=true` + `window_hidden_to_tray hidden=true`; `IsWindowVisible=false`, tiến trình sống, stream/heartbeat tiếp tục.
  - Gửi `WM_CLOSE` (Alt+F4/taskbar Close): `window_hidden_to_tray reason=os_close_request hidden=true`; cửa sổ ẩn, tiến trình sống.
  - Mở instance thứ hai (shortcut/exe): session mới `second_instance_focus_existing` → `app_exit reason=second_instance`; cửa sổ cũ `IsWindowVisible=true`, tiến trình mới thoát.
  - `WM_COMMAND` 1002 (Ẩn) → `tray_action hide hidden=true`, cửa sổ ẩn; callback `WM_APP+1`/`WM_LBUTTONUP` → `tray_action show shown=true`, cửa sổ hiện.
  - Chạy `--autostart`: `started_hidden_to_tray hidden=true`, `tray_icon_added`, `tray_ready icon_visible=true`, cửa sổ ẩn ngay sau khởi tạo; `auto_start_resume` → `stream_started` (12:26:23.009→12:26:28.068, ~5 s do A2DP idle) và heartbeat; mở instance thứ hai đánh thức cửa sổ.
  - Bật/tắt **Khởi động cùng Windows** trên bản A967: tắt → `autostart_changed false`, `tray_icon_changed false`, `tray_icon_removed`, registry mất; bật lại → `true`, `tray_icon_changed true`, `tray_icon_added`, registry trỏ đúng exe. Trạng thái cuối: BẬT.
  - `WM_COMMAND` 1003 (Thoát) → `tray_action quit`, `ui_action quit`, `engine_command_shutdown`, `stream_stopped reason=shutdown`, `tray_icon_removed`, `app_exit event_loop_returned`; tiến trình thoát sạch dù hook `on_window_should_close` đang bật.
  - Các session sự kiện: 26092 (33 sự kiện seq 0..32), 27816 (35 seq 0..34), 32252 (26 seq 0..25), CDF 24560 (39 seq 0..38; chạy 12:31:32→12:46:20 = 14 phút 49 giây), B364 23228 (62 seq 0..61 lúc 12:48:01); tất cả 0 WARN/ERROR.
- **Soak/ổn định:** bản 9BF chạy 20 phút 36 giây (78 sự kiện, 0 lỗi); CDF chạy 14 phút 49 giây (39 sự kiện, 0 lỗi); bản B364 chạy 12:46:23→13:01:17 (89 sự kiện, 0 lỗi); bản BD83/A967 cũng chạy ổn định trong các phiên test tray. Tổng hợp cuối ở mục 7.
- **Ảnh:** bộ `01`–`08` chụp từ bản UI **B364…** (titlebar 50 px, pill 28 px lề 11 px, cửa sổ 560×360, logo titlebar/icon căn lại); bản tối ưu 28C không thay đổi giao diện nên ảnh vẫn dùng được. `icon-sizes.png`, `app-icon.png`, `taskbar-icon.png` giữ nguyên (icon không đổi).

### 10.4. Chưa kiểm chứng / lưu ý

- **Popup menu chuột phải của tray** mới được kiểm tra gián tiếp qua `CreatePopupMenu`/`TrackPopupMenu` + `WM_COMMAND`; chưa bấm chuột phải thật để xem menu (tránh điều khiển chuột hệ thống khi người dùng đang làm việc).
- **Icon tray trong mục ẩn ▲** chưa được chụp ảnh; chỉ xác nhận bằng `Shell_NotifyIconW` thành công (`tray_icon_added`), callback hoạt động và cửa sổ tray tồn tại. Icon taskbar (khi cửa sổ hiện) đã chụp.
- **Chưa reboot Windows thật** để xem app tự chạy ẩn dưới tray lúc đăng nhập; đã mô phỏng bằng cách chạy `dist\AudioKeepAlive.exe --autostart` khi autostart bật. Chưa mô phỏng Explorer restart (`TaskbarCreated`) và chưa thử menu tray → Mở khi cửa sổ đang minimized (chỉ ẩn hẳn).
- **Alt+F4** được mô phỏng bằng `PostMessage(WM_CLOSE)`; chưa bấm phím thật. Nếu Windows gửi `WM_QUERYENDSESSION` khi tắt máy, app trả 1 và không chặn shutdown.
- **Menu → Thoát** chưa click chuột trực tiếp; đường tray → Thoát dùng cùng `on_quit` đã test. **Menu → Ghi chẩn đoán & mở log** vẫn chưa click thực tế.
- **Animation** không có tùy chọn giảm chuyển động (reduced motion); test trên màn 100% DPI, chưa thử DPI khác. Frame trung gian khi chụp có thể bị trễ do PrintWindow; chỉ dùng để xác nhận có animation, không đo FPS chính xác.
- **Icon** vẫn một biến thể tile sáng cho cả hai theme; chưa làm icon nền tối riêng.
- **Tự đổi giao diện live khi Windows đổi theme** vẫn chưa kích hoạt trực tiếp (chỉ test khởi động theo Windows Tối + bấm tay); cơ chế observer của GPUI đã nêu ở mục 9/14.
- Các giới hạn cũ khác ở mục 6 vẫn giữ nguyên (chưa power-cycle LG, chưa test mute, firmware TWS, v.v.).

### 10.5. File/tài liệu cập nhật

- Mã: `src/main.rs`, `src/theme.rs`, `src/icons.rs`, `src/tray.rs` (mới), `src/events.rs`, `src/winutil.rs`, `Cargo.toml`, `Cargo.lock`.
- Ảnh: `docs/screenshots/{01-off,02-running,03-waiting,04-scanning,05-devices,06-menu,07-light,08-light-devices}.png` (cập nhật); các ảnh icon/taskbar giữ nguyên.
- Tài liệu: `README.md` (titlebar/icon/tray/cách dùng), `docs/ARCHITECTURE.md` (mục 15), `docs/LOGGING.md` (sự kiện tray/đóng cửa sổ/second-instance), báo cáo này.

## 11. Tối ưu hiệu năng (27/12/2026)

### 11.1. Yêu cầu & cách đo

Người dùng yêu cầu app chiếm **ít RAM và CPU nhất có thể** khi dùng. Đã đo baseline trên bản B364 (trước tối ưu), rồi sửa – build – đo lại trên bản tối ưu; giữ nguyên tính năng âm thanh và giao diện.

- Máy đo: Windows 11 PC, **14 CPU logic**, Windows 11 build 28000, LG SP2(B2) A2DP 48 kHz đang Active/mặc định, autostart bật.
- CPU: chênh lệch `Get-Process(AudioKeepAlive).CPU` (user+kernel, toàn tiến trình) chia thời gian → **% một nhân logic**; chia thêm 14 để ra **% tổng CPU**. Mẫu 15–35 giây; app cũng tự tính `cpu_percent` mỗi 1 giây (hiển thị trên UI + `heartbeat`).
- RAM: `Get-Process.WorkingSet64` (Working Set — RAM resident thực tế), `PrivateMemorySize64` (Private commit — cam kết bộ nhớ); tham khảo thêm `Get-Counter '\Process(AudioKeepAlive)\Working Set - Private'`. GPU: `Get-Counter '\GPU Engine(*)\Utilization Percentage'`.
- Trạng thái đo: cửa sổ hiện idle (foreground hoặc bị Chrome che), ẩn tray, vừa hiện lại; kiểm tra log/heartbeat/audio session song song.

### 11.2. Thay đổi mã nguồn

| File | Thay đổi |
| --- | --- |
| `src/devices.rs` | `read_render_endpoints(probe_audio: bool)`: `scan()` (UI) dùng `true` — đủ tên, default endpoint, sample rate; `resolve_active_endpoint()` (engine) dùng `false` — chỉ đọc `DeviceState`, device interface path, profile/BT MAC; **bỏ** `default_render_endpoint_id()`, `probe_mix_rate()`, đọc desc/device name/friendly name, phân loại kind trong nhịp poll. |
| `src/engine.rs` | Vòng lặp `recv_timeout` **20 → 80 ms**; probe endpoint **500 ms → 1 s** (registry-only). Snapshot UI vẫn 1 s, heartbeat 60 s, WASAPI 200 ms không đổi. |
| `src/scanner.rs` | `AUTO_SCAN_INTERVAL` **2 → 5 s**; bỏ qua auto-scan khi `!winutil::main_window_active()` (ẩn tray hoặc minimized); manual scan vẫn ngay lập tức. |
| `src/main.rs` | `AppEvent::Engine` chỉ `cx.notify()` khi `main_window_active()`; pump 150 ms **không gọi `this.update` khi không có event**; thread `startup-trim` sau 10 s chỉ trim nếu cửa sổ active; nút `—` khi autostart bật gọi `hide_main_window()` + log `window_hidden_to_tray reason=window_minimize_autostart`; bỏ trim trong minimize. |
| `src/winutil.rs` | `main_window_active()` = `IsWindowVisible && !IsIconic`; `trim_working_set()` = `SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX)`; `hide_main_window()` gọi trim sau `ShowWindow(SW_HIDE)` (áp dụng cho ×, —, tray → Ẩn, `--autostart` ẩn lúc mở). |
| `Cargo.toml` | Release giai đoạn tối ưu hiệu năng: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`, `debug = false`, `strip = true` (trước: `opt-level = 2`). Bản phát hành cuối đổi thêm sang `opt-level="z"`, `lto="fat"`, `panic="abort"` (mục 13). |

Không đổi: `audio.rs` (waveform/WASAPI shared 48 kHz, buffer 200 ms), `tray.rs`, `theme.rs`, `icons.rs`, logic reconnect/backoff, settings. **Không có thay đổi giao diện.**

### 11.3. Build & test

| Bản | SHA-256 | Byte | Build | Test |
| --- | --- | --- | --- | --- |
| Baseline B364 | `B36470C2…926055` | 12.039.168 | 12:46:12 | 11/11, 0 warning |
| A8A6 (tối ưu lần 1, LTO) | `A8A6055D…F09D6C` | 10.591.232 | 13:01:06 | 11/11, 0 warning |
| 9756 (bỏ trim minimized + guard startup) | `9756DA32…5A4947E` | 10.591.232 | 13:05:33 | 11/11, 0 warning |
| 31BB (loop 80 ms + minimize→tray) | `31BB3150…C786C1` | 10.593.280 | 13:11:22 | 11/11, 0 warning |
| **28C04A1D (cuối, pump bỏ tick rỗng)** | `28C04A1D…7A2F7C6` | **10.593.280** | **13:15:30** | **11/11, 0 warning** |

- Full LTO build đầu tiên mất **2 phút 22 giây**; các relink sau ~31 giây.
- Exe giảm **1.445.888 byte = −12,0 %**; không thêm dependency.
- `cargo test --bin AudioKeepAlive`: 11/11 pass ở cả 4 bản tối ưu; release không có dòng `warning:`.
- `dist\AudioKeepAlive.exe` đã copy bản cuối; SHA-256 khớp `28C04A1D…`.

### 11.4. Kết quả đo

**Baseline B364 (PID 23228, build 12:46, chạy 12:46:23→13:01:17, 89 sự kiện, 0 lỗi):**

| Trạng thái | CPU (một nhân) | Working Set | Private | Handle | Thread |
| --- | --- | --- | --- | --- | --- |
| Hiện idle (20 s) | 1,09 % | 85,8 MB | 64,1 MB | 420 | 29 |
| Thu nhỏ taskbar (15 s) | 0,94 % | 85,8 MB | 64,1 MB | 420 | 29 |
| Ẩn tray (20 s) | 1,02 % | 85,7 MB | 63,9 MB | 414 | 27 |
| Vừa hiện lại (20 s) | 7,03 % transient | 86,1 MB | 64,0 MB | 415 | 27 |

- Baseline chưa trim: thử trim thủ công khi ẩn tray cho WS 86,2 → **5,0 MB** (sau 10 s 5,5 MB); hiện lại 15,2–15,3 MB; đây là cơ sở để đưa trim vào app.

**Bản cuối 28C04A1D (PID 1764, build 13:15, session `20261227-131544-1764`, chạy từ 13:15:44):**

| Trạng thái | CPU (một nhân) | Working Set | Private | Handle | Thread |
| --- | --- | --- | --- | --- | --- |
| Sau khởi động ~13 s (startup trim) | — | 13,0 MB | 63,4 MB | 423 | 32 |
| Hiện idle — 3 mẫu 15 s (13:16:07–13:16:42) | 0,10 / 1,15 / 2,29 % | 13,4–13,5 MB | 63,3 MB | 425 | 31 |
| Bấm `—` lúc autostart bật → ẩn tray; 4 mẫu 15 s | 1,46 / 0,42 / 0,42 / 0,10 % (TB 0,60 %) | 6,3 MB | 63,2 MB | 418 | 29 |
| Vừa hiện lại từ tray (20 s) | 7,03 % transient | 16,9–17,1 MB | 63,1 MB | 415 | 27 |
| Idle sau khi kéo cửa sổ, 5 s (13:23:09) | 0 % | 24,5 MB (đã tăng do kéo cửa sổ) | 65,3 MB | 423 | 29 |
| Idle sau tương tác, 8 s (13:25:56; foreground Chrome) | 2,34 % (heartbeat 13:25:44: 1,5 %; heartbeat 13:26:44: 0,0 %) | 24,4–24,5 MB | 65,0–65,2 MB | 415 | 27–28 |

- **Ẩn tray:** Working Set **4–6 MB** (các mẫu trước: 3,8–5,0 MB; bản cuối sau minimize: 6,3 MB); Private commit vẫn ~63 MB; GPU process = **0 %**; thread cao nhất ~0,15 % một nhân. Mẫu sạch 20 s trên bản 31BB (trước khi thêm pump skip): 0,31 % một nhân / WS 3,8 MB. Trong 4 mẫu của bản cuối, mẫu 1 (1,46 %) rơi ngay sau khi ẩn/trim; các mẫu sau 0,10–0,42 %.
- **Hiện idle:** Working Set **13–17 MB** trong các mẫu đầu; sau khi kéo cửa sổ nhiều, WS tăng lên **24,4–24,5 MB** và giữ nguyên khi cửa sổ còn hiện (chưa trim lại). CPU 0,10–2,34 % một nhân (phần lớn do GPUI repaint 1 Hz và tải nền máy), có lúc **0 %** khi cửa sổ hiện nhưng không foreground; heartbeat lúc idle sau tương tác ghi 1,5 % rồi **0,0 %** (13:26:44). 2,29 % một nhân ≈ 0,16 % tổng CPU 14 nhân.
- **Vừa hiện lại:** WS tăng lên ~17 MB và CPU có transient ~7 % một nhân (page-in + repaint); sau đó dịu. Đây là mẫu 20 s ngay sau show, không phải mức ổn định.
- **Task Manager-style:** `Working Set - Private` lúc hiện = **7,0–7,3 MB**; `Working Set` (Get-Process) lúc hiện 13–25 MB; Private commit 63–65 MB. Các công cụ hiển thị khác nhau nên báo cáo này nêu rõ từng chỉ số.
- **Audio/log:** LG SP2 Active/mặc định, volume 14,02 %, không mute; session `AudioKeepAlive.exe` Active; heartbeat 13:26:44 `uptime_secs=659`, `frames_written=31.670.400`, `reconnects=0`, `cpu_percent=0,0`; 32 sự kiện `seq` 0..31, **0 WARN/ERROR, 0 `device_lost`**.

### 11.5. Lỗi hiệu năng đã phát hiện & xử lý

- **Trim khi minimized gây page-fault thrash:** bản A8A6 trim ngay trong handler thu nhỏ; khi minimized 15 s, CPU tăng lên **9,06 % một nhân** dù WS chỉ 2,9 MB (GPUI vẫn chạm trang cho taskbar thumbnail/repaint). Đã **bỏ trim trong handler minimize** và guard startup-trim chỉ trim khi `main_window_active()` ở bản 9756.
- **Nút `—` khi autostart bật:** thay vì để cửa sổ minimized (WS ~15 MB, không được trim), nút `—` giờ ẩn xuống tray và trim như ×. Đã test trên bản cuối: `ui_action window_minimize` (`autostart=true`, `hide_to_tray=true`) → `window_hidden_to_tray reason=window_minimize_autostart` → cửa sổ visible=False, iconic=False; stream vẫn chạy; WS 6,3 MB; sau đó `tray_action show` mở lại bình thường.
- **Idle pump:** bản 31BB vẫn để pump gọi `this.update` mỗi 150 ms dù không có event; bản 28C bỏ tick rỗng, chỉ xử lý khi có `AppEvent`. Đây là thay đổi cuối cùng trong bản 28C.

### 11.6. Hành vi & khuyến nghị

- Autostart **BẬT** (hiện trạng): `×`, Alt+F4/WM_CLOSE, `—`, tray → Ẩn đều ẩn xuống tray và trim working set; keep-alive tiếp tục. Mở lại bằng icon tray hoặc shortcut desktop (instance thứ hai đánh thức cửa sổ). Thoát hẳn: **Menu → Thoát** hoặc tray → **Thoát**.
- Autostart **TẮT**: tray không có; `×`/Alt+F4 thoát; `—` thu nhỏ xuống taskbar (không trim để tránh thrash). Nhánh này **chưa test lại sau thay đổi** (code giữ nguyên `window.minimize_window()` như trước; nhánh autostart bật đã test).
- Để tiết kiệm tối đa khi không dùng: giữ app ẩn dưới tray (× hoặc —) → WS 4–6 MB, CPU ~0,3–0,6 % một nhân. Muốn giải phóng hoàn toàn: thoát app (đồng thời dừng keep-alive).
- **Private commit ~63 MB là sàn của GPUI + Direct3D/GPU stack**; muốn giảm nhiều hơn phải thay UI/tray-only native. Trong phạm vi giữ giao diện, RAM resident đã giảm ~80–90 % khi ẩn tray.
- Nếu cần CPU hiện thấp hơn nữa: giảm tần suất snapshot UI 1 s → 2 s (đổi trải nghiệm uptime) hoặc bỏ UI GPUI; chưa làm.

### 11.7. Giới hạn / chưa kiểm chứng

- **Số đo CPU dao động lớn** theo tải máy/desktop/foreground; các mẫu 15–35 s chỉ là tham khảo, không phải benchmark chuẩn. Một số mẫu ẩn tray lên 1,5–2,2 % rồi giảm; mẫu sạch 20 s (31BB) 0,31 % và mẫu 5 s khi idle hiện (13:23) 0 %.
- **Nhiễu do người dùng kéo cửa sổ:** từ ~13:20 người dùng liên tục kéo cửa sổ quanh màn hình (window rect thay đổi mỗi 3 s, có lúc ra ngoài màn hình); CPU tăng **30–70 % một nhân** trong lúc kéo, `heartbeat` 13:22:44 ghi `cpu_percent≈9,1`; thả ra (13:23:09) CPU 5 s = 0 %. Đây là chi phí GPUI repaint khi tương tác, **không phải mức idle/chạy nền**. WS cũng tăng lên 24,5 MB sau khi kéo (không tự trim khi đang hiện).
- **Working set không cố định:** trim chỉ xảy ra sau khởi động (10 s, nếu active) và khi ẩn tray; khi cửa sổ hiện lâu, WS có thể tăng theo tương tác (24,5 MB sau khi kéo). Không có cơ chế trim định kỳ khi đang hiện (tránh page-fault/CPU).
- **Chưa soak dài trên bản tối ưu cuối:** phiên 28C mới chạy ~11 phút 13 giây tính đến 13:26:57 (32 sự kiện, 0 lỗi, audio 48 kHz thật); các soak 15–31 phút trước đó là trên bản B364/9BF/CDF (cùng logic audio). Chưa test chu kỳ ẩn/hiện lặp lại nhiều lần trên bản 28C (mới test 1 lần ẩn bằng `—` + hiện bằng tray; các bản trước đã test nhiều chu kỳ tray).
- **Chưa test nhánh autostart TẮT + thu nhỏ** sau khi thêm chính sách minimize→tray (chỉ test nhánh autostart BẬT).
- Chưa reboot thật; chưa kiểm chứng thay đổi theme Windows live (không đổi so với mục 10); chỉ một máy, 14 CPU logic, màn 100 % DPI.
- `heartbeat.cpu_percent` là mẫu 1 giây, có thể bị kéo lên bởi thao tác người dùng/kéo cửa sổ; không dùng một heartbeat đơn lẻ làm mức CPU đại diện.

### 11.8. File/tài liệu cập nhật

- Mã: `src/devices.rs`, `src/engine.rs`, `src/scanner.rs`, `src/main.rs`, `src/winutil.rs`, `Cargo.toml`. Không thêm dependency; `Cargo.lock` không đổi.
- Tài liệu: `README.md` (mục Hiệu năng, auto-scan 5 s, nút `—` khi autostart bật), `docs/ARCHITECTURE.md` (mục 2/3/6–8/15.2 + **mục 16**), `docs/LOGGING.md` (`window_minimize`, `window_hidden_to_tray`, `stream_open_attempt`, `scan_auto_changed`), báo cáo này (mục 7, 10 ghi chú lịch sử, 11).
- Ảnh: không thay đổi (giao diện giữ nguyên; bộ ảnh hiện có từ bản UI B364 vẫn dùng).

## 12. Menu tray tự vẽ theo phong cách Menu trong cửa sổ chính + theo theme Windows (27/12/2026)

### 12.1. Yêu cầu

Người dùng gửi ảnh Menu trong cửa sổ chính (header **Audio Keep-Alive**, dòng **GPUI · Rust · v1.0.0**, icon, dấu check, hover) và yêu cầu: **làm lại giao diện menu dưới tray giống menu trong cửa sổ chính; menu tray cũng theo chế độ Sáng/Tối của hệ thống.**

### 12.2. Thay đổi

- **Thay menu Win32 gốc bằng popup tự vẽ (`src/tray.rs`):**
  - Thread tray tạo thêm cửa sổ ẩn class `AudioKeepAliveTrayMenu`: `WS_POPUP`, `WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST`; kích thước 1×1 lúc tạo, mỗi lần mở vẽ vào DIB 32bpp rồi `UpdateLayeredWindow` (alpha premultiplied) để có góc bo, viền mảnh, bóng mềm trong suốt.
  - Vẽ bằng **GDI+** (`Win32_Graphics_GdiPlus`): chữ ClearType (Segoe UI / Segoe UI Semibold), icon vector (logo 5 thanh, chevron, màn hình, thư mục, activity, nguồn, check). Không dùng ảnh tài nguyên cho icon menu.
  - Hình học giống menu chính: panel **258 px**, bo **12**, viền **1**, padding **6**, header **58**, hàng **38** (bo 8), icon 17 tại x=16, nhãn x=42, check 16 tại x=226, separator 1 px trong dải 9 px, bóng offset 4/blur 16. Tổng cao **325 px** cho 6 hàng + 3 separator; vùng cửa sổ 298×365 gồm 20 px đệm trong suốt quanh panel.
  - Màu lấy trực tiếp từ `theme::LIGHT` / `theme::DARK` (cùng field `menu_bg`, `menu_hover`, `menu_separator`, `border`, `text`, `text_strong`, `text_muted`, `text_faint`, `blue` như GPUI).
  - **6 hàng:** Mở Audio Keep-Alive · Ẩn xuống tray — separator — Khởi động cùng Windows (check xanh) · Mở thư mục log · Ghi chẩn đoán & mở log — separator — Thoát. Bốn mục giữa trùng Menu trong cửa sổ chính; hai mục đầu giữ chức năng Mở/Ẩn cũ của tray.
- **Theme theo Windows:** đọc `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\AppsUseLightTheme` mỗi lần mở; `WM_SETTINGCHANGE` khi menu đang mở → đọc lại, đổi palette và vẽ lại. Không theo nút Sáng/Tối thủ công của cửa sổ.
- **Tương tác:** đặt cạnh con trỏ theo work area + DPI monitor; hover đổi nền/con trỏ bàn tay; `↑`/`↓`/`Tab` chọn hàng; `Enter` kích hoạt; `Esc`/bấm ngoài/chuột phải đóng; `SetForegroundWindow` + `SetCapture` + xử lý `WM_ACTIVATE`/`WM_CAPTURECHANGED`; thêm **timer 50 ms** kiểm tra `GetAsyncKeyState` khi menu mở để đóng nếu click ngoài dù Windows không cấp foreground/capture (timer hủy khi đóng).
- **Hành động:** mở rộng `TrayAction` thêm `ToggleAutostart`, `OpenLogs`, `WriteDiagnostics` (`src/events.rs`); `AppView` (`src/main.rs`) xử lý qua lại các hàm sẵn có `on_toggle_autostart`/`on_open_logs`/`on_write_diagnostics`/`on_quit`, log `tray_action` rồi `ui_action`/`autostart_changed`. Fallback về menu Win32 gốc (ID 1001–1006) nếu renderer/cửa sổ menu lỗi; `tray_error` ghi `context`.
- **Log mới:** `tray_menu_opened` (INFO, `theme`, `autostart`); `tray_error` bổ sung `context`; `tray_action` thêm 3 action mới. Cập nhật `docs/LOGGING.md`.
- **Cargo:** bật feature `Win32_Graphics_Gdi`, `Win32_Graphics_GdiPlus`, `Win32_UI_HiDpi`, `Win32_UI_Input_KeyboardAndMouse`; **không thêm crate/dependency**, `Cargo.lock` không đổi.
- **QA override:** thêm `AUDIO_KEEP_ALIVE_TRAY_THEME=light|dark` (chỉ đọc khi có biến) để chụp/kiểm giao diện Sáng mà không đổi theme Windows của người dùng; bình thường không đặt. 

### 12.3. Build & test

| Bản | SHA-256 | Byte | Build | Test |
| --- | --- | --- | --- | --- |
| Bản tối ưu trước (28C) | `28C04A1D…7A2F7C6` | 10.593.280 | 13:15:30 | 11/11, 0 warning |
| Menu tray lần 1 (8474A7EC) | `8474A7EC…85AEFC` | 10.635.776 | 13:44:35 | 14/14, 0 warning |
| **Menu tray cuối (69131023)** | `69131023…DBB4A9A` | **10.633.728** | **13:47:13** | **14/14, 0 warning** |

- `cargo test --bin AudioKeepAlive`: **14/14 pass**; release **0 warning**. 3 test mới: `apps_theme_value_maps_to_light_or_dark`, `tray_menu_layout_matches_main_menu_proportions`, `tray_menu_hit_testing_skips_separators_and_outside`.
- Exe tăng **40.448 byte** (+0,38 %) so với 28C do GDI+ renderer; không giảm hiệu năng chạy nền (menu chỉ vẽ khi mở).
- Bản đầu 8474A7EC được test nhanh (mở/hover/phím/Esc/click ngoài/click Ẩn) rồi thay bằng bản cuối 69131023 (thêm timer dự phòng + dịch phụ đề xuống 2 px cho khớp menu chính).

### 12.4. Kiểm thử & ảnh

| Nội dung | Kết quả |
| --- | --- |
| Mở menu bằng callback tray (`WM_APP+1` + `WM_RBUTTONUP`) | **Đạt** — cửa sổ `AudioKeepAliveTrayMenu` hiện; log `tray_menu_opened` `{theme:"dark", autostart:true}` |
| Hover (`WM_MOUSEMOVE`) | **Đạt** — hàng “Ghi chẩn đoán & mở log” có nền `menu_hover`, ảnh 09/10 |
| Bàn phím | **Đạt** — `↓` chọn hàng đầu; `Enter` trên hàng “Mở Audio Keep-Alive” → `tray_action action=show`; `Esc` đóng menu |
| Click ngoài panel | **Đạt** — `WM_LBUTTONDOWN` tại (3,3) trong vùng đệm → menu ẩn |
| Click “Ẩn xuống tray” | **Đạt** — menu đóng, `tray_action hide`, `window_hidden_to_tray hidden=true`, cửa sổ ẩn |
| Mở menu khi cửa sổ đang ẩn → click “Mở Audio Keep-Alive” | **Đạt** — `tray_action show shown=true`, cửa sổ hiện |
| Click “Thoát” | **Đạt** — `tray_action quit` → `ui_action quit` → `engine_command_shutdown` → `stream_stopped` → `tray_icon_removed` → `app_exit event_loop_returned`; tiến trình thoát, 0 warning |
| **Người dùng thao tác chuột thật** (13:53:55–13:54:06) | **Đạt** — chuột phải icon tray mở menu, `GetForegroundWindow` = `AudioKeepAliveTrayMenu`; bấm **Ẩn xuống tray** → `tray_action hide hidden=true`, cửa sổ chính ẩn; mở lại menu lần 2; menu đóng, foreground trở lại taskbar, 0 lỗi |
| Theme Tối | **Đạt** — hệ thống đang Tối, log `theme:"dark"`; ảnh `09-tray-menu-dark.png` |
| Theme Sáng | **Đạt (QA override)** — chạy với `AUDIO_KEEP_ALIVE_TRAY_THEME=light`; log `theme:"light"`; đồng thời bấm Sáng trong app để nền ảnh đồng bộ; ảnh `10-tray-menu-light.png` |
| Theme tự đổi khi Windows đổi lúc menu đang mở | **Chưa kích hoạt thực tế** — code `WM_SETTINGCHANGE` đọc lại registry + vẽ lại; chưa gạt theme Windows thật |
| Hình học so với menu chính | Panel 258×325 (6 hàng) vs menu chính 258×240 (4 hàng); cùng header 58, hàng 38, separator 9, bo 12/8, viền 1, màu palette. Đo ảnh: dải chữ tiêu đề local 20–32 giống bản chính; phụ đề sau khi dịch +2 px ở 43–50 (bản chính 43–50); tâm hàng 92/130/177/215/253/300; bản chính 92/130/168/214 (cùng nhịp 38 px) |
| Màu/typography | Cùng hex palette với GPUI; chữ GDI+ ClearType hơi khác DirectWrite ở mức pixel; icon line tự dựng gần tương đương icon SVG chính |
| Giới hạn tương tác | Hover/click/phím chủ yếu test bằng `PostMessage`; riêng **mở menu bằng chuột phải thật + click “Ẩn xuống tray” đã được người dùng thực hiện** (menu nhận foreground đúng). Menu mở lần 2 đóng lại bình thường nhưng không log hành động nên chưa xác định chính xác Esc hay click ngoài; chưa test click ngoài bằng chuột thật có kiểm soát. Fallback native chưa kích hoạt. DPI khác 100 % và high-contrast chưa test. |

- **Ảnh minh họa:** `docs/screenshots/09-tray-menu-dark.png` và `10-tray-menu-light.png` (298×361, crop cửa sổ popup trên nền app; hover hàng “Ghi chẩn đoán & mở log”). Ảnh Tối chụp ở phiên 32056 (bản cuối 69131023), ảnh Sáng chụp ở phiên QA 29120 với QA override + app Light tạm thời; bộ ảnh `01`–`08` giữ nguyên từ bản UI B364 (không đổi giao diện cửa sổ).
- **Phiên kiểm thử:** 8474A7EC `20261227-134446-24284` (31 sự kiện, 0 lỗi); 69131023 `20261227-134727-32056` (33 sự kiện, 0 lỗi, thoát sạch bằng menu); QA Sáng `20261227-134829-29120` (28 sự kiện, 0 lỗi); hiện tại `20261227-134920-8268` (đang chạy, 30 sự kiện lúc 13:54:49, 0 lỗi, gồm tương tác chuột thật của người dùng).
- **Tài nguyên sau khi dùng menu:** khi menu đóng không còn timer/capture; đo nhanh: idle 8 s **1,37 %** một nhân (mẫu 10 s trước đó 0,39 %), WS **21,1 MB** (tăng do menu/tương tác, chưa trim lại; lúc khởi động 13 s ~13 MB), Private 63,7 MB, 401 handle, 28 thread; GDI+ hook/thread chỉ xuất hiện sau lần mở menu đầu tiên. Các số hiệu năng chi tiết ở mục 11 vẫn là của bản 28C, chưa đo lại toàn bộ cho bản này.

### 12.5. Giới hạn / chưa kiểm chứng

- **Đã kiểm chứng chuột thật một phần:** lúc 13:53:55 người dùng chuột phải icon tray (trong vùng ẩn `▲`) mở menu; `GetForegroundWindow` là `AudioKeepAliveTrayMenu`; 13:54:04 click “Ẩn xuống tray” chạy đúng; 13:54:06 mở lại menu; menu sau đó đóng, foreground về taskbar, 0 lỗi. Các thao tác khác (hover, `↓`/`Enter`, `Esc`, click ngoài) chủ yếu test qua `PostMessage`; chưa kiểm soát riêng một cú click ngoài bằng chuột thật (cơ chế capture + timer 50 ms dự phòng đã có).
- **Chưa bật/tắt theme Windows thật khi menu đang mở** (chỉ test cả hai palette qua QA override + test đơn vị ánh xạ registry); nhánh `WM_SETTINGCHANGE` live chưa kích hoạt thực tế.
- **Fallback native menu** đã viết nhưng chưa kích hoạt/test trong phiên này.
- **Ba mục tray chưa bấm thử từ menu:** “Khởi động cùng Windows”, “Mở thư mục log”, “Ghi chẩn đoán & mở log”. Lý do: bấm autostart sẽ tắt icon tray/đổi thiết lập người dùng, còn hai mục log sẽ mở Explorer. Cả ba dùng lại đúng các hàm `on_toggle_autostart`/`on_open_logs`/`on_write_diagnostics` đã có của Menu trong cửa sổ chính; phần định tuyến `tray_action` mới đã được kiểm chứng qua `Hide`/`Show`/`Quit` và `Enter`.
- **DPI khác 100 %**, màn hình nhiều DPI, high-contrast, screen reader/UIA: chưa test; menu là cửa sổ tự vẽ nên không có accessibility tree như menu Win32 gốc.
- **Chưa soak dài cho bản menu tray:** phiên dài nhất của bản cuối mới ~5,5 phút (13:49:20→13:54:49, gồm tương tác menu thật) và các phiên test trước đó vài chục giây; logic audio/perf không đổi so với 28C (đã soak ~11 phút + các soak trước).
- **Icon menu** là bản vẽ GDI+ gần giống SVG của GPUI, không phải cùng renderer; chữ GDI+ ClearType khác DirectWrite ở mức pixel — chấp nhận được, cùng bố cục/màu/kích thước.

### 12.6. File/tài liệu cập nhật

- Mã: `src/tray.rs` (viết lại menu + renderer GDI+ + input + fallback), `src/events.rs` (`TrayAction` mở rộng), `src/main.rs` (xử lý 3 action tray mới), `Cargo.toml` (4 feature Win32 mới; không thêm crate), `Cargo.lock` không đổi.
- Ảnh: `docs/screenshots/09-tray-menu-dark.png`, `10-tray-menu-light.png`.
- Tài liệu: `README.md` (tính năng, mục Menu tray, ảnh, 14 test), `docs/ARCHITECTURE.md` (mục 2/3/11/12/15.2 + **mục 17**), `docs/LOGGING.md` (`tray_menu_opened`, `tray_action`, `tray_error` + xử lý sự cố), báo cáo này (mục 0, 1, 7, 12).

## 13. Tối ưu kích thước bản phát hành (27/12/2026)

### 13.1. Lý do & thay đổi

Người dùng hỏi vì sao exe hơn 10 MB. Đo thực tế: `.text` 7.654 KB, `.rdata` 2.229 KB, icon 98 KB; mã app chỉ ~238 KB, ảnh mockup không nằm trong exe — phần lớn là GPUI + wgpu/naga + text/SVG/image/windows-rs link tĩnh. Đã thử và áp dụng profile release ưu tiên kích thước:

```toml
[profile.release]
opt-level = "z"
lto = "fat"
codegen-units = 1
debug = false
strip = true
panic = "abort"
```

Chỉ đổi `opt-level`, `lto`, `panic`; mã nguồn, dependency, tính năng, giao diện không đổi. Version giữ `1.0.0` (cùng release, asset được thay).

### 13.2. Kết quả

| Chỉ số | Bản thường (`opt-level=3`, thin LTO) | Bản size-optimized |
| --- | ---: | ---: |
| File exe | 10.624.512 byte (10,62 MB / 10,13 MiB) | **5.596.160 byte (5,60 MB / 5,34 MiB)** |
| Giảm | — | **−4.998.352 byte (−47,0 %)** |
| `.text` | 7.654 KB | **3.797 KB** |
| `.rdata` | 2.229 KB | **1.300 KB** |
| `.pdata` | 226 KB | **101 KB** |
| `.data` / `.rsrc` / `.reloc` | 130 / 98 / 38 KB | 130 / 98 / 38 KB |
| Build sạch | ~2m26s (bản remap) | ~2m14s; relink sau khi đổi profile ~58s |
| Debug build (tham khảo) | — | 28,8 MiB (bản thường) |

- Bản thử đầu tiên (profile truyền qua biến môi trường): hash `D4ACF21DA1AB65507A6A2590192B43B3D43C3B6A73F8D2DFAB802007E181FEFD`, 5.596.160 byte. Bản release cuối sau khi đưa profile vào `Cargo.toml` (cùng kích thước, khác timestamp/PE header): **`8DBB929F789E5E7854753B6371C0ED20F7E278054AF813D273E410C33392B3FD`**, 5.596.160 byte, build 18:49:18. 
- Release `v1.0.0` trên GitHub đã thay asset cũ `6976…` (10.624.512 byte) bằng bản 8DBB…; release notes/hash và README/badge đổi sang ~5,6 MB.

### 13.3. Kiểm chứng

- `cargo test --bin AudioKeepAlive`: **14/14 pass**; release 0 warning. Binary remap không chứa username/MAC thật/endpoint GUID/token; còn 1 chuỗi đường dẫn dự án build (`CARGO_MANIFEST_DIR` cho app_home), không phải định danh cá nhân.
- **`--scan`**: exit 0, 3 thiết bị, 8 ms.
- **Bản thử 5,6 MB (session `20261227-163555-16252`):** GUI hiện, tray icon/autostart, menu tray GDI+ mở/đóng (foreground đúng), stream tự mở ~0,8 giây, audio session Active; 26 sự kiện, **0 WARN/ERROR**, thoát sạch. Đo nhanh khi hiện + mở menu tray: WS ~14 MB, Private ~66,5 MB, CPU 8 giây ~0,78 % một nhân.
- **Bản cuối 8DBB… (session `20261227-185036-27128`):** đã copy vào `dist`, khởi chạy 18:50:36, stream mở 18:50:37.139; cửa sổ hiện, tray icon; heartbeat 18:51:36 `phase=running`, `uptime=59 s`, `frames=2.862.720`, `reconnects=0`, `cpu_percent≈1,5`; idle 8 giây CPU **0,39 %** một nhân, WS **13,5 MB**, Private 63,2 MB, 398 handle, 29 thread; 19 sự kiện, `seq` 0..18, **0 WARN/ERROR**, 0 `device_lost`; LG SP2 Active/mặc định, volume 14,02 %, không mute; autostart BẬT.
- **Chưa soak dài** và chưa benchmark lại toàn bộ animation/CPU cho bản size-optimized.

### 13.4. Đánh đổi

- **`panic = "abort"`**: panic bất ngờ sẽ dừng app ngay thay vì unwind; bình thường không ảnh hưởng. Đây là đánh đổi chính.
- **`opt-level = "z"`**: ưu tiên kích thước; smoke test không thấy chậm rõ rệt, nhưng chưa benchmark chi tiết animation.
- **`lto = "fat"`**: build sạch lâu hơn thin LTO; chấp nhận được cho release.
- Muốn nhỏ hơn nữa cần cắt dependency GPUI (image codecs/SVG/wgpu) hoặc đổi UI stack; UPX không khuyến nghị vì antivirus/SmartScreen.

### 13.5. File/tài liệu cập nhật

- `Cargo.toml` (profile release mới), `README.md`, `README.en.md`, `README.zh-CN.md` (badge/dung lượng 5,6 MB, bảng hiệu năng, ghi chú build), `docs/ARCHITECTURE.md` (mục 16 + **mục 18**), `docs/TEST-REPORT.md` (mục 0, 7, 11.2, 13), release `v1.0.0` (asset + notes). Không đổi mã nguồn chức năng; 14/14 test.
