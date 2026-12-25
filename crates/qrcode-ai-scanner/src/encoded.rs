//! Opening an encoded picture within the caller's [`Limits`]: what the
//! decoders may hold follows from the size of the file and the size of the
//! picture it states, never from what a part of the file unfolds to
//! (02-profiles § Anti-DoS limits).

use std::borrow::Cow;
use std::io::Cursor;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};

use crate::error::{Result, ScanError};
use crate::input::{Limits, validate_dims};

/// Bytes a decoder may hold for the file itself, past [`FILE_HELD`] times its
/// size: the lines and tables of a small picture, and a colour profile. One
/// that unfolds past what is left is passed over by the PNG decoder, and the
/// picture opens without it: the scanner reads no profile.
const HELD_ANYWAY: u64 = 1 << 20;

/// Times the size of a file its decoder may hold for the parts it stores as
/// they are: the PNG decoder counts a text twice in the buffer it grows by
/// doubling, and once in what it keeps. A picture is never refused for a long
/// text, which the caller already holds.
const FILE_HELD: u64 = 3;

/// Bytes a pixel takes at the most in a decoded picture: four channels of 16
/// bits, or a page and a frame of four channels of 8 bits.
const PIXEL_HELD: u64 = 8;

#[cfg(test)]
thread_local! {
    /// Test-only: while true, the decoder of a picture panics.
    static BROKEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The picture `bytes` hold, its size asked before its pixels.
///
/// A decoder that panics reads nothing, as an engine that does. Two kinds of
/// broken file are known to make one panic and are refused before it
/// ([`webp_picture_fits`], [`png_palette_is_whole`]): the boundary here is
/// for the ones nobody knows. A binding through a C interface has no other
/// place for it, since a panic that reaches the interface ends the process.
/// Nothing half written is left behind: the decoder and its buffers live in
/// the call and are dropped with it, and it writes no state another call
/// reads. What the panic prints is the caller's hook to say. A build whose
/// panics abort has no such boundary, here as around the engines.
///
/// # Errors
/// [`ScanError::InvalidImage`] where no decoder reads it, it asks for more
/// than its size takes or its decoder panics, and the errors of
/// [`validate_dims`].
pub(crate) fn decoded(bytes: &[u8], limits: &Limits) -> Result<DynamicImage> {
    crate::engine::run_isolated(|| read(bytes, limits))
        .unwrap_or_else(|| Err(unreadable(&"its decoder failed on it")))
}

/// [`decoded`], a panic of the decoder going to the caller.
fn read(bytes: &[u8], limits: &Limits) -> Result<DynamicImage> {
    #[cfg(test)]
    assert!(!BROKEN.get(), "a decoder broken by the test");
    let mut held = image::Limits::no_limits();
    held.max_alloc = Some(held_for_the_file(bytes));
    let (width, height) = opened(bytes, held.clone())?
        .into_dimensions()
        .map_err(|e| unreadable(&e))?;
    let pixels = validate_dims(width, height, limits)?;
    webp_picture_fits(bytes)?;
    png_palette_is_whole(bytes)?;
    // the second reading is held to the size the first one was told
    held.max_image_width = Some(width);
    held.max_image_height = Some(height);
    held.max_alloc = Some(
        pixels
            .saturating_mul(PIXEL_HELD)
            .saturating_add(held_for_the_file(bytes)),
    );
    opened(bytes, held)?.decode().map_err(|e| unreadable(&e))
}

/// The orientation the EXIF data of `bytes` ask for, as they number it: 1 to
/// 8, and 1, upright, where they ask for none, as in a file without such data
/// or with a number that names nothing. It is asked of a file [`decoded`] has
/// opened, and refuses nothing.
pub(crate) fn orientation(bytes: &[u8]) -> u8 {
    crate::engine::run_isolated(|| {
        let exif = exif(bytes)?;
        // a WebP may keep the name a JPEG gives these bytes
        Orientation::from_exif_chunk(exif.strip_prefix(b"Exif\0\0").unwrap_or(&exif))
    })
    .flatten()
    .unwrap_or(Orientation::NoTransforms)
    .to_exif()
}

/// The EXIF data of `bytes`. A PNG and a WebP keep them in a chunk, read
/// where it lies and never past the end of the file, whatever size it says; a
/// JPEG in a segment of 64 KiB at the most, which its decoder finds.
fn exif(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    match image::guess_format(bytes).ok()? {
        ImageFormat::Png => {
            let mut rest = bytes.get(8..)?;
            loop {
                let (&size, from) = rest.split_first_chunk()?;
                let size = usize::try_from(u32::from_be_bytes(size)).unwrap_or(usize::MAX);
                let (name, held) = from.split_first_chunk()?;
                match name {
                    b"eXIf" => return Some(Cow::Borrowed(&held[..size.min(held.len())])),
                    b"IEND" => return None,
                    // what the chunk holds, its check sum
                    _ => rest = held.get(size.saturating_add(4)..)?,
                }
            }
        }
        ImageFormat::WebP => {
            let mut rest = bytes.get(12..)?;
            loop {
                let chunk = chunk(rest)?;
                if chunk.name == *b"EXIF" {
                    let held = chunk.size.min(chunk.from.len());
                    return Some(Cow::Borrowed(&chunk.from[..held]));
                }
                rest = chunk.next();
            }
        }
        ImageFormat::Jpeg => {
            let mut held = image::Limits::no_limits();
            held.max_alloc = Some(held_for_the_file(bytes));
            let mut decoder = opened(bytes, held).ok()?.into_decoder().ok()?;
            decoder.exif_metadata().ok()?.map(Cow::Owned)
        }
        _ => None,
    }
}

/// What a decoder may hold before it says the size of the picture.
fn held_for_the_file(bytes: &[u8]) -> u64 {
    u64::try_from(bytes.len())
        .unwrap_or(u64::MAX)
        .saturating_mul(FILE_HELD)
        .saturating_add(HELD_ANYWAY)
}

/// Chunks of a WebP looked at for its picture. A file has it among its first
/// ones, after a colour profile, an animation header or an alpha plane.
const CHUNKS_BEFORE_THE_PICTURE: usize = 1_024;

/// Refuse a WebP whose lossy picture says another size than the page, or the
/// frame of an animation, that holds it. The decoder's size is the page's,
/// and it makes room for the picture's own and reads it whole before it
/// compares the two; behind the alpha plane of a frame it never does, and
/// panics at the end of one or the other. Of an animation the first frame
/// alone is read. A lossless picture is compared before it is read, and a
/// file without a page says its size once.
///
/// # Errors
/// [`ScanError::InvalidImage`] for such a picture, and for one that is not
/// among the first [`CHUNKS_BEFORE_THE_PICTURE`].
fn webp_picture_fits(bytes: &[u8]) -> Result<()> {
    if !(bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP")) {
        return Ok(());
    }
    let Some(page) = chunk(&bytes[12..]).filter(|first| first.name == *b"VP8X") else {
        return Ok(());
    };
    let [flags, _, _, _, size @ ..] = page.from else {
        return Ok(());
    };
    let animated = flags & 0b10 != 0;
    let mut rest = page.next();
    for _ in 0..CHUNKS_BEFORE_THE_PICTURE {
        // a file that ends first has no picture: its decoder says so
        let Some(chunk) = chunk(rest) else {
            return Ok(());
        };
        match &chunk.name {
            b"VP8 " if !animated => return lossy_picture_fits(chunk.from, size),
            b"VP8L" if !animated => return Ok(()),
            b"ANMF" if animated => return first_frame_fits(chunk.from),
            _ => rest = chunk.next(),
        }
    }
    Err(unreadable(&"no picture among the first chunks of the WebP"))
}

/// [`webp_picture_fits`] for the frame of an animation at `from`: its place,
/// its size, its duration and its flags, then its picture, which an alpha
/// plane may precede.
fn first_frame_fits(from: &[u8]) -> Result<()> {
    let (Some(size), Some(first)) = (from.get(6..), from.get(16..).and_then(chunk)) else {
        return Ok(());
    };
    match &first.name {
        b"VP8 " => lossy_picture_fits(first.from, size),
        // whatever the chunk after the alpha plane is called, it is read as
        // a lossy picture
        b"ALPH" => match chunk(first.next()) {
            Some(picture) => lossy_picture_fits(picture.from, size),
            None => Ok(()),
        },
        _ => Ok(()),
    }
}

/// Refuse the lossy picture at `picture` when it says another size than the
/// one at `held`, two numbers of 24 bits, each one less than the size. A
/// picture too short to say its size is its decoder's to refuse.
fn lossy_picture_fits(picture: &[u8], held: &[u8]) -> Result<()> {
    // a frame tag and a start code, of three bytes each, then the size: 14
    // bits each, under two of scale
    let (Some(&[w0, w1, h0, h1]), Some(&[x0, x1, x2, y0, y1, y2])) = (
        picture.get(6..10).and_then(<[u8]>::first_chunk),
        held.first_chunk(),
    ) else {
        return Ok(());
    };
    let side = |low, high| u32::from(u16::from_le_bytes([low, high]) & 0x3FFF);
    let (width, height) = (side(w0, w1), side(h0, h1));
    let (held_width, held_height) = (
        u32::from_le_bytes([x0, x1, x2, 0]) + 1,
        u32::from_le_bytes([y0, y1, y2, 0]) + 1,
    );
    if (width, height) != (held_width, held_height) {
        return Err(unreadable(&format_args!(
            "a WebP says {held_width}x{held_height} and its picture {width}x{height}"
        )));
    }
    Ok(())
}

/// A chunk of a WebP file.
struct Chunk<'a> {
    name: [u8; 4],
    /// The file from the first byte the chunk holds, to its end: a decoder
    /// reads on past the size a chunk says.
    from: &'a [u8],
    /// Bytes to the next chunk, which starts on an even one.
    size: usize,
}

