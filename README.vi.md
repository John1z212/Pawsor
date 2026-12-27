<div align="center">

<img src="src-tauri/icons/icon.png" alt="Pawsor icon" width="84">

# Pawsor

[English](README.md) | **Tiếng Việt**

Con trỏ chuột mèo 3D cho Windows, đóng gói trong 1 file `.exe` Rust duy nhất (~6.6 MB).

[![Release](https://img.shields.io/github/v/release/John1z212/Pawsor?label=T%E1%BA%A3i%20v%E1%BB%81&style=flat-square&color=0c0c0e)](https://github.com/John1z212/Pawsor/releases/latest)
[![Platform](https://img.shields.io/badge/h%E1%BB%87%20%C4%91i%E1%BB%81u%20h%C3%A0nh-Windows%2010%2F11%20x64-0c0c0e?style=flat-square)](https://github.com/John1z212/Pawsor/releases/latest)
[![License](https://img.shields.io/github/license/John1z212/Pawsor?style=flat-square&color=4d585e)](LICENSE)

<br>

<img src="docs/assets/demo.gif" alt="Demo Pawsor: đi bộ, click, chạy nhanh, né ô gõ chữ và Chinese Tom" width="760">

</div>

Pawsor thay con trỏ chuột Windows bằng mèo 3D dựng trực tiếp trên GPU (`Win32` + `OpenGL 3.3` + `egui`). Không dùng Electron, không cần WebView2, không cần cài đặt hay DLL ngoài.

## 4 model có sẵn

<div align="center">
  <img src="docs/assets/models-showcase.png" alt="4 model có sẵn: Gấu, Mèo Cam, Chinese Tom và Draco Ferret" width="880">
</div>

## Điểm nổi bật

- **Dựng 3D thời gian thực trên GPU:** Gấu, Mèo Cam, Chinese Tom và **Draco Ferret** (chồn sương trắng có bộ 26 hoạt ảnh chồn sương riêng + khăn len Slytherin vật lý lò xo) chạy bằng GLSL SDF raymarching, xoay mượt 360°, bước chân bám quãng đường, liếc đầu đón hướng và chuyển dáng mượt Quintic C2. Khớp tần số quét màn hình lúc di chuyển và tự hạ xuống 20-30 FPS khi đứng yên hoặc ngủ.
- **26 phản ứng theo thao tác chuột & hệ thống:** đi bộ, chạy nhanh khi lia chuột, phanh trượt khi dừng gấp, đập chân trái/phải khi click, nhảy vồ khi double click, lăn cuộn len (hoặc cầu tú cho Tom) khi kéo chuột, tha tài liệu khi kéo file, cuộn tròn lăn theo con lăn, rừ rừ, chóng mặt, cụng mép màn hình, ngồi, nằm và ngủ.
- **6 kiểu điểm ngắm click:** Tai mèo, Sao, Chân hồng, Chữ thập, Vòng tâm và Chấm tròn kèm thanh chỉnh cỡ 50%-150%. Mũi ngắm luôn khóa cứng vào đúng pixel click thật của Windows.
- **Không cản trở lúc làm việc:** tự lùi né khi rê vào ô gõ chữ (`I-beam`) hoặc viền kéo giãn, tự chuyển sang con trỏ phần cứng `HCURSOR` khi đè lên Start Menu / UAC / cửa sổ Admin nên không bao giờ mất chuột, và có tùy chọn tự ẩn khi mở app toàn màn hình.
- **Nhẹ và nằm gọn dưới khay hệ thống:** đóng cửa sổ Cài đặt sẽ tắt hẳn tiến trình UI (0 MB RAM UI). Khi bật tự khởi động cùng Windows (`--autostart`), app chạy ngầm thẳng xuống tray. Bấm `Ctrl + Alt + M` ở bất cứ đâu để bật/tắt nhanh.
- **Chạy offline, an toàn:** không kết nối mạng, không thu thập dữ liệu, không cần quyền Admin, có tiến trình `--watchdog` tự trả lại con trỏ Windows gốc nếu app bị tắt đột ngột.

## Giao diện & Điểm ngắm

<div align="center">
  <img src="docs/assets/settings-ui.png" alt="Cửa sổ cài đặt Pawsor" width="840">
</div>

<br>

<div align="center">
  <img src="docs/assets/pointers.png" alt="6 kiểu điểm ngắm có sẵn" width="840">
</div>

## Cài đặt & Sử dụng

1. Tải file **`Pawsor.exe`** tại [Releases mới nhất](https://github.com/John1z212/Pawsor/releases/latest).
2. Mở thẳng `Pawsor.exe` để chạy.
3. Chọn model, bấm **Bật con trỏ** (hoặc nhấn `Ctrl + Alt + M`), rồi đóng cửa sổ khi chỉnh xong.

Cài đặt và model tự import được lưu ở `%APPDATA%\vn.pawsor.app`. Chuột phải biểu tượng ở khay hệ thống để mở lại Cài đặt hoặc Thoát.

<details>
<summary><strong>Xem đầy đủ 26 động tác & thao tác kích hoạt</strong></summary>

| Thao tác | Phản ứng |
| :--- | :--- |
| Di chậm / lia nhanh | Đi bộ, chạy nhanh và phanh trượt khi dừng gấp |
| Click trái / phải / giữa / đúp | Đập chân trái, đập chân phải, đập 2 chân, nhảy vồ |
| Spam click liên tục | Xù lông khè (`CAO NI MA!` trên Chinese Tom) |
| Giữ im / Kéo chuột / Kéo file | Rình lắc mông, lăn cuộn len hoặc cầu tú, tha tờ giấy |
| Lăn chuột / Nút Back-Forward | Cuộn tròn lăn, nhảy lò cò |
| Lắc nhẹ / Lắc mạnh / Xoay tròn | Rừ rừ, chóng mặt té, đuổi đuôi |
| Đẩy mép màn hình / Đổi âm lượng | Cụng đầu, kêu meo (`CHING CHENG!` trên Chinese Tom) |
| Rê link / Đang tải / Vùng cấm | Đưa chân chỉ, ngồi chờ (`☯` trên Tom), lắc đầu (`-999!` trên Tom) |
| Để yên 6s / 25s / lâu hơn | Ngồi xuống, nằm xuống, ngủ khò, vươn vai khi dậy |

</details>

<details>
<summary><strong>Tự thêm model (.png, .webp, .gif, .zip)</strong></summary>

Cách nhanh: kéo thả trực tiếp 1 ảnh `.png`, `.webp` hoặc `.gif` nền trong suốt vào cửa sổ Pawsor.

Gói `.zip` đầy đủ: nén kèm `pack.json`, các tấm sprite và file âm thanh `.wav` (tùy chọn):

```json
{
  "format": 1,
  "id": "meo-xam",
  "name": "Mèo Xám",
  "author": "ten-ban",
  "frame": 320,
  "anchor": [160, 262],
  "reach": [90.8, 26.8],
  "directions": 8,
  "clips": {
    "idle": { "sheet": "idle.png", "frames": 24, "ms": 3200, "loop": true },
    "left": { "sheet": "left.png", "frames": 18, "ms": 340 }
  },
  "sounds": { "meow": "meow.wav", "purr": "purr.wav", "rage": "hiss.wav" }
}
```

- `frame`: cạnh khung hình vuông (px). `anchor`: tâm đứng. `reach` (tùy chọn cho gói 8 hướng): độ vươn `[rx, ry]` về phía trước mặt.
- Kích thước tấm sprite: rộng = `frame * frames`, cao = `frame * directions` (thứ tự: S, SE, E, NE, N, NW, W, SW; hoặc `"directions": 1`).
- Chỉ bắt buộc có `idle`; các động tác thiếu tự lấy dáng gần nhất.

</details>

## Cảnh báo Windows SmartScreen

Do `Pawsor.exe` là file độc lập chưa ký chứng chỉ số (code-signing), lần mở đầu tiên Windows có thể hiện bảng "Windows protected your PC". Chọn **More info** rồi bấm **Run anyway** (hoặc tự build trực tiếp từ mã nguồn bên dưới).

## Gỡ cài đặt sạch

1. Mở Cài đặt Pawsor, tắt mục **Tự khởi động cùng Windows**, sau đó chuột phải icon ở khay hệ thống chọn **Thoát**.
2. Xóa file `Pawsor.exe`.
3. Nếu muốn xóa luôn cấu hình và model đã import, xóa thư mục `%APPDATA%\vn.pawsor.app` (và kiểm tra mục Startup apps trong Task Manager để chắc chắn không còn `Pawsor`).

## Tự build từ mã nguồn

Cần Rust (`x86_64-pc-windows-gnu` hoặc `x86_64-pc-windows-msvc`) trên Windows:

```powershell
cd src-tauri
cargo test
cargo build --release
```

File chạy độc lập xuất ra tại `src-tauri\target\release\pawsor.exe`.

## Giấy phép

[MIT](LICENSE)
