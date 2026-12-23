# Chương 5: Cổng Gác Chánh Tả, Phương Ngữ Nam Bộ & Các Ngoại Lệ Kinh Điển

Nếu một bộ gõ chỉ biết ghép dấu mà không biết **chánh tả**, gõ Tiếng Anh sẽ biến thành thảm họa (`text` → `têt`, `windows` → `ưindoưs`).

## 5.1. Cổng gác chánh tả $O(1)$

`vnchKey` nạp sẵn ~6.750 âm tiết Tiếng Việt chuẩn vào một **`OnceLock<HashSet<String>>`** trong bộ nhớ. Mỗi lần bạn nhấn `Space`, việc kiểm tra "từ này có phải Tiếng Việt thiệt không?" chỉ tốn đúng **$O(1)$** (chưa tới một phần triệu giây!).

## 5.2. Giữ gìn hồn chữ Phương Ngữ Nam Bộ

Khác với nhiều bộ gõ quá cứng nhắc, `vnchKey` nhận diện và bảo vệ trọn vẹn các từ ngữ, khẩu ngữ Miền Nam thân thương:

* Từ cổ & cách viết quen thuộc: `chánh` (*chánh tả*, *chánh trực*), `nhứt`, `thiệt`, `ảnh`, `bả`, `ổng`, `cổ`, `hổng`, `nghen`, `quởn`/`quỡn`, `trớt quớt`, `bá cháy bù chét`.
* Biến thể khẩu ngữ `dz-`: `dzìa`, `dzô`, `dzí`, `dzậy`, `dzách` — không bị báo lỗi chánh tả và không bị Auto-Restore biến mất.

## 5.3. Ba góc khuất ngữ âm kinh điển

1. **Bộ ba ngoại lệ của vần `uơ`:** bình thường `uo` + `w`/`7` biến thành `ươ` (`được`, `nước`). Chỉ có **3 ngoại lệ** mà chữ `u` giữ nguyên và chỉ `o` nhận râu: **`thuở`**, **`quởn`/`quơ`** (vì `q` không bao giờ đi với `ư`), và **`huơ`**.
2. **Nguyên âm ba dị biệt:** **`khuỷu`** (dấu hỏi đặt trên `y`, không rớt sang `u`) và **`ngoèo`/`khoèo`** (dấu huyền đặt trên `e` ở giữa).
3. **Vần đôi `oo` gốc Pháp:** **`xoong`**, **`boong`**, **`goòng`** — engine không tự gộp `oo` thành `ô`. Khi thêm dấu huyền vào `goong`, dấu rơi vào chữ `o` thứ hai thành **`goòng`**.