impl<'a> Chunk<'a> {
    /// The file from the next chunk on.
    fn next(&self) -> &'a [u8] {
        self.from.get(self.size..).unwrap_or_default()
    }
}

/// The chunk at the start of `file`.
fn chunk(file: &[u8]) -> Option<Chunk<'_>> {
    let (&name, rest) = file.split_first_chunk()?;
    let (&size, from) = rest.split_first_chunk()?;
    let size = u32::from_le_bytes(size);
    Some(Chunk {
        name,
        from,
        size: usize::try_from(size.saturating_add(size & 1)).unwrap_or(usize::MAX),
    })
}

/// Refuse a PNG of indexed colours whose palette is no whole number of
/// colours, three bytes each: its decoder panics on the last one.
///
/// The palette comes before the pixels, and a chunk is passed by the length
/// it says: a step is twelve bytes of the file at the least, less work than
/// the decoder's own on the same chunk.
///
/// # Errors
/// [`ScanError::InvalidImage`] for such a palette.
fn png_palette_is_whole(bytes: &[u8]) -> Result<()> {
    // the signature, then the header chunk: its length and its name, the two
    // sides, the bits of a sample and the kind of the colours
    const INDEXED: u8 = 3;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") || bytes.get(25) != Some(&INDEXED) {
        return Ok(());
    }
    let mut rest = &bytes[8..];
    while let Some((&size, from)) = rest.split_first_chunk::<4>() {
        let size = usize::try_from(u32::from_be_bytes(size)).unwrap_or(usize::MAX);
        match from.first_chunk::<4>() {
            Some(b"PLTE") if size % 3 != 0 => {
                return Err(unreadable(&format_args!(
                    "a PNG palette of {size} bytes, three a colour"
                )));
            }
            // a file that has none, or ends first, is its decoder's to refuse
            Some(b"PLTE" | b"IDAT") | None => break,
            // the name, what the chunk holds, its check sum
            Some(_) => rest = from.get(size.saturating_add(8)..).unwrap_or_default(),
        }
    }
    Ok(())
}

