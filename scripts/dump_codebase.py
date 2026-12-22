import os
import re

exclude_dirs = {
    ".git", "target", "build", "dist", "node_modules", "docs",
    "dict", "dicts", "dictionary", "data", "refercences", "assets",
    "__pycache__", "presets", "tests", "Casks", "scripts"
}
exclude_exts = {
    ".png", ".jpg", ".jpeg", ".ico", ".svg", ".icns", ".ttf",
    ".dict", ".bin", ".dat", ".db", ".sqlite", ".so", ".a", ".o", ".d",
    ".exe", ".dmg", ".deb", ".zst", ".gz", ".tar", ".xz", ".sh"
}
exclude_files = {
    "vnchkey_codebase.txt", "generate_codebase.py", "generate_codebase_text.py",
    "dump_codebase.py", "Cargo.lock", "vietnamese_dict.rs", "english_frequency.rs",
    "LICENSE", "CHANGELOG.md", "publish-ppa.sh", "sync_to_vncharkey.py",
    "symbols.rs", "glyph.rs", "presets.rs", "PKGBUILD"
}
# Bỏ README phụ ở thư mục con (chỉ giữ README.md gốc)
exclude_rel_paths = {
    "./macos/README.md", "./windows/README.md",
    "./crates/vnchkey-core/examples/test_headless.rs"
}

def compact(text: str, ext: str) -> str:
    lines = []
    for line in text.splitlines():
        s = line.rstrip()
        # Bỏ dòng comment doc thuần túy nếu muốn siêu gọn (giữ lại //! và #![...])
        stripped = s.lstrip()
        if ext in {".rs", ".cpp", ".h", ".swift"} and stripped.startswith("///"):
            continue
        lines.append(s)
    return re.sub(r"\n{3,}", "\n\n", "\n".join(lines)).strip()

output_file = "vnchkey_codebase.txt"
count = 0
matched_files = []

for root, dirs, files in os.walk("."):
    dirs[:] = sorted([d for d in dirs if d not in exclude_dirs and not d.startswith(".")])
    for f in sorted(files):
        rel_path = os.path.join(root, f).replace("\\", "/")
        ext = os.path.splitext(f)[1].lower()
        if (
            f in exclude_files
            or rel_path in exclude_rel_paths
            or ext in exclude_exts
            or "dict" in f.lower()
        ):
            continue
        matched_files.append(rel_path)

with open(output_file, "w", encoding="utf-8") as out:
    out.write("=== PROJECT STRUCTURE ===\n")
    for path in matched_files:
        out.write(f"{path}\n")

    out.write("\n=== SOURCE CODE ===\n")
    for path in matched_files:
        ext = os.path.splitext(path)[1].lower()
        try:
            with open(path, "r", encoding="utf-8") as src:
                content = compact(src.read(), ext)
            out.write(f"\n==> {path} <==\n{content}\n")
            count += 1
        except UnicodeDecodeError:
            pass

size_kb = os.path.getsize(output_file) / 1024
print(f"Đã xuất {count} tệp mã nguồn vào {output_file} ({size_kb:.1f} KB, ~{int(size_kb * 256):,} tokens)")
