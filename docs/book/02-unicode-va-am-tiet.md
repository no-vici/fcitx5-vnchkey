# Chương 2: Mã Unicode & Khuôn "Bánh Mì Kẹp 5 Lớp" Của Tiếng Việt

Trước khi viết bất kỳ dòng code bỏ dấu nào, mình phải hiểu hai thứ nền tảng: **máy tính lưu chữ Tiếng Việt bằng con số nào** (Unicode), và **một tiếng Tiếng Việt được phép xếp như thế nào**.

## 2.1. Unicode NFC vs NFD — Cùng một chữ `ế` nhưng khác số byte!

Với máy tính, chữ `a` là con số `U+0061`. Nhưng chữ **`ế`** thì có **2 cách lưu khác nhau**:

* **Unicode NFC (Dựng sẵn — chuẩn mặc định của `vnchKey`):** lưu **`ế`** thành **1 con số duy nhất**: `U+1EBF`. Nhấn `Backspace` 1 lần là mất cả chữ `ế`.
* **Unicode NFD (Tổ hợp):** tách **`ế`** thành **3 mảnh rời**: `e` (`U+0065`) + mũ `ˆ` (`U+0302`) + sắc `´` (`U+0301`). Rất nhiều app Linux/Windows/Web bị lỗi hiển thị hoặc lệch số lần xóa khi gặp NFD.

Vì vậy **`vnchKey` luôn xuất chuẩn Unicode NFC** để tương thích 100% với mọi ứng dụng hiện đại.

## 2.2. Khuôn "bánh mì kẹp 5 lớp"

Hãy tưởng tượng mỗi âm tiết (một tiếng) Tiếng Việt giống một ổ bánh mì kẹp tối đa **5 lớp** từ trái sang phải:

```text
[ 1. Âm đầu ] + [ 2. Âm đệm ] + [ 3. Âm chính ] + [ 4. Âm cuối ] + [ 5. Thanh điệu ]
   (tùy chọn)     (tùy chọn)      (BẮT BUỘC!)       (tùy chọn)        (BẮT BUỘC*)
```
*(*Thanh ngang là không vẽ dấu, vẫn tính là 1 trong 6 thanh điệu.)*

| Chữ | Âm đầu | Âm đệm | Âm chính | Âm cuối | Thanh điệu |
| :--- | :-: | :-: | :-: | :-: | :--- |
| **`ba`** | `b` | — | `a` | — | Ngang |
| **`toán`** | `t` | `o` | **`a`** | `n` | Sắc trên `a` |
| **`được`** | `đ` | — | **`ươ`** | `c` | Nặng dưới `ơ` |
| **`người`** | `ng` | — | **`ươ`** | `i` | Huyền trên `ơ` |
| **`khuỷu`** | `kh` | `u` | **`y`** | `u` | Hỏi trên `y` |

## 2.3. Ba luật chánh tả giúp bắt gọn từ Tiếng Anh

1. **Cặp `c` / `k`:** `c` không bao giờ đứng trước `e`, `ê`, `i`, `y` → thấy `center`, `city` là biết ngay Tiếng Anh.
2. **Cặp `g` / `gh` và `ng` / `ngh`:** `g` và `ng` không bao giờ đứng trước `e`, `ê`, `i` → thấy `get`, `engine` là loại ngay.
3. **Đuôi tắc `-c`, `-ch`, `-p`, `-t`:** chỉ mang **thanh Sắc** hoặc **thanh Nặng** (`bác`, `bạc`). Không bao giờ có `bàc` hay `thỉch`.

*(Muốn tra cứu toàn bộ bảng phụ âm đầu/cuối, ma trận nguyên âm đôi/ba và mã Unicode NFC? Mở phụ lục **`docs/VIETNAMESE_TABLES.md`**.)*