/// A reader of `bytes` whose decoder is held to `held`.
fn opened(bytes: &[u8], held: image::Limits) -> Result<ImageReader<Cursor<&[u8]>>> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| unreadable(&e))?;
    if let Some(what) = instead_of_a_picture(bytes, reader.format()) {
        return Err(unreadable(&what));
    }
    reader.limits(held);
    Ok(reader)
}

/// Bytes at the start of a file looked at for what it is: past the comments
/// of a drawing and what may come before a PDF.
const HEAD: usize = 4_096;

/// What a file given for a picture is instead, and what to do with it: two
/// short sentences a person reads on every surface. `format` is what its
/// first bytes say. `None` for a picture in a format read here, and for a
/// file nobody can name, whose reason is the decoder's.
fn instead_of_a_picture(bytes: &[u8], format: Option<ImageFormat>) -> Option<String> {
    let head = &bytes[..bytes.len().min(HEAD)];
    let format = match format {
        Some(format) if format.reading_enabled() => return None,
        Some(format) => *format.extensions_str().first()?,
        None if head.is_empty() => {
            return Some("the file is empty. Copy it or download it again".to_owned());
        }
        None if head.windows(5).any(|at| at == b"%PDF-") => {
            let scan = "Save its page as PNG or JPEG and scan that picture";
            return Some(format!("the file is a PDF document. {scan}"));
        }
        None => match first_tag(head) {
            Some("<svg") => "svg",
            Some(_) => {
                let get = "Download the picture itself";
                return Some(format!("the file is a web page, not a picture. {get}"));
            }
            None => phone_format(head)?,
        },
    };
    Some(format!(
        "the file is in the {} format, which the scanner does not read. Save it as PNG or JPEG \
         first",
        format.to_uppercase()
    ))
}

