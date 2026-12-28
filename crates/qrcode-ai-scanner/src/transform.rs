//! Deterministic preprocessing — pure pixel ops + source planes access.
//!
//! Every function here is a pure deterministic mapping (no RNG, no wall
//! clock): same input ⇒ same output, the property the whole ladder and the
//! score contract stand on. RGB access is LAZY: channels materialize only
//! when the enhance stage actually runs (artistic-miss path).

use std::borrow::Cow;

use image::{DynamicImage, RgbaImage};

use crate::error::{Result, ScanError};
use crate::input::{ImageInput, Limits, LumaImage, bt601, validate_buffer, validate_dims};
use crate::ladder::AlphaBackground;

/// Color channel selector for per-channel decode attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Channel {
    /// Red plane.
    R,
    /// Green plane.
    G,
    /// Blue plane.
    B,
}

/// Normalized scan source: the luma plane always, RGB retained when the
/// input had color (channel planes materialize lazily on demand).
#[derive(Debug, Clone)]
pub(crate) struct SourcePlanes {
    /// BT.601 luma plane — what stages S1/S2 consume.
    pub luma: LumaImage,
    /// Interleaved RGB (w*h*3) when the source carried color.
    rgb: Option<Vec<u8>>,
}

impl SourcePlanes {
    /// Luma-only planes (no color retained) — the alpha fallback's
    /// re-flatten seam.
    pub(crate) fn luma_only(luma: LumaImage) -> Self {
        Self { luma, rgb: None }
    }

    /// Whether the source carried color (channel planes available) —
    /// presence check only, no extraction.
    pub(crate) fn has_color(&self) -> bool {
        self.rgb.is_some()
    }

    /// The interleaved RGB (w*h*3) the source carried. `None` for grayscale
    /// sources.
    pub(crate) fn rgb(&self) -> Option<&[u8]> {
        self.rgb.as_deref()
    }

    /// Materialize one color channel as a luma plane. `None` for grayscale sources.
    pub(crate) fn channel(&self, channel: Channel) -> Option<LumaImage> {
        let rgb = self.rgb.as_ref()?;
        let offset = match channel {
            Channel::R => 0,
            Channel::G => 1,
            Channel::B => 2,
        };
        let data: Vec<u8> = rgb.as_chunks::<3>().0.iter().map(|px| px[offset]).collect();
        Some(LumaImage::new(data, self.luma.width(), self.luma.height()))
    }
}

/// Alpha-aware normalization result — the planes the ladder consumes plus
/// the retained alpha context when the input carried transparent pixels
/// under a flattening mode.
pub(crate) struct NormalizedInput {
    /// Scan planes (flattened when transparency was handled).
    pub planes: SourcePlanes,
    /// Alpha context for the fallback + envelope + report block.
    pub alpha: Option<crate::alpha::AlphaContext>,
}

/// Validate an [`ImageInput`] and normalize it into scan planes under the
/// default alpha handling — the historical two-arg seam the unit tests
/// exercise (every opaque input is untouched by the alpha path).
#[cfg(test)]
pub(crate) fn normalize(input: &ImageInput<'_>, limits: &Limits) -> Result<SourcePlanes> {
    normalize_with(input, limits, AlphaBackground::Auto).map(|normalized| normalized.planes)
}

/// Validate an [`ImageInput`] and normalize it into scan planes.
///
/// The single decode point of the crate: encoded bytes are dimension-probed
/// BEFORE full decode (decompression-bomb guard), raw buffers are
/// length-checked, and color is retained for the enhance stage. Inputs
/// carrying transparent pixels flatten over the configured background
/// BEFORE luma conversion and RGB extraction — every downstream stage sees
/// the composited image. Fully opaque inputs (and every input under
/// `alpha_background: none`) take the historical path, bit for bit.
pub(crate) fn normalize_with(
    input: &ImageInput<'_>,
    limits: &Limits,
    alpha_background: AlphaBackground,
) -> Result<NormalizedInput> {
    match *input {
        ImageInput::Luma8 {
            data,
            width,
            height,
        } => {
            let pixels = validate_dims(width, height, limits)?;
            validate_buffer(data.len(), pixels)?;
            Ok(NormalizedInput {
                planes: SourcePlanes {
                    luma: LumaImage::new(data.to_vec(), width, height),
                    rgb: None,
                },
                alpha: None,
            })
        }
        ImageInput::Rgba8 {
            data,
            width,
            height,
        } => {
            let pixels = validate_dims(width, height, limits)?;
            let bytes = pixels.checked_mul(4).ok_or(ScanError::PixelOverflow {
                width,
                height,
                max_pixels: limits.max_pixels,
            })?;
            validate_buffer(data.len(), bytes)?;
            // browser ImageData is color by contract — RGB always retained
            Ok(flatten_or_drop(data, width, height, alpha_background, true))
        }
        ImageInput::Encoded(bytes) => {
            let img = crate::encoded::decoded(bytes, limits)?;
            Ok(picture_planes(Cow::Owned(img), alpha_background))
        }
        ImageInput::Opened(image) => {
            // another scanner may have opened it, under other limits
            validate_dims(image.width(), image.height(), limits)?;
            Ok(picture_planes(
                Cow::Borrowed(image.pixels()),
                alpha_background,
            ))
        }
    }
}

