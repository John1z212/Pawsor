# Quy Luật Bắt Buộc Khi Tạo & Nâng Cấp Model Cho Pawsor

Tài liệu này tổng hợp toàn bộ bài học kỹ thuật và thẩm mỹ đã rút ra trong quá trình phát triển Pawsor. **Mọi model built-in mới, bản nâng cấp animation/physics, hoặc bản tái cấu trúc pack bên ngoài PHẢI tuân thủ đủ 7 nhóm quy luật dưới đây trước khi báo xong hoặc phát hành.**

---

## 1. Tuyệt Đối Không Dùng Chung Khuôn ("Zero Reskin Rule")

- **Hình khối 3D (SDF) riêng theo loài**:
  - Thiết kế tỉ lệ đầu, mõm, má, tai, cổ, thân, chân và đuôi đúng đặc trưng sinh học/chibi của loài đó.
  - Tránh tạo mõm quá nhọn giống chuột; mọi đường nối đầu–thân–chân–đuôi phải tròn trịa, mượt mà, có khối rõ ràng.
- **Bộ 27 clip hoạt ảnh riêng (`eval_<species>_clip` trong `src-tauri/src/rig.rs`)**:
  - Không bê nguyên hoạt ảnh của mèo sang loài khác.
  - Đưa tập tính đặc trưng của từng loài vào bộ động tác (ví dụ: chồn nhảy *Weasel War Dance* & rướn người *periscope*; hồ ly xòe 9 đuôi & biến hình thổi sáo; cá đuối lượn sóng + mèo rơi từ trên xuống đầu; capybara chill đội quýt & ngâm bồn Onsen; corgi lắc mông bánh mì & lướt ván trượt; thỏ giậm chân *thump* & trực thăng tai; gấu mèo đỏ đứng T-pose dọa & cuộn bóng sọc; axolotl bơi chữ S & ngủ trong bong bóng).
- **Bảo toàn đặc trưng khi tái cấu trúc pack của người dùng/bạn bè**:
  - Đọc kỹ toàn bộ thư mục/asset gốc trước khi sửa.
  - **Không bao giờ tự ý xóa** chi tiết đặc trưng của tác giả (như hóa người, số lượng đuôi, pet đi kèm rơi từ trên xuống); chỉ nâng cấp cho mượt, rõ, tự nhiên và hợp lý hơn.
  - **Không bao giờ** thêm pack riêng tư của bạn bè vào `BUILTINS`, commit git, hoặc đính kèm GitHub Release nếu người dùng không yêu cầu.

---

## 2. Vật Lý Mềm Mại, Dẻo Dai & Đa Khớp Riêng Cho Từng Loài (`rig_gl.rs`)

- **Không dùng chung thông số lò xo cho các loài khác nhau**:
  - Mỗi loài phải có hồ sơ vật lý riêng: độ uốn xương sống (`max_pelv`), độ nảy mô mềm (`jiggle_pos[3]`, `uKOff[9]`), độ gật quán tính đầu (`head_bob_pos[2]`), và chuỗi khớp nối phụ (`tail_chain_pos[6]`).
- **Thân dài phải uốn cong theo quán tính khi cua gấp**:
  - Chồn, hồ ly, axolotl... không được cứng đơ thẳng băng khi đổi hướng đột ngột.
- **Đuôi dài / nhiều đuôi phải suôn mượt tự nhiên**:
  - Tuyệt đối không cứng như sừng, không gập khúc gãy góc, và nhiều đuôi (như Cửu Vĩ) phải tách rõ từng đuôi uốn lượn mềm mại chứ không dính chụm như nan quạt.
  - Chuỗi đa đốt phải truyền trễ sóng từ gốc đến ngọn sao cho đầu đuôi vẩy linh hoạt hơn gốc đuôi (phải có unit test kiểm chứng).
- **Phụ kiện & bộ phận thứ cấp có vật lý độc lập**:
  - Khăn len, quả quýt trên đầu, tai dài 2 đốt, 6 nhánh mang, mông tim... phải phản hồi theo cả gia tốc di chuyển (`last_speed`) lẫn vận tốc quay (`d_yaw`).
- **Luôn có `reset_springs()`** sạch khi đổi model hoặc gọi `snap_yaw()`.

---