/// The tag of a drawing or of a page in a text of tags, the first of them:
/// each one may hold the other.
fn first_tag(head: &[u8]) -> Option<&'static str> {
    let text = String::from_utf8_lossy(head).to_ascii_lowercase();
    let blank = |c: char| c.is_whitespace() || c == '\u{feff}';
    if !text.trim_start_matches(blank).starts_with('<') {
        return None;
    }
    ["<svg", "<html", "<!doctype html"]
        .into_iter()
        .filter_map(|tag| Some((text.find(tag)?, tag)))
        .min()
        .map(|(_, tag)| tag)
}

/// The format of a picture in an ISO media file, the one phones save photos
/// in, by the brands it names.
fn phone_format(head: &[u8]) -> Option<&'static str> {
    let (&size, file) = head.split_first_chunk()?;
    let size = usize::try_from(u32::from_be_bytes(size)).ok()?;
    let brands = file.strip_prefix(b"ftyp")?;
    let brands = &brands[..brands.len().min(size.checked_sub(8)?)];
    [
        (b"avif", "avif"),
        (b"heic", "heic"),
        (b"heix", "heic"),
        (b"mif1", "heif"),
        (b"msf1", "heif"),
    ]
    .into_iter()
    .find(|(brand, _)| brands.as_chunks().0.contains(brand))
    .map(|(_, name)| name)
}

