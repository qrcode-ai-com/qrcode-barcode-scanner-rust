//! A picture the scanner opened (`Scanner::open`) stands for its bytes: the
//! same report, the same refusals, the same limits, budget and cancellation,
//! and the pixels any decoder gives (02-profiles § Anti-DoS limits). What it
//! holds in memory is in `opening_memory.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{DynamicImage, ImageFormat};
use pretty_assertions::assert_eq;
use qrcode_barcode_scanner::{
    AlphaBackground, CancelToken, ImageInput, Limits, OpenedImage, ScanConfig, ScanError,
    ScanProfile, ScanReport, Scanner,
};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(fixtures().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Every picture of the public fixtures, by its name.
fn pictures() -> Vec<(String, Vec<u8>)> {
    let root = fixtures();
    let mut folders = vec![root.clone()];
    let mut found = Vec::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            let picture = path
                .extension()
                .is_some_and(|kind| ["png", "jpg", "webp"].iter().any(|&read| kind == read));
            if path.is_dir() {
                folders.push(path);
            } else if picture {
                let name = path.strip_prefix(&root).unwrap().display().to_string();
                found.push((name, std::fs::read(&path).unwrap()));
            }
        }
    }
    found.sort();
    for kind in [".png", ".jpg", ".webp"] {
        assert!(found.iter().any(|(name, _)| name.ends_with(kind)), "{kind}");
    }
    assert!(found.len() > 150, "{} pictures", found.len());
    found
}

/// `config` without a budget, whose cut would depend on the machine.
fn unbounded(config: ScanConfig) -> Scanner {
    let mut config = config;
    config.budget_ms = None;
    with(config, Limits::default())
}

fn with(config: ScanConfig, limits: Limits) -> Scanner {
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .limits(limits)
        .build()
}

/// A report as it is written, its durations left out: the one part of it two
/// scans of the same bytes do not share.
fn written(mut report: ScanReport) -> String {
    report.trace.total_ms = 0.0;
    for stage in &mut report.trace.stages {
        stage.ms = 0.0;
    }
    serde_json::to_string(&report).unwrap()
}

/// Run `work` on each of `items`, on every core of the machine.
fn on_every_core<T: Sync>(items: &[T], work: impl Fn(&T) + Sync) {
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..cores {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    work(item);
                }
            });
        }
    });
}

/// The report of `bytes` is the one of the picture opened from them.
fn assert_same_report(scanner: &Scanner, name: &str, bytes: &[u8]) -> String {
    let of_bytes = written(scanner.scan(ImageInput::encoded(bytes)).unwrap());
    let picture = scanner.open(bytes).unwrap();
    let of_picture = written(scanner.scan(ImageInput::opened(&picture)).unwrap());
    assert_eq!(of_picture, of_bytes, "{name}");
    of_bytes
}

fn every_fixture_gives_the_same_report(config: ScanConfig) {
    let scanner = unbounded(config);
    let (read, described) = (AtomicUsize::new(0), AtomicUsize::new(0));
    on_every_core(&pictures(), |(name, bytes)| {
        let report = assert_same_report(&scanner, name, bytes);
        if !report.starts_with("{\"detections\":[]") {
            read.fetch_add(1, Ordering::Relaxed);
        }
        // read from the pixels again, once the codes are known
        if report.contains("\"surface\":{") {
            described.fetch_add(1, Ordering::Relaxed);
        }
    });
    // two reports of nothing are the same too
    let (read, described) = (read.into_inner(), described.into_inner());
    assert!(read > 100, "{read} pictures with a code");
    assert!(described > 30, "{described} pictures with a surface");
}

#[test]
fn a_picture_gives_the_report_of_its_bytes_in_full() {
    every_fixture_gives_the_same_report(ScanConfig::full());
}

#[test]
fn a_picture_gives_the_report_of_its_bytes_in_fast() {
    every_fixture_gives_the_same_report(ScanConfig::fast());
}

#[test]
fn a_picture_gives_the_report_of_its_bytes_in_frame() {
    every_fixture_gives_the_same_report(ScanConfig::frame());
}

