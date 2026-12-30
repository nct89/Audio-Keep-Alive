<div align="center">
  <img src="docs/screenshots/readme-banner.png" alt="Audio Keep-Alive — Giữ loa &amp; tai nghe Bluetooth luôn thức">
  <p>
    <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-stable-000000?style=flat-square&amp;logo=rust&amp;logoColor=white" alt="Rust"></a>
    <a href="#cài-đặt"><img src="https://img.shields.io/badge/Windows-11-0078D6?style=flat-square&amp;logo=windows11&amp;logoColor=white" alt="Windows 11"></a>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><img src="https://img.shields.io/badge/release-v1.0.1-0D7BD9?style=flat-square" alt="v1.0.1"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blueviolet?style=flat-square" alt="AGPL-3.0-or-later"></a>
  </p>
  <p>
    <strong>Tiếng Việt</strong> · <a href="README.en.md">English</a> · <a href="README.zh-CN.md">简体中文</a>
  </p>
  <p>
    <a href="https://github.com/nct89/Audio-Keep-Alive/releases/latest"><b>Tải về</b></a> ·
    <a href="#video-demo">Video demo</a> ·
    <a href="#tính-năng">Tính năng</a> ·
    <a href="#giao-diện">Giao diện</a> ·
    <a href="#cài-đặt">Cài đặt</a> ·
    <a href="#cách-dùng">Cách dùng</a> ·
    <a href="#hiệu-năng">Hiệu năng</a> ·
    <a href="#xử-lý-lỗi">Xử lý lỗi</a>
  </p>
</div>

**Audio Keep-Alive** là ứng dụng desktop gọn nhẹ chuẩn **Windows 11 Fluent Design**, viết bằng **Rust + GPUI**. Nhiều loa soundbar và tai nghe Bluetooth tự tắt nguồn sau một thời gian không có tín hiệu (ví dụ LG SP2 tự tắt sau 15 phút). Ứng dụng giữ một luồng **WASAPI shared mode** (`48 kHz` stereo float 32-bit, `18 kHz @ −60 dBFS + 1 kHz @ −78 dBFS`) tới đúng thiết bị bạn chọn để thiết bị luôn thức — không cần bật nhạc, không độc quyền âm thanh, không đổi thiết bị mặc định hay âm lượng.

