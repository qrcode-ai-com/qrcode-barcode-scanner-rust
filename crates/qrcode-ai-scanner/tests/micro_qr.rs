//! The smallest Micro QR, version M1: five digits at most, and two check
//! codewords that detect an error and are not enough to correct one safely.

#![cfg(feature = "engine-rxing")]
#![allow(clippy::unwrap_used)]

use image::{GrayImage, Luma};
use qrcode::{Color, EcLevel, QrCode, Version};
use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner, Symbology};

/// Modules a side.
const SIZE: u32 = 11;
/// Pixels a module, and modules of margin.
const MODULE: u32 = 8;
const MARGIN: u32 = 4;

/// The modules of an M1, `true` where they are ink, by row and column.
fn m1(digits: &str) -> Vec<bool> {
    let code = QrCode::with_version(digits, Version::Micro(1), EcLevel::L).unwrap();
    let ink = |color| color == Color::Dark;
    code.into_colors().into_iter().map(ink).collect()
}

fn at(row: u32, column: u32) -> usize {
    (row * SIZE + column) as usize
}

/// The modules that hold codewords: all but the first row and column, and the
/// corner with the finder pattern and the format.
fn codewords() -> impl Iterator<Item = (u32, u32)> {
    (1..SIZE)
        .flat_map(|row| (1..SIZE).map(move |column| (row, column)))
        .filter(|&(row, column)| row > 8 || column > 8)
}

/// What a scan reads of this symbol, in each profile.
fn read(ink: &[bool]) -> [Vec<(Symbology, String)>; 3] {
    let side = (SIZE + 2 * MARGIN) * MODULE;
    let picture = GrayImage::from_fn(side, side, |x, y| {
        let module = |pixel: u32| (pixel / MODULE).wrapping_sub(MARGIN);
        let (row, column) = (module(y), module(x));
        let dark = row < SIZE && column < SIZE && ink[at(row, column)];
        Luma([if dark { 30 } else { 225 }])
    });
    [ScanProfile::Full, ScanProfile::Fast, ScanProfile::Frame].map(|profile| {
        let scanner = Scanner::builder().profile(profile).budget_ms(None).build();
        let input = ImageInput::luma8(picture.as_raw(), side, side);
        let report = scanner.scan(input).unwrap();
        let text = |d: qrcode_barcode_scanner::Detection| (d.symbology, d.content.text);
        report.detections.into_iter().map(text).collect()
    })
}

fn all_of(text: &str) -> [Vec<(Symbology, String)>; 3] {
    [(); 3].map(|()| vec![(Symbology::MicroQrCode, text.to_owned())])
}

/// The last codeword of its data has four modules. They were read as the wrong
/// half of a byte, so a whole symbol of five digits had an error before any of
/// its modules was wrong, and was lost with one.
#[test]
fn five_digits_are_read_with_any_module_wrong() {
    let whole = m1("12345");
    assert_eq!(read(&whole), all_of("12345"));
    assert_eq!(codewords().count(), 36);
    for (row, column) in codewords() {
        let mut ink = whole.clone();
        ink[at(row, column)] ^= true;
        assert_eq!(read(&ink), all_of("12345"), "row {row}, column {column}");
    }
}

/// A block of codewords that is nearly right by chance is no symbol. This one
/// says no digit: once in fifty, the corner of a blurred QR Code did as much,
/// and the scan ended there with an empty text.
#[test]
fn a_corrected_symbol_without_a_digit_is_not_one() {
    // the format of this symbol says the mask of condition 10
    let mut ink = m1("12345");
    for (row, column) in codewords() {
        let product = row * column;
        ink[at(row, column)] = (product % 2 + product % 3) % 2 == 0;
    }
    // all its codewords are zero, the check ones too
    assert_eq!(read(&ink), all_of(""));
    for (row, column) in codewords() {
        let mut ink = ink.clone();
        ink[at(row, column)] ^= true;
        assert_eq!(
            read(&ink),
            [(); 3].map(|()| vec![]),
            "row {row}, column {column}"
        );
    }
}