/// A QR Code of dark red on pale green, whose gray depends on the weights it
/// is made with. Behind its light part there is nothing when `clear`.
fn red_on_green(clear: bool) -> DynamicImage {
    let code = qrcode::QrCode::new(b"https://qrcode-ai.com").unwrap();
    let dark = code.to_colors();
    let modules = u32::try_from(code.width()).unwrap();
    let side = (modules + 8) * 6;
    let picture = image::RgbaImage::from_fn(side, side, |x, y| {
        let (x, y) = ((x / 6).wrapping_sub(4), (y / 6).wrapping_sub(4));
        let inside = x < modules && y < modules;
        if inside && dark[(y * modules + x) as usize] == qrcode::Color::Dark {
            image::Rgba([0x90, 0x20, 0x30, 0xFF])
        } else {
            image::Rgba([0xC0, 0xF0, 0xC8, if clear { 0 } else { 0xFF }])
        }
    });
    DynamicImage::ImageRgba8(picture)
}

/// The picture in every kind of pixels a decoder of the scanner gives, in a
/// file of a format that keeps them.
fn in_every_kind_of_pixels() -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    for clear in [false, true] {
        let drawn = red_on_green(clear);
        for (kind, format, picture) in [
            ("gray", ImageFormat::Png, drawn.to_luma8().into()),
            (
                "gray, alpha",
                ImageFormat::Png,
                drawn.to_luma_alpha8().into(),
            ),
            ("colour", ImageFormat::Png, drawn.to_rgb8().into()),
            ("colour, alpha", ImageFormat::Png, drawn.to_rgba8().into()),
            ("gray, 16 bits", ImageFormat::Png, drawn.to_luma16().into()),
            (
                "gray, alpha, 16 bits",
                ImageFormat::Png,
                drawn.to_luma_alpha16().into(),
            ),
            ("colour, 16 bits", ImageFormat::Png, drawn.to_rgb16().into()),
            (
                "colour, alpha, 16 bits",
                ImageFormat::Png,
                drawn.to_rgba16().into(),
            ),
            ("gray", ImageFormat::Jpeg, drawn.to_luma8().into()),
            ("colour", ImageFormat::Jpeg, drawn.to_rgb8().into()),
            ("colour", ImageFormat::WebP, drawn.to_rgb8().into()),
            ("colour, alpha", ImageFormat::WebP, drawn.to_rgba8().into()),
            ("colour, alpha", ImageFormat::Gif, drawn.to_rgba8().into()),
        ] {
            let picture: DynamicImage = picture;
            files.push((
                format!("{format:?}, {kind}, clear {clear}"),
                file_of(&picture, format),
            ));
        }
    }
    files
}

fn file_of(picture: &DynamicImage, format: ImageFormat) -> Vec<u8> {
    let mut file = Cursor::new(Vec::new());
    picture.write_to(&mut file, format).unwrap();
    file.into_inner()
}

#[test]
fn every_kind_of_pixels_gives_the_report_of_its_bytes_over_every_background() {
    for alpha_background in [
        AlphaBackground::Auto,
        AlphaBackground::White,
        AlphaBackground::Black,
        AlphaBackground::Custom([0x20, 0x90, 0x60]),
        AlphaBackground::None,
    ] {
        let mut config = ScanConfig::full();
        config.alpha_background = alpha_background;
        let scanner = unbounded(config);
        on_every_core(&in_every_kind_of_pixels(), |(name, bytes)| {
            let name = format!("{name}, over {alpha_background:?}");
            let report = assert_same_report(&scanner, &name, bytes);
            // the clear ones are laid over the background, where one is asked
            let laid = alpha_background != AlphaBackground::None
                && name.contains("alpha")
                && name.contains("clear true");
            assert_eq!(report.contains("\"alpha\":{"), laid, "{name}");
            // the ones with something behind the code are read
            if name.contains("clear false") {
                assert!(report.contains("https://qrcode-ai.com"), "{name}");
            }
        });
    }
}

#[test]
fn the_pixels_are_the_ones_of_a_plain_decoder() {
    let mut files = pictures();
    files.extend(in_every_kind_of_pixels());
    let scanner = Scanner::default();
    on_every_core(&files, |(name, bytes)| {
        let plain = image::load_from_memory(bytes).unwrap().to_rgba8();
        let picture = scanner.open(bytes).unwrap();
        assert_eq!(
            (picture.width(), picture.height()),
            plain.dimensions(),
            "{name}"
        );
        // a plain comparison: the difference of two pictures helps nobody
        assert!(picture.to_rgba8() == plain.into_raw(), "{name}");
    });
}