/// The planes of a picture a decoder gave: one way for the picture of a file,
/// let go as soon as it is read, and for one its caller keeps.
fn picture_planes(
    img: Cow<'_, DynamicImage>,
    alpha_background: AlphaBackground,
) -> NormalizedInput {
    if alpha_background != AlphaBackground::None && img.color().has_alpha() {
        // Borrow when the decoded image is already RGBA8 (the dominant PNG
        // class) — only exotic variants (Rgba16, LumaA…) pay a conversion
        // copy. The original `img` stays intact for the opaque fall-through:
        // routing a fully-opaque input through an RGBA round-trip could drift
        // luma by ±1 vs the historical conversion, and opaque bit-parity is
        // contract.
        let colored = img.color().has_color();
        let converted = img.as_rgba8().is_none().then(|| img.to_rgba8());
        // early-exit routing test first: fully-opaque inputs (the common
        // case) pay one alpha-byte scan, never the stats
        let transparent = converted
            .as_ref()
            .or(img.as_rgba8())
            .is_some_and(|rgba| crate::alpha::has_transparency(rgba.as_raw()));
        let flattened = |rgba: &RgbaImage| {
            let stats = crate::alpha::content_stats(rgba.as_raw());
            let (w, h) = (rgba.width(), rgba.height());
            flatten(rgba.as_raw(), w, h, alpha_background, colored, &stats)
        };
        if transparent {
            // the planes are made of one copy: a picture that was converted
            // is let go before they are
            if let Some(converted) = converted {
                drop(img);
                return flattened(&converted);
            }
            if let Some(rgba) = img.as_rgba8() {
                return flattened(rgba);
            }
        }
    }
    let rgb = img.color().has_color().then(|| img.to_rgb8().into_raw());
    let luma = match img {
        Cow::Owned(img) => img.into_luma8(),
        Cow::Borrowed(img) => img.to_luma8(),
    };
    let (w, h) = (luma.width(), luma.height());
    NormalizedInput {
        planes: SourcePlanes {
            luma: LumaImage::new(luma.into_raw(), w, h),
            rgb,
        },
        alpha: None,
    }
}

/// Raw-RGBA seam: flatten when transparent pixels exist under a flattening
/// mode, otherwise the historical drop-the-alpha loop (bit for bit).
fn flatten_or_drop(
    data: &[u8],
    width: u32,
    height: u32,
    mode: AlphaBackground,
    colored: bool,
) -> NormalizedInput {
    // early-exit routing test first: fully-opaque frames (every real
    // camera frame) pay one alpha-byte scan, never the stats pass
    if mode != AlphaBackground::None && crate::alpha::has_transparency(data) {
        let stats = crate::alpha::content_stats(data);
        return flatten(data, width, height, mode, colored, &stats);
    }
    let mut luma = Vec::with_capacity(data.len() / 4);
    let mut rgb = Vec::with_capacity(data.len() / 4 * 3);
    for px in data.as_chunks::<4>().0 {
        luma.push(bt601(px[0], px[1], px[2]));
        rgb.extend_from_slice(&px[..3]);
    }
    NormalizedInput {
        planes: SourcePlanes {
            luma: LumaImage::new(luma, width, height),
            rgb: Some(rgb),
        },
        alpha: None,
    }
}

/// Composite straight RGBA over the resolved background in ONE fused pass —
/// flattened planes for the ladder + the retained context for the
/// fallback/envelope/report.
fn flatten(
    data: &[u8],
    width: u32,
    height: u32,
    mode: AlphaBackground,
    colored: bool,
    stats: &crate::alpha::ContentStats,
) -> NormalizedInput {
    let bg = match mode {
        AlphaBackground::Auto => crate::alpha::auto_background(stats.content_luma),
        // both callers gate `none` out before flattening — the arm exists
        // only to keep the match total
        AlphaBackground::White | AlphaBackground::None => [255; 3],
        AlphaBackground::Black => [0; 3],
        AlphaBackground::Custom(custom) => custom,
    };
    let pixels = data.len() / 4;
    let mut luma = Vec::with_capacity(pixels);
    let mut rgb = colored.then(|| Vec::with_capacity(pixels * 3));
    let mut fg_luma = Vec::with_capacity(pixels);
    let mut alpha_plane = Vec::with_capacity(pixels);
    for px in data.as_chunks::<4>().0 {
        let a = px[3];
        let (r, g, b) = (
            crate::alpha::composite(px[0], bg[0], a),
            crate::alpha::composite(px[1], bg[1], a),
            crate::alpha::composite(px[2], bg[2], a),
        );
        luma.push(bt601(r, g, b));
        if let Some(rgb) = rgb.as_mut() {
            rgb.extend_from_slice(&[r, g, b]);
        }
        fg_luma.push(bt601(px[0], px[1], px[2]));
        alpha_plane.push(a);
    }
    let context =
        crate::alpha::AlphaContext::new(alpha_plane, fg_luma, width, height, stats, mode, bg);
    NormalizedInput {
        planes: SourcePlanes {
            luma: LumaImage::new(luma, width, height),
            rgb,
        },
        alpha: Some(context),
    }
}

/// Otsu binarization: maximize between-class variance, map `luma > t → 255`.
pub(crate) fn otsu_threshold(img: &LumaImage) -> LumaImage {
    // four counters per value: on a single one, a run of equal pixels (most
    // of a clean or a binarized image) makes each increment wait for the
    // write of the one before it
    let threshold = otsu_level(&histogram(img.data()));
    let data = img
        .data()
        .iter()
        .map(|&px| if px > threshold { 255 } else { 0 })
        .collect();
    LumaImage::new(data, img.width(), img.height())
}

/// The value Otsu's method cuts a histogram at: the first one that parts its
/// counts, up to it and past it, with the largest between-class variance.
#[expect(
    clippy::cast_precision_loss,
    reason = "counts/sums are bounded by Limits::max_pixels (64MP·255 < 2^52) — exact in f64"
)]
#[expect(
    clippy::needless_range_loop,
    reason = "t is simultaneously the histogram index AND the candidate threshold value"
)]
pub(crate) fn otsu_level(histogram: &[u64; 256]) -> u8 {
    let total: u64 = histogram.iter().sum();
    let weighted_sum: u64 = histogram
        .iter()
        .enumerate()
        .map(|(value, &count)| value as u64 * count)
        .sum();

    let mut best_threshold = 0usize;
    let mut best_variance = -1.0f64;
    let mut background_count = 0u64;
    let mut background_sum = 0u64;
    for t in 0..256 {
        background_count += histogram[t];
        if background_count == 0 {
            continue;
        }
        let foreground_count = total - background_count;
        if foreground_count == 0 {
            break;
        }
        background_sum += t as u64 * histogram[t];
        let background_mean = background_sum as f64 / background_count as f64;
        let foreground_mean = (weighted_sum - background_sum) as f64 / foreground_count as f64;
        let separation = background_mean - foreground_mean;
        let variance = background_count as f64 * foreground_count as f64 * separation * separation;
        if variance > best_variance {
            best_variance = variance;
            best_threshold = t;
        }
    }

    u8::try_from(best_threshold).unwrap_or(u8::MAX)
}