- **Tải nhanh:** [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (~5,6 MB, portable, chạy trực tiếp)
- **Tài liệu kỹ thuật:** [Kiến trúc](docs/ARCHITECTURE.md) · [Ghi log](docs/LOGGING.md) · [Báo cáo kiểm thử](docs/TEST-REPORT.md)

## Video demo

<p align="center">
  <a href="https://github.com/nct89/Audio-Keep-Alive/blob/main/docs/demo/AudioKeepAlive-Showcase-28s.mp4">
    <img src="docs/screenshots/demo-preview.gif" alt="Video giới thiệu Audio Keep-Alive 28 giây">
  </a>
  <br>
  <sub>▶ <a href="https://github.com/nct89/Audio-Keep-Alive/blob/main/docs/demo/AudioKeepAlive-Showcase-28s.mp4"><b>Xem video đầy đủ 28 giây (60fps · có nhạc nền &amp; hiệu ứng click chuột)</b></a></sub>
</p>

## Tính năng

- **Tự tìm & ghép thiết bị:** Quét Core Audio render endpoint và thiết bị Bluetooth đã ghép theo MAC, lọc điện thoại chỉ có HFP; vẫn liệt kê thiết bị đang tắt để chọn chờ sẵn.
- **Bốn trạng thái rõ ràng & tự phục hồi 24/7:** `TẮT`, `ĐANG GIỮ KẾT NỐI`, `ĐANG CHỜ`, `ĐANG QUÉT / LỖI`. Tự chuyển sang chờ khi mất kết nối và tự mở lại stream với backoff tăng dần (`0,5 → 5 s`, trần `30 s` nếu lỗi kéo dài).
- **Tín hiệu linh hoạt:** Mặc định `Ultrasonic` (gần như không nghe thấy); có thể đổi sang `AudibleGuard` hoặc `Silence` trong `settings.json`.
- **Giao diện Windows 11 Fluent + Tray gọn nhẹ:** Cửa sổ `560×312` phân lớp thanh tiêu đề `36 px`, nút điều khiển sát mép `46×36 px`, toàn bộ control đồng nhất `32 px`, hỗ trợ Sáng/Tối tự theo Windows (kèm nút đổi nhanh mượt `220 ms`). Menu chuột phải dưới tray vẽ bằng GDI+ gọn gàng không tiêu đề thừa (`258×246`) và tự khôi phục icon khi Explorer khởi động lại.
- **Siêu nhẹ & chạy bền bỉ nhiều tuần:** Một file `.exe` duy nhất (~5,6 MB), không cần quyền Admin, không service/driver, không mạng/telemetry; engine ngủ hoàn toàn khi tắt (`0 wake/s`), UI ngủ khi ẩn tray (`0 wake/s`, `4–6 MB RAM`) và tự xoay vòng log `5 MB` trực tiếp trong lúc chạy.

## Giao diện

<p align="center">
  <img src="docs/screenshots/hero-dark.png" alt="Audio Keep-Alive — giao diện Tối Windows 11 và menu tray">
</p>

<p align="center">
  <img src="docs/screenshots/feature-states.png" alt="Bốn trạng thái: TẮT, ĐANG GIỮ KẾT NỐI, ĐANG CHỜ, ĐANG QUÉT">
</p>

| Giao diện Tối | Giao diện Sáng |
|:---:|:---:|
| <img src="docs/screenshots/02-running.png" alt="Đang giữ kết nối — Tối"> | <img src="docs/screenshots/07-light.png" alt="Đang giữ kết nối — Sáng"> |

<details>
<summary>Xem thêm ảnh giao diện (dropdown, menu, tray, bản Sáng)</summary>

| | |
|:---:|:---:|
| <img src="docs/screenshots/05-devices.png" alt="Dropdown thiết bị — Tối"> | <img src="docs/screenshots/08-light-devices.png" alt="Dropdown thiết bị — Sáng"> |
| <img src="docs/screenshots/06-menu.png" alt="Menu trong cửa sổ — Tối"> | <img src="docs/screenshots/09-tray-menu-dark.png" alt="Menu tray — Tối"> |
| <img src="docs/screenshots/10-tray-menu-light.png" alt="Menu tray — Sáng"> | <img src="docs/screenshots/taskbar-icon.png" alt="Icon trên taskbar"> |

<p align="center">
  <img src="docs/screenshots/hero-light.png" alt="Audio Keep-Alive — giao diện Sáng Windows 11 và menu tray">
</p>

</details>

## Cài đặt

### Tải bản phát hành (khuyến nghị)

1. Yêu cầu **Windows 11 64-bit** và thiết bị âm thanh (Bluetooth A2DP hoặc loa có dây).
2. Tải [`AudioKeepAlive.exe`](https://github.com/nct89/Audio-Keep-Alive/releases/latest/download/AudioKeepAlive.exe) (hoặc từ trang [Releases](https://github.com/nct89/Audio-Keep-Alive/releases/latest)) và chạy trực tiếp ở thư mục bất kỳ.
3. Bản phát hành chưa ký số nên SmartScreen có thể cảnh báo — chọn **More info → Run anyway** nếu tải từ Releases chính thức của repo này.
4. `settings.json` và thư mục `logs\` được lưu cạnh file `.exe`. Nếu đặt ở thư mục chỉ đọc (như `Program Files`), hãy đặt biến môi trường `AUDIO_KEEP_ALIVE_HOME` tới thư mục ghi được.

### Build từ mã nguồn

Yêu cầu: **Rust stable (MSVC)** và Visual Studio Build Tools + Windows SDK 10.

```powershell
git clone https://github.com/nct89/Audio-Keep-Alive.git
cd Audio-Keep-Alive
cargo test --bin AudioKeepAlive
cargo build --release --bin AudioKeepAlive
.\target\release\AudioKeepAlive.exe
```

Hoặc dùng script có sẵn (`pwsh -File scripts\build.ps1`) để test (`16/16`), build và xuất sang `dist\AudioKeepAlive.exe`.

## Cách dùng

1. Chọn loa/tai nghe ở mục **THIẾT BỊ ÂM THANH** (nhấn **Quét lại** nếu vừa bật thiết bị), sau đó nhấn **Bật giữ kết nối**.
2. Nhấn **Tắt giữ kết nối** để dừng stream; nút **Sáng/Tối** trên titlebar đổi giao diện tạm cho phiên hiện tại.
3. **Khởi động cùng Windows & System Tray:**
   - Bật tại **Menu → Khởi động cùng Windows** (ghi vào `HKCU\...\Run`, không cần Admin). Icon tray chỉ hiện khi bật tùy chọn này (có thể nằm trong mục ẩn `▲` của Windows 11).
   - Khi đang bật: bấm `—`, `×` hoặc `Alt+F4` sẽ **ẩn cửa sổ xuống tray** và giữ stream chạy nền; dùng **Menu → Thoát** hoặc chuột phải icon tray → **Thoát** để thoát hẳn.
   - Khi đang tắt: `—` thu nhỏ xuống taskbar, `×` thoát hẳn.
   - Bấm chuột trái icon tray (hoặc mở lại shortcut) để đánh thức cửa sổ đang ẩn; ứng dụng chỉ chạy một instance duy nhất.
4. **Gỡ ứng dụng:** Tắt **Khởi động cùng Windows**, thoát hẳn ứng dụng và xóa thư mục chứa file `.exe` / dữ liệu.

<details>
<summary>Tùy chọn dòng lệnh (CLI) & xem log nhanh</summary>

| Lệnh | Tác dụng |
| --- | --- |
| `AudioKeepAlive.exe --autostart` | Khởi chạy ẩn sẵn xuống tray và tự khôi phục keep-alive (dùng bởi Windows Run). |
| `AudioKeepAlive.exe --scan` | Quét thiết bị, ghi `logs\scan-latest.json`, in JSON nếu có console rồi thoát. |
| `AudioKeepAlive.exe --console` | In thêm log ra terminal hiện tại (có thể kết hợp `--console --scan`). |

Mở thư mục log qua **Menu → Mở thư mục log** hoặc ghi snapshot chẩn đoán qua **Menu → Ghi chẩn đoán & mở log**. Tóm tắt phiên log gần nhất bằng PowerShell:

```powershell
.\scripts\log-report.ps1
```

Chi tiết định dạng sự kiện xem tại [docs/LOGGING.md](docs/LOGGING.md).

</details>

## Hiệu năng

Đo trên Windows 11 (14 luồng CPU) với loa LG SP2 A2DP 48 kHz:

| Chỉ số | Trước tối ưu | Sau tối ưu (`v1.0.1`) |
| --- | --- | --- |
| Kích thước exe | 12,0 MB | **~5,6 MB** |
| Working Set (hiện cửa sổ, idle) | 85,8 MB | **13–17 MB** |
| Working Set (ẩn dưới tray) | 85,7 MB | **4–6 MB** |
| Private commit | 64,1 MB | **63–65 MB** *(nền GPUI + Direct3D)* |
| Đánh thức UI / Engine khi tắt | ~19,2 lần/giây | **0 lần/giây** |
| CPU (ẩn dưới tray, đang giữ kết nối) | ~1,0 % một nhân | **~0,3–0,6 %** một nhân *(0 wake UI/giây)* |

> **Khuyên dùng:** Bật **Khởi động cùng Windows** rồi ẩn xuống tray (`×` / `—`) để giữ mức RAM resident ~4–6 MB và CPU gần như 0%. Chi tiết đo đạc và kiến trúc: [ARCHITECTURE.md](docs/ARCHITECTURE.md) · [TEST-REPORT.md](docs/TEST-REPORT.md).

## Kiến trúc tổng quan

```mermaid
flowchart LR
    UI["GPUI · main.rs"] <--> SC["scanner.rs"] --> DV["devices.rs"]
    UI <--> EN["engine.rs"] --> DV
    EN --> W["WASAPI 48 kHz"] --> BT["A2DP · Loa/Tai nghe"]
    UI <--> TR["tray.rs · GDI+"]
```

## Xử lý lỗi

| Tình huống | Cách xử lý |
| --- | --- |
| Loa vẫn tự tắt | Kiểm tra Windows không **Mute**, volume > 0 và PC không ngủ; thử đổi `signal_profile` sang `audible_guard` trong `settings.json`. |
| Không thấy icon tray | Bật **Menu → Khởi động cùng Windows** và kiểm tra khay ẩn `▲` cạnh đồng hồ. |
| Bấm `×` không thoát | Bình thường khi đang bật tự khởi động (`×` ẩn xuống tray). Chọn **Menu → Thoát** hoặc chuột phải tray → **Thoát**. |

## Giới hạn & Quyền riêng tư

- **Giới hạn phần cứng:** App chỉ giữ tín hiệu âm thanh đầu vào; không thể ngăn thiết bị tắt do hết pin, bỏ vào hộp sạc, cảm biến tháo tai nghe, PC ngủ/hibernate hoặc firmware bỏ qua tín hiệu. Đã kiểm chứng thực tế trên loa **LG SP2(B2)** A2DP 48 kHz; hãy thử trên thiết bị của bạn trước khi phụ thuộc hoàn toàn.
- **Quyền riêng tư:** Không có mạng, telemetry, analytics hay tự cập nhật. Mọi cấu hình và log chỉ lưu cục bộ (hãy xóa/che tên thiết bị, MAC hoặc đường dẫn cá nhân trước khi gửi log lên GitHub Issues).

## Đóng góp & Giấy phép

- Báo lỗi / PR: [GitHub Issues](https://github.com/nct89/Audio-Keep-Alive/issues). Chạy `cargo test --bin AudioKeepAlive` trước khi gửi PR; không đưa dữ liệu cá nhân hay log thật vào repo.
- Giấy phép: [AGPL-3.0-or-later](LICENSE) © 2026 nct89 (xem thêm [NOTICE](NOTICE)).