/// What `open` says of `bytes`, and what a scan of them says.
fn refusals(scanner: &Scanner, bytes: &[u8]) -> [Option<ScanError>; 2] {
    [
        scanner.open(bytes).err(),
        scanner.scan(ImageInput::encoded(bytes)).err(),
    ]
}

#[test]
fn a_file_a_scan_refuses_does_not_open_and_says_the_same() {
    let png = fixture("clean/gen_v5_q.png");
    let jpeg = fixture("degraded/exif6-rotated-qr.jpg");
    let scanner = Scanner::default();
    for bytes in [
        &b""[..],
        b"not an image",
        b"%PDF-1.4\n",
        b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
        b"\0\0\0\x20ftypheic\0\0\0\0mif1MiHEheic",
        b"GIF89a",
        &png[..60],
        &png[..png.len() / 2],
        &jpeg[..40],
    ] {
        let [of_open, of_scan] = refusals(&scanner, bytes).map(Option::unwrap);
        assert_eq!(of_open.code(), "QRS-001");
        assert_eq!(of_open.to_string(), of_scan.to_string());
    }
}

#[test]
fn the_limits_and_the_options_are_asked_as_a_scan_asks_them() {
    let png = fixture("clean/gen_v5_q.png");
    let side = Scanner::default().open(&png).unwrap().width();
    let mut unfit = ScanConfig::fast();
    unfit.pyramid_side = 0;
    let limits = |max_dimension, max_pixels| Limits {
        max_dimension,
        max_pixels,
    };
    let area = u64::from(side) * u64::from(side);
    for (config, limits, code) in [
        (ScanConfig::fast(), limits(side, area), None),
        (ScanConfig::fast(), limits(side - 1, area), Some("QRS-002")),
        (ScanConfig::fast(), limits(side, area - 1), Some("QRS-003")),
        (ScanConfig::fast(), limits(0, area), Some("QRS-006")),
        (ScanConfig::fast(), limits(side, 0), Some("QRS-006")),
        (unfit, limits(side, area), Some("QRS-006")),
    ] {
        let scanner = with(config, limits);
        let said = refusals(&scanner, &png).map(|error| error.map(|error| error.code()));
        assert_eq!(said, [code, code], "{limits:?}");
        // a picture another scanner opened, under limits of its own
        let picture = Scanner::default().open(&png).unwrap();
        let again = scanner.scan(ImageInput::opened(&picture));
        assert_eq!(again.err().map(|error| error.code()), code, "{limits:?}");
    }
    // an option outside its domain is said before the bytes are looked at
    let error = with(ScanConfig::fast(), limits(0, area))
        .open(b"not an image")
        .unwrap_err();
    assert_eq!(error.code(), "QRS-006");
}

#[test]
fn the_budget_and_the_cancellation_hold() {
    let bytes = fixture("artistic/blob-style-monkey-logo.webp");
    let whole = unbounded(ScanConfig::full());
    let picture = whole.open(&bytes).unwrap();

    // a budget that is over before the first stage: the cut does not depend
    // on the machine
    let mut config = ScanConfig::full();
    config.budget_ms = Some(0);
    let cut = with(config, Limits::default());
    let report = cut.scan(ImageInput::opened(&picture)).unwrap();
    assert_eq!(report.trace.budget_exhausted, Some(true));
    assert_eq!(
        written(report),
        written(cut.scan(ImageInput::encoded(&bytes)).unwrap())
    );

    let cancel = CancelToken::new();
    cancel.cancel();
    let stopped = whole.scan_cancellable(ImageInput::opened(&picture), &cancel);
    assert!(matches!(stopped, Err(ScanError::Cancelled)), "{stopped:?}");

    // neither one left anything in the picture
    assert_eq!(
        written(whole.scan(ImageInput::opened(&picture)).unwrap()),
        written(whole.scan(ImageInput::encoded(&bytes)).unwrap())
    );
}

