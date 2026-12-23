# Tài Liệu Kỹ Thuật & Hướng Dẫn Sử Dụng — vnchKey

Chào mừng đến với trung tâm tài liệu của **vnchKey** (**v0.7.0**) — bộ gõ tiếng Việt đa nền tảng (Linux/Fcitx5, macOS, Windows) với **Rust core** chung, tối ưu cho lập trình viên, **Neovim** và gõ song ngữ Anh–Việt.

---

## 1. Điều hướng nhanh

### Người dùng mới
1. **[Cẩm Nang Toàn Tập vnchKey (Sách 10 chương PDF)](./vnchKey-Book-v0.7.0.pdf)** — sách nhập môn từ con số 0 (giọng Người Miền Nam, nguồn Markdown tại [`docs/book/`](./book/)).
2. **[Hướng Dẫn Sử Dụng (USER_GUIDE.md)](./USER_GUIDE.md)** — cài đặt Linux/macOS/Windows, Telex/VNI/Auto, Macro động (`{cursor}`, `$|`, `{clipboard}`, `{date:FORMAT}`), `Hold-to-English`, `Smart Code Bypass`, tích hợp **Neovim (`vnchkey.lua`)**.
3. **[Xử Lý Lỗi Thường Gặp (COMMON_ISSUES.md)](./COMMON_ISSUES.md)** — khắc phục lỗi trên Wayland/X11, Electron/Chrome/VS Code, WPS Office, đọc `vnchkey-status.json` và xuất `Typing Trace`.

### Lập trình viên & Contributor
3. **[Hướng Dẫn Phát Triển & Release (DEVELOPMENT.md)](./DEVELOPMENT.md)** — cài đặt môi trường, build Rust/C++, kiểm thử 3 tầng (`verify-release.sh`), quy trình bump version (`set-version`), sync sang `VnCharKey`.
4. **[Kiến Trúc Tổng Quan (ARCHITECTURE_REVIEW.md)](./ARCHITECTURE_REVIEW.md)** — ranh giới giữa Rust core, `vnchkey-host`, FFI và frontend các hệ điều hành.
5. **[Kiểm Thử Đa Tầng (MULTI_TIER_TESTING_AND_VERIFICATION.md)](./MULTI_TIER_TESTING_AND_VERIFICATION.md)** — Rust unit test + ASan FFI + Wayland addon verification.

### Hiểu sâu về thuật toán & kỹ thuật
* **[INPUT_ENGINEERING_AND_INNOVATIONS.md](./INPUT_ENGINEERING_AND_INNOVATIONS.md)** — micro-diff LCP, select-and-replace cho web, hồi sinh từ sau dấu cách, `edit_at_caret`.
* **[VIETNAMESE_LANGUAGE_SYSTEM.md](./VIETNAMESE_LANGUAGE_SYSTEM.md)** — hệ thống âm tiết, chính tả, dấu thanh tiếng Việt & giải thích từ con số 0.
* **[VIETNAMESE_TABLES.md](./VIETNAMESE_TABLES.md)** — bảng tra cứu đầy đủ phụ âm đầu/cuối, ma trận nguyên âm đôi/ba, và mã Unicode NFC/NFD.
* **[NON_PREEDIT_WAYLAND_ANALYSIS.md](./NON_PREEDIT_WAYLAND_ANALYSIS.md)** — phân tích gõ không gạch chân trên Wayland/X11.
* **[MACOS_PORTING_GUIDE.md](./MACOS_PORTING_GUIDE.md)** — kiến trúc `CGEventTap` & `AXTextInjector` trên macOS.
* **[BUILDING_LINUX_IME_GUIDE.md](./BUILDING_LINUX_IME_GUIDE.md)** — kinh nghiệm xây dựng Fcitx5 addon trên Linux.
* **[DEVELOPMENT_JOURNEY.md](./DEVELOPMENT_JOURNEY.md)** — hành trình tiến hóa & các quyết định kiến trúc qua từng giai đoạn.
* **[ROADMAP.md](./ROADMAP.md)** — lộ trình phát triển dài hạn.

---

## 2. Bảng tra cứu nhanh (*"Tôi muốn... → Đọc..."*)

| Nhu cầu | Tài liệu |
| :--- | :--- |
| Cài đặt và dùng ngay trên Linux / macOS / Windows | [USER_GUIDE.md](./USER_GUIDE.md) |
| Dùng macro `{cursor}`, `$|`, `{clipboard}`, `{date:FORMAT}` | [USER_GUIDE.md](./USER_GUIDE.md#4-macro-động-snippet-mọi-ứng-dụng) |
| Bật `Hold-to-English` & `Smart Code Bypass` cho code/Neovim | [USER_GUIDE.md](./USER_GUIDE.md#5-tối-ưu-cho-lập-trình-viên--neovim) |
| App bị mất chữ / lặp chữ / tự chuyển sang `Preedit` | [COMMON_ISSUES.md](./COMMON_ISSUES.md) |
| Xuất log `Typing Trace` gởi báo lỗi | [COMMON_ISSUES.md](./COMMON_ISSUES.md#3-ghi-và-xuất-typing-trace) |
| Build, chạy test 3 tầng, tạo release mới không lệch version | [DEVELOPMENT.md](./DEVELOPMENT.md) |

---

## 3. Quy tắc bảo trì tài liệu

Khi thay đổi mã nguồn, hãy cập nhật tài liệu tương ứng trong cùng commit/PR:
* Thêm/sửa tính năng người dùng → `USER_GUIDE.md` và `README.md`
* Thêm/sửa cơ chế tự động fallback hoặc debug → `COMMON_ISSUES.md`
* Thay đổi lệnh build, test hoặc release → `DEVELOPMENT.md`
* Ghi nhận thay đổi phiên bản → `CHANGELOG.md`
