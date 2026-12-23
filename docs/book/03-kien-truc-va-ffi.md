# Chương 3: Kiến Trúc Tổng Thể `vnchKey` & Cầu Nối FFI Siêu Mỏng

Tại sao `vnchKey` chạy được trên cả **Linux**, **macOS** lẫn **Windows** mà không phải viết lại logic Tiếng Việt 3 lần? Câu trả lời nằm ở **kiến trúc tách lõi** bằng Rust.

## 3.1. Bức tranh toàn cảnh workspace

```text
crates/
  ├── vnchkey-core/        # Trái tim thuần Rust (Telex, VNI, Auto, Macro, Dict, Auto-Restore)
  ├── vnchkey-host/        # Tầng host độc lập OS phục vụ integration test headless
  ├── fcitx5-vnchkey-ffi/  # Cầu nối C-ABI (dùng chung cho Linux & macOS)
  ├── vnchkey-settings/    # Cửa sổ cấu hình native Rust (egui)
  └── vnchkey-dev/         # Công cụ nội bộ (ví dụ: set-version)

fcitx5-addon/              # Vỏ C++ mỏng cho Fcitx5 trên Linux (Wayland/X11)
macos/                     # Vỏ Swift cho macOS (CGEventTap + AXTextInjector)
windows/                   # Vỏ Rust cho Windows (SendInput)
```

Nhờ tách riêng `vnchkey-core`, mọi cải tiến ở lõi (như **`Smart Code Bypass`** hay **`{clipboard}` / `{date:FORMAT}`**) tự động có mặt trên cả 3 hệ điều hành!

## 3.2. Cầu nối FFI (`C-ABI`) hoạt động ra sao?

Fcitx5 được viết bằng **C++**, macOS frontend viết bằng **Swift**, còn lõi của mình viết bằng **Rust**. Ba ngôn ngữ này nói chuyện với nhau thông qua một "ngôn ngữ chung" là **hàm C (`extern "C"`)**:

```c
// Trong fcitx5-addon/src/vnchkey_addon.h
int fcitx5_vnchkey_process_key(
    void* ctx,
    uint32_t key_char,
    double timestamp_ms,
    size_t* out_backspaces,
    char** out_commit
);
void fcitx5_vnchkey_free_string(char* s);
```

Quy tắc vàng của FFI: **bên nào cấp phát bộ nhớ thì bên đó giải phóng**. Chuỗi `out_commit` do Rust tạo ra thì C++/Swift dùng xong **bắt buộc** gọi `fcitx5_vnchkey_free_string(out_commit)` để không bao giờ bị rò rỉ bộ nhớ (memory leak).

## 3.3. Mẹo né bug

* Kiểm thử tầng FFI bằng **AddressSanitizer (ASan)** trong `./scripts/verify-release.sh` giúp bắt ngay lỗi double-free hoặc use-after-free trước khi phát hành.
* Khi thêm tính năng mới liên quan tới ngôn ngữ học, hãy ưu tiên viết ở `vnchkey-core` thay vì nhét vào `vnchkey_addon.cpp`.