#[test]
fn two_threads_read_one_opening() {
    fn shared<T: Send + Sync>(_: &T) {}
    let bytes = fixture("undrawn/codabar-21-in-drawn-frames.webp");
    let scanners = [ScanConfig::full(), ScanConfig::frame()].map(unbounded);
    let picture = scanners[0].open(&bytes).unwrap();
    shared(&picture);
    std::thread::scope(|scope| {
        for scanner in &scanners {
            scope.spawn(|| {
                let of_picture = scanner.scan(ImageInput::opened(&picture)).unwrap();
                let of_bytes = scanner.scan(ImageInput::encoded(&bytes)).unwrap();
                assert_eq!(written(of_picture), written(of_bytes));
            });
        }
    });
    // and a batch, which shares it between the threads of its own pool
    let both = scanners[1].scan_batch(&[
        ImageInput::opened(&picture),
        ImageInput::encoded(&bytes),
        ImageInput::opened(&picture),
    ]);
    let [first, bytes, last] = both
        .try_into()
        .map(|reports: [_; 3]| reports.map(|report: Result<_, _>| written(report.unwrap())))
        .unwrap();
    assert_eq!([&first, &last], [&bytes, &bytes]);
}

/// EXIF data that say `orientation`, in either order of bytes, behind a tag
/// that says something else.
fn exif(orientation: u16, little: bool) -> Vec<u8> {
    let two = |value: u16| {
        if little {
            value.to_le_bytes()
        } else {
            value.to_be_bytes()
        }
    };
    let four = |value: u32| {
        if little {
            value.to_le_bytes()
        } else {
            value.to_be_bytes()
        }
    };
    let tag =
        |name: u16, value: u16| [&two(name)[..], &two(3), &four(1), &two(value), &[0, 0]].concat();
    [
        if little { b"II" } else { b"MM" },
        &two(42)[..],
        &four(8),
        &two(2),
        &tag(0x0100, 7),
        &tag(0x0112, orientation),
        &four(0),
    ]
    .concat()
}

/// `file`, a PNG, with `body` in a chunk `name`: before its pixels, or after.
fn png_with(file: &[u8], name: [u8; 4], body: &[u8], after: bool) -> Vec<u8> {
    let mut crc = u32::MAX;
    for &byte in name.iter().chain(body) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & 0_u32.wrapping_sub(crc & 1));
        }
    }
    let size = u32::try_from(body.len()).unwrap().to_be_bytes();
    // the signature and the header chunk, or all but the end chunk
    let (head, tail) = file.split_at(if after { file.len() - 12 } else { 33 });
    [head, &size, &name, body, &(!crc).to_be_bytes(), tail].concat()
}

/// `file`, a JPEG, with a segment of EXIF data first.
fn jpeg_with(file: &[u8], exif: &[u8]) -> Vec<u8> {
    let size = u16::try_from(exif.len() + 8).unwrap().to_be_bytes();
    [
        &file[..2],
        &[0xFF, 0xE1],
        &size,
        b"Exif\0\0",
        exif,
        &file[2..],
    ]
    .concat()
}

/// `file`, a WebP of one lossless picture, behind a page of `side` pixels a
/// side, and before a chunk of EXIF data that says it holds `says` bytes.
fn webp_with(file: &[u8], side: u32, exif: &[u8], says: u32) -> Vec<u8> {
    const HAS_EXIF: u8 = 0b1000;
    let [s0, s1, s2, _] = (side - 1).to_le_bytes();
    let page = [HAS_EXIF, 0, 0, 0, s0, s1, s2, s0, s1, s2];
    let all = [
        &b"WEBPVP8X"[..],
        &10_u32.to_le_bytes(),
        &page,
        &file[12..],
        b"EXIF",
        &says.to_le_bytes(),
        exif,
    ]
    .concat();
    let length = u32::try_from(all.len()).unwrap().to_le_bytes();
    [b"RIFF", &length[..], &all].concat()
}

/// The size of `exif`, as a chunk says it.
fn whole(exif: &[u8]) -> u32 {
    u32::try_from(exif.len()).unwrap()
}

