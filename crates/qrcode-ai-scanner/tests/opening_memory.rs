//! What opening a file may hold in memory (02-profiles § Anti-DoS limits): a
//! small file that unfolds to a large one is stopped before the memory is
//! asked for, whatever the limits of the caller. Each test draws its own
//! file, and reads the most the scan held on its thread.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use image::ImageEncoder;
use image::codecs::png::PngEncoder;
use qrcode_barcode_scanner::{
    CancelToken, ImageInput, Limits, OpenedImage, ScanError, ScanReport, Scanner,
};

/// The system's allocator, with the bytes each thread holds and the most it
/// held: the opening of a picture stays on the thread that asked for it.
struct Counted;

thread_local! {
    static HELD: Cell<usize> = const { Cell::new(0) };
    static MOST: Cell<usize> = const { Cell::new(0) };
}

// SAFETY: every call goes to `System` as it came; the counters allocate
// nothing, and a thread whose counters are gone is no longer counted.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = HELD.try_with(|held| {
            held.set(held.get().saturating_add(layout.size()));
            let _ = MOST.try_with(|most| most.set(most.get().max(held.get())));
        });
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        let _ = HELD.try_with(|held| held.set(held.get().saturating_sub(layout.size())));
        // SAFETY: the caller's contract is `System`'s.
        unsafe { System.dealloc(at, layout) }
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

const MIB: usize = 1 << 20;

/// Scan `file`, and say the most bytes the scan held past what this thread
/// held before it.
fn scan(file: &[u8], limits: Limits) -> (Result<ScanReport, ScanError>, usize) {
    cancellable(file, limits, &CancelToken::new())
}

fn cancellable(
    file: &[u8],
    limits: Limits,
    cancel: &CancelToken,
) -> (Result<ScanReport, ScanError>, usize) {
    let scanner = Scanner::builder().limits(limits).build();
    let before = HELD.get();
    MOST.set(before);
    let said = scanner.scan_cancellable(ImageInput::encoded(file), cancel);
    (said, MOST.get() - before)
}

/// The most bytes the opening of `file` holds: a scan cancelled before it
/// starts opens its picture and reads nothing in it.
fn opening(file: &[u8]) -> usize {
    let cancel = CancelToken::new();
    cancel.cancel();
    let (said, held) = cancellable(file, Limits::default(), &cancel);
    assert!(matches!(said, Err(ScanError::Cancelled)), "{said:?}");
    held
}

/// The picture of `file` kept by its caller, and the most bytes its opening
/// held.
fn kept(file: &[u8]) -> (OpenedImage, usize) {
    let before = HELD.get();
    MOST.set(before);
    let picture = Scanner::default().open(file).unwrap();
    (picture, MOST.get() - before)
}

/// The limits a server is told to lower, and lower ones.
fn both_limits() -> [Limits; 2] {
    let low = Limits {
        max_dimension: 1_000,
        max_pixels: 1_000_000,
    };
    [Limits::default(), low]
}

/// A light PNG of `side` pixels a side, and the profile `profile`.
fn png(side: u32, profile: Vec<u8>) -> Vec<u8> {
    let mut file = Vec::new();
    let mut encoder = PngEncoder::new(&mut file);
    if !profile.is_empty() {
        encoder.set_icc_profile(profile).unwrap();
    }
    let light = vec![255; (side * side) as usize];
    encoder
        .write_image(&light, side, side, image::ExtendedColorType::L8)
        .unwrap();
    file
}

/// `file`, a PNG, with a chunk `name` of `body` before its pixels.
fn with_chunk(file: &[u8], name: [u8; 4], body: &[u8]) -> Vec<u8> {
    // the signature, and the header chunk
    let (header, rest) = file.split_at(8 + 12 + 13);
    [header, &png_chunk(name, body), rest].concat()
}

/// A chunk of a PNG file.
fn png_chunk(name: [u8; 4], body: &[u8]) -> Vec<u8> {
    let mut crc = u32::MAX;
    for &byte in name.iter().chain(body) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0_u32.wrapping_sub(crc & 1));
        }
    }
    let size = u32::try_from(body.len()).unwrap().to_be_bytes();
    [size.as_slice(), &name, body, &(!crc).to_be_bytes()].concat()
}

