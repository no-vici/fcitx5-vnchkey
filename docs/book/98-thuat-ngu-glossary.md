# Thuật Ngữ (Glossary)

Bảng giải thích ngắn gọn các thuật ngữ kỹ thuật thường gặp trong *Cẩm Nang Toàn Tập vnchKey*, viết dễ hiểu cho người mới bắt đầu.

| Thuật ngữ | Giải thích ngắn gọn |
| :--- | :--- |
| **ASan (AddressSanitizer)** | Công cụ phát hiện lỗi bộ nhớ (tràn bộ đệm, dùng sau khi giải phóng, rò rỉ) khi chạy test C++/FFI trong `verify-release.sh`. |
| **Auto-Restore** | Cơ chế tự động khôi phục từ Tiếng Anh khi gõ trong chế độ Tiếng Việt (ví dụ `windows` không bị biến thành `ưindoưs`). |
| **AXTextInjector** | Bộ chèn chữ qua Accessibility API của macOS, dùng riêng cho Spotlight và `com.apple.campo` để tránh lỗi mất/lặp chữ. |
| **Bigram** | Cặp 2 từ liền nhau (`từ trước` + `từ hiện tại`), giúp `collision.rs` phân biệt `in rust` (Tiếng Anh) với `rút tiền` (Tiếng Việt). |
| **C-ABI** | Chuẩn giao tiếp nhị phân mức ngôn ngữ C, giúp code **Rust** nói chuyện trực tiếp với **C++** (Fcitx5) và **Swift** (macOS). |
| **CGEventTap** | Cơ chế của macOS để bắt và lọc sự kiện bàn phím ở mức hệ thống. |
| **`checkDirectHealth`** | Cơ chế tự kiểm tra `surroundingText` trên Linux/Fcitx5; nếu lệch 3 lần trong 60 giây ở Direct Mode thì tự chuyển riêng app đó sang `Preedit`. |
| **Collision (Va chạm)** | Trường hợp một chuỗi phím vừa có thể là từ Tiếng Anh hợp lệ vừa khớp quy tắc bỏ dấu Tiếng Việt (`rust`/`rút`, `char`/`chả`, `test`/`tết`). |
| **Direct Mode (Non-preedit)** | Chế độ gõ trực tiếp không có gạch chân dưới từ đang soạn; khi đổi dấu, addon xóa ký tự cũ rồi chèn phần mới. |
| **FFI (Foreign Function Interface)** | Cầu nối cho phép mã nguồn viết bằng ngôn ngữ này gọi hàm của ngôn ngữ khác (vd: C++ gọi Rust). |
| **Hold-to-English** | Tính năng giữ một phím modifier (`RightAlt`, `RightCtrl`, `RightShift`) để gõ tạm Tiếng Anh, thả tay ra tự về lại Tiếng Việt. |
| **IPC (Inter-Process Communication)** | Cơ chế trao đổi dữ liệu giữa 2 tiến trình riêng biệt (vd: Neovim `vnchkey.lua` nói chuyện với bộ gõ qua Unix socket). |
| **Micro-Diff LCP** | Thuật toán so sánh tiền tố chung dài nhất giữa chữ cũ và chữ mới để chỉ gửi số lần `Backspace` tối thiểu. |
| **NFC / NFD** | Hai cách lưu chữ có dấu trong Unicode: **NFC** (dựng sẵn, 1 codepoint/chữ — mặc định của `vnchKey`) và **NFD** (tổ hợp, tách chữ gốc và dấu thành nhiều mảnh). |
| **Preedit** | Vùng chữ nháp có gạch chân do Fcitx5/IME giữ tạm trước khi chốt (`commitString`) vào ứng dụng. |
| **SendInput** | API của Windows dùng để giả lập phím `Backspace`, `VK_LEFT`, và chèn ký tự Unicode UTF-16. |
| **Smart Code Bypass** | Cơ chế tự động giữ nguyên Tiếng Anh cho URL, email, đường dẫn file, cờ CLI và chuỗi chữ+số (`sha256`, `utf8`). |
| **SurroundingText** | Giao diện của Fcitx5 cho phép bộ gõ đọc và xóa văn bản ngay xung quanh con trỏ trong ứng dụng. |
| **Typing Trace** | Bộ đệm vòng (ring-buffer) lưu 200 sự kiện phím gần nhất trong RAM (tự che ô mật khẩu thành `key=hidden`) để xuất log gỡ lỗi. |
