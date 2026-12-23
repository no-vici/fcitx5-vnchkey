# Chương 1: Hành Trình Của Một Phím Gõ

Mỗi lần ngón tay bạn gõ một phím trên bàn phím, tín hiệu đi qua một hành trình ngắn đến mức mắt thường không thể cảm nhận nổi (chỉ vài phần nghìn giây). Hiểu rõ hành trình này là bạn đã nắm được **50% bí mật** của mọi bộ gõ!

## 1.1. Bốn trạm dừng chân từ bàn phím tới màn hình

Hãy tưởng tượng bạn đang gõ chữ **`t`**, **`i`**, **`e`**, **`e`**, **`s`**, **`n`**, **`g`** trong một cửa sổ trình duyệt hay terminal:

```text
[ Bàn phím ] ──► [ Hệ điều hành / Fcitx5 ] ──► [ vnchKey Core (Rust) ] ──► [ Ứng dụng ]
```

1. **Bàn phím vật lý** chỉ biết một chuyện duy nhất: *"Phím số X vừa được nhấn xuống!"*. Nó không hề biết chữ `ê` hay dấu sắc là gì.
2. **Hệ điều hành / Framework bộ gõ** (trên Linux là **Fcitx5**, trên macOS là **CGEventTap**, trên Windows là **Low-Level Keyboard Hook**) chặn phím đó lại và hỏi bộ gõ: *"Ê, phím này bạn muốn tự xử lý hay thả thẳng cho ứng dụng?"*.
3. **Lõi `vnchKey` (`crates/vnchkey-core`)** nhận phím, ghép vào từ đang soạn trong bộ nhớ đệm, kiểm tra luật Tiếng Việt/Tiếng Anh, rồi trả lời gọn lỏn:
   * *“Không cần làm gì, thả phím đi!”*
   * Hoặc *“Xóa `N` ký tự cũ trước con trỏ, rồi chèn chuỗi mới `M` vô!”*.
4. **Ứng dụng** (VS Code, Neovim, Chrome, LibreOffice...) nhận lệnh xóa/chèn đó và vẽ chữ mới lên màn hình.

## 1.2. Chạy tay một ví dụ thật: Gõ chữ `việt`

| Phím bấm | Bộ đệm trong `vnchKey` | Xóa cũ | Chèn mới | Trên màn hình |
| :-: | :--- | :-: | :--- | :--- |
| `v` | `v` | 0 | *(thả phím)* | `v` |
| `i` | `vi` | 0 | *(thả phím)* | `vi` |
| `e` | `vie` | 0 | *(thả phím)* | `vie` |
| `e` | `viê` | 1 | `ê` | `viê` |
| `j` | `việ` | 1 | `ệ` | `việ` |
| `t` | `việt` | 0 | *(thả phím)* | `việt` |

Để ý nhé: khi gõ phím `e` lần thứ hai, thay vì xóa cả 3 chữ `vie` rồi gõ lại `viê`, `vnchKey` chỉ xóa đúng **1 ký tự** (`e`) rồi chèn **`ê`**. Đó chính là mẹo **Micro-Diff** giúp chữ không bị nhấp nháy!

## 1.3. Mẹo né bug cho người mới

* **Đừng nhầm giữa "phím" và "ký tự":** phím `Shift` + `a` là 2 phím nhấn cùng lúc nhưng tạo ra 1 ký tự `A`.
* **Luôn nhớ ô mật khẩu:** khi người dùng đang gõ vào ô password/PIN, bộ gõ **tuyệt đối không được** đụng vào phím — trong `vnchKey`, hàm `isSensitiveContext(ic)` sẽ thả thẳng phím nguyên bản ngay lập tức.
