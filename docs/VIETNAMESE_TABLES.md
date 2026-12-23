# Bảng Tra Cứu Chi Tiết Ngữ Âm & Unicode Tiếng Việt

Tài liệu phụ lục tra cứu đầy đủ dành cho lập trình viên bộ gõ và người dùng muốn kiểm tra chính xác từng tổ hợp phụ âm, nguyên âm, thanh điệu và mã Unicode NFC/NFD trong Tiếng Việt. *(Bản đọc nhanh và giải thích dễ hiểu nằm tại [VIETNAMESE_LANGUAGE_SYSTEM.md](./VIETNAMESE_LANGUAGE_SYSTEM.md).)*

---

## 1. Bảng Phụ Âm Đầu (Initial Consonants — $C_1$)

| Phụ âm đầu | Loại | Kết hợp đặc biệt / Ràng buộc chính tả | Ví dụ |
| :-: | :--- | :--- | :--- |
| `b` | Đơn | Đứng trước mọi nguyên âm | ba, bé, bò |
| `c` | Đơn | **Cấm** đứng trước `e`, `ê`, `i`, `y` (phải dùng `k`) | ca, cô, cú |
| `k` | Đơn | **Bắt buộc** đứng trước `e`, `ê`, `i`, `y` | kẻ, kiếm, kỳ |
| `d` | Đơn | Đứng trước mọi nguyên âm | da, dì, dễ |
| `đ` | Đơn | Đứng trước mọi nguyên âm (`dd` trong Telex / `d9` trong VNI) | đa, đi, được |
| `g` | Đơn | **Cấm** đứng trước `e`, `ê`, `i` (phải dùng `gh`) | gà, gỗ, gởi |
| `gh` | Ghép | **Bắt buộc** đứng trước `e`, `ê`, `i` | ghe, ghế, ghi |
| `gi` | Ghép | Khi theo sau là nguyên âm khác, `i` hòa vào âm đầu; `gìn` chỉ có 1 `i` | gió, giữ, gìn |
| `h` | Đơn | Đứng trước mọi nguyên âm | hà, học, hư |
| `ch` | Ghép | Đứng trước mọi nguyên âm | cha, chè, chữ |
| `kh` | Ghép | Đứng trước mọi nguyên âm | kho, khuỷu, không |
| `l` | Đơn | Đứng trước mọi nguyên âm | la, lê, lửa |
| `m` | Đơn | Đứng trước mọi nguyên âm | ma, mẹ, mưa |
| `n` | Đơn | Đứng trước mọi nguyên âm | na, nói, nước |
| `ng` | Ghép | **Cấm** đứng trước `e`, `ê`, `i` (phải dùng `ngh`) | nga, ngô, người |
| `ngh` | Ghép | **Bắt buộc** đứng trước `e`, `ê`, `i` | nghe, nghệ, nghĩ |
| `nh` | Ghép | Đứng trước mọi nguyên âm | nhà, nhớ, nhẹ |
| `p` | Đơn | Ít gặp ở đầu âm tiết thuần Việt (chủ yếu từ mượn) | pin, pa-tê |
| `ph` | Ghép | Đứng trước mọi nguyên âm | phở, phim, phía |
| `qu` | Ghép | `u` luôn là âm đệm — dấu thanh đặt trên nguyên âm sau (`quý`, `quả`) | qua, quý, quyền |
| `r` | Đơn | Đứng trước mọi nguyên âm | ra, rõ, rượu |
| `s` | Đơn | Đứng trước mọi nguyên âm | sa, sớm, sữa |
| `t` | Đơn | Đứng trước mọi nguyên âm | ta, toán, tươi |
| `th` | Ghép | Đứng trước mọi nguyên âm | thả, thuở, thuyền |
| `tr` | Ghép | Đứng trước mọi nguyên âm | trà, trăng, trước |
| `v` | Đơn | Đứng trước mọi nguyên âm | và, về, viết |
| `x` | Đơn | Đứng trước mọi nguyên âm | xa, xem, xuân |
| `dz` | Phương ngữ | Biến thể khẩu ngữ Nam Bộ được `vnchKey` cho phép | dzìa, dzô, dzách |

---

## 2. Bảng Âm Cuối (Final Consonants / Offglides — $C_2$)

| Nhóm | Ký tự | Thanh điệu cho phép | Ví dụ |
| :--- | :-: | :--- | :--- |
| **Tắc vô thanh (Checked)** | `-c`, `-ch`, `-p`, `-t` | **Chỉ Sắc hoặc Nặng** | bác, bạc, thích, lịch, đẹp, mát, mạt |
| **Vang mũi (Nasal)** | `-m`, `-n`, `-ng`, `-nh` | Đủ 6 thanh | cam, cảm, bạn, sang, xanh, tình |
| **Bán nguyên âm (Offglide)** | `-i`, `-y`, `-u`, `-o` | Đủ 6 thanh | mai, mây, cau, mèo, núi, rượu |
| **Âm tiết mở (Trống)** | *(không có)* | Đủ 6 thanh | ba, bà, bả, bã, bạ |

---

## 3. Ma Trận Nguyên Âm Đôi Hợp Lệ (Diphthongs)