/// A PNG of `colours` bytes of palette: the light one, whose bytes name a
/// colour each.
fn of_a_palette(colours: usize) -> Vec<u8> {
    let light = with_chunk(&png(16, Vec::new()), *b"PLTE", &vec![9; colours]);
    let mut header: Vec<u8> = light[16..29].to_vec();
    header[9] = 3;
    [&light[..8], &png_chunk(*b"IHDR", &header), &light[33..]].concat()
}

#[test]
fn a_palette_that_ends_inside_a_colour_is_refused() {
    for whole in [3, 48, 768] {
        let (said, _) = scan(&of_a_palette(whole), Limits::default());
        assert_eq!(said.unwrap().detections.len(), 0, "{whole} bytes");
    }
    // the decoder stops the program on each of these
    for cut in [4, 5, 47, 767] {
        let far = with_chunk(&of_a_palette(cut), *b"tEXt", b"Comment\0far");
        for file in [of_a_palette(cut), far] {
            let (said, _) = scan(&file, Limits::default());
            let Err(ScanError::InvalidImage { details }) = said else {
                panic!("a palette of {cut} bytes gave {said:?}");
            };
            assert!(details.contains("palette"), "{details}");
        }
    }
}

#[test]
fn a_profile_that_unfolds_is_passed_over_and_the_picture_opens() {
    let file = png(16, vec![0; 64 * MIB]);
    assert!(file.len() < MIB / 8, "{} bytes", file.len());
    for limits in both_limits() {
        let (said, held) = scan(&file, limits);
        assert_eq!(said.unwrap().detections.len(), 0);
        assert!(held < 4 * MIB, "{held} bytes held under {limits:?}");
    }
}

#[test]
fn a_picture_past_the_limits_is_refused_before_its_profile_unfolds() {
    let file = png(16, vec![0; 64 * MIB]);
    let limits = Limits {
        max_dimension: 15,
        ..Limits::default()
    };
    let (said, held) = scan(&file, limits);
    assert!(
        matches!(
            said,
            Err(ScanError::DimensionsExceeded {
                width: 16,
                height: 16,
                max_dimension: 15
            })
        ),
        "{said:?}"
    );
    assert!(held < 4 * MIB, "{held} bytes held");
}

/// The caller already holds the file: what it stores as it is refuses
/// nothing, however long beside its picture.
#[test]
fn a_long_text_refuses_no_picture() {
    let text = [b"Comment\0".as_slice(), &vec![b'a'; 5 * MIB]].concat();
    let once = with_chunk(&png(16, Vec::new()), *b"tEXt", &text);
    let twice = with_chunk(&once, *b"tEXt", &text);
    for file in [once, twice] {
        for limits in both_limits() {
            let (said, _) = scan(&file, limits);
            assert_eq!(said.unwrap().detections.len(), 0);
        }
    }
}

/// A GIF of 16 pixels a side whose only frame says 4,096.
#[test]
fn a_frame_larger_than_its_page_is_refused_before_it_is_held() {
    let page = [16, 0, 16, 0, 0x80, 0, 0];
    let palette = [0, 0, 0, 255, 255, 255];
    let frame = [b',', 0, 0, 0, 0, 0, 16, 0, 16, 0];
    // a clear code and the end of the picture, on three bits each
    let pixels = [2, 1, 0b0010_1100, 0];
    let file = [b"GIF89a".as_slice(), &page, &palette, &frame, &pixels, b";"].concat();
    for limits in both_limits() {
        let (said, held) = scan(&file, limits);
        assert!(
            matches!(said, Err(ScanError::InvalidImage { .. })),
            "{said:?}"
        );
        assert!(held < 4 * MIB, "{held} bytes held under {limits:?}");
    }
}

/// Bytes a pixel an opening holds at the most, all its copies counted: the
/// decoded picture beside the one of 8 bits it is converted to, or beside
/// the planes the scan reads.
const A_PIXEL: usize = 12;

/// A PNG of `side` pixels a side, of four channels of `bits` bits, clear or
/// not.
fn four_channels(side: u32, bits: u8, clear: bool) -> Vec<u8> {
    let (color, bytes) = match bits {
        8 => (image::ExtendedColorType::Rgba8, 4),
        _ => (image::ExtendedColorType::Rgba16, 8),
    };
    let level = if clear { 0x7F } else { 0xFF };
    let pixels = vec![level; (side * side) as usize * bytes];
    let mut file = Vec::new();
    PngEncoder::new(&mut file)
        .write_image(&pixels, side, side, color)
        .unwrap();
    file
}

