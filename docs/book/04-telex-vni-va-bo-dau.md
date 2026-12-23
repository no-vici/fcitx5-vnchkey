# Chương 4: Bộ Máy Telex, VNI & Gõ Dấu Trung Gian Tự Do

Một bộ gõ sướng tay là bộ gõ **không bắt bạn gõ theo đúng thứ tự máy móc**. Dù bạn gõ `tiengs`, `tiesng`, hay `tieesng` — kết quả đều phải ra **`tiếng`**.

## 4.1. So sánh nhanh Telex và VNI

| Tác dụng | Telex | VNI | Ví dụ |
| :--- | :-: | :-: | :--- |
| Mũ (`â`, `ê`, `ô`) | `aa`, `ee`, `oo` | `6` | `tên`: `teen` / `te6n` |
| Trăng (`ă`) | `aw` | `8` | `ăn`: `awn` / `a8n` |
| Râu/Móc (`ơ`, `ư`) | `ow`, `uw` / `w` | `7` | `được`: `dduowcj` / `d9uo75c` |
| Chữ `đ` | `dd` | `9` | `đi`: `ddi` / `d9i` |
| Sắc / Huyền / Hỏi / Ngã / Nặng | `s`/`f`/`r`/`x`/`j` | `1`/`2`/`3`/`4`/`5` | `á`, `à`, `ả`, `ã`, `ạ` |
| Bỏ dấu thanh | `z` | `0` | `á` → `a` |

Ở chế độ **`Auto`** của `vnchKey`, bạn thậm chí có thể gõ xen kẽ cả Telex lẫn VNI mà không cần chuyển đổi thủ công!

## 4.2. Gõ dấu trung gian tự do & Bảo vệ chuỗi dở dang

Trong ngữ âm học, các nguyên âm đôi khép có âm cuối như `uo`, `ie`, `ye` phải có mũ/móc (`ươ`, `uô`, `iê`, `yê`) thì mới mang dấu thanh hợp lệ. Nhưng ngoài đời, rất nhiều người quen tay **gõ dấu thanh trước rồi mới gõ râu/mũ sau**:

* `duong` → `duong2` (tạm giữ để chờ bạn gõ `7`) → `duong27` → **`dường`**.
* `Huyen` → `Huyèn` → `Huyen` + `e` → **`Huyền`**.

**Mẹo né bug cực hay của `vnchKey`:** Nếu bạn nhấn **`Space`** ngay khi từ vẫn đang ở trạng thái dở dang (`duong2`, `tuongf`, `nuoc1`), engine hiểu là bạn đang gõ **mã số / tên biến** chứ không phải Tiếng Việt, nên nó **tự hoàn nguyên về chữ gốc** (`duong2 `, `tuongf `).

## 4.3. Đặt dấu kiểu Mới (Modern) vs Cổ Điển (Classic)

* **Kiểu Mới (`modern = true`):** đặt dấu trên **nguyên âm chính**: `hoà`, `thuỷ`, `khoẻ`.
* **Kiểu Cổ Điển (`modern = false`):** đặt dấu trên âm đệm ở tổ hợp mở `oa`, `oe`, `uy`: `hòa`, `thủy`, `khỏe`.
* **Ngoại lệ chung cho cả hai kiểu:** khi âm chính là nguyên âm có dấu phụ (`ê`, `ơ`, `â`, `ă`, `ô`) như `thuế`, `huế`, `quyết`, dấu **luôn nằm trên hạt nhân mang dấu phụ** (tuyệt đối không rớt sang âm đệm thành `thúê`).
