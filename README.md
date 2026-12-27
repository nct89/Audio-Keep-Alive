<div align="center">
  <img src="docs/screenshots/app-icon.png" width="96" alt="Audio Keep-Alive">
  <h1>Audio Keep-Alive</h1>
  <p><strong>Giữ loa/tai nghe Bluetooth luôn thức bằng một luồng âm thanh gần như im lặng.</strong></p>
  <p>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust"></a>
    <a href="#cài-đặt"><img src="https://img.shields.io/badge/Windows-11-0078D6?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 11"></a>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><img src="https://img.shields.io/badge/version-v1.0.0-0D7BD9?style=flat-square" alt="v1.0.0"></a>
    <a href="#cài-đặt"><img src="https://img.shields.io/badge/portable_exe-5.6_MB-2A955D?style=flat-square" alt="5.6 MB"></a>
    <a href="#kiểm-thử-và-giới-hạn"><img src="https://img.shields.io/badge/tests-14_passing-2A955D?style=flat-square" alt="14 tests"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blueviolet?style=flat-square" alt="AGPL-3.0-or-later"></a>
  </p>
  <p>
    <strong>Tiếng Việt</strong> · <a href="README.en.md">English</a> · <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><b>Tải bản phát hành</b></a> ·
    <a href="#vì-sao">Vì sao?</a> ·
    <a href="#tính-năng">Tính năng</a> ·
    <a href="#ảnh-giao-diện">Ảnh giao diện</a> ·
    <a href="#cài-đặt">Cài đặt</a> ·
    <a href="#cách-dùng">Cách dùng</a> ·
    <a href="#hiệu-năng">Hiệu năng</a> ·
    <a href="#kiến-trúc">Kiến trúc</a> ·
    <a href="#ghi-log-và-xử-lý-lỗi">Ghi log</a> ·
    <a href="#kiểm-thử-và-giới-hạn">Kiểm thử</a> ·
    <a href="#đóng-góp">Đóng góp</a>
  </p>
</div>

<p align="center">
  <img src="docs/screenshots/hero-dark.png" alt="Audio Keep-Alive — giao diện Tối và menu tray">
</p>

**Audio Keep-Alive** là ứng dụng desktop **Windows 11** viết bằng **Rust + GPUI**. Khi không có nhạc/video đang phát, nhiều loa và tai nghe Bluetooth tự tắt sau một thời gian không có tín hiệu (ví dụ loa LG SP2 tự tắt sau 15 phút). Audio Keep-Alive giữ một luồng **WASAPI shared mode** gần như im lặng tới đúng thiết bị bạn chọn để thiết bị luôn "thức" — không cần mở nhạc, không độc quyền âm thanh, không đổi thiết bị mặc định hay âm lượng.