## 3. Quy Luật Bắt Buộc Cho Hoạt Ảnh Cuộn Chuột (`"roll"`)

- **Khác biệt & có xoay 360° rõ rệt**:
  - Mỗi loài phải có tuyệt chiêu cuộn chuột riêng, dễ nhận diện và phản hồi ngay theo chiều lăn lên/xuống (tránh chỉ lắc nhẹ tại chỗ không có cảm giác xoay/cuộn).
  - Không đổi trục xoay làm mất dáng đặc trưng của loài (ví dụ: Gấu Mèo Đỏ phải cuộn tròn quả bóng sọc lộn tới/lùi theo `rx = a`, không đổi sang xoay ngang `rz`).
- **Tuyệt đối không nhét pha nhún lấy đà hay tiếp đất vào trong clip `looped: true`**:
  - Nếu đặt nhún/hạ cánh vào trong vòng lặp, khi người dùng lăn chuột liên tục model sẽ nhảy lên xuống giật cục lặp đi lặp lại.
  - Để `PoseBlender` tự xử lý chuyển tiếp vào/ra mượt mà.
- **Không giật, không đảo vòng 350° khi lăn liên tục hoặc đổi chiều**:
  - Trong `cat.rs`, luôn tích phân pha liên tục theo chiều cuộn: `phase_ms = (phase_ms + dir * dt * 1000.0).rem_euclid(ms)` — **cấm** dùng `1.0 - t` khi đổi chiều vì gây nhảy góc 180°.
  - Trong `rig.rs`, `mix()` và `PoseBlender::step_for` luôn nội suy góc `rx`, `ry`, `rz` theo **cung ngắn nhất (`lerp_ang` / `wrap_ang`)**.
  - Chu kỳ `roll` giữ tốc độ vừa mắt (~`560 ms`) để người dùng nhìn rõ chuyển động xoay.
- **Bắt buộc pass test hồi quy `roll` cho mọi model**:
  - Khớp biên `t = 0` và `t = 1` lệch `< 0.02`.
  - Độ nhấp nhô dọc `max(lift) - min(lift) < 0.18`.
  - Mọi model xoay 360° phải có bước góc mỗi 10% `>= 0.40 rad` (không khựng giữa vòng).
  - Bắt đầu cuộn ngược (`t = 0.97`) và thoát cuộn (`270° -> 0°`) phải đi cung ngắn nhất.

---

## 4. Khử Răng Cưa, Độ Phân Giải Cao & Chống Cắt Cụt Biên (`±90°`)

- **Mịn viền trên màn hình DPI cao (150%–200%+)**:
  - Giữ khử răng cưa SDF/viền mượt cho cả model built-in lẫn custom pack; không để viền đen lộ răng cưa.
- **Không bao giờ cắt cụt đuôi/mõm/cánh khi quay ngang `±90°`**:
  - Toàn bộ tọa độ hình học ở mọi góc `yaw` (đặc biệt `±π/2`) phải nằm gọn trong khung `HALF` và bounding sphere của shader.
  - Luôn giữ và chạy test tự động kiểm tra chạm biên `±90°` trong `gpu_shaders_compile_and_render_all_11_skins`.

---

## 5. Quy Luật Vẽ FX 2D & Đạo Cụ (`Painter` trong `rig_gl.rs`)

- **Luôn dùng `p.draw_behind(|u| ...)` cho đạo cụ nhiều lớp phía sau pet**:
  - **Cấm** bật `p.behind = true` rồi vẽ trực tiếp nhiều lớp lên `p.px` vì lớp viền trắng/đen đầu tiên sẽ lấp đầy `alpha = 255` và chặn toàn bộ lớp màu bên trong, làm đạo cụ biến thành mảng trắng/đen đặc.
- **Đạo cụ & FX phải nhìn thấy rõ ở mọi model (đặc biệt `"file"`, `"drag"`, `"dizzy"`, `"rage"`, `"loading"`, `"hand"`, `"hold"`)**:
  - Tính độ sâu `z_prop` linh hoạt theo `pose.h[2]`, thêm viền halo trắng nổi bật và tạo tư thế tha/ngậm riêng cho từng loài để đạo cụ không bao giờ chìm sau đầu/thân.
  - **Không dùng chung hiệu ứng `"play"` với `"drag"`** (chơi đùa phải tách biệt hoàn toàn với kéo thả file).
  - Các trạng thái cảm xúc như `"dizzy"` (chóng mặt) phải có hiệu ứng trực quan xung quanh người (sao/xoáy/mồ hôi...), không để model đứng trơ.
  - Bắt buộc pass **ma trận kiểm tra hiển thị FX** (`diff >= 20 px` trên toàn bộ model built-in × toàn bộ FX).