/// `drawn` in a file of each format that can state an orientation, saying
/// `orientation`.
fn stating(drawn: &DynamicImage, orientation: u16) -> Vec<(&'static str, Vec<u8>)> {
    let png = file_of(drawn, ImageFormat::Png);
    let jpeg = file_of(drawn, ImageFormat::Jpeg);
    let webp = file_of(drawn, ImageFormat::WebP);
    let [big, little] = [false, true].map(|little| exif(orientation, little));
    let named = [&b"Exif\0\0"[..], &big].concat();
    let side = drawn.width();
    vec![
        ("png", png_with(&png, *b"eXIf", &big, false)),
        ("png, after", png_with(&png, *b"eXIf", &little, true)),
        ("jpeg", jpeg_with(&jpeg, &little)),
        ("jpeg, big end first", jpeg_with(&jpeg, &big)),
        ("webp", webp_with(&webp, side, &little, whole(&little))),
        ("webp, named", webp_with(&webp, side, &named, whole(&named))),
    ]
}

#[test]
fn the_orientation_of_a_file_is_said_and_never_applied() {
    let drawn: DynamicImage = red_on_green(false).to_rgb8().into();
    let scanner = unbounded(ScanConfig::fast());
    let plain = file_of(&drawn, ImageFormat::Png);
    let upright = written(scanner.scan(ImageInput::encoded(&plain)).unwrap());
    for orientation in 1..=8 {
        for (name, file) in stating(&drawn, orientation) {
            let picture = scanner.open(&file).unwrap();
            assert_eq!(u16::from(picture.orientation()), orientation, "{name}");
            assert_same_report(&scanner, name, &file);
            if !name.starts_with("jpeg") {
                assert!(picture.to_rgba8() == drawn.to_rgba8().into_raw(), "{name}");
                let report = scanner.scan(ImageInput::opened(&picture)).unwrap();
                assert_eq!(written(report), upright, "{name}");
            }
        }
    }
    // a photograph, stored on its side
    let photograph = fixture("degraded/exif6-rotated-qr.jpg");
    let picture = scanner.open(&photograph).unwrap();
    assert_eq!(picture.orientation(), 6);
    let stored = image::load_from_memory(&photograph).unwrap();
    assert_eq!(
        (picture.width(), picture.height()),
        (stored.width(), stored.height())
    );
}

#[test]
fn a_file_that_states_no_orientation_is_upright_and_opens() {
    let drawn: DynamicImage = red_on_green(false).to_rgb8().into();
    let png = file_of(&drawn, ImageFormat::Png);
    let webp = file_of(&drawn, ImageFormat::WebP);
    let side = drawn.width();
    let six = exif(6, true);
    let mut files = vec![
        ("gif", file_of(&drawn, ImageFormat::Gif)),
        ("png", png.clone()),
        ("jpeg", file_of(&drawn, ImageFormat::Jpeg)),
        ("webp", webp.clone()),
        ("a text", png_with(&png, *b"tEXt", b"eXIf\0eXIf", false)),
        (
            "past the end",
            [&png[..], &png_with(&png, *b"eXIf", &six, false)[33..]].concat(),
        ),
        ("no data", png_with(&png, *b"eXIf", b"", false)),
        (
            "cut",
            png_with(&png, *b"eXIf", &six[..six.len() - 9], false),
        ),
        ("cut, webp", webp_with(&webp, side, &six[..20], 20)),
        // the chunk ends before the number, whatever the file goes on with
        ("short, webp", webp_with(&webp, side, &six, 20)),
    ];
    for orientation in [0, 9, 256, 262, u16::MAX] {
        files.extend(stating(&drawn, orientation));
    }
    let scanner = unbounded(ScanConfig::frame());
    for (name, file) in files {
        assert_eq!(scanner.open(&file).unwrap().orientation(), 1, "{name}");
        assert_same_report(&scanner, name, &file);
    }
    // more than the file holds: read to its end
    let long = webp_with(&webp, side, &six, u32::MAX - 1);
    assert_eq!(scanner.open(&long).unwrap().orientation(), 6);
}

#[test]
fn a_picture_is_not_printed_with_its_pixels() {
    let picture: OpenedImage = Scanner::default()
        .open(&fixture("degraded/exif6-rotated-qr.jpg"))
        .unwrap();
    let (width, height) = (picture.width(), picture.height());
    let said = format!("OpenedImage {{ width: {width}, height: {height}, orientation: 6, .. }}");
    assert_eq!(format!("{picture:?}"), said);
    assert_eq!(
        format!("{:?}", ImageInput::opened(&picture)),
        format!("Opened({said})")
    );
}