- **Tải về:** [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (~5,6 MB, portable, không cần cài đặt)
- **Nền tảng:** Windows 11 64-bit · **Ngôn ngữ:** Rust (GPUI) · **Giấy phép:** AGPL-3.0-or-later · **Bản:** v1.0.0
- **Tài liệu chi tiết:** [Kiến trúc](docs/ARCHITECTURE.md) · [Ghi log](docs/LOGGING.md) · [Báo cáo kiểm thử](docs/TEST-REPORT.md) *(tiếng Việt)*

## Vì sao

- Nhiều loa soundbar/loa Bluetooth có bộ đếm trong firmware: không có audio đầu vào sau X phút thì tự tắt nguồn. Windows không có API hay lệnh AVRCP chuẩn để tắt bộ đếm này.
- App tạo một **luồng WASAPI shared mode 48 kHz, stereo, float 32-bit** chứa tín hiệu **18 kHz @ -60 dBFS + 1 kHz @ -78 dBFS** (profile `Ultrasonic`). Tín hiệu gần như không nghe thấy nhưng đủ để tầng audio/Bluetooth coi như đang có phát.
- Vì dùng shared mode, nhạc/video của ứng dụng khác vẫn phát bình thường. App **không** gọi `SetDefaultEndpoint`, **không** đổi volume/mute, **không** dùng exclusive mode và **không** mở microphone.
- App không chống được tắt nguồn do hết pin, hộp sạc, tháo tai nghe, công tắc nguồn, PC ngủ hoặc firmware bỏ qua tín hiệu — xem [Kiểm thử và giới hạn](#kiểm-thử-và-giới-hạn).

## Tính năng

- **Tự tìm thiết bị:** đọc render endpoint và thiết bị Bluetooth đã ghép, ghép theo MAC, lọc điện thoại chỉ có HFP; vẫn liệt kê thiết bị đang tắt để chọn trước.
- **Bốn trạng thái rõ ràng:** TẮT, ĐANG GIỮ KẾT NỐI, ĐANG CHỜ, ĐANG QUÉT/LỖI.
- **Tự phục hồi:** mất endpoint → ĐANG CHỜ → tự mở lại khi thiết bị trở lại; mở stream lỗi → tự thử lại với backoff 0,5 → 1 → 2 → 4 → 5 giây.
- **Tín hiệu gần như im lặng:** `Ultrasonic` mặc định; có thể đổi sang `AudibleGuard` hoặc `Silence` trong `settings.json`.
- **Giao diện GPUI:** cửa sổ 560×360, logo/titlebar căn chỉnh, dropdown thiết bị, menu; nút **Sáng/Tối** có animation 220 ms và mặc định theo Windows.
- **Menu tray đồng bộ:** popup GDI+ cùng phong cách Menu trong cửa sổ chính (header, icon, check, hover, bo góc, bóng), tự theo Sáng/Tối của Windows.
- **Tray + Khởi động cùng Windows:** icon tray chỉ xuất hiện khi bật autostart; chạy với `--autostart` sẽ ẩn xuống tray; khi autostart bật, cả `×` và `—` đều ẩn xuống tray; mở lại bằng icon tray hoặc shortcut.
- **Tối ưu tài nguyên:** engine 80 ms, giám sát endpoint 1 giây chỉ đọc registry, tự quét 5 giây và tạm dừng khi ẩn, không vẽ UI khi ẩn, trim working set khi ẩn/khởi động; release dùng `opt-level="z"`, full LTO, `panic="abort"`.
- **Gọn nhẹ:** một file `.exe` portable ~5,6 MB; không installer, không service/driver, không cần quyền Admin, không kết nối mạng, không telemetry.
- **Log có cấu trúc:** JSONL + text, xoay vòng 5 MB, heartbeat 60 giây, chẩn đoán hệ thống, CLI `--scan` / `--console`.

<p align="center">
  <img src="docs/screenshots/feature-states.png" alt="Bốn trạng thái: TẮT, ĐANG GIỮ KẾT NỐI, ĐANG CHỜ, ĐANG QUÉT">
</p>

## Ảnh giao diện

Ảnh chụp thực tế từ app (giao diện ứng dụng hiện là tiếng Việt); hero phía trên và ảnh bên dưới là mockup ghép từ ảnh chụp thật.

| Giao diện Tối | Giao diện Sáng |
|:---:|:---:|
| <img src="docs/screenshots/02-running.png" alt="Đang giữ kết nối — Tối"> | <img src="docs/screenshots/07-light.png" alt="Đang giữ kết nối — Sáng"> |
| <img src="docs/screenshots/05-devices.png" alt="Dropdown thiết bị — Tối"> | <img src="docs/screenshots/08-light-devices.png" alt="Dropdown thiết bị — Sáng"> |
| <img src="docs/screenshots/06-menu.png" alt="Menu trong cửa sổ — Tối"> | <img src="docs/screenshots/09-tray-menu-dark.png" alt="Menu tray — Tối"> |
| <img src="docs/screenshots/10-tray-menu-light.png" alt="Menu tray — Sáng"> | <img src="docs/screenshots/app-icon.png" width="128" alt="Icon ứng dụng"> |

<p align="center">
  <img src="docs/screenshots/hero-light.png" alt="Audio Keep-Alive — giao diện Sáng và menu tray Sáng">
</p>

| Icon | Kích thước | Trên taskbar |
|:---:|:---:|:---:|
| <img src="docs/screenshots/app-icon.png" width="96" alt="App icon"> | <img src="docs/screenshots/icon-sizes.png" width="300" alt="Các kích thước icon"> | <img src="docs/screenshots/taskbar-icon.png" alt="Icon trên taskbar"> |

## Cài đặt

### Tải bản phát hành (khuyến nghị)

1. Cần **Windows 11 64-bit** và một thiết bị âm thanh (Bluetooth A2DP hoặc loa có dây) đang hoạt động.
2. Tải [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (~5,6 MB) hoặc mở [trang Releases](https://github.com/nct89/Audio-Keep-Alive/releases/latest).
3. Đặt file ở thư mục bất kỳ và chạy trực tiếp. Không cần cài đặt, không cần quyền Admin.
4. Bản phát hành **chưa ký số**, nên Windows SmartScreen có thể cảnh báo. Chọn **More info → Run anyway** nếu bạn tải file từ Releases chính thức của repo này.

Khi chạy bản portable, `settings.json` và thư mục `logs\` được tạo cạnh exe (nếu thư mục ghi được). Nếu đặt exe trong thư mục chỉ đọc như `Program Files`, hãy đặt biến môi trường `AUDIO_KEEP_ALIVE_HOME` tới một thư mục ghi được.

### Build từ mã nguồn

Yêu cầu: **Rust stable (MSVC)**, Visual Studio Build Tools + Windows SDK 10, Windows 11 x64. Đã kiểm thử với Rust 1.97.1.

```powershell
git clone https://github.com/nct89/Audio-Keep-Alive.git
cd Audio-Keep-Alive

cargo test --bin AudioKeepAlive
cargo build --release --bin AudioKeepAlive
.\target\release\AudioKeepAlive.exe
```

Hoặc dùng script có sẵn (test + build + copy sang `dist\AudioKeepAlive.exe`):

```powershell
pwsh -File scripts\build.ps1
```

- `scripts\make_icon.py` tạo lại bộ icon từ `logo.png` (cần Python + Pillow).
- `scripts\log-report.ps1` tóm tắt phiên log gần nhất để chẩn đoán lỗi.
- Khi build từ mã nguồn, dữ liệu mặc định nằm trong thư mục repo (đã được `.gitignore` bỏ qua); đặt `AUDIO_KEEP_ALIVE_HOME` nếu muốn lưu nơi khác.

## Cách dùng

1. Chạy app. Trong **THIẾT BỊ ÂM THANH**, chọn loa/tai nghe đích; bấm **Quét lại** nếu vừa bật thiết bị.
2. Bấm **Bật giữ kết nối**. Header xanh nghĩa là đang giữ; header cam nghĩa là đang chờ thiết bị, đang quét hoặc đang mở stream/lỗi.
3. Bấm **Tắt giữ kết nối** để dừng stream mà vẫn mở app.
4. Đổi giao diện bằng nút **Sáng/Tối** trên titlebar (chỉ có hiệu lực cho phiên hiện tại; lần mở sau hoặc khi Windows đổi theme sẽ theo hệ thống trở lại).
5. **Thu nhỏ/đóng:**
   - Khi **Khởi động cùng Windows** đang bật: cả `—` và `×` (kể cả Alt+F4) đều **ẩn cửa sổ xuống tray**; keep-alive vẫn chạy.
   - Khi đang tắt: `—` thu nhỏ xuống taskbar; `×`/Alt+F4 thoát app.
6. **Thoát hẳn:** **Menu → Thoát** hoặc menu chuột phải icon tray → **Thoát**. Khi autostart bật, `×` chỉ ẩn xuống tray.

### Tray và menu tray

- Icon tray chỉ xuất hiện khi **Khởi động cùng Windows** bật; icon có thể nằm trong mục ẩn `▲` cạnh đồng hồ.
- **Chuột trái** icon tray: mở cửa sổ. **Chuột phải**: mở menu tự vẽ gồm **Mở Audio Keep-Alive, Ẩn xuống tray, Khởi động cùng Windows, Mở thư mục log, Ghi chẩn đoán & mở log, Thoát**.
- Menu tray dùng cùng phong cách với Menu trong cửa sổ chính và tự lấy **Sáng/Tối theo Windows** (`AppsUseLightTheme`), không phụ thuộc nút Sáng/Tối thủ công của cửa sổ.
- Điều khiển menu: rê chuột; `↑`/`↓`/`Tab` chọn hàng; `Enter` thực hiện; `Esc` hoặc bấm ra ngoài để đóng.
- Nếu app đang ẩn, chạy lại shortcut/exe sẽ đánh thức cửa sổ hiện có thay vì mở instance thứ hai.

### Dòng lệnh và dữ liệu

| Lệnh | Tác dụng |
| --- | --- |
| `AudioKeepAlive.exe` | Mở app bình thường (một instance). |
| `AudioKeepAlive.exe --autostart` | Dùng bởi giá trị `HKCU\...\Run`; nếu autostart bật, app ẩn sẵn xuống tray và tự khôi phục keep-alive. |
| `AudioKeepAlive.exe --scan` | Quét thiết bị, ghi `logs\scan-latest.json` + `cli_scan`, in JSON nếu có console, rồi thoát. |
| `AudioKeepAlive.exe --console` | In thêm log ra terminal nếu chạy từ terminal có console (bản release là GUI subsystem). |
| `AudioKeepAlive.exe --console --scan` | Kết hợp log text + JSON ra terminal. |

Dữ liệu được lưu tại `AUDIO_KEEP_ALIVE_HOME` nếu đặt; nếu không, app dùng thư mục dự án lúc build (nếu còn tồn tại), sau đó tới thư mục chứa exe. Các file chính: `settings.json`, `logs\events.jsonl`, `logs\audio-keepalive.log`, `logs\scan-latest.json`. **Không có dữ liệu nào được gửi lên mạng.**

### Tắt tự khởi động / gỡ app

- Tắt tự khởi động: **Menu → Khởi động cùng Windows** (bỏ tick) hoặc xóa giá trị `AudioKeepAlive` trong `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
- Thoát app, xóa shortcut (nếu có) và xóa thư mục chứa exe/dữ liệu. App không tạo service, driver hay mục Programs & Features nào.

## Hiệu năng

Đo trên một PC Windows 11 (14 CPU logic) với loa LG SP2 A2DP 48 kHz, so sánh trước/sau đợt tối ưu:

| Chỉ số | Trước tối ưu | Bản tối ưu |
| --- | --- | --- |
| Kích thước exe | 12,0 MB | **5,6 MB** (−53%) |
| Working Set khi cửa sổ hiện, idle | 85,8 MB | **13–17 MB** khi vừa hiện (có thể ~24–25 MB sau khi kéo cửa sổ nhiều) |
| Working Set khi ẩn tray | 85,7 MB | **4–6 MB** |
| Private commit | 64,1 MB | **63–65 MB** (sàn của GPUI + Direct3D/GPU stack) |
| CPU khi ẩn tray | ~1,0 % một nhân | **~0,3–0,6 %** một nhân (≈ 0,02–0,04 % tổng CPU 14 nhân) |
| CPU khi cửa sổ hiện, idle | 1,09 % một nhân | **~0–2,3 %** một nhân; dao động theo tải, có lúc 0 % khi bị che |

- **Cách tiết kiệm nhất:** bật **Khởi động cùng Windows**, rồi đóng cửa sổ bằng `×` hoặc `—` để app nằm dưới tray. Khi cần thoát hẳn, dùng **Menu → Thoát**.
- **Private commit ~63 MB** là bộ nhớ nền của GPUI + Direct3D; muốn giảm sâu hơn phải thay bộ UI. Working set (RAM resident) mới là phần giảm mạnh nhất.
- Đo CPU dao động đáng kể theo tải máy và thao tác tay; kéo cửa sổ liên tục có thể làm CPU tăng tạm thời. Menu tray chỉ vẽ khi mở (GDI+ khởi tạo lần đầu), thêm ~40 KB vào exe và không chạy timer khi đóng.
- **Tối ưu kích thước:** bản release dùng `opt-level = "z"`, `lto = "fat"`, `panic = "abort"`, `strip = true` — exe giảm từ 10,6 MB (bản opt-level 3/thin LTO) xuống **5,6 MB** (−47%). Đổi lại, nếu xảy ra panic bất ngờ app dừng ngay thay vì unwind; tính năng và mức RAM/CPU giữ nguyên.
- Chi tiết phép đo, nhiễu và giới hạn: [TEST-REPORT.md](docs/TEST-REPORT.md) mục 11–13.

## Kiến trúc

```mermaid
flowchart LR
    UI["GPUI · main.rs<br/>4 trạng thái · menu · titlebar"]
    SC["scanner.rs<br/>quét thiết bị"]
    DV["devices.rs<br/>registry + Core Audio"]
    EN["engine.rs<br/>state machine · reconnect"]
    TR["tray.rs<br/>Win32 tray · menu GDI+"]
    W["Windows Core Audio<br/>WASAPI shared 48 kHz"]
    BT["A2DP · loa/tai nghe"]

    UI <-->|ScanCommand / AppEvent| SC
    SC --> DV
    UI <-->|EngineCommand / AppEvent| EN
    EN --> DV
    EN --> W --> BT
    UI <-->|AppEvent::Tray| TR
```

- **`engine.rs`** giữ luồng WASAPI shared 48 kHz stereo float 32-bit, buffer 200 ms; vòng lặp 80 ms ghi waveform 1 giây lặp vòng; kiểm tra endpoint mỗi 1 giây bằng registry-only; snapshot UI mỗi 1 giây; heartbeat 60 giây.
- **`scanner.rs`** quét thiết bị tự động mỗi 5 giây khi cửa sổ hiển thị, tạm dừng khi ẩn/thu nhỏ; **`devices.rs`** đọc `MMDevices\Audio\Render`, `Enum\BTHENUM`, `BTHPORT`, ghép theo Bluetooth MAC, lọc điện thoại chỉ có HFP.
- **`tray.rs`** chạy thread riêng, sở hữu icon tray (`Shell_NotifyIconW`) và popup GDI+ (layered window, palette lấy từ `theme.rs`, theme đọc từ Windows). Nếu renderer lỗi, app quay về menu Win32 gốc.
- **`main.rs` / `theme.rs` / `icons.rs`** vẽ giao diện GPUI, bốn trạng thái, animation Sáng/Tối 220 ms và icon SVG nội tuyến.
- **`audio.rs`** đọc endpoint mặc định, probe sample rate, tạo waveform và đo CPU tiến trình; **`logging.rs`** ghi JSONL + text, xoay vòng; **`winutil.rs`** xử lý autostart, single-instance, DWM, ẩn/hiện cửa sổ.
- Không có kết nối mạng, không service, không driver; mọi thứ nằm trong một tiến trình desktop.

Chi tiết đầy đủ: [ARCHITECTURE.md](docs/ARCHITECTURE.md) *(tiếng Việt)*.

## Ghi log và xử lý lỗi

- **Menu → Ghi chẩn đoán & mở log** (hoặc menu tray) ghi `diagnostic_snapshot` rồi mở thư mục log. Dùng **Menu → Mở thư mục log** để mở nhanh.
- Log JSONL: `logs\events.jsonl`; log text: `logs\audio-keepalive.log`; kết quả quét gần nhất: `logs\scan-latest.json`.
- Tóm tắt nhanh một phiên bằng PowerShell:

```powershell
.\scripts\log-report.ps1
Get-Content .\logs\events.jsonl -Encoding UTF8 |
  ForEach-Object { $_ | ConvertFrom-Json } |
  Select-Object -Last 20 ts,event,phase,detail,error |
  Format-Table -Wrap
```

| Tình huống | Cách xử lý |
| --- | --- |
| Loa vẫn tự tắt | Kiểm tra Windows không **Mute** và volume > 0; tín hiệu có thể bị firmware bỏ qua — thử `AudibleGuard` trong `settings.json`; chắc chắn app đang chạy và PC không ngủ. |
| Không thấy icon tray | Bật **Menu → Khởi động cùng Windows**; trên Windows 11 icon thường nằm trong mục ẩn `▲`. |
| Bấm `×` mà app không thoát | Bình thường khi autostart đang bật (`×` ẩn xuống tray). Dùng **Menu → Thoát** hoặc menu tray → **Thoát**. |
| Mở app báo đã chạy | App chỉ cho một instance; cửa sổ hiện có sẽ được đánh thức (kể cả đang ẩn). |
| SmartScreen cảnh báo | Bản release chưa ký số; chọn **More info → Run anyway** nếu tải từ Releases chính thức. |
| Loa vẫn tắt sau khi thoát app | Stream dừng khi thoát app; để giữ kết nối hãy ẩn xuống tray thay vì Thoát. |

Trước khi đăng log lên GitHub Issues, hãy xóa/che tên thiết bị, địa chỉ MAC, endpoint ID hoặc đường dẫn cá nhân nếu bạn không muốn công khai. Hướng dẫn sự kiện log chi tiết: [LOGGING.md](docs/LOGGING.md) *(tiếng Việt)*.

## Kiểm thử và giới hạn

- **14/14 unit test pass** (`cargo test --bin AudioKeepAlive`), release 0 warning, full LTO + `opt-level="z"` + `panic="abort"`; kiểm tra trên Windows 11 x64. Bản release dùng `panic="abort"` (nếu panic app dừng ngay) và đã smoke-test GUI/tray/stream đạt.
- Đã kiểm chứng thực tế trên loa **LG SP2(B2)** A2DP 48 kHz: bốn trạng thái, dropdown/menu, tray, autostart, Sáng/Tối, menu tray tự vẽ; WASAPI stream 48 kHz thật; soak 15–31 phút trên các bản trước với 0 lỗi/mất kết nối. Báo cáo chi tiết (tiếng Việt, đã ẩn danh): [TEST-REPORT.md](docs/TEST-REPORT.md).
- **Không phải mọi thiết bị đều hành xử giống nhau:** bộ đếm tự tắt nằm ở firmware từng loa/tai nghe. App chỉ giữ tín hiệu đầu vào; không chống được hết pin, hộp sạc, tháo tai nghe, công tắc nguồn, PC ngủ/hibernate hoặc firmware bỏ qua tín hiệu.
- **Chưa kiểm chứng đầy đủ:** các model tai nghe TWS khác, DPI/màn hình khác, Windows 10, high-contrast/screen reader; bản release chưa ký số. Kiểm tra trên thiết bị của bạn trước khi phụ thuộc hoàn toàn.

## Quyền riêng tư

- **Không có mạng, telemetry, analytics hay tự động cập nhật.** Ứng dụng chỉ đọc/ghi dữ liệu cục bộ.
- App đọc registry âm thanh/Bluetooth và theme Windows; chỉ ghi `HKCU\...\Run\AudioKeepAlive` khi bạn bật **Khởi động cùng Windows**. Không cần quyền Admin, không sửa thiết bị mặc định hay âm lượng hệ thống.
- Log và `settings.json` nằm trên máy bạn và có thể chứa tên thiết bị, MAC/endpoint ID. Repo không chứa `settings.json`, log hay dữ liệu thiết bị thật; một số định danh trong tài liệu đã được ẩn danh.
- App không gửi dữ liệu đi đâu cả; nếu bạn chia sẻ log, hãy tự che thông tin nhận dạng nếu cần.

## Đóng góp

- Báo lỗi/đề xuất tính năng: mở [GitHub Issues](https://github.com/nct89/Audio-Keep-Alive/issues) kèm phiên bản, hành vi mong đợi và trích đoạn log đã che thông tin cá nhân.
- Pull request được chào đón: chạy `cargo test --bin AudioKeepAlive` trước khi gửi; giữ thay đổi gọn theo từng mục đích, không thêm telemetry/mạng và không đưa dữ liệu cá nhân/log thật vào repo.
- Giao diện hiện cố định tiếng Việt; các cải thiện i18n, tài liệu và kiểm thử trên thiết bị khác rất hữu ích.
- Bằng việc gửi pull request, bạn đồng ý đóng góp theo giấy phép AGPL-3.0-or-later.

## Giấy phép

[GNU Affero General Public License v3.0 hoặc mới hơn (AGPL-3.0-or-later)](LICENSE) © 2026 nct89.

Đây là phần mềm mã nguồn mở theo AGPL-3.0-or-later. Bạn được quyền dùng, sửa và phân phối — kể cả thương mại — miễn là tuân thủ AGPL: khi phân phối bản sửa đổi hoặc cung cấp phần mềm qua mạng, bạn phải công khai mã nguồn tương ứng theo AGPL. Nếu không đồng ý với các điều khoản này, bạn không được sử dụng phần mềm. Toàn văn: [LICENSE](LICENSE); thông báo bản quyền: [NOTICE](NOTICE).

## Ghi công

- UI: [GPUI](https://gpui.rs) (`gpui-x` 0.2.6); Windows API: crate [`windows`](https://crates.io/crates/windows) 0.62.2; registry: [`winreg`](https://crates.io/crates/winreg) 0.56.
- Logo và icon do chủ dự án cung cấp; bộ `.ico` được tạo từ `logo.png` bằng `scripts/make_icon.py`.
- Bố cục giao diện lấy cảm hứng từ **Defender Control v2.1** (chỉ bố cục/trạng thái, không dùng mã hay tài nguyên của ứng dụng đó và không có chức năng tắt Windows Defender). Nút Sáng/Tối lấy cảm hứng từ mẫu Fluent Design.
- LG, HUAWEI, Soundcore và các tên sản phẩm khác là nhãn hiệu của chủ sở hữu tương ứng; dự án không liên kết với các hãng này.

<p align="center">
  <a href="https://github.com/nct89/Audio-Keep-Alive">GitHub</a> ·
  <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest">Releases</a> ·
  <a href="https://github.com/nct89/Audio-Keep-Alive/issues">Issues</a> ·
  <a href="LICENSE">AGPL-3.0-or-later</a>
</p>
