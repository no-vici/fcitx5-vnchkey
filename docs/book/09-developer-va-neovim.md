# Chương 9: Tối Ưu Cho Developer & Neovim

`vnchKey` được thiết kế với một mục tiêu rõ ràng: trở thành **bộ gõ Tiếng Việt sướng tay nhứt cho Neovim trên Linux và macOS**.

## 9.1. Tích hợp Neovim (`vnchkey.lua`) & `Esc` pass-through

* **Module `data/neovim/lua/vnchkey.lua`** tự động giao tiếp qua socket IPC (`vim.uv.new_pipe()`):
  * Tự chuyển chế độ khi vào/thoát Insert Mode (`InsertEnter` / `InsertLeave`).
  * Tự kiểm tra lại trạng thái khi bạn alt-tab quay lại cửa sổ Neovim.
* **`Esc` pass-through mặc định:** phím `Esc` luôn được thả thẳng cho Neovim thoát Insert Mode tức thì. Khi muốn undo từ đang gõ về raw strokes, dùng **`Shift+Esc`**.

## 9.2. Hold-to-English (`HoldEnglishKey`)

Trong tab **Typing** của `vnchkey-settings`, chọn phím modifier giữ tạm: **`Off` / `RightAlt` / `RightCtrl` / `RightShift`**.
* Đang gõ Tiếng Việt bình thường, muốn gõ nhanh một tên biến hay cờ CLI (`--verbose`, `useEffect`) → **giữ phím đó**, gõ xong **thả tay ra** là tự về lại Tiếng Việt mà không cần liếc icon V/E!

## 9.3. Smart Code Bypass (`is_smart_code_token`)

Khi bật **Developer Mode**, `vnchKey` tự động giữ nguyên Tiếng Anh cho:
* Backticks (`` `code` ``), `snake_case`, `__init__`, `camelCase`.
* URL (`http://`, `https://`, `ftp://`, `www.`), Email (`dev@example.com`).
* Đường dẫn file & cờ CLI (`/etc/hosts`, `./src/main.rs`, `--verbose`).
* Chuỗi chữ + số (`sha256`, `utf8`, `v2` — có kèm guard `!has_digits` để không phá cách bỏ dấu VNI).

## 9.4. Đổi kiểu chữ nhanh (`Case Converter`)

Bấm **`Ctrl+Shift+U`** để xoay vòng nhanh `chữ thường` → `CHỮ HOA` → `Viết Hoa Đầu Từ` cho từ đang gõ hoặc đoạn văn bản đang bôi đen.