fn unreadable(why: &dyn std::fmt::Display) -> ScanError {
    ScanError::InvalidImage {
        details: why.to_string(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn a_decoder_that_panics_refuses_its_picture() {
        // a sound file, so that nothing before the decoder refuses it
        let mut file = Cursor::new(Vec::new());
        DynamicImage::new_luma8(30, 20)
            .write_to(&mut file, image::ImageFormat::Png)
            .unwrap();
        let scan = || crate::Scanner::default().scan(crate::ImageInput::encoded(file.get_ref()));
        let whole = scan().unwrap().detections;
        BROKEN.set(true);
        let refused = scan();
        let kept = crate::Scanner::default().open(file.get_ref());
        BROKEN.set(false);
        assert_eq!(kept.unwrap_err().code(), "QRS-001");
        let error = refused.unwrap_err();
        assert_eq!(error.code(), "QRS-001");
        // the answer says nothing the panic said
        assert_eq!(
            error.to_string(),
            "unsupported or corrupt image: its decoder failed on it"
        );
        // and the next one opens
        assert_eq!(scan().unwrap().detections, whole);
    }

    /// A picture the reader is given in a format it does not read is named by
    /// its content, whatever the name of its file.
    #[test]
    fn a_file_that_is_no_picture_read_is_named_with_what_to_do() {
        const SAVE: &str = "which the scanner does not read. Save it as PNG or JPEG first";
        let refused = |bytes: &[u8]| {
            let error = crate::Scanner::default()
                .scan(crate::ImageInput::encoded(bytes))
                .unwrap_err();
            assert_eq!(error.code(), "QRS-001");
            let said = error.to_string();
            said.strip_prefix("unsupported or corrupt image: ")
                .unwrap()
                .to_owned()
        };
        for (bytes, name) in [
            (&b"\0\0\0\x20ftypheic\0\0\0\0mif1MiHEheic"[..], "HEIC"),
            (b"\0\0\0\x18ftypmif1\0\0\0\0heixmif1", "HEIC"),
            (b"\0\0\0\x18ftypmif1\0\0\0\0mif1miaf", "HEIF"),
            (b"\0\0\0\x1cftypmif1\0\0\0\0mif1avifmiaf", "AVIF"),
            (b"\0\0\0\x18ftypavif\0\0\0\0avifmif1", "AVIF"),
            (b"II*\0\x08\0\0\0", "TIFF"),
            (b"BM\x36\0\0\0", "BMP"),
            (b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>", "SVG"),
            (
                b"\xEF\xBB\xBF<?xml version=\"1.0\"?>\n<!-- drawn by hand -->\n<!DOCTYPE svg>\n\
                  <SVG><foreignObject><html/></foreignObject></SVG>",
                "SVG",
            ),
        ] {
            assert_eq!(
                refused(bytes),
                format!("the file is in the {name} format, {SAVE}")
            );
        }
        for page in [
            &b"\n <!DOCTYPE html><title>404</title><svg/>"[..],
            b"<html lang=\"en\"><body><svg/></body></html>",
        ] {
            assert_eq!(
                refused(page),
                "the file is a web page, not a picture. Download the picture itself"
            );
        }
        for document in [&b"%PDF-1.4\n"[..], b"\r\n%PDF-2.0\n"] {
            assert_eq!(
                refused(document),
                "the file is a PDF document. Save its page as PNG or JPEG and scan that picture"
            );
        }
        assert_eq!(
            refused(b""),
            "the file is empty. Copy it or download it again"
        );
        // nothing known is named: a text, a list of tags, a film, boxes cut short
        for unknown in [
            &b"not an image"[..],
            b"<rss><channel/></rss>",
            b"the <svg> tag",
            b"\0\0\0\x18ftypisom\0\0\0\0isommp42",
            b"\0\0\0\x04ftypheic",
            b"\0\0\0\x10ftypisom\0\0\0\0heic",
            b"\0\0\0",
        ] {
            assert_eq!(refused(unknown), "The image format could not be determined");
        }
        // a picture of a format read here keeps the reason of its decoder
        assert!(refused(b"GIF89a").starts_with("Format error decoding Gif"));
    }
}
