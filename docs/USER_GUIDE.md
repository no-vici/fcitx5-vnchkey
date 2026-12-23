# Hướng Dẫn Sử Dụng vnchKey (v0.7.0)

**vnchKey** là bộ gõ tiếng Việt đa nền tảng sử dụng chung một **Rust core** cho **Linux (Fcitx5)**, **macOS**, và **Windows**, tập trung vào tốc độ phản hồi thấp, gõ song ngữ Anh–Việt thông minh và trải nghiệm mượt mà trong **Neovim** / terminal.

---

## 1. Cài đặt nhanh

### Linux (Fcitx5)
* **Arch Linux / AUR:** cài bằng `PKGBUILD` có sẵn trong repo (`makepkg -si`).
* **Ubuntu / Debian:** cài gói `.deb` từ trang GitHub Releases, sau đó khởi động lại Fcitx5 (`fcitx5 -r`) và thêm **vnchKey** trong `fcitx5-configtool`.
* **Build từ mã nguồn:** xem [DEVELOPMENT.md](./DEVELOPMENT.md).

### macOS & Windows
* Tải bản phát hành mới nhất tại [GitHub Releases](https://github.com/no-vici/fcitx5-vnchkey/releases).
* Trên macOS: cấp quyền **Accessibility** trong *System Settings → Privacy & Security → Accessibility*.

---

## 2. Chế độ gõ & Chuyển đổi nhanh

* **Kiểu gõ:** `Auto` (tự nhận diện Telex/VNI), `Telex`, `VNI`.
* **Chế độ xuất chữ (Linux/Fcitx5):**
  * **Direct (Non-preedit):** gõ trực tiếp không gạch chân.
  * **Preedit:** hiển thị gạch chân khi đang bỏ dấu (ổn định nhất với các app không hỗ trợ tốt `deleteSurroundingText`).
  * **Tự động chuyển `Preedit` (`checkDirectHealth`):** nếu một ứng dụng lệch `surroundingText` **3 lần trong 60 giây** ở chế độ `Direct`, vnchKey sẽ tự động lưu rule `Preedit` riêng cho ứng dụng đó mà không ảnh hưởng chế độ mặc định toàn cục.
* **Bảo vệ ô mật khẩu (`isSensitiveContext`):** tự động bỏ qua và thả phím nguyên bản trong các trường `Password` / `Sensitive`.

---

## 3. Cửa sổ cấu hình (`vnchkey-settings`)

Các cấu hình được lưu tại `~/.config/fcitx5/conf/vnchkey.conf` (Linux). Một số mục quan trọng:
* **Tab `Typing`:** chọn kiểu gõ, phím tắt Flip Word, chuyển đổi chữ hoa/thường, và **`Hold-to-English`**.
* **Tab `Macros`:** quản lý bảng gõ tắt (hỗ trợ cả định dạng `k=v`, `k:v`, `k;v` từ UniKey/EVKey).
* **Tab `Inspector`:** bật/tắt Debug Log chi tiết, bật/tắt **Typing Trace in-memory**, và nhấn **Lưu Trace ngay**.

---

## 4. Macro động (Snippet mọi ứng dụng)

vnchKey hỗ trợ các biến động theo giờ hệ thống local và nội dung clipboard:

| Biến | Ý nghĩa | Ví dụ |
| :--- | :--- | :--- |
| `$DATE` / `$ISO_DATE` / `$VN_DATE` | Ngày hiện tại (`DD/MM/YYYY`, `YYYY-MM-DD`, `DD-MM-YYYY`) | `23/12/2026` |
| `$TIME` / `$NOW` / `$DATETIME` | Giờ hiện tại / ngày + giờ | `06:57` |
| `$YEAR` / `$WEEKDAY` | Năm / thứ trong tuần | `2026`, `Thứ Tư` |
| `{date:FORMAT}` | Định dạng ngày/giờ tùy biến (`YYYY`/`MM`/`DD`/`HH`/`mm` hoặc `%Y`/`%m`/`%d`/`%H`/`%M`) | `{date:YYYY-MM-DD}` → `2026-12-23` |
| `$CLIPBOARD` / `{clipboard}` | Chèn nội dung clipboard hiện tại | `ref=Xem thêm: {clipboard}` |
| `{cursor}` hoặc `$|` | **Đặt con trỏ tự động** sau khi bung (hỗ trợ **Linux, macOS, Windows**) | `fn=fn {cursor}() {}` |

**Mẹo:** Kết hợp `{cursor}` với `{clipboard}`:
```text
link=[{cursor}]({clipboard})
```

**Hoàn tác Macro:** nhấn `Backspace` ngay sau khi bung macro để thu hồi về từ viết tắt gốc.

---

## 5. Tối ưu cho Lập trình viên & Neovim

1. **Neovim Integration (`vnchkey.lua`):**
   * Tự động bật/tắt tiếng Việt theo `InsertEnter` / `InsertLeave` và kiểm tra focus khi quay lại Neovim.
2. **`Esc` pass-through mặc định:**
   * Phím `Esc` được thả thẳng cho Neovim thoát Insert Mode; dùng `Shift+Esc` để undo từ đang gõ.
3. **Hold-to-English (`HoldEnglishKey`):**
   * Trong tab **Typing**, chọn `RightAlt`, `RightCtrl`, hoặc `RightShift` (hoặc `Off`).
   * Giữ phím đã chọn để gõ tạm tiếng Anh (tên biến, lệnh CLI), thả tay ra là tự động quay về tiếng Việt.
4. **Smart Code Bypass (`is_smart_code_token`):**
   * Khi bật **Developer Mode**, vnchKey tự động giữ nguyên tiếng Anh cho:
     * Backticks (`` `code` ``), `snake_case`, `__init__`, `camelCase`
     * URL (`http://`, `https://`, `ftp://`, `www.`)
     * Email (`dev@example.com`)
     * Đường dẫn file & cờ CLI (`/etc/hosts`, `./src/main.rs`, `--verbose`)
     * Chuỗi chữ + số (`sha256`, `utf8`, `v2` — có guard `!has_digits` để không ảnh hưởng cách gõ VNI).
