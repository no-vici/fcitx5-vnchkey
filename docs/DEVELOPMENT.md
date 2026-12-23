# Hướng Dẫn Phát Triển, Kiểm Thử & Release

Tài liệu này dành cho contributor làm việc trên **vnchKey** (và repo song sinh **VnCharKey**).

---

## 1. Cấu trúc Workspace

* `crates/vnchkey-core/` — Engine xử lý tiếng Việt thuần Rust (Telex, VNI, Auto, `macros.rs`, `dev_code.rs`, `auto_restore.rs`, `habit_learner.rs`, `collision.rs`, `vietnamese_dict.rs`).
* `crates/fcitx5-vnchkey-ffi/` — C-ABI bridge cho Linux/macOS.
* `crates/vnchkey-host/` — Tầng host độc lập OS phục vụ integration test.
* `crates/vnchkey-settings/` — Ứng dụng cấu hình native Rust (`egui`).
* `crates/vnchkey-dev/` — Công cụ dev nội bộ, bao gồm `set-version`.
* `fcitx5-addon/` — Frontend C++ cho Fcitx5 trên Linux.
* `macos/` — Frontend Swift (`CGEventTap`, `AXTextInjector`) cho macOS.
* `windows/` — Frontend Rust (`SendInput`) cho Windows.

---

## 2. Build & Kiểm thử cục bộ

### Rust core & tests
```bash
cargo test -p vnchkey-core --lib
cargo check -p fcitx5-vnchkey-settings
```

### Linux Fcitx5 addon (C++)
```bash
cmake --build build --parallel
```

### Kiểm tra toàn diện 3 tầng (giống GitHub Actions CI)
```bash
./scripts/verify-release.sh
```
Script này kiểm tra:
* **Tầng 0/3:** đồng bộ phiên bản trên **toàn bộ 10 file cấu hình/packaging**.
* **Tầng 1/3:** Rust unit tests.
* **Tầng 2/3:** FFI tests với AddressSanitizer (ASan).
* **Tầng 3/3:** Fcitx5 Wayland addon build.

---

## 3. Quy trình Release (Tránh lỗi CI lệch version)

> **Quan trọng:** Không sửa version thủ công ở riêng `Cargo.toml`! Luôn chạy `set-version` từ thư mục gốc repo:

```bash
# 1. Đồng bộ version mới trên toàn bộ 10 file (Cargo.toml, PKGBUILD, CMakeLists.txt, scripts, macOS, Windows, Cask)
cargo run --bin set-version 0.7.0

# 2. Cập nhật CHANGELOG.md & README.md / docs nếu cần
# 3. Chạy kiểm chứng cục bộ
./scripts/verify-release.sh

# 4. Sync sang VnCharKey (nếu cần đồng bộ cả hai repo)
python3 scripts/sync_to_vncharkey.py

# 5. Commit, gắn tag và push
git commit -am "chore(release): bump version to 0.7.0"
git tag -a v0.7.0 -m "vnchKey v0.7.0"
git push origin main v0.7.0

# 6. Tạo GitHub Release note
gh release create v0.7.0 --title "vnchKey v0.7.0" --notes-file ...
```

---

## 4. Quy ước Commit

Dùng định dạng Conventional Commits:
* `feat(core): ...`, `feat(fcitx5): ...`, `feat(macos,windows): ...`
* `fix(...): ...`
* `docs: ...`
* `chore(release): ...`
