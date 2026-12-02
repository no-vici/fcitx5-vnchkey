import os

exclude_dirs = {
    ".git", "target", "build", "dist", "node_modules",
    "dict", "dicts", "dictionary", "data", "refercences", "assets"
}
exclude_exts = {
    ".png", ".jpg", ".jpeg", ".ico", ".svg", ".icns", ".ttf",
    ".dict", ".bin", ".dat", ".db", ".sqlite", ".so", ".a", ".o", ".d", ".exe", ".dmg", ".deb", ".zst"
}
exclude_files = {
    "vnchkey_codebase.txt", "Cargo.lock", "vietnamese_dict.rs", "words.txt", "hunspell.txt"
}

output_file = "vnchkey_codebase.txt"
count = 0

with open(output_file, "w", encoding="utf-8") as out:
    out.write("=== PROJECT STRUCTURE ===\n")
    for root, dirs, files in os.walk("."):
        dirs[:] = sorted([d for d in dirs if d not in exclude_dirs and not d.startswith(".")])
        for f in sorted(files):
            ext = os.path.splitext(f)[1].lower()
            if f in exclude_files or ext in exclude_exts or "dict" in f.lower():
                continue
            out.write(f"{os.path.join(root, f)}\n")

    out.write("\n=== SOURCE CODE ===\n")
    for root, dirs, files in os.walk("."):
        dirs[:] = sorted([d for d in dirs if d not in exclude_dirs and not d.startswith(".")])
        for f in sorted(files):
            ext = os.path.splitext(f)[1].lower()
            if f in exclude_files or ext in exclude_exts or "dict" in f.lower():
                continue
            path = os.path.join(root, f)
            try:
                with open(path, "r", encoding="utf-8") as src:
                    content = src.read()
                out.write(f"\n==> {path} <==\n{content}\n")
                count += 1
            except UnicodeDecodeError:
                pass

size_kb = os.path.getsize(output_file) / 1024
print(f"Đã xuất {count} tệp mã nguồn vào {output_file} ({size_kb:.1f} KB)")
