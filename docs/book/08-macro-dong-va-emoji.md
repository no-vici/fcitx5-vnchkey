# Chương 8: Macro Động, Hoàn Tác 2 Bước & Emoji Tức Thì

Macro giúp biến bộ gõ thành một **công cụ snippet toàn hệ thống** — dùng được trong mọi ứng dụng từ Slack, trình duyệt, Word tới Terminal và Neovim.

## 8.1. Các biến động tích hợp sẵn

| Biến | Tác dụng | Ví dụ |
| :--- | :--- | :--- |
| `$DATE` / `$ISO_DATE` / `$VN_DATE` | Ngày hiện tại theo giờ local | `23/12/2026`, `2026-12-23` |
| `$TIME` / `$NOW` / `$DATETIME` | Giờ hiện tại / ngày + giờ | `11:59` |
| `$YEAR` / `$WEEKDAY` | Năm / thứ trong tuần | `2026`, `Thứ Tư` |
| `{date:FORMAT}` | Định dạng tùy ý (`YYYY`/`MM`/`DD`/`HH`/`mm` hoặc `%Y`/`%m`/`%d`/`%H`/`%M`) | `{date:YYYY-MM-DD}` |
| `$CLIPBOARD` / `{clipboard}` | Nội dung clipboard hiện tại | `ref=Xem: {clipboard}` |
| **`{cursor}` / `$|`** | **Đặt con trỏ tự động** sau khi bung (Linux, macOS, Windows!) | `fn=fn {cursor}() {}` |

**Ví dụ "bá cháy" kết hợp cả `{cursor}` lẫn `{clipboard}`:**
```text
link=[{cursor}]({clipboard})
```
Chỉ cần copy một URL, gõ `link` + `Space` → nó bung thành `[](https://...)` và con trỏ **tự nhảy vô giữa `[]`** để bạn gõ mô tả liền tay!

## 8.2. Hoàn tác 2 bước & Hút dấu câu thông minh

* **2-Step Macro Undo:** gõ `vn` + `Space` → `Việt Nam `. Bấm `Backspace` lần 1 xóa dấu cách, lần 2 thu hồi nguyên cụm `Việt Nam` về lại `vn`.
* **Smart Punctuation Snapping:** sau khi bung `vn` + `Space` → `Việt Nam `, gõ ngay `,` / `.` / `!` / `?` → tự nuốt dấu cách thừa để thành **`Việt Nam,`**.

## 8.3. Chèn Symbol / Emoji tức thì (`:` shortcode)

Gõ `:sm` hoặc `:heart` để mở danh sách gợi ý ngay tại con trỏ. Chọn bằng phím **`1..5`** (hoặc `Ctrl+1..5`), hoặc nhấn **`Space`** để **atomic commit** (`symbol + ' '` trong đúng 1 lần `commitString` duy nhất, không bao giờ bị đảo chữ).