| Nhóm | Các tổ hợp hợp lệ | Ví dụ |
| :--- | :--- | :--- |
| **Hướng lên (mở)** | `ia`, `ua`, `ưa` | kia, mua, mưa |
| **Hướng lên (khép)** | `iê`, `yê`, `uô`, `ươ` | tiên, yên, muốn, người |
| **Hướng xuống (`-i`/`-y`)** | `ai`, `ay`, `ây`, `oi`, `ôi`, `ơi`, `ui`, `ưi`, `iu` | hai, hay, đây, coi, tôi, bơi, núi, gởi, dịu |
| **Hướng xuống (`-u`/`-o`)** | `ao`, `au`, `âu`, `êu`, `eo`, `ưu` | cao, sau, đâu, kêu, keo, lưu |
| **Âm đệm + âm chính** | `oa`, `oă`, `oe`, `uê`, `uy`, `uâ`, `uơ` *(hiếm: thuở, quởn, huơ)* | hoa, xoắn, khoe, huệ, quy, quân, thuở |
| **Vần đôi `oo` (từ mượn)** | `oo` | xoong, boong, goòng |

---

## 4. Ma Trận Nguyên Âm Ba Hợp Lệ (Triphthongs)

| Tổ hợp | Cấu trúc | Vị trí dấu thanh | Ví dụ |
| :-: | :-: | :-: | :--- |
| `iêu` | `i + ê + u` | `ê` | tiêu, kiều |
| `yêu` | `y + ê + u` | `ê` | yêu, yếu |
| `oai` | `o + a + i` | `a` | ngoài, loại |
| `oay` | `o + a + y` | `a` | xoay, ngoáy |
| `oeo` | `o + e + o` | `e` | khoèo, ngoẹo |
| `uây` | `u + â + y` | `â` | khuấy, quậy |
| `uôi` | `u + ô + i` | `ô` | cuối, tuổi |
| `ươi` | `ư + ơ + i` | `ơ` | mười, tươi |
| `ươu` | `ư + ơ + u` | `ơ` | rượu, hươu |
| `uyê` | `u + y + ê` | `ê` | khuyên, chuyên |
| `uy` + `u` | `u + y + u` | `y` | khuỷu |

---

## 5. Bảng Mã Unicode NFC (Dựng Sẵn) Của 12 Nguyên Âm Có Dấu

> **Ghi chú:** `vnchKey` mặc định xuất chuẩn **Unicode NFC** (1 codepoint mỗi chữ cái). Chuẩn **NFD** (Tổ hợp) ghép chữ gốc với dấu combining: Sắc `U+0301`, Huyền `U+0300`, Hỏi `U+0309`, Ngã `U+0303`, Nặng `U+0323`.

| Gốc | Ngang | Sắc (`U+0301`) | Huyền (`U+0300`) | Hỏi (`U+0309`) | Ngã (`U+0303`) | Nặng (`U+0323`) |
| :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| `a` | `a` (`0061`) | `á` (`00E1`) | `à` (`00E0`) | `ả` (`1EA3`) | `ã` (`00E3`) | `ạ` (`1EA1`) |
| `ă` | `ă` (`0103`) | `ắ` (`1EAF`) | `ằ` (`1EB1`) | `ẳ` (`1EB3`) | `ẵ` (`1EB5`) | `ặ` (`1EB7`) |
| `â` | `â` (`00E2`) | `ấ` (`1EA5`) | `ầ` (`1EA7`) | `ẩ` (`1EA9`) | `ẫ` (`1EAB`) | `ậ` (`1EAD`) |
| `e` | `e` (`0065`) | `é` (`00E9`) | `è` (`00E8`) | `ẻ` (`1EBB`) | `ẽ` (`1EBD`) | `ẹ` (`1EB9`) |
| `ê` | `ê` (`00EA`) | `ế` (`1EBF`) | `ề` (`1EC1`) | `ể` (`1EC3`) | `ễ` (`1EC5`) | `ệ` (`1EC7`) |
| `i` | `i` (`0069`) | `í` (`00ED`) | `ì` (`00EC`) | `ỉ` (`1EC9`) | `ĩ` (`0129`) | `ị` (`1ECB`) |
| `o` | `o` (`006F`) | `ó` (`00F3`) | `ò` (`00F2`) | `ỏ` (`1ECF`) | `õ` (`00F5`) | `ọ` (`1ECD`) |
| `ô` | `ô` (`00F4`) | `ố` (`1ED1`) | `ồ` (`1ED3`) | `ổ` (`1ED5`) | `ỗ` (`1ED7`) | `ộ` (`1ED9`) |
| `ơ` | `ơ` (`01A1`) | `ớ` (`1EDB`) | `ờ` (`1EDD`) | `ở` (`1EDF`) | `ỡ` (`1EE1`) | `ợ` (`1EE3`) |
| `u` | `u` (`0075`) | `ú` (`00FA`) | `ù` (`00F9`) | `ủ` (`1EE7`) | `ũ` (`0169`) | `ụ` (`1EE5`) |
| `ư` | `ư` (`01B0`) | `ứ` (`1EE9`) | `ừ` (`1EEB`) | `ử` (`1EED`) | `ữ` (`1EEF`) | `ự` (`1EF1`) |
| `y` | `y` (`0079`) | `ý` (`00FD`) | `ỳ` (`1EF3`) | `ỷ` (`1EF7`) | `ỹ` (`1EF9`) | `ỵ` (`1EF5`) |
| `đ` | `đ` (`0111`) | `Đ` (`0110`) | *(phụ âm đặc biệt — không mang dấu thanh)* | | | |
