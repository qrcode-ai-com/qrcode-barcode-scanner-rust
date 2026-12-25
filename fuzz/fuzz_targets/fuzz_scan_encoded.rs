//! Arbitrary bytes through the full scan pipeline, and through the opening of
//! a picture its caller keeps: must never panic, and refuse the same files.
//! Seed corpus: `cargo fuzz run fuzz_scan_encoded fixtures/` from the root.
#![no_main]

use libfuzzer_sys::fuzz_target;
use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner};

fuzz_target!(|data: &[u8]| {
    let scanner = Scanner::builder().profile(ScanProfile::Fast).build();
    let scanned = scanner.scan(ImageInput::encoded(data));
    assert_eq!(scanner.open(data).is_ok(), scanned.is_ok());
});
