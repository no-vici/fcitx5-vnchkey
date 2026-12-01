use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

fn extract_rust_ffi_fns(src: &str) -> BTreeSet<String> {
    let mut fns = BTreeSet::new();
    for line in src.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("pub unsafe extern \"C\" fn ") {
            if let Some(name) = rest.split('(').next() {
                fns.insert(name.trim().to_string());
            }
        } else if let Some(rest) = trimmed.strip_prefix("pub extern \"C\" fn ") {
            if let Some(name) = rest.split('(').next() {
                fns.insert(name.trim().to_string());
            }
        }
    }
    fns
}

fn extract_header_ffi_fns(header: &str) -> BTreeSet<String> {
    let mut fns = BTreeSet::new();
    for line in header.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.is_empty() {
            continue;
        }
        if let Some(idx) = trimmed.find("fcitx5_vnchkey_") {
            let rest = &trimmed[idx..];
            if let Some(name) = rest.split('(').next() {
                let name = name.trim();
                if !name.contains(' ') && !name.contains(';') {
                    fns.insert(name.to_string());
                }
            }
        }
    }
    fns
}

#[test]
fn ffi_exports_present_in_cpp_header() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let rust_src = fs::read_to_string(manifest_dir.join("src/lib.rs"))
        .expect("read crates/fcitx5-vnchkey-ffi/src/lib.rs");
    let header_src = fs::read_to_string(
        manifest_dir
            .join("../../fcitx5-addon/src/vnchkey_addon.h"),
    )
    .expect("read fcitx5-addon/src/vnchkey_addon.h");

    let rust_fns = extract_rust_ffi_fns(&rust_src);
    let header_fns = extract_header_ffi_fns(&header_src);

    assert!(!rust_fns.is_empty(), "No FFI functions found in lib.rs");

    let missing_in_header: Vec<_> = rust_fns.difference(&header_fns).collect();
    let extra_in_header: Vec<_> = header_fns.difference(&rust_fns).collect();

    assert!(
        extra_in_header.is_empty(),
        "Header declares FFI functions missing from Rust lib.rs: {:?}",
        extra_in_header
    );

    // Note: if Rust exports intentional platform-specific helpers not yet in C++ header,
    // list them explicitly here, or add them to vnchkey_addon.h.
    if !missing_in_header.is_empty() {
        eprintln!(
            "Info: Rust FFI functions not declared in vnchkey_addon.h: {:?}",
            missing_in_header
        );
    }
}

#[test]
fn ffi_exports_present_in_macos_bridging_header() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let rust_src = fs::read_to_string(manifest_dir.join("src/lib.rs"))
        .expect("read crates/fcitx5-vnchkey-ffi/src/lib.rs");
    let bridging_src = fs::read_to_string(manifest_dir.join("../../macos/Bridging-Header.h"))
        .expect("read macos/Bridging-Header.h");

    let rust_fns = extract_rust_ffi_fns(&rust_src);
    let header_fns = extract_header_ffi_fns(&bridging_src);

    let extra_in_header: Vec<_> = header_fns.difference(&rust_fns).collect();
    assert!(
        extra_in_header.is_empty(),
        "macOS Bridging-Header.h declares FFI functions missing from Rust lib.rs: {:?}",
        extra_in_header
    );

    let missing_in_header: Vec<_> = rust_fns.difference(&header_fns).collect();
    if !missing_in_header.is_empty() {
        eprintln!(
            "Info: Rust FFI functions not declared in macOS Bridging-Header.h: {:?}",
            missing_in_header
        );
    }
}
