# Hành Trình Phát Triển & Tối Ưu Kiến Trúc vnchKey

Tài liệu này tóm tắt quá trình xây dựng **vnchKey** (và repo song sinh **VnCharKey**) từ một addon Fcitx5 đơn giản trên Linux thành một bộ gõ tiếng Việt đa nền tảng tối ưu cho lập trình viên và **Neovim**.

---

## Giai đoạn 1: Khởi tạo Core Rust & Addon Fcitx5 (Linux MVP)
* **Mục tiêu:** Xây dựng engine tiếng Việt thuần Rust (`vnchkey-core`) độc lập hệ điều hành và kết nối vào Fcitx5 qua C-ABI (`fcitx5-vnchkey-ffi`).
* **Kết quả:** Gõ mượt Telex/VNI/Auto, tách sạch tầng xử lý ngôn ngữ khỏi frontend C++.

## Giai đoạn 2: Ngôn ngữ học, Va chạm Anh–Việt & Tự học
* **Vấn đề:** Khi gõ song ngữ Anh–Việt hoặc code, bộ gõ thường xuyên bỏ dấu nhầm các từ tiếng Anh và định danh kỹ thuật.
* **Giải pháp:**
  * Thêm từ điển tiếng Việt tích hợp (`vietnamese_dict.rs`), bảng tần suất tiếng Anh (`english_frequency.rs`), và bộ phân giải va chạm (`collision.rs`).
  * Bổ sung `auto_restore.rs` (kèm hoàn tác 2 bước bằng `Backspace`), `habit_learner.rs` (tự học thói quen người dùng), và `developer_mode` (`dev_code.rs`: backticks, `snake_case`, `camelCase`, từ kỹ thuật).

## Giai đoạn 3: Đa nền tảng (macOS, Windows) & Host độc lập
* Tách `crates/vnchkey-host` độc lập OS để chạy integration test headless.
* **macOS:** `CGEventTap` (`KeyTapManager.swift`) kèm `AXTextInjector` đặc trị cho Spotlight / `com.apple.campo`.
* **Windows:** `SendInput` 2 giai đoạn với micro-diff LCP và `vk_to_char` đồng bộ trạng thái phím live.
* **Tiện ích người dùng:** `vnchkey-settings` (GUI native Rust bằng `egui`), macro động (`$DATE`, `$TIME`, `$CLIPBOARD`), sửa từ đã gõ khi lùi con trỏ (`edit_at_caret_diff`).

## Giai đoạn 4: Kiểm thử 3 tầng & Đồng bộ phiên bản
* Xây dựng `./scripts/verify-release.sh` kiểm tra 3 tầng: đồng bộ version (`set-version`), Rust unit tests, FFI tests với AddressSanitizer (ASan), và build addon Wayland.
* Tự động đồng bộ mã nguồn & tài liệu sang repo song sinh `VnCharKey` bằng `scripts/sync_to_vncharkey.py`.

## Giai đoạn 5: v0.7.0 — Tự phục hồi, Chẩn đoán & Tối ưu Developer/Neovim
* **Học hỏi từ `NexKey`:**
  * `checkDirectHealth`: tự phát hiện ứng dụng lệch `surroundingText` 3 lần/60s và tự chuyển riêng app đó sang `Preedit`.
  * `publishStatus`: ghi snapshot chẩn đoán nhẹ ra `~/.config/fcitx5/conf/vnchkey-status.json`.
  * Atomic `Space` commit cho candidate list.
* **Học hỏi từ `ms-key`:**
  * `Typing Trace` in-memory (200 phím, tự che ô mật khẩu), nối thẳng vào tab **Inspector** của `vnchkey-settings`.
  * `Hold-to-English` (`Off` / `RightAlt` / `RightCtrl` / `RightShift`) ở tab **Typing**.
  * Macro động nâng cao: `{clipboard}`, `{date:FORMAT}`, và **`{cursor}` / `$|`** hoạt động trên cả **Linux, macOS, và Windows**.
  * `Smart Code Bypass` (`is_smart_code_token`) mở rộng `developer_mode` cho URL, email, file path, CLI flag và chuỗi chữ+số (kèm guard `!has_digits` bảo vệ VNI).
* **Tích hợp Neovim:** kết hợp cùng `vnchkey.lua` (tự động theo `InsertEnter`/`InsertLeave` & focus) và `Esc` pass-through mặc định.
