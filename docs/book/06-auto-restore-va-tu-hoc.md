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

## 6.4. Case study thực tế: Vụ `rust` (`rút`) và `char` (`chả`)

Hồi trước trong `vnchKey`, có một bug ngoài đời rất thú vị mà người dùng phát hiện ra ngay khi gõ câu Tiếng Việt bình thường: **gõ `rust` lại bị tự động đổi thành `rust` thay vì `rút`!**

Khi mở bảng tần suất `crates/vnchkey-core/src/english_frequency.rs` ra kiểm tra, con số nói lên tất cả:

| Từ | Điểm Tiếng Anh (`EN`) | Điểm Tiếng Việt (`VN`) | Từ Tiếng Việt tương ứng |
| :--- | :-: | :-: | :--- |
| **`rust`** | `89` | **`152`** | **`rút`** |
| **`char`** | `76` | **`156`** | **`chả`** |

**Nguyên nhân gốc rễ:** trước đây cả `"rust"` lẫn `"char"` đều bị xếp cứng vào danh sách `is_dev_tech_collision_word` (ưu tiên Tiếng Anh tuyệt đối khi bật `Developer Mode`), nên dù điểm Tiếng Việt cao gần gấp đôi Tiếng Anh, chúng vẫn bị Auto-Restore trả về Tiếng Anh.

**Cách `vnchKey` sửa dứt điểm (v0.7.0):**
1. Gỡ `"rust"` và `"char"` khỏi danh sách ép Tiếng Anh trong `crates/vnchkey-core/src/engine/dev_code.rs`.
2. Dời cả hai vào bảng **Tier-1 Vietnamese-preferred** trong `crates/vnchkey-core/src/collision.rs`:
   * Gõ trong câu Tiếng Việt bình thường (`rút tiền`, `chả cá`) → mặc định ra **`rút`** và **`chả`**.
   * Chỉ chuyển về Tiếng Anh **`rust`** / **`char`** khi đi ngay sau ngữ cảnh Tiếng Anh hoặc bigram kỹ thuật (`in rust`, `cargo rust`, `learn rust`, `programming rust`, `const char`, `utf8 char`...).
3. Khóa hành vi bằng unit test `test_auto_restore_two_step_backspace_undo_and_suppress` (kiểm chứng `94 passed; 0 failed`).

**Bài học rút ra:** khi một từ bị đụng giữa Tiếng Anh và Tiếng Việt, **đừng ép cứng một chiều** — hãy dựa vào **điểm tần suất (`EN` vs `VN`)** kết hợp **ngữ cảnh từ đứng trước (bigram Tier-1 / Tier-2)** để vừa tự nhiên cho người gõ Tiếng Việt, vừa thông minh khi lập trình!