/// Exact photometric inversion.
pub(crate) fn invert(img: &LumaImage) -> LumaImage {
    let data = img.data().iter().map(|&px| 255 - px).collect();
    LumaImage::new(data, img.width(), img.height())
}

/// Min-max contrast stretch to the full 0-255 range (flat images unchanged).
pub(crate) fn contrast_stretch(img: &LumaImage) -> LumaImage {
    // Fused min/max in ONE pass (was two separate `.min()`/`.max()` scans) —
    // identical (min, max) result, half the read traffic before the map pass.
    let Some((&first, rest)) = img.data().split_first() else {
        return img.clone(); // empty image: nothing to stretch
    };
    let (mut min, mut max) = (first, first);
    for &px in rest {
        min = min.min(px);
        max = max.max(px);
    }
    if min == max {
        return img.clone();
    }
    let range = u32::from(max - min);
    // no pixel is below the least one
    mapped(img, |px| {
        let stretched = u32::from(px.saturating_sub(min)) * 255 / range;
        u8::try_from(stretched).unwrap_or(u8::MAX)
    })
}

/// `img` with each pixel replaced by what `to` makes of its value, asked once
/// for each value and not for each pixel.
fn mapped(img: &LumaImage, to: impl Fn(u8) -> u8) -> LumaImage {
    let mut table = [0u8; 256];
    for (value, own) in (0..=u8::MAX).zip(&mut table) {
        *own = to(value);
    }
    let data = img.data().iter().map(|&px| table[usize::from(px)]);
    LumaImage::new(data.collect(), img.width(), img.height())
}

#[cfg(test)]
thread_local! {
    /// How many times this thread asked for a downscale.
    pub(crate) static SCALED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Deterministic box-average downscale so the longest side fits `max_side`.
/// No-op (clone) when the image already fits.
#[expect(
    clippy::cast_possible_truncation,
    reason = "every u64 here is a pixel index bounded by the u32 source dimensions"
)]
pub(crate) fn downscale_to(img: &LumaImage, max_side: u32) -> LumaImage {
    #[cfg(test)]
    SCALED.set(SCALED.get() + 1);
    let (w, h) = (img.width(), img.height());
    let longest = w.max(h);
    if longest <= max_side {
        return img.clone();
    }
    let new_w = (u64::from(w) * u64::from(max_side) / u64::from(longest)).max(1) as u32;
    let new_h = (u64::from(h) * u64::from(max_side) / u64::from(longest)).max(1) as u32;

    // where the boxes end along a side: they part it, and none is empty
    let ends = |side: u32, boxes: u32| {
        (1..=u64::from(boxes)).map(move |box_| (box_ * u64::from(side) / u64::from(boxes)) as usize)
    };
    let width = w as usize;
    let rights: Vec<usize> = ends(w, new_w).collect();
    // the rows of a box are added up column by column, whole rows at a time,
    // then the columns of each box
    let mut columns = vec![0u16; width];
    let mut boxes = vec![0u64; new_w as usize];
    let mut data = Vec::with_capacity(new_w as usize * new_h as usize);
    let (mut below, mut top) = (img.data(), 0);
    for bottom in ends(h, new_h) {
        let (band, rest) = below.split_at((bottom - top) * width);
        boxes.fill(0);
        for rows in band.chunks(ROWS_IN_A_U16 * width) {
            columns.fill(0);
            for row in rows.chunks_exact(width) {
                for (sum, &px) in columns.iter_mut().zip(row) {
                    *sum += u16::from(px);
                }
            }
            let mut left = 0;
            for (sum, &right) in boxes.iter_mut().zip(&rights) {
                let own = columns[left..right].iter().map(|&column| u64::from(column));
                *sum += own.sum::<u64>();
                left = right;
            }
        }
        let mut left = 0;
        data.extend(boxes.iter().zip(&rights).map(|(sum, &right)| {
            let count = (bottom - top) as u64 * (right - left) as u64;
            left = right;
            u8::try_from(sum / count).unwrap_or(u8::MAX)
        }));
        (below, top) = (rest, bottom);
    }
    LumaImage::new(data, new_w, new_h)
}

/// The most pixels of one column whose sum a `u16` always holds.
const ROWS_IN_A_U16: usize = 257;

/// v0.2-semantics contrast/brightness boost:
/// `clamp(((p · brightness) − 128) · contrast + 128)`.
/// Multiplicative contrast around the midpoint — distinct from
/// [`contrast_stretch`] (min-max): boost CRUSHES mid-tones outward, which is
/// what separates art texture from module structure on artistic codes.
pub(crate) fn contrast_boost(img: &LumaImage, contrast: f32, brightness: f32) -> LumaImage {
    mapped(img, |px| {
        let adjusted = ((f32::from(px) * brightness) - 128.0) * contrast + 128.0;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0.0..=255.0 on the previous line"
        )]
        {
            adjusted.clamp(0.0, 255.0) as u8
        }
    })
}

/// Separable windowed-minimum filter (grayscale erosion). Dark structures
/// GROW by `(k-1)/2` pixels in every direction — on blob/dot pixel styles
/// this closes the gaps between sub-module blobs so grid sampling reads
/// solid modules instead of gap-noise. `k` is the full window side; even
/// values are bumped to the next odd. Output is identical to the naive
/// `O(w·h·k)` fold (a test holds the one to the other).
pub(crate) fn min_filter(img: &LumaImage, k: u32) -> LumaImage {
    extrema(img, k, u8::MAX, u8::min)
}

/// Separable windowed-maximum filter (grayscale dilation) — the mirror of
/// [`min_filter`] for LIGHT blob structures (light-on-dark styles).
pub(crate) fn max_filter(img: &LumaImage, k: u32) -> LumaImage {
    extrema(img, k, u8::MIN, u8::max)
}