#[test]
fn an_opening_holds_no_more_than_its_page_takes() {
    const SIDE: u32 = 2_000;
    let pixels = (SIDE * SIDE) as usize;
    let files = [
        ("16 bits, clear", four_channels(SIDE, 16, true)),
        ("16 bits, opaque", four_channels(SIDE, 16, false)),
        ("8 bits, clear", four_channels(SIDE, 8, true)),
        ("8 bits, opaque", four_channels(SIDE, 8, false)),
    ];
    for (name, file) in files {
        let held = opening(&file);
        assert!(
            held <= A_PIXEL * pixels + 3 * file.len() + MIB,
            "{name}: {held} bytes held for {pixels} pixels"
        );
    }
}

/// A picture its caller keeps is held once, as its decoder gave it: opening
/// it takes no more than opening it for a scan, and a scan of it holds its
/// own copies alone.
#[test]
fn a_picture_that_is_kept_is_held_once() {
    const SIDE: u32 = 2_000;
    let pixels = (SIDE * SIDE) as usize;
    let cancel = CancelToken::new();
    cancel.cancel();
    // the bytes a pixel of the picture, and the ones of what a scan makes of
    // it: the planes it reads, and before them four channels of 8 bits where
    // the transparent ones have 16
    for (name, file, picture, copies) in [
        ("16 bits, clear", four_channels(SIDE, 16, true), 8, 10),
        ("16 bits, opaque", four_channels(SIDE, 16, false), 8, 5),
        ("8 bits, clear", four_channels(SIDE, 8, true), 4, 7),
        ("8 bits, opaque", four_channels(SIDE, 8, false), 4, 5),
    ] {
        let before = HELD.get();
        let (opened, most) = kept(&file);
        let held = HELD.get() - before;
        assert!(
            most <= picture * pixels + 3 * file.len() + MIB,
            "{name}: {most} bytes to open {pixels} pixels"
        );
        assert!(
            (picture * pixels..=picture * pixels + 1_024).contains(&held),
            "{name}: {held} bytes kept for {pixels} pixels"
        );
        let before = HELD.get();
        MOST.set(before);
        let said = Scanner::default().scan_cancellable(ImageInput::opened(&opened), &cancel);
        assert!(matches!(said, Err(ScanError::Cancelled)), "{said:?}");
        let most = MOST.get() - before;
        assert!(
            most <= copies * pixels + 1_024,
            "{name}: {most} bytes to scan {pixels} pixels that are held"
        );
        assert_eq!(HELD.get(), before, "{name}");
    }
}

/// A chunk of a WebP file, on an even number of bytes.
fn webp_chunk(name: [u8; 4], body: &[u8]) -> Vec<u8> {
    let size = u32::try_from(body.len()).unwrap().to_le_bytes();
    let mut chunk = [name.as_slice(), &size, body].concat();
    chunk.resize(chunk.len().next_multiple_of(2), 0);
    chunk
}

/// A WebP of `chunks` behind a page of `side` pixels a side.
fn webp(flags: u8, side: u32, chunks: &[Vec<u8>]) -> Vec<u8> {
    let flags = [flags, 0, 0, 0];
    let header = [flags.as_slice(), &less_one(side), &less_one(side)].concat();
    let all = [webp_chunk(*b"VP8X", &header), chunks.concat()].concat();
    let length = u32::try_from(4 + all.len()).unwrap().to_le_bytes();
    [b"RIFF".as_slice(), &length, b"WEBP", &all].concat()
}

/// A side as a page and a frame say it: on 24 bits, less one.
fn less_one(side: u32) -> [u8; 3] {
    let [low, middle, high, _] = (side - 1).to_le_bytes();
    [low, middle, high]
}

/// A lossy picture that says `side` pixels a side: a key frame that is
/// shown, whose partitions are zeros. It decodes to one even grey.
fn lossy(side: u16) -> Vec<u8> {
    let first = 1_024 + u32::from(side) * 16;
    let [t0, t1, t2, _] = (first << 5 | 1 << 4).to_le_bytes();
    let [low, high] = side.to_le_bytes();
    let header = [t0, t1, t2, 0x9d, 0x01, 0x2a, low, high, low, high];
    [header.as_slice(), &vec![0; 2 * first as usize]].concat()
}

