# Chương 7: Linux / Fcitx5 — Direct vs Preedit, Micro-Diff LCP & `checkDirectHealth`

Trên Linux (X11 & Wayland), thách thức lớn nhứt không phải thuật toán Tiếng Việt mà là **sự không đồng đều giữa các ứng dụng**: Terminal, Electron, Chrome, GTK, Qt, WPS Office... mỗi thằng xử lý xóa/chèn chữ một kiểu!

## 7.1. Direct (Non-preedit) vs Preedit

* **Direct Mode (không gạch chân):** chữ xuất hiện thẳng trong văn bản. Khi đổi dấu, addon gọi `deleteSurroundingText(-n, n)` rồi `commitString(suffix)`. Cảm giác gõ tự nhiên y như UniKey trên Windows.
* **Preedit Mode (có gạch chân):** từ đang gõ được giữ trong vùng nháp riêng của Fcitx5 rồi mới chốt khi nhấn `Space`/`Enter`. Ổn định tuyệt đối ở các app không hỗ trợ `deleteSurroundingText`.
* **WPS Office:** `vnchKey` tự động bật **tooltip nổi (`AuxUp`)** vì WPS ẩn preedit và không hỗ trợ sửa surrounding text.

## 7.2. Tự học ứng dụng lỗi: `checkDirectHealth`

Lấy cảm hứng từ `NexKey`, `vnchKey` v0.7.0 tích hợp **`checkDirectHealth`** ngay trong `fcitx5-addon/src/vnchkey_addon.cpp`:
1. Trước mỗi phím gõ ở Direct Mode, addon so sánh phần text thực tế ngay trước con trỏ (`surroundingText`) với từ đang soạn (`fcitx5_vnchkey_get_current_word`).
2. Nếu lệch (nghĩa là ứng dụng phớt lờ lệnh xóa), addon ghi nhận 1 **mismatch** và reset bộ đệm.
3. Nếu xảy ra **3 lần lệch trong 60 giây**, addon **tự động lưu rule `Preedit` riêng cho ứng dụng đó** vào `app_output_modes_` mà **không ghi đè** cấu hình mặc định toàn cục!

## 7.3. Snapshot chẩn đoán `publishStatus`

Mỗi khi trạng thái thay đổi (hoặc tối đa mỗi 5 giây), addon ghi nhẹ một snapshot JSON ra:
```text
~/.config/fcitx5/conf/vnchkey-status.json
```
Bạn chỉ cần chạy `cat ~/.config/fcitx5/conf/vnchkey-status.json` là thấy ngay `program`, `mode`, `reason`, `surrounding_capability`, `surrounding_valid`, `recent_mismatches`, và `last_learned`.