/// What `pick`, a minimum or a maximum, keeps of the square of side `k`
/// around each pixel, as much of it as lies in the image. `none` is the value
/// `pick` never keeps: the image is lined with it, and every window is whole.
///
/// What is kept of 2 pixels in a row gives what is kept of 4, then of 8, and
/// two such spans that overlap cover a window. Each step is one operation
/// between two rows of pixels, that a processor makes on many at a time,
/// where a queue of the pixels a window may still keep is asked one by one.
fn extrema(img: &LumaImage, k: u32, none: u8, pick: impl Fn(u8, u8) -> u8 + Copy) -> LumaImage {
    let radius = (k.max(3) / 2) as usize; // ≥ 1; an even window has that of the next odd one
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (rx, ry) = (
        radius.min(w.saturating_sub(1)),
        radius.min(h.saturating_sub(1)),
    );
    if rx == 0 && ry == 0 {
        return img.clone();
    }
    // along the rows, into a plane lined with `ry` rows above and below
    let mut plane = vec![none; (h + 2 * ry) * w];
    let mut line = vec![none; w + 2 * rx];
    let mut doubled = line.clone();
    let window = 2 * rx + 1;
    for (row, out) in img
        .data()
        .chunks_exact(w)
        .zip(plane[ry * w..].chunks_exact_mut(w))
    {
        line.fill(none);
        line[rx..rx + w].copy_from_slice(row);
        // `line[x]` is what is kept of the `span` pixels from `x` on. The
        // last ones, whose span leaves the line, are not used
        let mut span = 1;
        while 2 * span <= window {
            for ((out, &near), &far) in doubled.iter_mut().zip(&line).zip(&line[span..]) {
                *out = pick(near, far);
            }
            std::mem::swap(&mut line, &mut doubled);
            span *= 2;
        }
        for ((out, &near), &far) in out.iter_mut().zip(&line).zip(&line[window - span..]) {
            *out = pick(near, far);
        }
    }
    // down the columns, a whole row at a time, in place: a row is only made
    // of rows below it that are still to come
    let mut fold = |apart: usize| {
        for top in 0..h + 2 * ry - apart {
            let (near, far) = plane[top * w..].split_at_mut(apart * w);
            for (near, &far) in near[..w].iter_mut().zip(&far[..w]) {
                *near = pick(*near, far);
            }
        }
    };
    let window = 2 * ry + 1;
    let mut span = 1;
    while 2 * span <= window {
        fold(span);
        span *= 2;
    }
    if window > span {
        fold(window - span);
    }
    plane.truncate(w * h);
    LumaImage::new(plane, img.width(), img.height())
}

/// Deterministic gaussian blur (separable, via the image crate).
/// On artistic codes a light blur averages art texture into module means.
pub(crate) fn gaussian_blur(img: &LumaImage, sigma: f32) -> LumaImage {
    let Some(buffer) = image::ImageBuffer::<image::Luma<u8>, _>::from_raw(
        img.width(),
        img.height(),
        img.data().to_vec(),
    ) else {
        return img.clone();
    };
    let blurred = image::imageops::blur(&buffer, sigma);
    let (w, h) = (blurred.width(), blurred.height());
    LumaImage::new(blurred.into_raw(), w, h)
}