---

## 6. Đồng Bộ Model Tự Nhập (Custom Pack) & Giao Diện

- Model do người dùng tự tạo/nhập vào (`.zip`, `.png`, `.gif`, `.webp`, hoặc có `gpu_skin`) phải chạy mượt qua cùng hệ thống xem trước, điểm ngắm con trỏ, và tương tác như model mặc định.
- Tên model dài phải được rút gọn sạch (`fit_label` + `…`) kèm tooltip xem đủ tên, không tràn khung thẻ.
- Dùng thuật ngữ thống nhất là **pet / thú cưng** thay vì gọi cứng "mèo" ở giao diện cài đặt và tài liệu.

---

## 7. Quy Trình Kiểm Chứng Bắt Buộc Trước Khi Báo Xong (Zero-Shortcut Live QA)

Không bao giờ giao bản sửa chưa tự chạy thử thật để người dùng phải tự đi tìm lỗi ngách, và **tuyệt đối không chỉ soi ảnh tĩnh `snap_yaw`**:

1. **Test tự động đầy đủ (bao gồm mô phỏng chuyển động thực)**:
   - Chạy `cargo test -- --test-threads=1` — phải pass 100% (vật lý từng loài, `roll` liên tục, `±90°` không cắt biên, ma trận hiển thị FX, updater).
   - Bắt buộc có bước kiểm tra **chuyển động sống có lò xo thật** (`dt = 16ms`, `set_motion(spd, omega)` cho vẩy chuột gắt, quặt chữ U 180°, phanh gấp, chạy ngang, xoay đuôi, ngủ, kéo thả) kèm kiểm tra **liên thông hình khối (`connected components == 1`)** để đảm bảo đuôi/tai/chi không bao giờ bị kéo dãn đứt rời khi lia chuột mạnh.
2. **Clippy sạch tuyệt đối**: chạy `cargo clippy --all-targets -- -D warnings` — 0 warning.
3. **Soi ảnh render độ phân giải cao (`PAWSOR_DUMP_DIR`)**:
   - Xuất và mở ảnh HD (`>= 288×288/ô`) kiểm tra đa góc nhìn + 8 pha chuyển động thật + 4 pha `roll` + `"file"` cho model vừa sửa/thêm.
   - Kiểm tra cụ thể: viền có mịn không, đuôi có bị cụt/đứt/gập không, đạo cụ có che sai lớp hay lộ đáy không.
4. **BẮT BUỘC mở `Pawsor.exe` thật & tự test rê chuột toàn bộ chức năng trên máy**:
   - Build `cargo build --release`, dừng `Pawsor.exe` cũ, phục hồi con trỏ Windows (`SPI_SETCURSORS`), ghi đè `D:\Pawsor\Pawsor.exe`, và khởi chạy thật trên desktop.
   - **Tự thực hiện test chuột thật trực tiếp trên model vừa làm**: đứng yên, lia nhanh trái/phải, quặt chữ U đột ngột, lăn chuột lên/xuống (`roll`), click/giữ/kéo và các tương tác chính (trả con trỏ về vị trí cũ sau khi test).
   - Chụp ảnh trực tiếp cửa sổ lớp phủ `PawsorPet` đang chạy thật (dùng `SetProcessDpiAwarenessContext(-4)` + `BitBlt` với `CAPTUREBLT`), mở ảnh lên soi kỹ bằng mắt để tự phát hiện và sửa triệt để mọi điểm bất hợp lý / mất tự nhiên trước khi bàn giao cho người dùng.
5. **Chính sách phát hành GitHub**:
   - Chỉ commit/push/tạo Release khi người dùng xác nhận.
   - Luôn tăng số phiên bản đồng bộ ở `src-tauri/Cargo.toml` và `src-tauri/app.manifest`, và không bao giờ đưa pack riêng tư vào git hay Release.
