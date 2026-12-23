# Phụ Lục: Thống Kê Mã Nguồn Thực Tế (v0.7.0)

Các số liệu dưới đây được đo trực tiếp bằng `wc -l` trên cây mã nguồn `vnchKey` (phiên bản **v0.7.0**).

| Tệp tin | Số dòng | Vai trò |
| :--- | ---: | :--- |
| `crates/vnchkey-core/src/engine/mod.rs` | 3,242 | Máy trạng thái trung tâm của engine |
| `crates/vnchkey-core/src/engine/tests.rs` | 1,658 | Bộ unit & regression tests cho engine |
| `crates/vnchkey-core/src/english_frequency.rs` | 1,625 | Bảng điểm tần suất Tiếng Anh / Tiếng Việt |
| `crates/vnchkey-core/src/telex.rs` | 1,575 | Bộ quy tắc biến đổi Telex |
| `crates/vnchkey-core/src/syllable_parser.rs` | 944 | Phân tích cấu trúc âm tiết 5 thành phần |
| `crates/vnchkey-core/src/engine/dev_code.rs` | 886 | `developer_mode` & `is_smart_code_token` |
| `crates/vnchkey-core/src/vietnamese_dict_data.rs` | 771 | Dữ liệu từ điển Tiếng Việt tích hợp |
| `crates/vnchkey-core/src/collision.rs` | 506 | Phân giải va chạm song ngữ Anh–Việt |
| `crates/vnchkey-core/src/vni.rs` | 450 | Bộ quy tắc biến đổi VNI |
| `crates/vnchkey-core/src/habit_learner.rs` | 416 | Tự học thói quen người dùng |
| `crates/vnchkey-core/src/glyph.rs` | 396 | Biểu diễn ký tự, mũ/râu & thanh điệu |
| `crates/vnchkey-core/src/macros.rs` | 383 | Macro động (`$DATE`, `{date:FORMAT}`, `{clipboard}`) |
| `crates/vnchkey-core/src/auto_restore.rs` | 352 | Tự động khôi phục từ Tiếng Anh |
| `crates/vnchkey-core/src/logger.rs` | 338 | Debug logger bất đồng bộ, xoay vòng 2 MB |
| `crates/vnchkey-core/src/vietnamese_dict.rs` | 317 | Tra cứu từ điển chánh tả $O(1)$ |
| `crates/vnchkey-core/src/symbols.rs` | 294 | Shortcode Emoji & Symbol (`:...`) |
| `crates/vnchkey-core/src/casing.rs` | 202 | Chuyển đổi hoa/thường/title (`Case Converter`) |
| `crates/vnchkey-core/src/lib.rs` | 108 | Điểm vào crate `vnchkey-core` |
| `crates/vnchkey-core/src/presets.rs` | 14 | Cấu hình preset mặc định |
| `fcitx5-addon/src/vnchkey_addon.cpp` | 2,486 | Frontend C++ cho Fcitx5 (Linux/Wayland/X11) |
| `macos/Sources/KeyTapManager.swift` | 1,320 | Frontend Swift (`CGEventTap` + `AXTextInjector`) |
| `windows/src/main.rs` | 3,721 | Frontend Rust (`SendInput` + Win32) |
| `data/neovim/lua/vnchkey.lua` | 208 | Plugin tích hợp Neovim (IPC + focus) |
| **Tổng cộng (các file chính)** | **22,212** | **Toàn bộ hệ thống lõi & 3 nền tảng** |