/// How many pixels of `data` hold each value: four counters per value, one
/// for each pixel position modulo four, added up at the end. The count is
/// the same sum; [`otsu_threshold`] says why it is split.
fn histogram(data: &[u8]) -> [u64; 256] {
    let mut lanes = [[0u64; 256]; 4];
    let (quads, rest) = data.as_chunks::<4>();
    for quad in quads {
        for (lane, &px) in lanes.iter_mut().zip(quad) {
            lane[usize::from(px)] += 1;
        }
    }
    for &px in rest {
        lanes[0][usize::from(px)] += 1;
    }
    let mut histogram = [0u64; 256];
    for lane in &lanes {
        for (count, own) in histogram.iter_mut().zip(lane) {
            *count += own;
        }
    }
    histogram
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::input::{ImageInput, Limits};

    fn luma(data: &[u8], w: u32, h: u32) -> LumaImage {
        LumaImage::new(data.to_vec(), w, h)
    }

    #[test]
    fn otsu_splits_a_bimodal_image_exactly() {
        let img = luma(&[10, 10, 200, 200], 2, 2);
        let out = otsu_threshold(&img);
        assert_eq!(out.data(), &[0, 0, 255, 255]);
    }

    #[test]
    fn min_filter_grows_dark_pixel_to_exact_kernel_block() {
        // single dark pixel at the center of a 5×5 white field
        let mut data = vec![255u8; 25];
        data[12] = 0;
        let out = min_filter(&luma(&data, 5, 5), 3);
        let mut want = [255u8; 25];
        for y in 1..=3 {
            for x in 1..=3 {
                want[y * 5 + x] = 0;
            }
        }
        assert_eq!(out.data(), &want[..]);
    }

    #[test]
    fn max_filter_is_the_exact_mirror_on_inverted_input() {
        let mut data = vec![0u8; 25];
        data[12] = 255;
        let out = max_filter(&luma(&data, 5, 5), 3);
        let mut want = [0u8; 25];
        for y in 1..=3 {
            for x in 1..=3 {
                want[y * 5 + x] = 255;
            }
        }
        assert_eq!(out.data(), &want[..]);
    }

    #[test]
    fn morph_filter_runs_the_vertical_pass_on_single_column_images() {
        // 1×3 column: rx = 0 but ry = 1 — the vertical pass must still run
        // (the early-return fires only when BOTH radii collapse).
        let out = min_filter(&luma(&[200, 5, 200], 1, 3), 3);
        assert_eq!(out.data(), &[5, 5, 5]);
        // true no-op case: 1×1
        let out = min_filter(&luma(&[42], 1, 1), 9);
        assert_eq!(out.data(), &[42]);
    }

    #[test]
    fn morph_filter_clamps_kernel_to_image_and_bumps_even_k() {
        // k=4 bumps to 5 (radius 2); on a 3×3 image the radius clamps to 2…
        // then to dim-1=2 — a corner dark pixel floods the full image.
        let mut data = vec![255u8; 9];
        data[0] = 7;
        let out = min_filter(&luma(&data, 3, 3), 4);
        assert!(out.data().iter().all(|&p| p == 7), "{:?}", out.data());
        // k below the floor (k=1) behaves as k=3
        let single = min_filter(&luma(&[9, 255], 2, 1), 1);
        assert_eq!(single.data(), &[9, 9]);
    }

    /// Naive O(w·h·k) clamped-window extremum — the REFERENCE the fast
    /// `extrema` must reproduce bit-for-bit.
    fn morph_naive(img: &LumaImage, k: u32, pick: fn(u8, u8) -> u8) -> Vec<u8> {
        let r = ((k.max(3) | 1) / 2) as usize;
        let (w, h) = (img.width() as usize, img.height() as usize);
        let (rx, ry) = (r.min(w.saturating_sub(1)), r.min(h.saturating_sub(1)));
        if rx == 0 && ry == 0 {
            return img.data().to_vec();
        }
        let src = img.data();
        let mut horiz = vec![0u8; w * h];
        for y in 0..h {
            let row = &src[y * w..(y + 1) * w];
            for x in 0..w {
                let lo = x.saturating_sub(rx);
                let hi = (x + rx).min(w - 1);
                horiz[y * w + x] = row[lo..=hi].iter().copied().fold(row[x], pick);
            }
        }
        let mut data = vec![0u8; w * h];
        for y in 0..h {
            let lo = y.saturating_sub(ry);
            let hi = (y + ry).min(h - 1);
            for x in 0..w {
                let mut acc = horiz[lo * w + x];
                for row in (lo + 1)..=hi {
                    acc = pick(acc, horiz[row * w + x]);
                }
                data[y * w + x] = acc;
            }
        }
        data
    }

    /// The doubling of spans is an optimization that MUST be output-
    /// identical to the naive fold for every shape and kernel — a divergence
    /// would silently change which artistic codes the morph rungs recover.
    /// Deterministic LCG covers a spread of dims (incl. 1×N, N×1, even/odd k).
    #[test]
    fn morph_filters_match_the_naive_fold_exhaustively() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |bound: u32| -> u32 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as u32 % bound
        };
        for _ in 0..240 {
            let w = 1 + next(40);
            let h = 1 + next(40);
            let k = 1 + next(23); // spans below-floor, even, odd, > dim
            #[expect(clippy::cast_possible_truncation, reason = "next(256) ∈ 0..256")]
            let data: Vec<u8> = (0..w * h).map(|_| next(256) as u8).collect();
            let img = luma(&data, w, h);
            assert_eq!(
                min_filter(&img, k).data(),
                &morph_naive(&img, k, u8::min)[..],
                "MIN mismatch w={w} h={h} k={k}"
            );
            assert_eq!(
                max_filter(&img, k).data(),
                &morph_naive(&img, k, u8::max)[..],
                "MAX mismatch w={w} h={h} k={k}"
            );
        }
    }

    #[test]
    fn otsu_flat_image_maps_to_white() {
        // Convention pinned: luma > otsu-threshold → 255 (flat lands all-white).
        let img = luma(&[128; 9], 3, 3);
        let out = otsu_threshold(&img);
        assert_eq!(out.data(), &[255; 9]);
    }

    #[test]
    fn invert_is_exact() {
        let img = luma(&[0, 128, 255], 3, 1);
        let out = invert(&img);
        assert_eq!(out.data(), &[255, 127, 0]);
    }

    #[test]
    fn contrast_stretch_min_max_full_range() {
        let img = luma(&[100, 150, 125], 3, 1);
        let out = contrast_stretch(&img);
        assert_eq!(out.data(), &[0, 255, 127]);
    }

    #[test]
    fn contrast_changes_are_those_of_each_value() {
        let all: Vec<u8> = (0..=u8::MAX).collect();
        for (least, most) in [(0, 255), (10, 11), (3, 250), (90, 170)] {
            let img = luma(
                &all[least..=most],
                u32::try_from(most - least).unwrap() + 1,
                1,
            );
            let range = u32::try_from(most - least).unwrap();
            for (i, &px) in contrast_stretch(&img).data().iter().enumerate() {
                let stretched = u32::try_from(i).unwrap() * 255 / range;
                assert_eq!(u32::from(px), stretched);
            }
        }
        let img = luma(&all, 256, 1);
        for (contrast, brightness) in [(2.5f32, 1.0f32), (4.0, 1.1), (0.02, 1.0), (1.8, 0.9)] {
            let boosted = contrast_boost(&img, contrast, brightness);
            for (&px, &own) in all.iter().zip(boosted.data()) {
                let adjusted = ((f32::from(px) * brightness) - 128.0) * contrast + 128.0;
                let whole = adjusted.clamp(0.0, 255.0).floor();
                assert_eq!(f32::from(own).to_bits(), whole.to_bits(), "{px}");
            }
        }
    }

    #[test]
    fn contrast_stretch_flat_image_unchanged() {
        let img = luma(&[7, 7, 7, 7], 2, 2);
        let out = contrast_stretch(&img);
        assert_eq!(out.data(), &[7, 7, 7, 7]);
    }

    #[test]
    fn downscale_averages_blocks_exactly() {
        // 4x4 with 2x2 uniform blocks of 0 / 40 / 200 / 100.
        #[rustfmt::skip]
        let img = luma(&[
            0, 0, 40, 40,
            0, 0, 40, 40,
            200, 200, 100, 100,
            200, 200, 100, 100,
        ], 4, 4);
        let out = downscale_to(&img, 2);
        assert_eq!((out.width(), out.height()), (2, 2));
        assert_eq!(out.data(), &[0, 40, 200, 100]);
    }

    /// Every box averaged on its own, pixel by pixel: the reference
    /// [`downscale_to`] is held to.
    fn downscaled_naive(img: &LumaImage, max_side: u32) -> LumaImage {
        let (w, h) = (img.width(), img.height());
        let side = |own: u32| (own * max_side / w.max(h)).max(1);
        let (new_w, new_h) = (side(w), side(h));
        let mut data = Vec::new();
        for oy in 0..new_h {
            for ox in 0..new_w {
                let xs = ox * w / new_w..(ox + 1) * w / new_w;
                let ys = oy * h / new_h..(oy + 1) * h / new_h;
                let count = (xs.end - xs.start) * (ys.end - ys.start);
                let pixels = ys.flat_map(|y| xs.clone().map(move |x| (y * w + x) as usize));
                let sum: u32 = pixels.map(|at| u32::from(img.data()[at])).sum();
                data.push(u8::try_from(sum / count).unwrap());
            }
        }
        LumaImage::new(data, new_w, new_h)
    }

    #[test]
    fn downscale_matches_every_box_averaged_on_its_own() {
        let mut seed = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |bound: u32| -> u32 {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as u32 % bound
        };
        // sides of any proportion, white ones among them, then boxes of more
        // rows than a `u16` holds the sum of
        let sizes: Vec<(u32, u32, u32)> = (0..200)
            .map(|_| (1 + next(90), 1 + next(90), 1 + next(60)))
            .chain([(3, 1_000, 2), (2, 771, 1), (1, 515, 1), (900, 2, 1)])
            .collect();
        for (w, h, side) in sizes {
            for white in [false, true] {
                #[expect(clippy::cast_possible_truncation, reason = "next(256) ∈ 0..256")]
                let data: Vec<u8> = (0..w * h)
                    .map(|_| if white { 255 } else { next(256) as u8 })
                    .collect();
                let img = luma(&data, w, h);
                if side < w.max(h) {
                    let expected = downscaled_naive(&img, side);
                    assert_eq!(downscale_to(&img, side), expected, "{w}x{h} to {side}");
                }
            }
        }
    }

    #[test]
    fn downscale_noop_when_already_small() {
        let img = luma(&[1, 2, 3, 4], 2, 2);
        let out = downscale_to(&img, 512);
        assert_eq!(out.data(), img.data());
        assert_eq!((out.width(), out.height()), (2, 2));
    }

    #[test]
    fn contrast_boost_matches_v02_semantics() {
        let img = luma(&[100, 200, 128], 3, 1);
        let out = contrast_boost(&img, 2.0, 1.0);
        // ((100-128)*2)+128 = 72 · ((200-128)*2)+128 = 272→255 · 128 fixed point
        assert_eq!(out.data(), &[72, 255, 128]);
    }

    #[test]
    fn contrast_boost_brightness_applies_before_contrast() {
        let img = luma(&[100], 1, 1);
        let out = contrast_boost(&img, 2.0, 1.1);
        // ((100*1.1)-128)*2+128 = 92
        assert_eq!(out.data(), &[92]);
    }

    #[test]
    fn gaussian_blur_spreads_an_impulse_deterministically() {
        let mut data = vec![0u8; 25];
        data[12] = 255;
        let img = luma(&data, 5, 5);
        let a = gaussian_blur(&img, 1.0);
        let b = gaussian_blur(&img, 1.0);
        assert_eq!(a.data(), b.data(), "blur must be deterministic");
        assert!(a.data()[12] < 255, "center spread out");
        assert!(
            a.data()[11] > 0 && a.data()[7] > 0,
            "neighbors received mass"
        );
        assert_eq!((a.width(), a.height()), (5, 5));
    }

    #[test]
    fn rgba_source_extracts_channels() {
        // red px, green px
        let rgba = [255u8, 0, 0, 255, 0, 255, 0, 255];
        let planes = normalize(&ImageInput::rgba8(&rgba, 2, 1), &Limits::default()).unwrap();
        let r = planes.channel(Channel::R).expect("rgb retained");
        assert_eq!(r.data(), &[255, 0]);
        let g = planes.channel(Channel::G).expect("rgb retained");
        assert_eq!(g.data(), &[0, 255]);
    }

    #[test]
    fn encoded_color_source_extracts_channels_lazily() {
        // 2x1 png: pure blue then pure red
        let mut img = image::RgbImage::new(2, 1);
        img.put_pixel(0, 0, image::Rgb([0, 0, 255]));
        img.put_pixel(1, 0, image::Rgb([255, 0, 0]));
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .unwrap();

        let planes = normalize(&ImageInput::encoded(&buf), &Limits::default()).unwrap();
        let b = planes.channel(Channel::B).expect("color png has channels");
        assert_eq!(b.data(), &[255, 0]);
    }

    #[test]
    fn luma_source_has_no_channels() {
        let data = [0u8, 255];
        let planes = normalize(&ImageInput::luma8(&data, 2, 1), &Limits::default()).unwrap();
        assert!(planes.channel(Channel::R).is_none());
        assert_eq!(planes.luma.data(), &[0, 255]);
    }

    // ---------------------------------------------------------------------
    // Golden-value pins — expected outputs computed BY HAND (in comments)
    // from the algorithm, NOT frozen from `fn` output, so a regression in
    // the arithmetic is caught rather than blessed. Cover the otsu variance
    // argmax + tie-break, the separable morph passes end-to-end, and the
    // box-downscale dimension math + truncation.
    // ---------------------------------------------------------------------

    #[test]
    fn otsu_unbalanced_classes_pin_the_variance_argmax() {
        // 8 px @40 · 4 px @120 · 4 px @200 (total 16, weighted_sum 1600).
        // Between-class variance ω_bg·ω_fg·(μ_bg−μ_fg)² over the 3 candidate
        // thresholds that add mass:
        //   t=40  → 8·8·(40−160)²   = 64·14400 = 921600  ← unique max
        //   t=120 → 12·4·(66.67−200)² ≈ 48·17778 ≈ 853333
        //   t=200 → foreground empty, loop breaks
        // argmax threshold = 40, and the binarize step maps px>40 → 255. A
        // mutation that shifts the argmax to 120 would flip the 120-row to 0.
        #[rustfmt::skip]
        let img = luma(&[
            40,  40,  40,  40,
            40,  40,  40,  40,
            120, 120, 120, 120,
            200, 200, 200, 200,
        ], 4, 4);
        let out = otsu_threshold(&img);
        let want = [
            0u8, 0, 0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        assert_eq!(out.data(), &want[..]);
    }

    #[test]
    fn otsu_variance_tie_keeps_the_lower_threshold() {
        // 6 px @40 · 4 px @120 · 6 px @200 (total 16, weighted_sum 1920).
        //   t=40  → 6·10·(40−168)²  = 60·16384 = 983040
        //   t=120 → 10·6·(72−200)²  = 60·16384 = 983040  (EXACT f64 tie)
        // The comparison is strict `variance > best_variance`, so the FIRST
        // (lower) threshold 40 wins the tie. A `>=` mutation would advance to
        // 120 and drop the 120-cluster below the cut → observable flip.
        #[rustfmt::skip]
        let img = luma(&[
            40,  40,  40,  40,
            40,  40,  120, 120,
            120, 120, 200, 200,
            200, 200, 200, 200,
        ], 4, 4);
        let out = otsu_threshold(&img);
        // threshold 40 → px>40 ? 255 : 0
        let want = [
            0u8, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255,
        ];
        assert_eq!(out.data(), &want[..]);
    }

    #[test]
    fn otsu_uniform_zero_image_maps_to_black() {
        // All-zero: t=0 adds every pixel to background, foreground is empty →
        // the loop breaks at the first step with best_threshold still 0. The
        // binarize is px>0, so 0 is NOT > 0 → the whole image lands black.
        // (Mirror of `otsu_flat_image_maps_to_white`, which pins the >0 case.)
        let img = luma(&[0; 9], 3, 3);
        let out = otsu_threshold(&img);
        assert_eq!(out.data(), &[0; 9]);
    }

    #[test]
    fn min_filter_closes_a_one_pixel_gap_and_dilates_the_dark_bar() {
        // 8×8 white field with a dark bar on row 3 broken by a 1px light gap
        // at col 4. min_filter (windowed minimum, k=3 → radius 1) is a
        // grayscale erosion of the light / dilation of the dark.
        let mut data = [255u8; 64];
        data[3 * 8..4 * 8].copy_from_slice(&[255, 0, 0, 0, 255, 0, 0, 255]);
        let out = min_filter(&luma(&data, 8, 8), 3);
        // Horizontal pass: every row-3 cell has a dark neighbour, so the whole
        // row collapses to 0 (the col-4 gap closes AND the bar reaches the
        // borders). Vertical pass then grows that solid dark row up into row 2
        // and down into row 4. Rows 0,1,5,6,7 stay white.
        let mut want = [255u8; 64];
        for row in 2..=4 {
            for col in 0..8 {
                want[row * 8 + col] = 0;
            }
        }
        assert_eq!(out.data(), &want[..]);
    }

    #[test]
    fn max_filter_mirrors_the_gap_close_on_light_structures() {
        // Photometric mirror of the min case: dark field, a light bar on row 3
        // with a 1px dark gap at col 4. max_filter (windowed maximum) grows
        // the LIGHT structure, so the mirrored output is rows 2,3,4 all white.
        let mut data = [0u8; 64];
        data[3 * 8..4 * 8].copy_from_slice(&[0, 255, 255, 255, 0, 255, 255, 0]);
        let out = max_filter(&luma(&data, 8, 8), 3);
        let mut want = [0u8; 64];
        for row in 2..=4 {
            for col in 0..8 {
                want[row * 8 + col] = 255;
            }
        }
        assert_eq!(out.data(), &want[..]);
    }

    #[test]
    fn morph_filter_on_a_uniform_field_is_identity() {
        // No structure to erode/dilate: every window extremum is the field
        // value. This exercises the FULL two-pass path (an 8×8 does not hit
        // the collapsed-radius early return) yet must return the input.
        let img = luma(&[128u8; 64], 8, 8);
        assert_eq!(min_filter(&img, 3).data(), img.data());
        assert_eq!(max_filter(&img, 5).data(), img.data());
    }

    #[test]
    fn downscale_odd_dimension_uses_uneven_boxes() {
        // 5×5 → longest side 5 > max_side 2 → new dims (5·2/5)=2 each. The
        // source→dest box mapping is uneven: rows/cols split {0,1} | {2,3,4},
        // so the four output boxes cover 2×2, 2×3, 3×2, 3×3 source pixels.
        // Each box below is filled with one value so its mean is exact.
        #[rustfmt::skip]
        let img = luma(&[
            40,  40,  100, 100, 100,
            40,  40,  100, 100, 100,
            200, 200, 130, 130, 130,
            200, 200, 130, 130, 130,
            200, 200, 130, 130, 130,
        ], 5, 5);
        let out = downscale_to(&img, 2);
        assert_eq!((out.width(), out.height()), (2, 2));
        // (0,0)=mean(40)=40 · (0,1)=mean(100)=100 · (1,0)=mean(200)=200 ·
        // (1,1)=mean(130)=130
        assert_eq!(out.data(), &[40, 100, 200, 130]);
    }

    #[test]
    fn downscale_truncates_the_box_mean() {
        // 2×2 → 1×1: the single output pixel is the integer (truncating) mean
        // of all four. (10+20+30+41)/4 = 101/4 = 25 — NOT 25.25 rounded to 25
        // by luck; a `+1` or rounding mutation on the divide would read 26.
        let img = luma(&[10, 20, 30, 41], 2, 2);
        let out = downscale_to(&img, 1);
        assert_eq!((out.width(), out.height()), (1, 1));
        assert_eq!(out.data(), &[25]);
    }

    // ---------------------------------------------------------------------
    // Mutant-harvest pins (weekly deep-checks run 28740297335) — each test
    // documents WHICH surviving mutant its assertion traps, by line.
    // ---------------------------------------------------------------------

    /// `has_color` gates the ladder's per-channel enhance rungs; a `-> false`
    /// stub (:36) silently disables channel splitting for every color source
    /// (plain codes still decode off luma, so no e2e test notices). Pin the
    /// flag on both sides of the source kind.
    #[test]
    fn has_color_reflects_the_source_kind() {
        let rgba = [10u8, 20, 30, 255];
        let planes = normalize(&ImageInput::rgba8(&rgba, 1, 1), &Limits::default()).unwrap();
        assert!(planes.has_color(), "an rgba source retains color planes");
        let planes = normalize(&ImageInput::luma8(&[7], 1, 1), &Limits::default()).unwrap();
        assert!(!planes.has_color(), "a luma source has no color planes");
    }

    /// The variance argmax must start BELOW every real candidate. With two
    /// pixels {100, 101} the single computed variance is EXACTLY
    /// 1·1·(100−101)² = 1.0 (integers are exact in f64), so the −1.0 init
    /// admits it and t=100 wins → [0, 255]. A `delete -` on the init (:150)
    /// starts the argmax at +1.0; strict `>` then rejects the candidate, the
    /// threshold stays 0, and the whole image flips light → [255, 255].
    #[test]
    fn otsu_two_pixel_split_needs_the_negative_variance_init() {
        let img = luma(&[100, 101], 2, 1);
        let out = otsu_threshold(&img);
        assert_eq!(out.data(), &[0, 255]);
    }

    /// 2@0 · 3@5 · 1@20 pins the mean/weight arithmetic of the variance
    /// argmax (every quantity below is a dyadic rational — exact in f64):
    ///   t=0: ω 2·4 · (0 − 35/4)² = 8·76.5625 = 612.5
    ///   t=5: ω 5·1 · (3 − 20)²   = 5·289     = 1445   ← argmax → px > 5
    /// Four harvest survivors all flip the argmax to t=0, misreading the
    /// 5-cluster as light ([0,0,255,255,255,255]):
    ///   :164 `/`→`*` — `μ_fg` = rest·count = 140 → t=0 var 156 800 ≫ 1445
    ///   :166:48 `*`→`+` — var = `ω_bg` + `ω_fg`·sep² → t=0 308.25 > t=5 294
    ///   :166:74/:87 `*`→`/` — var ≈ `ω_bg`·`ω_fg` → t=0 8 > t=5 5
    #[test]
    fn otsu_argmax_weighs_class_balance_times_separation_squared() {
        let img = luma(&[0, 0, 5, 5, 5, 20], 6, 1);
        let out = otsu_threshold(&img);
        assert_eq!(out.data(), &[0, 0, 0, 0, 0, 255]);
    }

    /// A window wider than the image is all of it, along a row and down a
    /// column: every pixel is the least one, or the greatest.
    #[test]
    fn a_window_past_both_ends_of_a_line_keeps_its_one_extremum() {
        for (w, h) in [(3, 1), (1, 3)] {
            let img = luma(&[7, 200, 3], w, h);
            assert_eq!(min_filter(&img, 11).data(), &[3, 3, 3], "{w}x{h}");
            assert_eq!(max_filter(&img, 11).data(), &[200, 200, 200], "{w}x{h}");
        }
    }

    /// The side of one pixel has no window: a line is filtered along itself
    /// only, by the same three pixels whether it lies or stands. The extremum
    /// of the last window is its last pixel.
    #[test]
    fn a_line_is_filtered_along_itself_only() {
        for (w, h) in [(5, 1), (1, 5)] {
            let img = luma(&[50, 40, 60, 45, 10], w, h);
            // min(50,40)=40 · min(50,40,60)=40 · min(40,60,45)=40 ·
            // min(60,45,10)=10 · min(45,10)=10
            let least = min_filter(&img, 3);
            assert_eq!(least.data(), &[40, 40, 40, 10, 10], "{w}x{h}");
            // max(50,40)=50 · max(50,40,60)=60 · max(40,60,45)=60 ·
            // max(60,45,10)=60 · max(45,10)=45
            let greatest = max_filter(&img, 3);
            assert_eq!(greatest.data(), &[50, 60, 60, 60, 45], "{w}x{h}");
        }
    }

    /// Raw RGBA flattens only when both hold, a flattening mode and a
    /// transparent pixel: an opaque frame under `auto` and a transparent
    /// one under `none` take the drop-the-alpha loop (no alpha context, the
    /// luma of their straight RGB); the same transparent frame under
    /// `white` flattens.
    #[test]
    fn raw_rgba_flattens_only_transparency_under_a_flattening_mode() {
        let scan = |data: &[u8], mode| {
            normalize_with(&ImageInput::rgba8(data, 2, 1), &Limits::default(), mode).unwrap()
        };
        let straight = [bt601(10, 20, 30), bt601(200, 100, 50)];
        let opaque = scan(&[10, 20, 30, 255, 200, 100, 50, 255], AlphaBackground::Auto);
        assert!(
            opaque.alpha.is_none(),
            "an opaque frame keeps no alpha context"
        );
        assert_eq!(opaque.planes.luma.data(), straight);
        let transparent = [10, 20, 30, 0, 200, 100, 50, 255];
        let kept = scan(&transparent, AlphaBackground::None);
        assert!(kept.alpha.is_none(), "`none` never flattens");
        assert_eq!(kept.planes.luma.data(), straight);
        let flattened = scan(&transparent, AlphaBackground::White);
        assert!(
            flattened.alpha.is_some(),
            "`white` flattens a transparent frame"
        );
        assert_eq!(flattened.planes.luma.data(), [255, straight[1]]);
    }

    #[test]
    fn flattened_rgba_retains_exact_rgb_capacity_and_pixels() {
        let rgba = [10, 20, 30, 128].repeat(17);
        let normalized = normalize_with(
            &ImageInput::rgba8(&rgba, 17, 1),
            &Limits::default(),
            AlphaBackground::White,
        )
        .unwrap();

        // Inspect the retained Vec: cloning or channel extraction can hide
        // excess capacity. This pins capacity, not allocator calls or RSS.
        let rgb = normalized.planes.rgb.as_ref().unwrap();
        assert_eq!(rgb.len(), 51);
        assert_eq!(rgb.capacity(), 51);
        assert_eq!(rgb.as_slice(), [132, 137, 142].repeat(17));
        assert_eq!(normalized.planes.luma.width(), 17);
        assert_eq!(normalized.planes.luma.height(), 1);
        assert_eq!(normalized.planes.luma.data(), [136; 17]);

        let alpha = normalized.alpha.unwrap().into_report(false, None);
        assert_eq!(alpha.mode, crate::report::AlphaMode::White);
        assert_eq!(alpha.background, "white");
        assert_eq!(alpha.coverage.to_bits(), 1.0_f32.to_bits());
        assert_eq!(alpha.content_luma, 18);
    }

    #[test]
    fn the_histogram_counts_every_pixel_once_at_any_length() {
        // lengths around the four-pixel stride, and values that repeat
        // within a stride and across strides
        for len in 0..=13_usize {
            let data: Vec<u8> = (0..len)
                .map(|i| [7, 7, 200, 7, 0, 255, 200][i % 7])
                .collect();
            let mut want = [0u64; 256];
            for &px in &data {
                want[usize::from(px)] += 1;
            }
            assert_eq!(histogram(&data), want, "{len} pixels");
        }
    }
}
