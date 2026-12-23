# Xử Lý Lỗi Thường Gặp (Troubleshooting)

Tài liệu này giúp chẩn đoán nhanh các lỗi thực tế khi sử dụng **vnchKey** trên Linux (Fcitx5/Wayland/X11), macOS và Windows.

---

## 1. Ứng dụng tự động chuyển sang `Preedit` (hoặc gõ bị lệch/lặp chữ)

Trên Linux/Fcitx5, vnchKey tích hợp sẵn **`checkDirectHealth`**: nếu một ứng dụng không phản hồi đúng với `deleteSurroundingText` (lệch `surroundingText` **3 lần trong 60 giây**), addon sẽ tự động chuyển riêng ứng dụng đó sang chế độ `Preedit`.

Để kiểm tra xem ứng dụng nào đang dùng chế độ gì và lý do:
```bash
cat ~/.config/fcitx5/conf/vnchkey-status.json
```
Ví dụ nội dung:
```json
{
  "program": "code",
  "mode": "Preedit",
  "reason": "auto-learned: 3 surroundingText mismatches in 60s",
  "surrounding_capability": true,
  "surrounding_valid": true,
  "recent_mismatches": 0,
  "last_learned": "code",
  "last_learned_at": 1766420000,
  "updated": 1766420010
}
```
* File này được cập nhật nhẹ **khi có thay đổi hoặc tối đa mỗi 5 giây**.
* Để đổi lại thủ công cho 1 ứng dụng, chỉnh trong menu Fcitx5 tray hoặc xóa rule tương ứng trong `~/.config/fcitx5/conf/`.

---

## 2. Chế độ `Direct` trên trình duyệt / Electron / WPS Office

* Một số ứng dụng (Chrome, Electron, Discord, Slack, Notion) có thể xử lý bất đồng bộ với `deleteSurroundingText` tùy phiên bản Wayland/X11. Nếu thấy mất chữ khi gõ nhanh, hãy chuyển riêng app đó sang **`Preedit`**.
* Với **WPS Office**, vnchKey đã tự động bật tooltip (`AuxUp`) khi app ẩn preedit.

---

## 3. Ghi và xuất `Typing Trace`

Khi cần gởi báo lỗi mất chữ / lặp chữ mà không muốn bật debug log nặng ra đĩa liên tục:
1. Mở **`vnchkey-settings`** → tab **Inspector**.
2. Tích chọn **“Typing Trace in-memory (200 phím gần nhất, tự che ô mật khẩu)”**.
   * Mọi phím gõ trong trường mật khẩu / nhạy cảm (`Password` / `Sensitive`) được tự động che thành `key=hidden`.
3. Ngay sau khi tái hiện được lỗi, bấm nút **“Lưu Trace ngay”**.
   * App tạo trigger `~/.config/fcitx5/conf/vnchkey-save-trace.trigger`.
   * Ở lần gõ phím hoặc reload cấu hình kế tiếp, addon sẽ xuất trace ra:
     ```text
     ~/.config/fcitx5/vnchkey-traces/trace-<timestamp>.log
     ```

---

## 4. Lỗi môi trường Wayland / X11 cơ bản

* Kiểm tra Fcitx5 đang chạy và nạp đúng addon:
  ```bash
  fcitx5 -r
  fcitx5 --verbose=*:4
  ```
* Kiểm tra liên kết thư viện:
  ```bash
  ldd /usr/lib/fcitx5/fcitx5-vnchkey-addon.so
  ```
* Đảm bảo các biến môi trường IM được đặt đúng cho phiên làm việc (`XMODIFIERS=@im=fcitx`, `GTK_IM_MODULE=fcitx`, `QT_IM_MODULE=fcitx` tùy desktop environment / Wayland compositor).
