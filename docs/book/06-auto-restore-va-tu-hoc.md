# Chương 6: Auto-Restore Tiếng Anh, Va Chạm & Tự Học Thói Quen

Làm sao để vừa gõ Tiếng Việt mượt mà, vừa gõ Tiếng Anh xen kẽ mà **không phải liếc icon V/E**? Đó là nhiệm vụ của bộ ba `auto_restore.rs`, `collision.rs`, và `habit_learner.rs`.

## 6.1. Chạy tay ví dụ va chạm (Collision)

Có những từ vừa giống Tiếng Anh, vừa vô tình khớp phím Telex:
* Bạn gõ `t-e-s-t` + `Space` → Telex biến tạm thành `tết`, nhưng `auto_restore` nhận ra **`test`** là từ Tiếng Anh phổ biến (trong bảng tần suất `english_frequency.rs`) nên trả lại **`test `**.
* Bạn gõ `d-o-c-s` + `Space` → ở **`Developer Mode`**, `docs` nằm trong danh sách ưu tiên kỹ thuật (`is_dev_tech_collision_word`) nên được giữ nguyên **`docs `**.

## 6.2. Hoàn tác 2 bước bằng `Backspace` & Flip Word (`Ctrl+Shift+Z`)

Nhỡ bạn **thiệt sự** muốn gõ chữ *“tết”* hoặc *“hẻ”* mà bộ gõ lỡ trả về `test` / `her`? Rất đơn giản:
* **Cách 1:** nhấn **`Backspace` 1–2 lần** để thu hồi và tạm khóa auto-restore cho từ đó.
* **Cách 2:** nhấn phím tắt **Flip Word (`Ctrl+Shift+Z`)** để đảo qua lại giữa bản Tiếng Việt và chuỗi phím gốc tức thì.

## 6.3. Tự học thói quen (`habit_learner.rs`)

Khi bạn bật **Habit Learning** trong `vnchkey-settings`, mỗi lần bạn chủ động dùng **Flip Word** hoặc **Backspace sửa lại** cùng một từ lặp đi lặp lại, `vnchKey` sẽ tự ghi nhớ sở thích cá nhân của bạn. Tới ngưỡng đã cấu hình (`habit_promote_threshold`), từ đó sẽ được ưu tiên đúng theo ý bạn mà không cần mở file từ điển sửa tay!
