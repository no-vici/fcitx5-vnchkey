# Chương 10: Đa Nền Tảng (macOS, Windows) & Chẩn Đoán Lỗi (`Typing Trace`)

Nhờ kiến trúc **1 Rust core**, trải nghiệm `vnchKey` đồng nhất trên cả 3 hệ điều hành lớn — chỉ khác tầng "vỏ" giao tiếp với OS.

## 10.1. macOS (`CGEventTap` & `AXTextInjector`)

* Bắt phím hệ thống qua `CGEventTap` trong `macos/Sources/KeyTapManager.swift`.
* Với **Spotlight** và `com.apple.campo`, dùng riêng **`AXTextInjector`** (Accessibility API kèm cache `lastWrittenText`) để tránh race condition.
* Hỗ trợ đầy đủ **`{cursor}` / `$|`**: sau khi chèn chuỗi sạch bằng `postUnicodeString`, `KeyTapManager.swift` tự gởi phím mũi tên trái (`keyCode: 123`) đúng số ký tự phía sau marker.

## 10.2. Windows (`SendInput` 2 giai đoạn)

* Trong `windows/src/main.rs`, `emit_output` tách thành 3 giai đoạn rõ ràng:
  1. **Stage 1:** gởi `VK_BACK` (kèm xử lý Omnibox autocomplete của Chrome/Edge/Brave).
  2. **Stage 2:** gởi UTF-16 (`KEYEVENTF_UNICODE`).
  3. **Stage 3:** nếu có marker `{cursor}` / `$|`, gởi `VK_LEFT` (`0x25`) đưa con trỏ về đúng vị trí.

## 10.3. Chẩn đoán lỗi không tốn tài nguyên: `Typing Trace`

Khi gặp lỗi mất chữ hoặc lặp chữ trên một ứng dụng mới trên Linux:
1. Mở **`vnchkey-settings`** → tab **Inspector**.
2. Bật **“Typing Trace in-memory (200 phím gần nhất, tự che ô mật khẩu)”**.
   * Mọi phím trong trường `Password` / `Sensitive` được tự động che thành `key=hidden`.
3. Tái hiện lỗi rồi nhấn **“Lưu Trace ngay”** → file log được xuất ra `~/.config/fcitx5/vnchkey-traces/trace-<timestamp>.log` (qua one-shot trigger `vnchkey-save-trace.trigger`, không cần mở thêm socket IPC!).

---

## LỜI KẾT

Chúc mừng bạn đã đi hết **10 chương** của *Cẩm Nang Toàn Tập vnchKey*! Dù bạn chỉ là người dùng hằng ngày muốn gõ Tiếng Việt sướng tay trên Neovim, hay một dev tò mò muốn tự tay mở rộng Rust core / Fcitx5 addon, tụi mình hy vọng cuốn sách này là một người bạn đồng hành rõ ràng, dễ hiểu và thực dụng.

**Hẹn gặp lại bạn ở những phiên bản tiếp theo của `vnchKey` & `VnCharKey`!**