/// A frame of `side` pixels a side, of `chunks`, at the corner of its page.
fn frame(side: u32, chunks: &[Vec<u8>]) -> Vec<u8> {
    let corner = [0; 6];
    let time = [40, 0, 0, 0];
    let header = [corner.as_slice(), &less_one(side), &less_one(side), &time].concat();
    webp_chunk(*b"ANMF", &[header, chunks.concat()].concat())
}

const ANIMATED: u8 = 0b10;
const WITH_ALPHA: u8 = 0b1_0000;

/// One WebP a way to hold a lossy picture of `side` pixels a side in `page`:
/// on its page, in a frame, in a frame behind its alpha plane.
fn a_page_that_holds(page: u32, side: u16) -> [(&'static str, Vec<u8>); 3] {
    let picture = || webp_chunk(*b"VP8 ", &lossy(side));
    let clock = || webp_chunk(*b"ANIM", &[0; 6]);
    let alpha = || webp_chunk(*b"ALPH", &vec![0; 1 + (page * page) as usize]);
    let animated =
        |flags, chunks: &[Vec<u8>]| webp(ANIMATED | flags, page, &[clock(), frame(page, chunks)]);
    [
        ("page", webp(0, page, &[picture()])),
        ("frame", animated(0, &[picture()])),
        ("alpha", animated(WITH_ALPHA, &[alpha(), picture()])),
    ]
}

#[test]
fn a_webp_that_holds_the_picture_it_says_opens() {
    for (name, file) in a_page_that_holds(16, 16) {
        let (said, _) = scan(&file, Limits::default());
        assert_eq!(said.unwrap().detections.len(), 0, "{name}");
    }
}

#[test]
fn a_picture_that_is_not_the_size_of_its_webp_is_refused_before_it_is_held() {
    // smaller ones too: behind the alpha plane of a frame the decoder takes
    // any size, and stops the program past the end of a row
    for side in [0, 1, 15, 17, 32, 4_096] {
        for (name, file) in a_page_that_holds(16, side) {
            for limits in both_limits() {
                let (said, held) = scan(&file, limits);
                assert!(
                    matches!(said, Err(ScanError::InvalidImage { .. })),
                    "{name} {side}: {said:?}"
                );
                assert!(held < MIB, "{name} {side}: {held} bytes held");
            }
        }
    }
}

/// The search for the picture has an end of its own: a picture behind more
/// chunks than any encoder writes is refused, not let through.
#[test]
fn a_webp_whose_picture_is_far_behind_is_refused() {
    let empty = webp_chunk(*b"none", &[]);
    let picture = webp_chunk(*b"VP8 ", &lossy(16));
    let near = webp(0, 16, &[empty.repeat(1_000), picture.clone()]);
    let (said, _) = scan(&near, Limits::default());
    assert_eq!(said.unwrap().detections.len(), 0);
    let far = webp(0, 16, &[empty.repeat(1 << 20), picture]);
    let (said, held) = scan(&far, Limits::default());
    assert!(
        matches!(said, Err(ScanError::InvalidImage { .. })),
        "{said:?}"
    );
    assert!(held < MIB, "{held} bytes held");
}

#[test]
fn a_webp_opens_within_what_its_page_takes() {
    const SIDE: u16 = 2_000;
    let pixels = usize::from(SIDE) * usize::from(SIDE);
    for (name, file) in a_page_that_holds(u32::from(SIDE), SIDE) {
        let held = opening(&file);
        assert!(
            held <= A_PIXEL * pixels + 3 * file.len() + MIB,
            "{name}: {held} bytes held for {pixels} pixels"
        );
    }
}

/// The orientation of a picture is asked beside its pixels: the chunk that
/// says it is read where it lies, whatever size it says.
#[test]
fn asking_the_orientation_of_a_picture_holds_nothing_more() {
    const WITH_EXIF: u8 = 0b1000;
    let picture = webp_chunk(*b"VP8 ", &lossy(16));
    let mut exif = webp_chunk(
        *b"EXIF",
        b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0",
    );
    for says in [22, 1 << 20, u32::MAX - 1] {
        exif[4..8].copy_from_slice(&says.to_le_bytes());
        let (opened, held) = kept(&webp(WITH_EXIF, 16, &[picture.clone(), exif.clone()]));
        assert_eq!(opened.orientation(), 6, "{says} bytes");
        assert!(held < MIB, "{says} bytes said, {held} held");
    }
}
