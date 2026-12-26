//! The scanner reads the grids of QR Codes with its own code. The library that
//! read them up to 0.15, and what it alone brought, stay out of the
//! repository: a test that calls it again would hold the reader to a second
//! one instead of its record (`src/engine/qr_record.rs`).
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

/// The library, and the crates nothing but it asked for.
const GONE: [&str; 5] = ["rqrr", "g2p", "g2gen", "g2poly", "lru"];

/// The files of `folder` cargo reads, built and downloaded ones aside.
fn read_by_cargo(folder: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name().into_string().unwrap_or_default();
        if entry.file_type().unwrap().is_dir() {
            if !name.starts_with('.') && !["target", "node_modules"].contains(&name.as_str()) {
                read_by_cargo(&entry.path(), found);
            }
        } else if ["Cargo.toml", "Cargo.lock"].contains(&name.as_str()) {
            found.push(entry.path());
        }
    }
}

/// The names of [`GONE`] a manifest or a lockfile holds outside its comments.
/// `engine-rqrr`, the feature under its former name, is another word.
fn named(text: &str) -> Vec<&'static str> {
    let words: Vec<&str> = text
        .lines()
        .map(|line| line.split('#').next().unwrap())
        .flat_map(|line| line.split(|c: char| !(c.is_alphanumeric() || "-_".contains(c))))
        .collect();
    GONE.into_iter()
        .filter(|name| words.contains(name))
        .collect()
}

#[test]
fn no_lockfile_names_rqrr() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    // the repository's own first: a copy of the crate alone stops here
    for file in [
        "Cargo.toml",
        "Cargo.lock",
        "crates/qrcode-ai-scanner/Cargo.toml",
        "crates/qrcode-ai-scanner-py/Cargo.lock",
        "crates/qrcode-ai-scanner-uniffi/Cargo.lock",
        "bindings/flutter/rust/Cargo.lock",
        "fuzz/Cargo.lock",
    ] {
        assert!(root.join(file).is_file(), "no {file}");
    }
    let mut files = Vec::new();
    read_by_cargo(&root, &mut files);
    assert!(files.len() > 7, "{files:?}");
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        assert_eq!(named(&text), [""; 0], "{}", file.display());
    }
}

#[test]
fn a_name_is_found_as_a_word_alone() {
    let lock = "[[package]]\nname = \"rqrr\"\ndependencies = [\n \"g2p\",\n \"lru 0.16.3\",\n]\n";
    assert_eq!(named(lock), ["rqrr", "g2p", "lru"]);
    assert_eq!(named("rqrr.workspace = true\n"), ["rqrr"]);
    assert_eq!(named("other = { package = \"g2gen\" }\n"), ["g2gen"]);
    let kept = "engine-rqrr = [\"engine-qr-grid\"] # rqrr read these grids\n";
    assert_eq!(named(kept), [""; 0]);
}
