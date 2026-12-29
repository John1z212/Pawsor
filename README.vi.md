<div align="center">

<img src="src-tauri/icons/icon.png" alt="Pawsor icon" width="84">

# Pawsor

[English](README.md) | **Tiếng Việt**

Con trỏ chuột thú cưng 3D cho Windows, đóng gói trong 1 file `.exe` Rust duy nhất.

[![Release](https://img.shields.io/github/v/release/John1z212/Pawsor?label=T%E1%BA%A3i%20v%E1%BB%81&style=flat-square&color=0c0c0e)](https://github.com/John1z212/Pawsor/releases/latest)
[![Platform](https://img.shields.io/badge/h%E1%BB%87%20%C4%91i%E1%BB%81u%20h%C3%A0nh-Windows%2010%2F11%20x64-0c0c0e?style=flat-square)](https://github.com/John1z212/Pawsor/releases/latest)
[![License](https://img.shields.io/github/license/John1z212/Pawsor?style=flat-square&color=4d585e)](LICENSE)

<br>

<img src="docs/assets/demo.gif" alt="Demo Pawsor: đi bộ, click, chạy nhanh, né ô gõ chữ và hiệu ứng thú cưng" width="760">

</div>

Pawsor thay (hoặc cho chạy đuổi theo!) con trỏ chuột Windows bằng thú cưng 3D dựng trực tiếp trên GPU (`Win32` + `OpenGL 3.3` + `egui`). Không dùng Electron, không cần WebView2, không cần cài đặt hay DLL ngoài.

## 9 thú cưng 3D có sẵn

<div align="center">
  <img src="docs/assets/models-showcase.png" alt="9 thú cưng 3D có sẵn: Gấu, Mèo Cam, Chinese Tom, Draco Ferret, Capybara, Corgi, Thỏ Tai Cụp, Red Panda và Axolotl" width="760">
</div>

- **Gấu** (Mèo Tuxedo), **Mèo Cam**, **Chinese Tom** (nón lá & cầu tú cổ trang)
- **Draco Ferret** (chồn sương trắng, khăn len vật lý lò xo, Golden Snitch & cỏ 3 lá)
- **Capybara** (mặt chill vô tri, quả quýt 3D nảy lò xo trên đỉnh đầu, hơi suối nước nóng)
- **Corgi** (mông bánh mì hình trái tim lắc dẻo, khăn rằn đỏ chấm bi, ngủ sploot, bóng tennis)
- **Thỏ Tai Cụp** (nhảy bật lò xo, đôi tai cụp Bezier bay theo quán tính, rửa mặt bằng 2 tay, dâu tây)
- **Red Panda** (đuôi xù 5 khoang sọc, chiêu đứng 2 chân giơ 2 tay dọa `RAWR!`, lá phong mùa thu)
- **Axolotl** (bơi uốn chữ S lơ lửng trong không khí, 6 nhánh mang tua rua rung rinh, ngủ trong bong bóng)

## Điểm nổi bật

- **Dựng 3D thời gian thực trên GPU & vật lý mượt:** GLSL SDF raymarching với xương sống 4 đốt xoay trễ pha, dáng di chuyển riêng cho từng loài, chuyển dáng Quintic C2 và lò xo giảm chấn bậc 2 (tai, đuôi, khăn len, quả quýt, mang tua rua). Khớp tần số quét màn hình lúc di chuyển và tự hạ xuống 20–30 FPS khi nghỉ.
- **27 phản ứng theo thao tác chuột & hệ thống:** đi/nhảy/bơi, chạy nhanh, phanh trượt, đập chân khi click, nhảy vồ khi double click, kéo đồ chơi riêng từng loài, tha tài liệu khi kéo file, cuộn lăn theo con lăn, tự chơi đồ chơi khi rảnh (`play`), thả tim, chóng mặt, cụng mép màn hình, ngồi, nằm và ngủ.
- **Chế độ chạy đuổi (Free Chase) & Chấm Laser:** cho pet chạy tự do đuổi theo con trỏ mà vẫn giữ mũi tên phần cứng 0 ms — kèm chế độ chấm Laser đỏ để pet quay đầu nhìn chăm chăm vào tia laser.
- **Cá nhân hóa sâu:** chỉnh riêng màu mắt trái/phải (mắt 2 màu), đổi màu viền sticker, đặt thẻ tên pet, và **8 kiểu điểm ngắm click** (Tai mèo, Chấm Laser, Sao, Chân hồng, Chữ thập, Vòng tâm, Chấm tròn, hoặc tự nhập file `.cur`/`.ani`/`.png`/`.webp`/`.gif` và chỉnh điểm bấm trực tiếp).
- **Không cản trở lúc làm việc & an toàn:** tự né khi rê vào ô gõ chữ (`I-beam`) hoặc viền kéo giãn, tự chuyển sang con trỏ phần cứng `HCURSOR` khi đè lên Start Menu / UAC / cửa sổ Admin, tự ẩn trong game/video toàn màn hình, tự báo ngay trong app khi có phiên bản mới, và có tiến trình `--watchdog` tự trả lại con trỏ Windows gốc nếu app bị tắt đột ngột.
- **Nhẹ và nằm gọn dưới khay hệ thống:** đóng cửa sổ Cài đặt sẽ tắt hẳn tiến trình UI (0 MB RAM UI). Bấm `Ctrl + Alt + M` ở bất cứ đâu để bật/tắt nhanh.

## Giao diện & Điểm ngắm

<div align="center">
  <img src="docs/assets/settings-ui.png" alt="Cửa sổ cài đặt Pawsor" width="840">
</div>

<br>

<div align="center">
  <img src="docs/assets/pointers.png" alt="Các kiểu điểm ngắm có sẵn" width="840">
</div>

## Cài đặt & Sử dụng

1. Tải file **`Pawsor.exe`** tại [Releases mới nhất](https://github.com/John1z212/Pawsor/releases/latest).
2. Mở thẳng `Pawsor.exe` để chạy.
3. Chọn pet yêu thích, bấm **Bật con trỏ** (hoặc nhấn `Ctrl + Alt + M`), rồi đóng cửa sổ khi chỉnh xong.

Cài đặt và model tự import được lưu ở `%APPDATA%\vn.pawsor.app`. Chuột phải biểu tượng ở khay hệ thống để mở lại Cài đặt hoặc Thoát.

<details>
<summary><strong>Xem đầy đủ 27 động tác & thao tác kích hoạt</strong></summary>

| Thao tác | Phản ứng |
| :--- | :--- |
| Di chậm / lia nhanh | Đi bộ / nhảy / bơi, chạy nhanh và phanh trượt khi dừng gấp |
| Click trái / phải / giữa / đúp | Đập chân trái, đập chân phải, đập 2 chân, nhảy vồ |
| Spam click liên tục | Phản ứng giận / dọa riêng từng loài (Red Panda đứng `RAWR!`, Thỏ giậm chân `THUMP!`, Capybara `CHILL!`...) |
| Giữ im / Kéo chuột / Kéo file | Rình lắc mông, kéo đồ chơi riêng, tha tờ giấy |
| Lăn chuột / Nút Back-Forward | Cuộn tròn lăn / thả trôi, nhảy vui vẻ |
| Lắc nhẹ / Lắc mạnh / Xoay tròn | Thả tim khoái chí, chóng mặt té, xoay vòng |
| Đẩy mép màn hình / Đổi âm lượng | Cụng đầu, bong bóng tiếng kêu |
| Rê link / Đang tải / Vùng cấm | Đưa tay chỉ, ngồi chờ, lắc đầu |
| Để yên 6s / 13s / 25s / lâu hơn | Ngồi thư giãn, tự chơi đồ chơi, nằm xuống, ngủ khò, vươn vai khi dậy |

</details>

<details>
<summary><strong>Tự thêm model (.png, .webp, .gif, .zip)</strong></summary>

Cách nhanh: kéo thả trực tiếp 1 ảnh `.png`, `.webp` hoặc `.gif` nền trong suốt vào cửa sổ Pawsor.

Gói `.zip` đầy đủ: nén kèm `pack.json`, các tấm sprite và file âm thanh `.wav` (tùy chọn):

```json
{
  "format": 1,
  "id": "pet-cua-ban",
  "name": "Pet Của Bạn",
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

Cần Rust (`x86_64-pc-windows-msvc` hoặc `x86_64-pc-windows-gnu`) trên Windows:

```powershell
cd src-tauri
cargo test -- --test-threads=1
cargo build --release
```

File chạy độc lập xuất ra tại `src-tauri\target\release\pawsor.exe`.

## Giấy phép

[MIT](LICENSE)
