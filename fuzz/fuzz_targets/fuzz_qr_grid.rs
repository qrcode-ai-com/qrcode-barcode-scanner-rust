//! Any small black and white plane through the search for QR Code grids, those
//! with a finder pattern out of sight and those too small for a threshold
//! included, and the reading of each grid found, both ways round: no panic,
//! and the count of the search of three patterns never passes its bound by
//! more than one grid
//! (`qr_grids::WORK_A_PIXEL`). The first byte gives the width, each bit of
//! the rest one pixel. Seed corpus: `fuzz/corpus/fuzz_qr_grid/`, plain codes.
#![no_main]

use libfuzzer_sys::fuzz_target;
use qrcode_barcode_scanner::fuzzing;

/// The bytes of a plane of 256 pixels a side: the seeds are smaller, a picture
/// of `fixtures/` is not.
const PLANE: usize = 8_192;

fuzz_target!(|data: &[u8]| {
    let Some((&wide, rows)) = data.split_first() else {
        return;
    };
    let black: Vec<bool> = rows
        .iter()
        .take(PLANE)
        .flat_map(|byte| (0..8).rev().map(move |bit| byte >> bit & 1 == 1))
        .collect();
    fuzzing::read_qr_grids(usize::from(wide) + 1, &black);
});
