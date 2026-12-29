//! rxing wrapper — the robustness engine (`ZXing` lineage + zxing-cpp detector).
//!
//! The luma helper defaults `TryHarder` on; we add `AlsoInverted`. rxing
//! tries two QR readers in turn and `getRawBytes()` means something
//! different for each (verified in the 0.9.1 and 0.9.3 sources):
//!
//! - its zxing-cpp port (the first try for every image — it runs its
//!   general finder-pattern detector unless `PureBarcode` is set — and the
//!   only Micro QR / rMQR reader): the ORIGINAL payload bytes, ECI
//!   designators excluded — exact, but the designators themselves are not
//!   exposed (only their presence, through the AIM modifier `]Q2`/`]Q4`/
//!   `]Q6`). A plain (`]Q1`) read of ASCII text carries that text's bytes,
//!   or a byte-order mark and the bytes rxing decoded the text from; a read
//!   that carries anything else is no payload of this reader and is
//!   refused;
//! - its `ZXing`-lineage reader (when the port fails): the RS-corrected
//!   data codewords — parsed here with the scanner's segment parser, and
//!   kept only when the parse's byte-mode segments are the reader's own.
//!
//! The decoded text is neither the payload nor the reading: content is
//! interpreted once, in `engine::content` (a port read's text only says
//! which complete double-byte decoding the engine chose, rule 1e). Version
//! and corners are NOT published from the QR paths — `qr_grid` supplies
//! geometry; the result points stay internal (they tell symbols apart and
//! frame the re-read). Other symbologies carry the ISO/IEC 8859-1 bytes of
//! the engine's text when it fits, else its UTF-8 (spec/01 § raw), and the
//! FNC1 position their symbology identifier states; a Code 128 read carries
//! what ISO/IEC 15417 transmits of its FNC1 characters. A `DataBar` read is
//! a GTIN-14 or nothing; the reads of the symbologies rxing invents from
//! noise (and of thinly protected PDF417 symbols) wait for confirmation at
//! an independent scale (07-pipeline § Acceptance).

use std::borrow::Cow;

use rxing::RXingResultMetadataType as MetaKey;
use rxing::RXingResultMetadataValue as MetaValue;

use super::RawDetection;
use super::content::{EciEvidence, EngineReading, Fnc1, Segments};
use super::identifier::{self as symbology_identifier, Stated};
use super::linear_rows::Word;
use super::locate::LocateHint;
use super::multi_reader::Reach;
use super::occurrence::{Footprint, Kind};
use super::scan_line::SecondLines;
use super::view::View;
use crate::input::LumaImage;
use crate::report::{EcLevel, EngineKind, Point, Symbology};
use crate::rescue::{Margin, bitstream};

/// rxing format → our wire symbology. `None` = formats we refuse to
/// publish unlabeled (extensions, unrecognized).
fn map_symbology(format: rxing::BarcodeFormat) -> Option<Symbology> {
    use rxing::BarcodeFormat as F;
    Some(match format {
        F::QR_CODE => Symbology::QrCode,
        F::MICRO_QR_CODE => Symbology::MicroQrCode,
        F::RECTANGULAR_MICRO_QR_CODE => Symbology::RectangularMicroQrCode,
        F::DATA_MATRIX => Symbology::DataMatrix,
        F::AZTEC => Symbology::Aztec,
        F::PDF_417 => Symbology::Pdf417,
        F::MAXICODE => Symbology::MaxiCode,
        F::EAN_13 => Symbology::Ean13,
        F::EAN_8 => Symbology::Ean8,
        F::UPC_A => Symbology::UpcA,
        F::UPC_E => Symbology::UpcE,
        F::CODE_128 => Symbology::Code128,
        F::CODE_39 => Symbology::Code39,
        F::CODE_93 => Symbology::Code93,
        F::CODABAR => Symbology::Codabar,
        F::ITF => Symbology::Itf,
        F::RSS_14 => Symbology::DataBar,
        F::RSS_EXPANDED => Symbology::DataBarExpanded,
        F::TELEPEN => Symbology::Telepen,
        F::RSS_LIMITED => Symbology::DataBarLimited,
        // UPC_EAN_EXTENSION add-ons + UNSUPORTED_FORMAT: never published
        F::UPC_EAN_EXTENSION | F::DXFilmEdge | F::UNSUPORTED_FORMAT => return None,
    })
}

fn parse_ec(s: &str) -> Option<EcLevel> {
    match s {
        "L" => Some(EcLevel::L),
        "M" => Some(EcLevel::M),
        "Q" => Some(EcLevel::Q),
        "H" => Some(EcLevel::H),
        _ => None,
    }
}

/// Every symbology an rxing pass can be restricted to.
const SYMBOLOGIES: [Symbology; 20] = [
    Symbology::QrCode,
    Symbology::MicroQrCode,
    Symbology::RectangularMicroQrCode,
    Symbology::DataMatrix,
    Symbology::Aztec,
    Symbology::Pdf417,
    Symbology::MaxiCode,
    Symbology::Ean13,
    Symbology::Ean8,
    Symbology::UpcA,
    Symbology::UpcE,
    Symbology::Code128,
    Symbology::Code39,
    Symbology::Code93,
    Symbology::Codabar,
    Symbology::Itf,
    Symbology::DataBar,
    Symbology::DataBarExpanded,
    Symbology::Telepen,
    Symbology::DataBarLimited,
];

/// The rxing format set of a caller's symbology set.
fn formats_of(set: super::Formats) -> std::collections::HashSet<rxing::BarcodeFormat> {
    SYMBOLOGIES
        .into_iter()
        .filter(|symbology| set.contains(*symbology))
        .flat_map(formats_for)
        .collect()
}

/// Our symbology → the rxing format set to restrict a pass to.
fn formats_for(only: Symbology) -> std::collections::HashSet<rxing::BarcodeFormat> {
    use rxing::BarcodeFormat as F;
    let format = match only {
        Symbology::QrCode => F::QR_CODE,
        Symbology::MicroQrCode => F::MICRO_QR_CODE,
        Symbology::RectangularMicroQrCode => F::RECTANGULAR_MICRO_QR_CODE,
        Symbology::DataMatrix => F::DATA_MATRIX,
        Symbology::Aztec => F::AZTEC,
        Symbology::Pdf417 => F::PDF_417,
        Symbology::MaxiCode => F::MAXICODE,
        Symbology::Ean13 => F::EAN_13,
        Symbology::Ean8 => F::EAN_8,
        Symbology::UpcA => F::UPC_A,
        Symbology::UpcE => F::UPC_E,
        Symbology::Code128 => F::CODE_128,
        Symbology::Code39 => F::CODE_39,
        Symbology::Code93 => F::CODE_93,
        Symbology::Codabar => F::CODABAR,
        Symbology::Itf => F::ITF,
        Symbology::DataBar => F::RSS_14,
        Symbology::DataBarExpanded => F::RSS_EXPANDED,
        Symbology::Telepen => F::TELEPEN,
        Symbology::DataBarLimited => F::RSS_LIMITED,
    };
    std::collections::HashSet::from([format])
}

/// One rxing pass under `filter`, ended as `reach` says. The decoder panics
/// caught on the second lines of its linear reads are counted there. The rows
/// of a linear reader go on past a read the walk will not collect
/// (`scan_line::Judge`): it gives way to a better one of another row. The
/// reads carry what was answered of them.
///
/// `expanded_pass`: with the `DataBar` Expanded reader's own pass over the
/// image, or without it (07-pipeline property 8): the readers of the
/// filter's general pass, rMQR's where the filter reads it alone, and
/// nothing else. That pass reads `DataBar` Expanded alone, so what this
/// leaves out is never a QR-family read.
pub(super) fn decode(
    luma: &LumaImage,
    filter: super::FormatFilter,
    expanded_pass: bool,
    reach: &Reach<'_>,
) -> Vec<RawDetection> {
    let mut judge = super::scan_line::Judge::of(luma);
    if matches!(filter, super::FormatFilter::Laid(_)) {
        judge = judge.of_laid_bars();
    }
    let reads = decode_until(
        luma,
        filter,
        expanded_pass,
        &|_| false,
        &|read| match judge.says(read) {
            SecondLines::Same => Word::Kept,
            SecondLines::Alike => Word::Held,
            SecondLines::Another | SecondLines::Nothing => Word::Refused,
        },
        reach,
    );
    let reads = reads.into_iter().map(|read| judge.sealed(read)).collect();
    reach.count(judge.panics());
    reads
}

/// Whether a pass restricted to `symbology` makes a read `admits` accepts.
/// The pass ends at the first such read ([`decode_until`]): the regions
/// around it are not searched, and the answer is the one the whole pass
/// would give (a read it filters out as a duplicate carries the content of
/// the read that replaces it). A linear reader goes on past a row that reads
/// something else, as the walk's goes on past a read it refuses.
pub(super) fn probe(
    luma: &LumaImage,
    symbology: Symbology,
    admits: &dyn Fn(&RawDetection) -> bool,
    reach: &Reach<'_>,
) -> bool {
    decode_until(
        luma,
        super::FormatFilter::Only(symbology),
        true,
        admits,
        &|read| {
            if admits(read) {
                Word::Kept
            } else {
                Word::Refused
            }
        },
        reach,
    )
    .iter()
    .any(admits)
}

/// Rows of a band [`rows_read`] asks.
const ROWS_OF_A_BAND: usize = 32;

/// What at most [`ROWS_OF_A_BAND`] rows of `band`, spread over it, read in the
/// symbology of the read `beside` which they lie, from their end toward their
/// start when `backward`, asked until one reads its bytes. The rows are read
/// as the walk's linear pass reads them, under the same hints, and nothing
/// else of the pass runs.
///
/// For a read of the inverted view, light bars on a dark ground: that view
/// gives its rows out of the image's black matrix, which
/// tells small bars apart less well than the row of pixels a dark bar is read
/// on: a light band is asked as a dark one is first, on its pixels turned to
/// their opposite, then on the view that made the read.
pub(super) fn rows_read(band: &LumaImage, beside: &RawDetection, backward: bool) -> SecondLines {
    let rows = |mut image| rows_say(&mut image, beside, backward);
    if !beside.inverted {
        return bitmap(band).map_or(SecondLines::Nothing, rows);
    }
    let light = crate::transform::invert(band);
    let said = bitmap(&light).map_or(SecondLines::Nothing, rows);
    if said == SecondLines::Same {
        return said;
    }
    let view = bitmap(band).map(|mut image| {
        image.invert();
        image
    });
    match view.map_or(SecondLines::Nothing, rows) {
        SecondLines::Nothing => said,
        again => again,
    }
}

/// What the rows [`rows_read`] asks of one view of a band, `image`, read.
fn rows_say<B: rxing::Binarizer>(
    image: &mut rxing::BinaryBitmap<B>,
    beside: &RawDetection,
    backward: bool,
) -> SecondLines {
    use rxing::oned::OneDReader as _;
    let hints = rxing::DecodeHints {
        AssumeGs1: Some(true),
        TryHarder: Some(true),
        PossibleFormats: Some(formats_for(beside.symbology)),
        ..Default::default()
    };
    let mut said = SecondLines::Nothing;
    let mut reader = rxing::oned::MultiFormatOneDReader::new(&hints);
    let height = image.get_height();
    let asked = height.min(ROWS_OF_A_BAND);
    for i in 0..asked {
        let number = (2 * i + 1) * height / (2 * asked);
        let Ok(mut row) = image.get_black_row(number) else {
            continue;
        };
        if backward {
            row.to_mut().reverse();
        }
        let number = u32::try_from(number).unwrap_or(u32::MAX);
        // a read made without a quiet zone is held to lines read as it was
        let reads: Vec<_> = if beside.cropped {
            let mut reversed = row.clone().into_owned();
            reversed.reverse();
            super::cropped::reads(&row, &reversed, number, &hints).collect()
        } else {
            reader
                .decode_row(number, &row, &hints)
                .into_iter()
                .collect()
        };
        for read in reads.iter().filter_map(observe) {
            if read.raw == beside.raw {
                return SecondLines::Same;
            }
            said = SecondLines::Another;
        }
    }
    said
}

/// One rxing pass under `filter`, ended at the first read whose observation
/// `stop` accepts: that read is then the only one returned. `expanded_pass`:
/// the `DataBar` Expanded reader's own pass runs where the filter reads that
/// symbology ([`decode`]). A linear reader goes on past a row whose read
/// `keep` does not keep (`linear_rows`).
fn decode_until(
    luma: &LumaImage,
    filter: super::FormatFilter,
    expanded_pass: bool,
    stop: &dyn Fn(&RawDetection) -> bool,
    keep: &dyn Fn(&RawDetection) -> Word,
    reach: &Reach<'_>,
) -> Vec<RawDetection> {
    use rxing::BarcodeFormat as F;
    let stop = |result: &rxing::RXingResult| observe(result).is_some_and(|read| stop(&read));
    let keep = |result: &rxing::RXingResult| observe(result).map_or(Word::Kept, |read| keep(&read));
    let possible = match filter {
        super::FormatFilter::All => None,
        super::FormatFilter::NonQr => Some(std::collections::HashSet::from([
            F::DATA_MATRIX,
            F::AZTEC,
            F::PDF_417,
            F::MAXICODE,
            F::EAN_13,
            F::EAN_8,
            F::UPC_A,
            F::UPC_E,
            F::CODE_128,
            F::CODE_39,
            F::CODE_93,
            F::CODABAR,
            F::ITF,
            F::RSS_14,
            F::RSS_EXPANDED,
            F::RSS_LIMITED,
            F::TELEPEN,
        ])),
        super::FormatFilter::QrFamily => Some(std::collections::HashSet::from([
            F::QR_CODE,
            F::MICRO_QR_CODE,
            F::RECTANGULAR_MICRO_QR_CODE,
        ])),
        super::FormatFilter::Only(symbology) => {
            Some(formats_for(symbology)).filter(|set| !set.is_empty())
        }
        super::FormatFilter::Set(set) | super::FormatFilter::Laid(set) => Some(formats_of(set)),
    };
    let laid = matches!(filter, super::FormatFilter::Laid(_));
    // the dispatcher of the general pass runs the zxing-cpp port for QR Code
    // or Micro QR only: a set with rMQR and neither of them reads rMQR in
    // the pass of its own (`decode_rmqr`), after the general one
    let (general, rmqr_alone) = match filter {
        super::FormatFilter::Only(Symbology::RectangularMicroQrCode) => (false, true),
        super::FormatFilter::Set(set) => {
            let alone = set.contains(Symbology::RectangularMicroQrCode)
                && !set.contains(Symbology::QrCode)
                && !set.contains(Symbology::MicroQrCode);
            // a set of rMQR and nothing else leaves the general pass no
            // format to read
            (
                set != super::Formats::of(&[Symbology::RectangularMicroQrCode]),
                alone,
            )
        }
        _ => (true, false),
    };
    let expanded = expanded_pass
        && match filter {
            super::FormatFilter::All
            | super::FormatFilter::NonQr
            | super::FormatFilter::Only(Symbology::DataBarExpanded) => true,
            super::FormatFilter::Set(set) => set.contains(Symbology::DataBarExpanded),
            _ => false,
        };
    // TryHarder defaults on in the helper; inverted symbols are real in the
    // artistic corpus — always on (a config knob nobody turns is debt), but
    // for a part whose bars are known to be dark.
    // `AssumeGs1`: rxing 0.9.4's Code 128 reader (the only reader that reads
    // it) then transmits an FNC1 after the data as GS (0x1D) instead of
    // dropping it, which GS1-128 needs; `non_qr` takes off what it adds
    // that ISO/IEC 15417 does not transmit (`code128_transmitted`). Every
    // pass that can read Code 128 is built here: probes and score cells read
    // the same bytes as the walk.
    let mut hints = rxing::DecodeHints {
        AlsoInverted: Some(!laid),
        AssumeGs1: Some(true),
        PossibleFormats: possible,
        ..Default::default()
    };

    // one image for every pass, whose rows and quarter turn are made once
    let Ok(mut image) = bitmap(luma) else {
        return Vec::new();
    };
    let mut view = View::of(&mut image);
    let mut results = if general {
        let mut reader = super::multi_reader::FormatReader::keeping(&keep).within(reach);
        if laid {
            reader = reader.of_laid_bars();
        }
        decode_by(&mut reader, luma, &mut view, &mut hints, &stop, reach).unwrap_or_default()
    } else {
        Vec::new()
    };
    if rmqr_alone {
        let mut hints = rxing::DecodeHints {
            AlsoInverted: Some(true),
            PossibleFormats: Some(formats_for(Symbology::RectangularMicroQrCode)),
            ..Default::default()
        };
        results.extend(decode_rmqr(luma, &mut hints, &stop, reach).unwrap_or_default());
    }
    if expanded
        && !results
            .iter()
            .any(|result| *result.getBarcodeFormat() == F::RSS_EXPANDED)
    {
        // The upstream reader can stop at an internal false finder. The
        // patched reader retains checksums, stacked rows and independent
        // confirmation; it only rejects incorrectly spaced finders.
        if let Ok(expanded) = decode_expanded(luma, &mut view, &stop, reach) {
            results.extend(expanded);
        }
    }
    results.iter().filter_map(observe).collect()
}

type Bitmap<'l> = rxing::BinaryBitmap<rxing::common::HybridBinarizer<rxing::Luma8Source<'l>>>;

/// The binarized attempt image every rxing pass reads: the helper's hybrid
/// binarizer over the luma bytes, which it borrows.
fn bitmap(luma: &LumaImage) -> rxing::common::Result<Bitmap<'_>> {
    let source = rxing::Luma8Source::new_with_slice(luma.data(), luma.width(), luma.height())?;
    Ok(rxing::BinaryBitmap::new(
        rxing::common::HybridBinarizer::new(source),
    ))
}

/// The unrestricted, family and single-format passes: the helper's reader
/// stack (`detect_multiple_in_luma_with_hints`, `TryHarder` on) as the
/// scanner's multiple reader runs it — the format dispatch in one fixed
/// order, every point in the image's frame, physically distinct copies of
/// one content kept (`multi_reader`).
fn decode_by<B: rxing::Binarizer>(
    reader: &mut super::multi_reader::FormatReader<'_>,
    luma: &LumaImage,
    view: &mut View<'_, B>,
    hints: &mut rxing::DecodeHints,
    stop: &dyn Fn(&rxing::RXingResult) -> bool,
    reach: &Reach<'_>,
) -> rxing::common::Result<Vec<rxing::RXingResult>> {
    hints.TryHarder = hints.TryHarder.or(Some(true));
    let reads = super::multi_reader::decode_view(reader, view, hints, luma, stop, reach);
    reach.count(reader.panics());
    reads
}

/// [`decode_by`] the reader whose linear rows go on past what `keep` refuses.
#[cfg(test)]
fn decode_all<B: rxing::Binarizer>(
    luma: &LumaImage,
    view: &mut View<'_, B>,
    hints: &mut rxing::DecodeHints,
    stop: &dyn Fn(&rxing::RXingResult) -> bool,
    keep: &dyn Fn(&rxing::RXingResult) -> Word,
    reach: &Reach<'_>,
) -> rxing::common::Result<Vec<rxing::RXingResult>> {
    let mut reader = super::multi_reader::FormatReader::keeping(keep).within(reach);
    decode_by(&mut reader, luma, view, hints, stop, reach)
}

fn decode_expanded<B: rxing::Binarizer>(
    luma: &LumaImage,
    view: &mut View<'_, B>,
    stop: &dyn Fn(&rxing::RXingResult) -> bool,
    reach: &Reach<'_>,
) -> rxing::common::Result<Vec<rxing::RXingResult>> {
    // The patched reader reads only TryHarder; the ladder retries inverted images.
    let hints = rxing::DecodeHints {
        TryHarder: Some(true),
        ..Default::default()
    };
    let mut reader = super::databar_expanded::RSSExpandedReader::default();
    super::multi_reader::decode_view(&mut reader, view, &hints, luma, stop, reach)
}

/// The pass of an rMQR-only filter (score cells, envelope probes): the
/// helper's reader stack — the multiple-barcode reader over a hybrid
/// binarizer, `TryHarder` on — with the format dispatcher that sends rMQR
/// to the zxing-cpp port, the reader the unrestricted passes read rMQR
/// with. The multi-use dispatcher behind the helper has no rMQR arm in
/// rxing 0.9.1: restricted to that format it ran no reader at all, and
/// every cell of an rMQR read as failed. Restricted the same way, this
/// dispatcher runs the port alone, for rMQR alone: no other reader, no
/// other symbology.
fn decode_rmqr(
    luma: &LumaImage,
    hints: &mut rxing::DecodeHints,
    stop: &dyn Fn(&rxing::RXingResult) -> bool,
    reach: &Reach<'_>,
) -> rxing::common::Result<Vec<rxing::RXingResult>> {
    hints.TryHarder = hints.TryHarder.or(Some(true));
    let mut image = bitmap(luma)?;
    let mut reader = rxing::MultiFormatReader::default();
    super::multi_reader::decode_multiple(&mut reader, &mut image, hints, luma, stop, reach)
}

/// Which rxing QR reader produced a result — it decides what
/// `getRawBytes()` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reader {
    /// The zxing-cpp port: `getRawBytes()` is the payload itself.
    Port,
    /// The `ZXing`-lineage reader: `getRawBytes()` is the RS-corrected data
    /// codeword stream of a symbol at this EC level.
    Codewords(EcLevel),
}

/// Tell the readers apart by what each deterministically writes (rxing
/// 0.9.1-0.9.3): the port states the EC level as a letter, the
/// `ZXing`-lineage reader as its format-bits value (M=0 · L=1 · H=2 · Q=3).
/// Micro QR and rMQR exist only on the port. `None`: neither shape — the
/// bytes' meaning is unknown.
fn reader(symbology: Symbology, ec_level: Option<&str>) -> Option<Reader> {
    if symbology != Symbology::QrCode {
        return Some(Reader::Port);
    }
    match ec_level? {
        "L" | "M" | "Q" | "H" => Some(Reader::Port),
        "0" => Some(Reader::Codewords(EcLevel::M)),
        "1" => Some(Reader::Codewords(EcLevel::L)),
        "2" => Some(Reader::Codewords(EcLevel::H)),
        "3" => Some(Reader::Codewords(EcLevel::Q)),
        _ => None,
    }
}

/// What the port's AIM modifier (ISO 18004 Annex F) observes: 2 · 4 · 6 =
/// ECI in use, 3/4 = FNC1 first (GS1), 5/6 = FNC1 second (an AIM
/// application), 0-2 = no FNC1; an identifier that does not parse observes
/// neither. A QR Code Model 1 symbol (`]Q0`) states the one fact of its
/// identifier the content does not carry (`identifier::published`).
fn port_modifier(symbology: Symbology, modifier: Option<u8>) -> (EciEvidence, Fnc1, Stated) {
    let eci = match modifier {
        Some(2 | 4 | 6) => EciEvidence::Signalled,
        Some(_) => EciEvidence::NoEci,
        None => EciEvidence::Unobserved,
    };
    let fnc1 = match modifier {
        Some(3 | 4) => Fnc1::First,
        Some(5 | 6) => Fnc1::Second,
        Some(_) => Fnc1::None,
        None => Fnc1::Unobserved,
    };
    let identifier = if symbology == Symbology::QrCode && modifier == Some(0) {
        Stated::One(symbology_identifier::QR_MODEL_1)
    } else {
        Stated::Nothing
    };
    (eci, fnc1, identifier)
}

/// Whether the reader read `result` on the inverted view of the image.
fn inverted(result: &rxing::RXingResult) -> bool {
    matches!(
        result.getRXingResultMetadata().get(&MetaKey::IS_INVERTED),
        Some(MetaValue::IsInverted(true))
    )
}

/// Map one rxing result to an observation. `None`: a format we refuse to
/// publish, or a QR-family result whose original bytes cannot be
/// established — never published with a stand-in.
fn observe(result: &rxing::RXingResult) -> Option<RawDetection> {
    let symbology = map_symbology(*result.getBarcodeFormat())?;
    let metadata = result.getRXingResultMetadata();
    let ec_level = match metadata.get(&MetaKey::ERROR_CORRECTION_LEVEL) {
        Some(MetaValue::ErrorCorrectionLevel(level)) => Some(level.as_str()),
        _ => None,
    };
    let identifier = match metadata.get(&MetaKey::SYMBOLOGY_IDENTIFIER) {
        Some(MetaValue::SymbologyIdentifier(id)) => id.as_str(),
        _ => "",
    };
    let mut detection = RawDetection {
        symbology,
        raw: Vec::new(),
        eci: EciEvidence::Unobserved,
        masked_stream: None,
        corners: None,
        version: None,
        ec: ec_level.and_then(parse_ec),
        mask: None,
        fnc1: Fnc1::Unobserved,
        parsed: false,
        engine: EngineKind::Rxing,
        segments: Segments::NotObserved,
        engine_reading: EngineReading::None,
        location: None,
        matrix_region: None,
        footprint: Footprint::unavailable(),
        line: None,
        inverted: inverted(result),
        cropped: super::cropped::is_cropped(result),
        second_lines: None,
        characters: Vec::new(),
        locate: None,
        needs_confirmation: false,
        linked_composite: false,
        margin: Margin::Unknown,
        identifier: Stated::Nothing,
    };
    if !symbology.is_qr_family() {
        return non_qr(detection, result, identifier, ec_level);
    }
    let reader = reader(symbology, ec_level)?;
    detection.footprint = footprint(symbology, Some(reader), result.getPoints());
    detection.location = location(result.getPoints()).map(|points| match reader {
        // rxing 0.9.3's grid sampler returns TL, TR, BL, BR. Keep the
        // cyclic corner order required by the scanner's grid re-read.
        Reader::Port => [points[0], points[1], points[3], points[2]],
        Reader::Codewords(_) => points,
    });
    // a corner the sampler could not project is its (0,0) default, not a
    // measurement: no exclusion region from it
    if reader == Reader::Port
        && result.getPoints().len() == 4
        && !result.getPoints().iter().any(|p| unprojected(*p))
    {
        detection.matrix_region = detection.location.map(|corners| super::MatrixRegion {
            corners,
            grid: None,
        });
    }
    match reader {
        Reader::Port => {
            let raw = result.getRawBytes();
            // a plain read of ASCII text carries that text's bytes: anything
            // else is not the port's payload (another reader's shape). An
            // empty text claims nothing of them: it is what rxing renders for
            // a segment its decoders reject (a Kanji pair 5949-5951)
            let text = result.getText();
            if identifier == "]Q1" && !text.is_empty() && text.is_ascii() && !reads_as(raw, text) {
                return None;
            }
            detection.raw = raw.to_vec();
            let modifier = identifier
                .strip_prefix("]Q")
                .and_then(|m| m.parse::<u8>().ok());
            (detection.eci, detection.fnc1, detection.identifier) =
                port_modifier(symbology, modifier);
            detection.engine_reading = EngineReading::of(&detection.raw, result.getText());
            detection.locate = locate_hint(&detection, result, modifier);
        }
        Reader::Codewords(ec) => {
            let codewords = result.getRawBytes();
            let parsed = crate::rescue::version_of_data(codewords.len(), ec)
                .and_then(|version| bitstream::parse(codewords, version))?;
            // the parse must be the reader's own: its byte-mode segments,
            // in order (none with none)
            let segments: Vec<&[u8]> = parsed
                .byte_segments
                .iter()
                .filter_map(|range| parsed.bytes.get(range.clone()))
                .collect();
            let reader_segments: Vec<&[u8]> = match metadata.get(&MetaKey::BYTE_SEGMENTS) {
                Some(MetaValue::ByteSegments(own)) => own.iter().map(Vec::as_slice).collect(),
                _ => Vec::new(),
            };
            if segments != reader_segments {
                return None;
            }
            detection.raw = parsed.bytes;
            detection.eci = EciEvidence::from_marks(parsed.eci);
            detection.fnc1 = parsed.fnc1;
            detection.segments = Segments::Observed(parsed.segments);
            detection.parsed = true;
            // the EC level this reader states is not published: the
            // detection metadata stays exactly what it was before
            detection.ec = None;
        }
    }
    Some(detection)
}

/// A result of another symbology than the QR family: outside the QR
/// content contract, the engine's reading, never its byte segments (they
/// omit every non-byte encodation), and the footprint its points measured.
fn non_qr(
    mut detection: RawDetection,
    result: &rxing::RXingResult,
    identifier: &str,
    ec_level: Option<&str>,
) -> Option<RawDetection> {
    let symbology = detection.symbology;
    let text = match symbology {
        // DataBar (RSS-14) and DataBar Limited carry a GTIN-14: any other
        // text is no DataBar the reader decoded
        Symbology::DataBar | Symbology::DataBarLimited => {
            let (gtin, linked) = databar_gtin(result.getText())?;
            detection.linked_composite = linked;
            gtin
        }
        Symbology::Code128 => {
            let (text, fnc1) = code128_transmitted(result.getText(), result.getRawBytes());
            detection.fnc1 = fnc1.unwrap_or_else(|| identifier_fnc1(identifier));
            detection.characters = result.getRawBytes().to_vec();
            text
        }
        Symbology::Aztec => {
            let (text, fnc1) =
                aztec_transmitted(result.getText(), result.getRawBytes(), result.getNumBits());
            detection.fnc1 = fnc1;
            text
        }
        // the data codewords decide; the identifier when there are none
        Symbology::DataMatrix => {
            let (text, fnc1) = data_matrix_transmitted(result.getText(), result.getRawBytes());
            detection.fnc1 = fnc1.unwrap_or_else(|| identifier_fnc1(identifier));
            text
        }
        _ => {
            detection.fnc1 = identifier_fnc1(identifier);
            Cow::Borrowed(result.getText())
        }
    };
    detection.footprint = footprint(symbology, None, result.getPoints());
    detection.line = match (symbology, result.getPoints()) {
        (Symbology::Codabar | Symbology::Telepen, [a, b]) => {
            Some([a, b].map(|p| Point { x: p.x, y: p.y }))
        }
        _ => None,
    };
    detection.raw = non_qr_raw(&text);
    detection.identifier = Stated::of(symbology_identifier::of_read(
        symbology,
        detection.fnc1,
        &detection.raw,
        ec_level,
    ));
    detection.needs_confirmation = needs_confirmation(symbology, ec_level);
    Some(detection)
}

/// A `DataBar` (RSS-14) or `DataBar` Limited text as its GTIN-14, and
/// whether the symbol's linkage flag is set. ISO/IEC 24724 adds the flag to
/// the symbol value. The pinned decoder (`qrcode-ai-rxing` 0.10.6) takes it
/// off and writes the GTIN-14 of a linked symbol like any other: its text is
/// 14 digits and the flag is not reported, so `false`. rxing 0.9.4 wrote,
/// for a linked `DataBar`, the 14 digits `1` + the 13 GTIN data digits, then
/// a check digit computed over all fourteen: such a text still reads as the
/// GTIN-14 with the flag set, the flag digit dropped and the GTIN-14 check
/// digit computed from the 13 data digits (rxing's last digit is the flag's,
/// not the GTIN's). Any other text is no `DataBar` the reader decoded.
fn databar_gtin(text: &str) -> Option<(Cow<'_, str>, bool)> {
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    match text.len() {
        14 => Some((Cow::Borrowed(text), false)),
        15 if text.starts_with('1') => {
            let data = text.get(1..14)?;
            let check = crate::gs1::check_digit_of(data)?;
            Some((Cow::Owned(format!("{data}{check}")), true))
        }
        _ => None,
    }
}

/// Code 128 symbol character values (ISO/IEC 15417 Table 1): the start
/// characters and the function characters whose meaning depends on the
/// code set.
mod code128 {
    pub(super) const START_A: u8 = 103;
    pub(super) const START_B: u8 = 104;
    pub(super) const START_C: u8 = 105;
    pub(super) const FNC1: u8 = 102;
    /// Code A/B: SHIFT, the next character only from the other set.
    pub(super) const SHIFT: u8 = 98;
    /// Code A/B: CODE C.
    pub(super) const CODE_C: u8 = 99;
    /// Code A/C: CODE B; Code B: FNC4.
    pub(super) const CODE_B: u8 = 100;
    /// Code B/C: CODE A; Code A: FNC4.
    pub(super) const CODE_A: u8 = 101;
}

/// Where a Code 128 symbol's first FNC1 stands, from its symbol character
/// values (rxing's raw bytes: the start character, the data and function
/// characters, then the check and stop characters), read as zxing-cpp reads
/// them (ISO/IEC 15417 Annex B).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Code128Fnc1 {
    /// Before any data character: GS1-128 (`]C1`, Annex B.1).
    First,
    /// Right after an application indicator (`]C2`, Annex B.2): one letter
    /// `A`-`Z` or `a`-`z` of Code A or B, the FNC1 read in Code A or B, or
    /// two digits, the FNC1 read in Code C.
    Second {
        /// The indicator is two digits.
        digits: bool,
    },
    /// After anything else (a digit or a punctuation mark of Code A or B, a
    /// control or FNC4-extended character, more data), or no FNC1 at all:
    /// every FNC1 is a GS (Annex B.3).
    Neither,
}

/// Code A and B: the code set a SHIFT or a code-set change does not name.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Code128Set {
    A,
    B,
    C,
}

/// The position of a Code 128 symbol's first FNC1 ([`Code128Fnc1`]); `None`
/// for values that are no Code 128 symbol. Code-set changes, shifts and
/// FNC2-FNC4 are no data; FNC4 extends the next character (or latches
/// extension, twice), which then is no letter.
fn code128_fnc1(codes: &[u8]) -> Option<Code128Fnc1> {
    use code128::{CODE_A, CODE_B, CODE_C, FNC1, SHIFT, START_A, START_B, START_C};
    let (start, rest) = codes.split_first()?;
    // the check and stop characters close the symbol: never data
    let body = rest.get(..rest.len().checked_sub(2)?)?;
    let mut set = match *start {
        START_A => Code128Set::A,
        START_B => Code128Set::B,
        START_C => Code128Set::C,
        _ => return None,
    };
    let other = |set| {
        if set == Code128Set::A {
            Code128Set::B
        } else {
            Code128Set::A
        }
    };
    // the first characters of the text, as far as the rule reads it
    let mut text = [0u8; 2];
    let mut len = 0usize;
    let mut shift = false;
    let mut fnc4_latched = false;
    let mut fnc4_next = false;
    for &code in body {
        if len > 2 {
            return Some(Code128Fnc1::Neither);
        }
        if code == FNC1 {
            let indicator = text.get(..len.min(2)).unwrap_or_default();
            return Some(match (set, len, indicator) {
                (_, 0, _) => Code128Fnc1::First,
                (Code128Set::C, 2, [a, b]) if a.is_ascii_digit() && b.is_ascii_digit() => {
                    Code128Fnc1::Second { digits: true }
                }
                (Code128Set::A | Code128Set::B, 1, [c]) if c.is_ascii_alphabetic() => {
                    Code128Fnc1::Second { digits: false }
                }
                _ => Code128Fnc1::Neither,
            });
        }
        if set == Code128Set::C {
            match code {
                0..=99 => {
                    code128_push(&mut text, &mut len, b'0' + code / 10);
                    code128_push(&mut text, &mut len, b'0' + code % 10);
                }
                CODE_A => set = Code128Set::A,
                CODE_B => set = Code128Set::B,
                _ => return None,
            }
            continue;
        }
        let unshift = shift;
        match code {
            // a character: Code A's 64-95 are the control characters
            0..=95 => {
                let base = if set == Code128Set::A && code >= 64 {
                    code - 64
                } else {
                    code + 32
                };
                let extended = fnc4_latched != fnc4_next;
                code128_push(
                    &mut text,
                    &mut len,
                    if extended { base | 0x80 } else { base },
                );
                fnc4_next = false;
            }
            // FNC3, FNC2
            96 | 97 => {}
            SHIFT if !shift => {
                shift = true;
                set = other(set);
            }
            // the code of the current set is its FNC4
            CODE_A | CODE_B => {
                let named = if code == CODE_A {
                    Code128Set::A
                } else {
                    Code128Set::B
                };
                if set == named {
                    if fnc4_next {
                        fnc4_latched = !fnc4_latched;
                    }
                    fnc4_next = !fnc4_next;
                } else {
                    set = named;
                }
            }
            CODE_C => set = Code128Set::C,
            _ => return None,
        }
        if unshift {
            set = other(set);
            shift = false;
        }
    }
    Some(Code128Fnc1::Neither)
}

/// One more character of the text [`code128_fnc1`] reads: kept while it is
/// one of the first two, counted always.
fn code128_push(text: &mut [u8; 2], len: &mut usize, c: u8) {
    if let Some(slot) = text.get_mut(*len) {
        *slot = c;
    }
    *len += 1;
}

/// What ISO/IEC 15417 (and GS1 General Specifications 5.4.6.4 / 5.4.7.4)
/// transmits for a Code 128 read that rxing 0.9.4 made under `AssumeGs1`:
/// an FNC1 in first position is not transmitted (the `]C1` identifier says
/// it), nor one right after an application indicator, a letter or a digit
/// pair; any other FNC1 is transmitted as GS (0x1D). Under that hint rxing
/// writes `]C1` before the data for the first and a GS for every other
/// FNC1, and states `]C2` for one after any first character, a digit or a
/// punctuation mark too, but `]C0` for one after a Code C digit pair, which
/// it counts as two characters. The `]C1` and the indicator's GS are taken
/// off here, each only where the symbol's characters ([`code128_fnc1`]) put
/// that FNC1 there and rxing wrote it, so a symbol without FNC1 reads
/// exactly as without the hint. Returns the text and the FNC1 position the
/// symbol's characters put: first (`]C1`), second (`]C2`), or neither, a GS
/// (`]C0`); `None` when they are no Code 128 symbol.
fn code128_transmitted<'a>(text: &'a str, codes: &[u8]) -> (Cow<'a, str>, Option<Fnc1>) {
    let (transmitted, fnc1) = match code128_fnc1(codes) {
        Some(Code128Fnc1::First) => (text.strip_prefix("]C1").map(Cow::Borrowed), Fnc1::First),
        Some(Code128Fnc1::Second { digits }) => (
            without_gs_at(text, if digits { 2 } else { 1 }),
            Fnc1::Second,
        ),
        Some(Code128Fnc1::Neither) => (Some(Cow::Borrowed(text)), Fnc1::None),
        None => return (Cow::Borrowed(text), None),
    };
    (transmitted.unwrap_or(Cow::Borrowed(text)), Some(fnc1))
}

/// Aztec Code character tables (ISO/IEC 24778 Table 2): the codes that
/// change tables, per table; every other code is a data character.
mod aztec {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum Table {
        Upper,
        Lower,
        Mixed,
        Punct,
        Digit,
    }

    /// What one code of a table does.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum Code {
        /// A latch (`true`) or a shift (`false`) to a table.
        Change(Table, bool),
        /// Punct code 0: FLG(n), followed by the 3-bit `n`.
        Flag,
        /// Data: a character, or the binary shift (31 in Upper, Lower and Mixed) whose bytes
        /// follow.
        Data,
    }

    /// The code's width in bits: 4 in Digit, 5 elsewhere.
    pub(super) const fn width(table: Table) -> usize {
        match table {
            Table::Digit => 4,
            _ => 5,
        }
    }

    pub(super) const fn code(table: Table, value: u32) -> Code {
        use Table::{Digit, Lower, Mixed, Punct, Upper};
        match (table, value) {
            (Upper | Lower | Mixed | Digit, 0) => Code::Change(Punct, false),
            (Punct, 0) => Code::Flag,
            (Upper | Mixed, 28) => Code::Change(Lower, true),
            (Lower, 28) | (Digit, 15) => Code::Change(Upper, false),
            (Upper | Lower, 29) => Code::Change(Mixed, true),
            (Upper | Lower, 30) => Code::Change(Digit, true),
            (Mixed, 29) | (Punct, 31) | (Digit, 14) => Code::Change(Upper, true),
            (Mixed, 30) => Code::Change(Punct, true),
            _ => Code::Data,
        }
    }

    /// What a data code of a table is.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(super) enum Class {
        /// `A`-`Z` (Upper) or `a`-`z` (Lower).
        Letter,
        /// `0`-`9` (Digit).
        Digit,
        /// The binary shift (31 in Upper, Lower and Mixed): a length, then
        /// that many bytes.
        BinaryShift,
        /// Any other character: space, punctuation, a control.
        Other,
    }

    pub(super) const fn class(table: Table, value: u32) -> Class {
        use Table::{Digit, Lower, Mixed, Upper};
        match (table, value) {
            (Upper | Lower, 2..=27) => Class::Letter,
            (Digit, 2..=11) => Class::Digit,
            (Upper | Lower | Mixed, 31) => Class::BinaryShift,
            _ => Class::Other,
        }
    }
}

/// Where an Aztec symbol's first FNC1 (FLG(0), ISO/IEC 24778 7.3.1.2)
/// stands among its data characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AztecFnc1 {
    /// Before any data character: GS1 data, `]z1`.
    First,
    /// After an initial letter (`digits: false`) or pair of digits: an
    /// application indicator first, `]z2`.
    AfterOne {
        /// The indicator is a pair of digits.
        digits: bool,
    },
    /// At neither position: every FLG(0) is a GS (0x1D) in the data.
    None,
}

/// Where an Aztec symbol's first FNC1 stands ([`AztecFnc1`]). `bits` holds
/// the corrected data bits, most significant first (rxing's raw bytes and
/// bit count); table changes and ECI flags (FLG(1) to FLG(6) and their
/// digits) are no data; a binary shift's bytes are data characters, letters
/// and digits as ASCII reads them (zxing-cpp's rule). Tables change as
/// rxing's decoder changes them (a shift returns to the table it was invoked
/// from, a shift included; a binary shift returns to the table it was coded
/// in). rxing 0.9.4 reports neither position: it states `]z0` and writes
/// every FNC1 as a GS.
fn aztec_fnc1(bits: &[u8], num_bits: usize) -> AztecFnc1 {
    use aztec::{Class, Code, Table};
    /// The data characters read so far, while FNC1 can still follow them
    /// at a position.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Prefix {
        Empty,
        Letter,
        Digit,
        Digits,
    }
    // one more data character: the prefix it makes, or `None` when no FNC1
    // position remains after it
    let grow = |prefix: Prefix, class: Class| match (prefix, class) {
        (Prefix::Empty, Class::Letter) => Some(Prefix::Letter),
        (Prefix::Empty, Class::Digit) => Some(Prefix::Digit),
        (Prefix::Digit, Class::Digit) => Some(Prefix::Digits),
        _ => None,
    };
    let mut at = 0usize;
    let mut read = |width: usize| -> Option<u32> {
        let end = at.checked_add(width).filter(|end| *end <= num_bits)?;
        let mut value = 0u32;
        for index in at..end {
            let byte = bits.get(index / 8)?;
            value = (value << 1) + u32::from((byte >> (7 - index % 8)) & 1);
        }
        at = end;
        Some(value)
    };
    let (mut latch, mut current) = (Table::Upper, Table::Upper);
    let mut prefix = Prefix::Empty;
    loop {
        let Some(value) = read(aztec::width(current)) else {
            return AztecFnc1::None;
        };
        match aztec::code(current, value) {
            Code::Change(table, is_latch) => {
                latch = if is_latch { table } else { current };
                current = table;
            }
            Code::Flag => match read(3) {
                Some(0) => {
                    return match prefix {
                        Prefix::Empty => AztecFnc1::First,
                        Prefix::Letter => AztecFnc1::AfterOne { digits: false },
                        Prefix::Digits => AztecFnc1::AfterOne { digits: true },
                        Prefix::Digit => AztecFnc1::None,
                    };
                }
                Some(n @ 1..=6) => {
                    // an ECI designator: n digits of 4 bits, then back
                    let digits = usize::try_from(4 * n).ok().and_then(&mut read);
                    if digits.is_none() {
                        return AztecFnc1::None;
                    }
                    current = latch;
                }
                _ => return AztecFnc1::None,
            },
            Code::Data => match aztec::class(current, value) {
                Class::BinaryShift => {
                    // a 5-bit length; 0 announces an 11-bit length past 31,
                    // bytes after which no FNC1 position remains
                    let Some(length @ 1..) = read(5) else {
                        return AztecFnc1::None;
                    };
                    // the prefix holds two characters at most: the walk
                    // decides within the first three bytes
                    for _ in 0..length {
                        let Some(byte) = read(8).and_then(|b| u8::try_from(b).ok()) else {
                            return AztecFnc1::None;
                        };
                        let class = if byte.is_ascii_alphabetic() {
                            Class::Letter
                        } else if byte.is_ascii_digit() {
                            Class::Digit
                        } else {
                            Class::Other
                        };
                        let Some(grown) = grow(prefix, class) else {
                            return AztecFnc1::None;
                        };
                        prefix = grown;
                    }
                    latch = current;
                }
                class => {
                    let Some(grown) = grow(prefix, class) else {
                        return AztecFnc1::None;
                    };
                    prefix = grown;
                    current = latch;
                }
            },
        }
    }
}

/// Whether an Aztec message opens with a structured-append header: M/L then
/// U/L as its first two codes, in a message longer than 20 bits (zxing-cpp's
/// test; ISO/IEC 24778 8.4). rxing 0.9.4 does not decode the header: it
/// reads it as data, so such a read states no identifier.
fn aztec_structured_append(bits: &[u8], num_bits: usize) -> bool {
    const ML_UL: u16 = 0b11101_11101;
    num_bits > 20
        && matches!(bits, [high, low, ..] if (u16::from(*high) << 2) | u16::from(*low >> 6) == ML_UL)
}

/// What ISO/IEC 24778 transmits for an Aztec read: an FNC1 in first
/// position is not transmitted (the `]z1` identifier says it), nor one after
/// an initial letter or pair of digits (`]z2`: the application indicator
/// comes first); any later FNC1 is a GS (0x1D). rxing 0.9.4 writes a GS for
/// every FLG(0): that character is taken off where the symbol's bits
/// ([`aztec_fnc1`]) put an FNC1 at one of those positions and rxing wrote
/// it, so a symbol whose data holds a GS character reads exactly as before.
/// Returns the text and the FNC1 position: `Unobserved` when rxing's text
/// does not hold the FNC1 the bits put there, or the message opens with a
/// structured-append header (its positions follow the header).
fn aztec_transmitted<'a>(text: &'a str, bits: &[u8], num_bits: usize) -> (Cow<'a, str>, Fnc1) {
    if aztec_structured_append(bits, num_bits) {
        return (Cow::Borrowed(text), Fnc1::Unobserved);
    }
    let (taken, fnc1) = match aztec_fnc1(bits, num_bits) {
        AztecFnc1::None => return (Cow::Borrowed(text), Fnc1::None),
        AztecFnc1::First => (text.strip_prefix('\u{1d}').map(Cow::Borrowed), Fnc1::First),
        AztecFnc1::AfterOne { digits } => (
            without_gs_at(text, if digits { 2 } else { 1 }),
            Fnc1::Second,
        ),
    };
    match taken {
        Some(rest) => (rest, fnc1),
        None => (Cow::Borrowed(text), Fnc1::Unobserved),
    }
}

/// Where a Data Matrix symbol's data puts an FNC1 (codeword 232) at its
/// head, and what rxing 0.9.4 wrote of it (ISO/IEC 16022, ASCII
/// encodation). zxing-cpp's rule: FNC1 as the first codeword (the fifth
/// behind a structured-append header) is GS1 data; as the next one, after a
/// letter or a digit pair, it is an application indicator's; anywhere else
/// it is a GS (0x1D). rxing drops an FNC1 in that second position whatever
/// precedes it, an FNC1 too, and forgets the header's positions after a
/// character.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DataMatrixFnc1 {
    /// First: not transmitted, `]d2`.
    First,
    /// First, and the next codeword is an FNC1 too: a GS before the data,
    /// which rxing did not write.
    FirstTwice,
    /// After a letter or a digit pair: not transmitted, `]d3`.
    Second {
        /// rxing wrote a GS after the letter (behind a structured-append
        /// header).
        written: bool,
    },
    /// Second after anything else: a GS that rxing did not write, after
    /// `at` characters of its text.
    Unwritten {
        /// Characters rxing wrote for the codeword before it: one
        /// character, none (reader programming, upper shift) or a macro's
        /// seven-character header.
        at: usize,
    },
    /// No FNC1 at the head: rxing wrote every one as a GS.
    None,
}

/// What a Data Matrix symbol's data codewords (rxing's raw bytes) put at the
/// head of its data ([`DataMatrixFnc1`]); `None` when there are none.
fn data_matrix_fnc1(codewords: &[u8]) -> Option<DataMatrixFnc1> {
    const FNC1: u8 = 232;
    const STRUCTURED_APPEND: u8 = 233;
    let header = codewords.first() == Some(&STRUCTURED_APPEND);
    let start = if header { 4 } else { 0 };
    let first = *codewords.get(start)?;
    if first == FNC1 {
        return Some(if codewords.get(start + 1) == Some(&FNC1) {
            DataMatrixFnc1::FirstTwice
        } else {
            DataMatrixFnc1::First
        });
    }
    if codewords.get(start + 1) != Some(&FNC1) {
        return Some(DataMatrixFnc1::None);
    }
    Some(match first {
        // `A`-`Z`, `a`-`z` (ASCII value + 1): rxing's decoder returns to its
        // loop after a character, where the header's positions are reset
        66..=91 | 98..=123 => DataMatrixFnc1::Second { written: header },
        // a digit pair
        130..=229 => DataMatrixFnc1::Second { written: false },
        // another character: rxing drops the FNC1, unless behind a header
        // (where it wrote the GS)
        1..=128 if !header => DataMatrixFnc1::Unwritten { at: 1 },
        // reader programming, upper shift
        234 | 235 => DataMatrixFnc1::Unwritten { at: 0 },
        // the 05 and 06 macros: `[)>` RS `05` GS
        236 | 237 => DataMatrixFnc1::Unwritten { at: 7 },
        // pad ends the data; a latch or an ECI reads the next codeword;
        // behind a header rxing wrote the GS after a character
        _ => DataMatrixFnc1::None,
    })
}

/// What zxing-cpp transmits for a Data Matrix read ([`DataMatrixFnc1`]):
/// rxing's text with the GS it wrote for an application indicator's FNC1
/// taken off, or the GS it dropped put back. Returns the text and the FNC1
/// position: `Unobserved` when rxing's text does not hold what its codewords
/// say it wrote; `None` when there are no codewords.
fn data_matrix_transmitted<'a>(text: &'a str, codewords: &[u8]) -> (Cow<'a, str>, Option<Fnc1>) {
    let (fixed, fnc1) = match data_matrix_fnc1(codewords) {
        None => return (Cow::Borrowed(text), None),
        Some(DataMatrixFnc1::First) => (Some(Cow::Borrowed(text)), Fnc1::First),
        Some(DataMatrixFnc1::FirstTwice) => (with_gs_at(text, 0), Fnc1::First),
        Some(DataMatrixFnc1::Second { written: false }) => {
            (Some(Cow::Borrowed(text)), Fnc1::Second)
        }
        Some(DataMatrixFnc1::Second { written: true }) => (without_gs_at(text, 1), Fnc1::Second),
        Some(DataMatrixFnc1::Unwritten { at }) => (with_gs_at(text, at), Fnc1::None),
        Some(DataMatrixFnc1::None) => (Some(Cow::Borrowed(text)), Fnc1::None),
    };
    match fixed {
        Some(fixed) => (fixed, Some(fnc1)),
        None => (Cow::Borrowed(text), Some(Fnc1::Unobserved)),
    }
}

/// `text` without its character at `index`, when that character is a GS
/// (0x1D): an FNC1 the reader wrote where ISO/IEC 15417 and 24778 transmit
/// none.
fn without_gs_at(text: &str, index: usize) -> Option<Cow<'_, str>> {
    let (at, ch) = text.char_indices().nth(index)?;
    (ch == '\u{1d}').then(|| {
        let mut out = String::with_capacity(text.len() - 1);
        out.push_str(&text[..at]);
        out.push_str(&text[at + 1..]);
        Cow::Owned(out)
    })
}

/// `text` with a GS (0x1D) inserted before its character at `index` (at its
/// end when `index` is its length): an FNC1 the reader dropped where ISO/IEC
/// 16022 transmits a GS. `None` when `text` is shorter.
fn with_gs_at(text: &str, index: usize) -> Option<Cow<'static, str>> {
    let at = match text.char_indices().nth(index) {
        Some((at, _)) => at,
        None if text.chars().count() == index => text.len(),
        None => return None,
    };
    let mut out = String::with_capacity(text.len() + 1);
    out.push_str(&text[..at]);
    out.push('\u{1d}');
    out.push_str(&text[at..]);
    Some(Cow::Owned(out))
}

/// rxing 0.9.3's grid sampler default for a corner no sampling region
/// covers (`default_grid_sampler.rs`, `projectCorner`): exactly (0,0),
/// without the half pixel every projected corner carries.
fn unprojected(p: rxing::Point) -> bool {
    p.x.to_bits() == 0 && p.y.to_bits() == 0
}

/// What an rxing result's points measured of its symbol, in attempt space
/// and before validation (`occurrence` module doc): never completed or
/// extended. QR family: the port's four sampler corners (TL, TR, BL, BR,
/// outer corners plus half a pixel) as the quad TL, TR, BR, BL on the outer
/// corners; the lineage reader's finder centres (and alignment pattern) as
/// partial points. Data Matrix and Aztec: their four corners. PDF417: the
/// symbol corners of its eight vertices (TL, BL, TR, BR, then the codeword
/// area's four) when all are present — missing vertices lose their index,
/// so fewer are partial. Linear symbologies: the scan line's two points
/// (`DataBar` Limited's are its first and last bar pixels on that line).
/// `DataBar` and its Expanded form: the finder spans, partial. `MaxiCode`:
/// its points, partial, if any (rxing 0.9.3 reports none).
fn footprint(symbology: Symbology, reader: Option<Reader>, points: &[rxing::Point]) -> Footprint {
    let measured: Vec<Point> = points.iter().map(|p| Point { x: p.x, y: p.y }).collect();
    let quad = |order: [usize; 4]| order.map(|i| measured[i]).to_vec();
    let (kind, published) = match symbology {
        _ if measured.is_empty() => return Footprint::unavailable(),
        // measured by the scanner's own row loop, for its acceptance alone:
        // the report states no place for these two (spec/01 § occurrences)
        Symbology::Codabar | Symbology::Telepen => return Footprint::unavailable(),
        Symbology::QrCode | Symbology::MicroQrCode | Symbology::RectangularMicroQrCode => {
            match reader {
                Some(Reader::Port)
                    if points.len() == 4 && !points.iter().any(|p| unprojected(*p)) =>
                {
                    let outer = quad([0, 1, 3, 2])
                        .into_iter()
                        .map(|p| Point {
                            x: p.x - 0.5,
                            y: p.y - 0.5,
                        })
                        .collect();
                    (Kind::Quad, outer)
                }
                _ => (
                    Kind::Partial,
                    points
                        .iter()
                        .filter(|p| !unprojected(**p))
                        .map(|p| Point { x: p.x, y: p.y })
                        .collect(),
                ),
            }
        }
        Symbology::DataMatrix | Symbology::Aztec if measured.len() == 4 => (Kind::Quad, measured),
        Symbology::Pdf417 if measured.len() == 8 => (Kind::Quad, quad([0, 2, 3, 1])),
        Symbology::DataMatrix
        | Symbology::Aztec
        | Symbology::Pdf417
        | Symbology::MaxiCode
        | Symbology::DataBar
        | Symbology::DataBarExpanded => (Kind::Partial, measured),
        _ if measured.len() == 2 => (Kind::Segment, measured),
        _ => (Kind::Partial, measured),
    };
    Footprint::candidate(kind, published, EngineKind::Rxing)
}

/// Whether a port read's bytes are its text: the text's own bytes or, behind
/// a byte-order mark, the text rxing decodes them to — its decoders sniff
/// and strip the mark (`encoding_rs`'s `Encoding::decode`, the call rxing
/// makes).
fn reads_as(raw: &[u8], text: &str) -> bool {
    match raw {
        [0xEF, 0xBB, 0xBF, ..] | [0xFE, 0xFF, ..] | [0xFF, 0xFE, ..] => {
            encoding_rs::UTF_8.decode(raw).0 == text
        }
        _ => raw == text.as_bytes(),
    }
}

/// Whether a non-QR read waits for a read at an independent scale before the
/// walk publishes it: UPC-E, `DataBar`, `DataBar` Limited and `DataBar`
/// Expanded — rxing reads them out of module noise, and a check digit or a
/// checksum is all that guards their payload — and PDF417 at
/// error-correction level 0 or 1, or at no stated level: `2^(level + 1)` EC
/// codewords, two or four, barely refuse a misread.
fn needs_confirmation(symbology: Symbology, ec_level: Option<&str>) -> bool {
    match symbology {
        Symbology::UpcE
        | Symbology::DataBar
        | Symbology::DataBarLimited
        | Symbology::DataBarExpanded => true,
        Symbology::Pdf417 => ec_level
            .and_then(|level| level.parse::<u8>().ok())
            .is_none_or(|level| level < 2),
        _ => false,
    }
}

/// A non-QR read's bytes (spec/01 § raw): the ISO/IEC 8859-1 encoding of
/// the engine's text when every character is at most U+00FF — exactly the
/// symbol's bytes on the engine's paths without ECI — else its UTF-8.
fn non_qr_raw(text: &str) -> Vec<u8> {
    text.chars()
        .map(|c| u8::try_from(u32::from(c)).ok())
        .collect::<Option<Vec<u8>>>()
        .unwrap_or_else(|| text.as_bytes().to_vec())
}

/// The FNC1 position an ISO/IEC 15424 symbology identifier states: Data
/// Matrix `]d2`/`]d5` and GS1-128 `]C1` first, `]d3`/`]d6`/`]C2` second,
/// `]d1`/`]d4`/`]C0`/`]C4` none; any other identifier says nothing of it.
fn identifier_fnc1(identifier: &str) -> Fnc1 {
    match identifier {
        "]d2" | "]d5" | "]C1" => Fnc1::First,
        "]d3" | "]d6" | "]C2" => Fnc1::Second,
        "]d1" | "]d4" | "]C0" | "]C4" => Fnc1::None,
        _ => Fnc1::Unobserved,
    }
}

/// A QR-family result's points as four corners: the port's four outer
/// corners, or the general reader's finder centres completed to a
/// parallelogram (its fourth point, when present, is an alignment pattern
/// near the missing corner).
fn location(points: &[rxing::Point]) -> Option<[Point; 4]> {
    let at = |i: usize| points.get(i).map(|p| Point { x: p.x, y: p.y });
    match points.len() {
        3 => {
            let (a, b, c) = (at(0)?, at(1)?, at(2)?);
            Some([
                a,
                b,
                c,
                Point {
                    x: a.x + c.x - b.x,
                    y: a.y + c.y - b.y,
                },
            ])
        }
        n if n >= 4 => Some([at(0)?, at(1)?, at(2)?, at(3)?]),
        _ => None,
    }
}

/// What the re-read needs for a port read of a QR Code symbol: on every
/// version, its declarations or segments when its modifier leaves them
/// unverified — an ECI or FNC1 indicator (`]Q2`-`]Q6`), or no indicator
/// over a payload that is not UTF-8 (Kanji segments to find); otherwise, at
/// EC level L or M, its word's margin on the versions where errors alone
/// pass the Annex B reserve ([`LocateHint::for_margin`]). Micro QR and rMQR
/// are never re-read.
fn locate_hint(
    detection: &RawDetection,
    result: &rxing::RXingResult,
    modifier: Option<u8>,
) -> Option<LocateHint> {
    let modifier = modifier?;
    let unverified = match modifier {
        2..=6 => true,
        0 | 1 => std::str::from_utf8(&detection.raw).is_err(),
        _ => false,
    };
    if detection.symbology != Symbology::QrCode || result.getPoints().len() != 4 {
        return None;
    }
    let hint = LocateHint {
        points: detection.location?,
        inverted: inverted(result),
        ec: detection.ec?,
        versions: 1..=40,
        modifier,
        declarations: true,
    };
    if unverified {
        Some(hint)
    } else {
        hint.for_margin()
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::cast_precision_loss)]

    use super::{MetaKey, MetaValue, Reach, Reader, location, observe, reader};
    use crate::engine::content::{EciEvidence, EciMark, Fnc1, Segments};
    use crate::engine::identifier::Stated;
    use crate::engine::{Ends, FormatFilter};
    use crate::input::LumaImage;
    use crate::report::{EcLevel, EngineKind, Symbology};
    use crate::rescue::test_symbols;

    /// Render a QR to a luma plane (default 4-module quiet zone, 6px modules).
    fn render(content: &[u8], ec: qrcode::EcLevel) -> LumaImage {
        let code = qrcode::QrCode::with_error_correction_level(content, ec).unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(6, 6)
            .build();
        let (w, h) = (img.width(), img.height());
        LumaImage::new(img.into_raw(), w, h)
    }

    /// A pass nothing ends early.
    fn whole() -> Reach<'static> {
        Reach::new(Ends::NEVER)
    }

    /// The reads of a whole pass.
    fn decode(luma: &LumaImage, filter: FormatFilter) -> Vec<crate::engine::RawDetection> {
        super::decode(luma, filter, true, &whole())
    }

    /// The reads of a pass without the `DataBar` Expanded reader's own.
    fn decode_without_expanded(
        luma: &LumaImage,
        filter: FormatFilter,
    ) -> Vec<crate::engine::RawDetection> {
        super::decode(luma, filter, false, &whole())
    }

    /// Render an FNC1-in-first-position (GS1) symbol from an explicit bitstream.
    fn render_fnc1(byte_data: &[u8]) -> LumaImage {
        let mut bits = qrcode::bits::Bits::new(qrcode::Version::Normal(3));
        bits.push_fnc1_first_position().unwrap();
        bits.push_byte_data(byte_data).unwrap();
        bits.push_terminator(qrcode::EcLevel::M).unwrap();
        let code = qrcode::QrCode::with_bits(bits, qrcode::EcLevel::M).unwrap();
        let img = code
            .render::<image::Luma<u8>>()
            .module_dimensions(6, 6)
            .build();
        let (w, h) = (img.width(), img.height());
        LumaImage::new(img.into_raw(), w, h)
    }

    #[test]
    fn decodes_a_clean_qr_with_raw_bytes_and_ec() {
        let luma = render(b"parity check 1234", qrcode::EcLevel::Q);
        let found = decode(&luma, FormatFilter::All);
        let d = found
            .iter()
            .find(|d| d.symbology == Symbology::QrCode)
            .expect("rxing decodes a clean QR");
        assert_eq!(d.raw, b"parity check 1234");
        assert_eq!(d.engine, EngineKind::Rxing);
        assert_eq!(d.ec, Some(EcLevel::Q));
        // the rxing 0.9.1 QR path supplies no geometry/stream — qr_grid owns that
        assert_eq!(d.version, None);
        assert!(d.corners.is_none() && d.masked_stream.is_none() && d.mask.is_none());
        assert_eq!(
            d.fnc1,
            Fnc1::None,
            "]Q1 observes: plain byte-mode QR is not FNC1"
        );
        assert!(!d.parsed, "the port states its account, never exposes it");
    }

    #[test]
    fn surfaces_the_fnc1_flag_on_a_gs1_symbol() {
        // rxing is THE GS1 engine: it reads the ]Q3 symbology identifier and
        // states FNC1 first so the payload router sends the bytes to the
        // element-string classifier. The raw bytes are the port's payload.
        let luma = render_fnc1(b"010950600013435210ABC123\x1d17261231");
        let found = decode(&luma, FormatFilter::All);
        let d = found
            .iter()
            .find(|d| d.symbology == Symbology::QrCode)
            .expect("rxing decodes the GS1 QR");
        assert_eq!(d.fnc1, Fnc1::First, "the ]Q3 identifier states FNC1 first");
        assert!(
            d.raw.starts_with(b"0109506000134352"),
            "raw carries the element data: {:?}",
            d.raw
        );
    }

    #[test]
    fn decodes_an_inverted_symbol_via_also_inverted() {
        // AlsoInverted is forced on in the adapter (light-on-dark artistic
        // codes are real). Photometrically invert a clean render — rxing still
        // reads it, proving the hint is wired.
        let luma = render(b"inverted-ok", qrcode::EcLevel::M);
        let inverted = LumaImage::new(
            luma.data().iter().map(|&p| 255 - p).collect(),
            luma.width(),
            luma.height(),
        );
        let found = decode(&inverted, FormatFilter::All);
        let d = found
            .iter()
            .find(|d| d.symbology == Symbology::QrCode)
            .expect("AlsoInverted decodes a light-on-dark QR");
        assert_eq!(d.raw, b"inverted-ok");
    }

    #[test]
    fn only_filter_restricts_to_the_requested_symbology() {
        // FormatFilter::Only(QrCode) routes through formats_for → a one-format
        // hint set; a clean QR still decodes under the restriction.
        let luma = render(b"only-qr", qrcode::EcLevel::M);
        let found = decode(&luma, FormatFilter::Only(Symbology::QrCode));
        assert!(
            found
                .iter()
                .any(|d| d.symbology == Symbology::QrCode && d.raw == b"only-qr")
        );
    }

    #[test]
    fn three_finder_centres_complete_to_a_parallelogram() {
        // the general reader's finder centres a, b, c gain the fourth corner
        // a + c − b; the port's four corners pass as they are; fewer points
        // locate nothing
        let at = |x, y| rxing::Point { x, y };
        let corner = |x, y| crate::report::Point { x, y };
        assert_eq!(
            location(&[at(10.0, 20.0), at(50.0, 20.0), at(50.0, 70.0)]),
            Some([
                corner(10.0, 20.0),
                corner(50.0, 20.0),
                corner(50.0, 70.0),
                corner(10.0, 70.0),
            ])
        );
        let four = [at(1.0, 2.0), at(9.0, 2.0), at(9.0, 8.0), at(1.0, 8.0)];
        assert_eq!(location(&four), Some(four.map(|p| corner(p.x, p.y))));
        assert_eq!(location(&four[..2]), None);
        assert_eq!(location(&[]), None);
    }

    #[test]
    fn a_plain_read_of_double_byte_bytes_is_re_read_for_its_segments() {
        // no indicator (]Q1) over Shift JIS bytes: the Kanji segments are
        // what a re-read finds — on every version, at every EC level (not
        // just the margin re-read of L and M)
        for ec in [qrcode::EcLevel::M, qrcode::EcLevel::H] {
            let luma = test_symbols::from_segments(qrcode::Version::Normal(2), ec, |b| {
                b.push_kanji_data(&[0x93, 0xFA, 0x96, 0x7B])
            });
            let found = decode(&luma, FormatFilter::All);
            let read = qr(&found);
            assert_eq!(read.raw, [0x93, 0xFA, 0x96, 0x7B], "{ec:?}");
            let hint = read.locate.as_ref().expect("a declarations re-read");
            assert!(
                hint.declarations && hint.versions == (1..=40) && hint.modifier == 1,
                "{ec:?}: {hint:?}"
            );
        }
    }

    /// The QR-family detection of a clean render.
    fn qr(found: &[super::RawDetection]) -> &super::RawDetection {
        found
            .iter()
            .find(|d| d.symbology.is_qr_family())
            .expect("rxing decodes the clean render")
    }

    #[test]
    fn the_port_reports_the_original_bytes_and_eci_presence() {
        // ECI 4 + byte A1: rxing's text is 'Ą'; the payload stays [A1] and
        // the ]Q2 modifier says a designator exists (position unexposed)
        let luma =
            test_symbols::from_segments(qrcode::Version::Normal(3), qrcode::EcLevel::M, |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            });
        let found = decode(&luma, FormatFilter::All);
        let d = qr(&found);
        assert_eq!(d.raw, vec![0xA1], "never the UTF-8 of rxing's text");
        assert_eq!(d.eci, EciEvidence::Signalled);
        // a plain symbol: ]Q1 — no designator, stated
        let found = decode(&render(b"plain", qrcode::EcLevel::M), FormatFilter::All);
        assert_eq!(qr(&found).eci, EciEvidence::NoEci);
    }

    #[test]
    fn micro_qr_raw_is_the_symbol_byte_not_its_text() {
        // Micro QR decodes through the port only — exact bytes there too
        let luma =
            test_symbols::from_segments(qrcode::Version::Micro(3), qrcode::EcLevel::M, |b| {
                b.push_byte_data(&[0xE9])
            });
        let found = decode(&luma, FormatFilter::All);
        let d = qr(&found);
        assert_eq!(d.symbology, Symbology::MicroQrCode);
        assert_eq!(d.raw, vec![0xE9]);
        assert_eq!(d.eci, EciEvidence::NoEci);
    }

    #[test]
    fn fnc1_second_keeps_its_indicator_and_is_not_gs1() {
        let luma =
            test_symbols::from_segments(qrcode::Version::Normal(3), qrcode::EcLevel::M, |b| {
                b.push_fnc1_second_position(37)?;
                b.push_byte_data(b"abc")
            });
        let found = decode(&luma, FormatFilter::All);
        let d = qr(&found);
        assert_eq!(d.raw, b"37abc");
        assert_eq!(d.fnc1, Fnc1::Second, "]Q5: an AIM application, never GS1");
    }

    /// Data codewords of `12345` (numeric) + `abc` (byte) in a v1-M symbol.
    fn mixed_codewords() -> Vec<u8> {
        let mut bits = qrcode::bits::Bits::new(qrcode::Version::Normal(1));
        bits.push_numeric_data(b"12345").unwrap();
        bits.push_byte_data(b"abc").unwrap();
        bits.push_terminator(qrcode::EcLevel::M).unwrap();
        bits.into_bytes()
    }

    /// A result shaped like rxing's `ZXing`-lineage reader output, with the
    /// byte segments it lists (none: no metadata, as rxing omits it).
    fn general_reader_result(
        codewords: Vec<u8>,
        ec_digit: &str,
        byte_segments: &[&[u8]],
    ) -> rxing::RXingResult {
        let mut result = rxing::RXingResult::new(
            "12345abc",
            codewords,
            Vec::new(),
            rxing::BarcodeFormat::QR_CODE,
        );
        if !byte_segments.is_empty() {
            result.putMetadata(
                MetaKey::BYTE_SEGMENTS,
                MetaValue::ByteSegments(byte_segments.iter().map(|s| s.to_vec()).collect()),
            );
        }
        result.putMetadata(
            MetaKey::ERROR_CORRECTION_LEVEL,
            MetaValue::ErrorCorrectionLevel(ec_digit.to_owned()),
        );
        result.putMetadata(
            MetaKey::SYMBOLOGY_IDENTIFIER,
            MetaValue::SymbologyIdentifier("]Q1".to_owned()),
        );
        result
    }

    #[test]
    fn general_reader_codewords_reparse_to_the_whole_payload() {
        // the general reader's byte segments hold 'abc' only; its raw bytes
        // are the data codewords — re-parsed, the payload is all of it
        let abc: &[&[u8]] = &[b"abc"];
        let d = observe(&general_reader_result(mixed_codewords(), "0", abc)).expect("parses");
        assert_eq!(d.raw, b"12345abc", "never the byte segments alone");
        assert_eq!(d.eci, EciEvidence::NoEci, "observed: no designator");
        assert_eq!(d.fnc1, Fnc1::None, "observed: no FNC1 indicator");
        assert_eq!(d.segments, Segments::Observed(Vec::new()));
        assert!(d.parsed, "the scanner's parser read the codewords");
        assert_eq!(d.ec, None, "the reader's EC digit stays unpublished");
        assert!(d.locate.is_none(), "a parsed read needs no re-read");
        // a stream that does not parse is no observation — never a stand-in
        assert!(observe(&general_reader_result(vec![0xFF; 16], "0", abc)).is_none());
        // a length no version has at that EC level: unknown structure
        assert!(observe(&general_reader_result(vec![0x40; 17], "0", abc)).is_none());
        // an EC field of neither reader's shape: the bytes' meaning is unknown
        assert!(observe(&general_reader_result(mixed_codewords(), "?", abc)).is_none());
    }

    #[test]
    fn general_reader_codewords_must_be_the_readers_own() {
        // the parse's byte-mode segments equal the reader's own, in order,
        // or the codewords are not what it decoded — no observation
        for segments in [
            &[][..],
            &[&b"ab"[..]][..],
            &[&b"abc"[..], &b""[..]][..],
            &[&b"12345"[..], &b"abc"[..]][..],
        ] {
            assert!(
                observe(&general_reader_result(mixed_codewords(), "0", segments)).is_none(),
                "{segments:?}"
            );
        }
        // numeric data alone: none with none
        let digits = codewords(1, qrcode::EcLevel::M, |b| b.push_numeric_data(b"12345"));
        let d = observe(&general_reader_result(digits.clone(), "0", &[])).expect("parses");
        assert_eq!(d.raw, b"12345");
        assert!(observe(&general_reader_result(digits, "0", &[b"12345"])).is_none());
    }

    #[test]
    fn general_reader_codewords_must_carry_the_readers_own_byte_text() {
        // equal segment count and length, other bytes: not what it decoded
        assert!(observe(&general_reader_result(mixed_codewords(), "0", &[b"abd"])).is_none());
        let d = observe(&general_reader_result(mixed_codewords(), "0", &[b"abc"])).expect("parses");
        assert_eq!(d.raw, b"12345abc");
    }

    #[test]
    fn class_crossing_lengths_parse_only_at_their_own_level() {
        // 154 data codewords are v8-M and v10-Q, 1276 are v25-L and v40-H:
        // under the other level's digit the length names another version,
        // whose character-count widths misread the numeric segment
        use qrcode::EcLevel as L;
        let mixed = |b: &mut qrcode::bits::Bits| {
            b.push_numeric_data(b"12345")?;
            b.push_byte_data(b"abc")
        };
        for (version, level, right, wrong) in [(10, L::Q, "3", "0"), (40, L::H, "2", "1")] {
            let stream = codewords(version, level, mixed);
            assert!(
                observe(&general_reader_result(stream.clone(), wrong, &[b"abc"])).is_none(),
                "v{version} {level:?} read under digit {wrong}"
            );
            let d = observe(&general_reader_result(stream, right, &[b"abc"]))
                .unwrap_or_else(|| panic!("v{version} {level:?} parses under digit {right}"));
            assert_eq!(d.raw, b"12345abc");
        }
    }

    /// A result shaped like rxing's zxing-cpp port output: the EC level as a
    /// letter, the modifier `identifier`.
    fn port_result(text: &str, raw: Vec<u8>, identifier: &str) -> rxing::RXingResult {
        let mut result =
            rxing::RXingResult::new(text, raw, Vec::new(), rxing::BarcodeFormat::QR_CODE);
        result.putMetadata(
            MetaKey::ERROR_CORRECTION_LEVEL,
            MetaValue::ErrorCorrectionLevel("M".to_owned()),
        );
        result.putMetadata(
            MetaKey::SYMBOLOGY_IDENTIFIER,
            MetaValue::SymbologyIdentifier(identifier.to_owned()),
        );
        result
    }

    #[test]
    fn a_plain_port_read_is_kept_only_when_its_bytes_are_its_text() {
        // ]Q1 and an ASCII text: the bytes are the text's own, or the codewords
        // of a misread reader shape (refused)
        assert!(observe(&port_result("12345abc", mixed_codewords(), "]Q1")).is_none());
        let d = observe(&port_result("12345abc", b"12345abc".to_vec(), "]Q1")).expect("its text");
        assert_eq!(d.raw, b"12345abc");
        // behind a byte-order mark: the text rxing decodes the bytes to (it
        // sniffs and strips the mark), the bytes kept whole
        let bom = |rest: &[u8]| [&[0xEF, 0xBB, 0xBF][..], rest].concat();
        let url = b"https://qrc-ai.com/K1Ng2";
        let d = observe(&port_result("https://qrc-ai.com/K1Ng2", bom(url), "]Q1")).expect("BOM");
        assert_eq!(d.raw, bom(url));
        let utf16 = vec![0xFE, 0xFF, 0x00, b'a', 0x00, b'b', 0x00, b'c'];
        assert!(observe(&port_result("abc", utf16, "]Q1")).is_some());
        let utf16le = vec![0xFF, 0xFE, b'a', 0x00, b'b', 0x00, b'c', 0x00];
        assert!(observe(&port_result("abc", utf16le, "]Q1")).is_some());
        assert!(observe(&port_result("abc", bom(b"abd"), "]Q1")).is_none());
        // the rule reads only plain reads of ASCII text: a declared ECI or a
        // non-ASCII text is the content contract's to decide
        assert!(observe(&port_result("\u{104}", vec![0xA1], "]Q1")).is_some());
        assert!(observe(&port_result("abc", vec![0xA1], "]Q2")).is_some());
        // an empty text claims nothing of the bytes: rxing renders a segment
        // its decoder rejects (the Kanji pair 9F FD, value 5949) as nothing,
        // and the content contract reads the bytes. A non-empty ASCII text
        // that is not the bytes still refuses, with such a pair in them too
        let d = observe(&port_result("", vec![0x9F, 0xFD], "]Q1")).expect("an empty text");
        assert_eq!(d.raw, [0x9F, 0xFD]);
        assert!(observe(&port_result("QR", b"QR\x9F\xFD".to_vec(), "]Q1")).is_none());
    }

    /// Cell 825 of the rescue-stress grid: a v6-M symbol of a 120-byte filler
    /// under a gray square over 10 % of its area, below and left of the
    /// top-right finder. rxing's port cannot read it; its `ZXing`-lineage
    /// reader can.
    fn lineage_only() -> (LumaImage, String) {
        const ALPHABET: &[u8] = b"QRCODEAI0123456789abcdefghijklmnopqrstuvwxyz-./:";
        let truth: String = (0..120)
            .map(|i| char::from(ALPHABET[i % ALPHABET.len()]))
            .collect();
        let code = qrcode::QrCode::with_version(
            truth.as_bytes(),
            qrcode::Version::Normal(6),
            qrcode::EcLevel::M,
        )
        .unwrap();
        let symbol = code
            .render::<image::Luma<u8>>()
            .quiet_zone(false)
            .module_dimensions(8, 8)
            .build();
        let side = symbol.width() as f32;
        let quiet = 48;
        let canvas_side = symbol.width() + 2 * quiet;
        let mut canvas = image::GrayImage::from_pixel(canvas_side, canvas_side, image::Luma([255]));
        image::imageops::replace(&mut canvas, &symbol, i64::from(quiet), i64::from(quiet));
        let (cx, cy) = (quiet as f32 + 0.78 * side, quiet as f32 + 0.30 * side);
        let half = (0.10 * side * side).sqrt() / 2.0;
        let span = |lo: f32, hi: f32| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "pixel bounds inside the canvas"
            )]
            let bounds = (lo.floor() as u32, hi.ceil() as u32);
            bounds.0..bounds.1
        };
        for y in span(cy - half, cy + half) {
            for x in span(cx - half, cx + half) {
                canvas.put_pixel(x, y, image::Luma([120]));
            }
        }
        let (w, h) = (canvas.width(), canvas.height());
        (LumaImage::new(canvas.into_raw(), w, h), truth)
    }

    #[test]
    fn qr_family_reads_never_depend_on_the_format_set_order() {
        // rxing walks the QR-family format set in std HashSet order, and every
        // pass builds a set with fresh random keys: each format calls the same
        // stateless port reader with the same hints, and only QR_CODE then
        // tries the lineage reader, so every order reads the same
        let port = render(b"https://qrc-ai.com/order", qrcode::EcLevel::M);
        let (lineage, truth) = lineage_only();
        let reads = |luma: &LumaImage| format!("{:?}", decode(luma, FormatFilter::QrFamily));
        for (name, luma) in [("port", &port), ("lineage", &lineage)] {
            let first = reads(luma);
            for _ in 1..16 {
                assert_eq!(reads(luma), first, "{name}");
            }
        }
        let found = decode(&lineage, FormatFilter::QrFamily);
        let d = qr(&found);
        assert!(d.parsed, "the lineage reader's codewords");
        assert_eq!(d.raw, truth.as_bytes());
    }

    #[test]
    fn identifiers_state_the_fnc1_position_of_other_symbologies() {
        // ISO/IEC 15424 symbology identifiers
        for (identifier, fnc1) in [
            ("]d2", Fnc1::First),
            ("]d5", Fnc1::First),
            ("]C1", Fnc1::First),
            ("]d3", Fnc1::Second),
            ("]d6", Fnc1::Second),
            ("]C2", Fnc1::Second),
            ("]d1", Fnc1::None),
            ("]d4", Fnc1::None),
            ("]C0", Fnc1::None),
            ("]C4", Fnc1::None),
            ("]e0", Fnc1::Unobserved),
            ("]z0", Fnc1::Unobserved),
            ("]L2", Fnc1::Unobserved),
            ("", Fnc1::Unobserved),
        ] {
            assert_eq!(super::identifier_fnc1(identifier), fnc1, "{identifier:?}");
        }
    }

    #[test]
    fn other_symbologies_carry_the_engines_reading() {
        // the ISO/IEC 8859-1 bytes of the text when they fit, else its
        // UTF-8 — never the byte segments
        assert_eq!(super::non_qr_raw("日本"), "日本".as_bytes());
        assert_eq!(super::non_qr_raw("Ã©"), vec![0xC3, 0xA9]);
        assert_eq!(super::non_qr_raw("Café"), vec![b'C', b'a', b'f', 0xE9]);
        // an FNC1 codeword first, then a byte
        let mut result = rxing::RXingResult::new(
            "Ã©",
            vec![232, 0xFF],
            Vec::new(),
            rxing::BarcodeFormat::DATA_MATRIX,
        );
        result.putMetadata(
            MetaKey::BYTE_SEGMENTS,
            MetaValue::ByteSegments(vec![vec![0xFF]]),
        );
        result.putMetadata(
            MetaKey::SYMBOLOGY_IDENTIFIER,
            MetaValue::SymbologyIdentifier("]d2".to_owned()),
        );
        let d = observe(&result).expect("a Data Matrix read");
        assert_eq!(d.raw, vec![0xC3, 0xA9]);
        assert_eq!((d.eci, d.fnc1), (EciEvidence::Unobserved, Fnc1::First));
        assert!(d.location.is_none() && d.locate.is_none());
    }

    /// An rxing result of `format` with `text`, its identifier and, when
    /// given, its error-correction level as rxing's PDF417 reader states it.
    fn other_result(
        format: rxing::BarcodeFormat,
        text: &str,
        identifier: &str,
        ec_level: Option<&str>,
    ) -> rxing::RXingResult {
        let mut result =
            rxing::RXingResult::new(text, text.as_bytes().to_vec(), Vec::new(), format);
        result.putMetadata(
            MetaKey::SYMBOLOGY_IDENTIFIER,
            MetaValue::SymbologyIdentifier(identifier.to_owned()),
        );
        if let Some(level) = ec_level {
            result.putMetadata(
                MetaKey::ERROR_CORRECTION_LEVEL,
                MetaValue::ErrorCorrectionLevel(level.to_owned()),
            );
        }
        result
    }

    #[test]
    fn a_data_matrix_fnc1_is_placed_by_its_codewords() {
        use super::{DataMatrixFnc1, data_matrix_fnc1};
        let second = |written| Some(DataMatrixFnc1::Second { written });
        let unwritten = |at| Some(DataMatrixFnc1::Unwritten { at });
        let neither = Some(DataMatrixFnc1::None);
        for (codewords, expected) in [
            // FNC1 first (GS1), then data
            (&[232, 49, 50][..], Some(DataMatrixFnc1::First)),
            (&[232][..], Some(DataMatrixFnc1::First)),
            // a later FNC1 is a GS rxing wrote
            (&[232, 49, 232], Some(DataMatrixFnc1::First)),
            // FNC1 first, then another: rxing drops the second, a GS
            (&[232, 232, 131], Some(DataMatrixFnc1::FirstTwice)),
            (&[232, 232], Some(DataMatrixFnc1::FirstTwice)),
            // second after a letter (`A` 66, `Z` 91, `a` 98, `z` 123) or a
            // digit pair (130 + 37 = `37`; `00` 130, `99` 229)
            (&[66, 232, 67], second(false)),
            (&[91, 232], second(false)),
            (&[98, 232], second(false)),
            (&[123, 232], second(false)),
            (&[167, 232, 66], second(false)),
            (&[130, 232], second(false)),
            (&[229, 232], second(false)),
            // second after another character (`5` 54, `!` 34, `@` 65, `[`
            // 92, `{` 124, 128), reader programming, upper shift, a macro:
            // a GS rxing does not write
            (&[54, 232, 66], unwritten(1)),
            (&[34, 232], unwritten(1)),
            (&[65, 232], unwritten(1)),
            (&[92, 232], unwritten(1)),
            (&[124, 232], unwritten(1)),
            (&[1, 232], unwritten(1)),
            (&[128, 232], unwritten(1)),
            (&[234, 232], unwritten(0)),
            (&[235, 232, 66], unwritten(0)),
            (&[236, 232], unwritten(7)),
            (&[237, 232], unwritten(7)),
            // after a codeword that ends the data (pad, an invalid 0), or
            // whose next codeword is no ASCII one (a latch, an ECI)
            (&[129, 232], neither),
            (&[0, 232], neither),
            (&[230, 232], neither),
            (&[231, 232], neither),
            (&[238, 232], neither),
            (&[239, 232], neither),
            (&[240, 232], neither),
            (&[241, 232], neither),
            // later, or none
            (&[66, 67, 232], neither),
            (&[66, 67], neither),
            (&[66], neither),
            // behind a structured-append header (233 and three codewords):
            // fifth and sixth, rxing writing the GS after a character
            (&[233, 1, 2, 3, 232, 49], Some(DataMatrixFnc1::First)),
            (&[233, 1, 2, 3, 232, 232], Some(DataMatrixFnc1::FirstTwice)),
            (&[233, 1, 2, 3, 66, 232], second(true)),
            (&[233, 1, 2, 3, 167, 232], second(false)),
            (&[233, 1, 2, 3, 54, 232], neither),
            (&[233, 1, 2, 3, 235, 232], unwritten(0)),
            (&[233, 1, 2, 3, 236, 232], unwritten(7)),
            (&[233, 1, 2, 3, 66, 67, 232], neither),
            (&[233, 232, 2, 3, 66], neither),
            (&[233, 1, 2, 3], None),
            (&[], None),
        ] {
            assert_eq!(data_matrix_fnc1(codewords), expected, "{codewords:?}");
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one row per codeword case
    fn a_data_matrix_read_carries_what_zxing_cpp_transmits_of_its_fnc1() {
        // (text rxing writes, data codewords, rxing's identifier) → (bytes,
        // FNC1 position, the identifier the scanner states)
        for (text, codewords, identifier, raw, fnc1, stated) in [
            // FNC1 first: GS1 `(01)…`
            (
                "0109506000134352",
                &[232, 131, 139, 180, 190, 130, 143, 173, 182][..],
                "]d2",
                &b"0109506000134352"[..],
                Fnc1::First,
                Some("]d2"),
            ),
            // FNC1 first and again: the second is a GS, which rxing dropped
            (
                "0109506000134352",
                &[232, 232, 131, 139, 180, 190, 130, 143, 173, 182],
                "]d2",
                b"\x1d0109506000134352",
                Fnc1::First,
                Some("]d2"),
            ),
            (
                "AB",
                &[233, 1, 2, 3, 232, 232, 66, 67],
                "]d2",
                b"\x1dAB",
                Fnc1::First,
                Some("]d2"),
            ),
            // after an initial letter: `A`, FNC1, `BC`, `12`, `3`
            (
                "ABC123",
                &[66, 232, 67, 68, 142, 52],
                "]d3",
                b"ABC123",
                Fnc1::Second,
                Some("]d3"),
            ),
            // after a digit pair (`37` = 167), which rxing 0.9.4 states as
            // `]d1`
            (
                "37ABC123",
                &[167, 232, 66, 67, 68, 142, 52],
                "]d1",
                b"37ABC123",
                Fnc1::Second,
                Some("]d3"),
            ),
            // after a lone digit or a punctuation mark: a GS, which rxing
            // 0.9.4 drops and states as `]d3`
            (
                "5ABC123",
                &[54, 232, 66, 67, 68, 142, 52],
                "]d3",
                b"5\x1dABC123",
                Fnc1::None,
                Some("]d1"),
            ),
            (
                "!ABC",
                &[34, 232, 66, 67, 68],
                "]d3",
                b"!\x1dABC",
                Fnc1::None,
                Some("]d1"),
            ),
            // after an upper shift (the GS first, then `A` + 128) or a 05
            // macro's header
            (
                "\u{c1}",
                &[235, 232, 66],
                "]d2",
                b"\x1d\xc1",
                Fnc1::None,
                Some("]d1"),
            ),
            (
                "[)>\u{1e}05\u{1d}B\u{1e}\u{4}",
                &[236, 232, 67],
                "]d1",
                b"[)>\x1e05\x1d\x1dB\x1e\x04",
                Fnc1::None,
                Some("]d1"),
            ),
            // a later FNC1 is the GS rxing writes, though rxing 0.9.4 states
            // `]d2` when the text up to it is four characters, the GS
            // included (`]d3` at five)
            (
                "ABC\u{1d}123",
                &[66, 67, 68, 232, 142, 52],
                "]d2",
                b"ABC\x1d123",
                Fnc1::None,
                Some("]d1"),
            ),
            // behind a structured-append header: the GS rxing writes after a
            // letter is taken off, the one after another character stays
            (
                "B\u{1d}C",
                &[233, 1, 2, 3, 67, 232, 68],
                "]d1",
                b"BC",
                Fnc1::Second,
                Some("]d3"),
            ),
            (
                "5\u{1d}C",
                &[233, 1, 2, 3, 54, 232, 68],
                "]d1",
                b"5\x1dC",
                Fnc1::None,
                Some("]d1"),
            ),
            // a text that does not hold what the codewords say rxing wrote:
            // as read, the position unknown
            (
                "BC",
                &[233, 1, 2, 3, 67, 232, 68],
                "]d1",
                b"BC",
                Fnc1::Unobserved,
                None,
            ),
            ("AB", &[236, 232, 66], "]d1", b"AB", Fnc1::Unobserved, None),
            // no codewords: rxing's identifier, when it parses
            ("AB", &[], "]d1", b"AB", Fnc1::None, Some("]d1")),
            ("AB", &[], "]d2", b"AB", Fnc1::First, Some("]d2")),
            ("AB", &[], "", b"AB", Fnc1::Unobserved, None),
        ] {
            let mut result = rxing::RXingResult::new(
                text,
                codewords.to_vec(),
                Vec::new(),
                rxing::BarcodeFormat::DATA_MATRIX,
            );
            result.putMetadata(
                MetaKey::SYMBOLOGY_IDENTIFIER,
                MetaValue::SymbologyIdentifier(identifier.to_owned()),
            );
            let d = observe(&result).expect("a Data Matrix read");
            assert_eq!(d.raw, raw, "{text:?}");
            assert_eq!(d.fnc1, fnc1, "{text:?} {identifier:?}");
            assert_eq!(stated_wire(d.identifier).as_deref(), stated, "{text:?}");
        }
        // a GS goes in at a character boundary, or at the end
        assert_eq!(super::with_gs_at("é", 1).as_deref(), Some("é\u{1d}"));
        assert_eq!(super::with_gs_at("éa", 1).as_deref(), Some("é\u{1d}a"));
        assert_eq!(super::with_gs_at("", 0).as_deref(), Some("\u{1d}"));
        assert_eq!(super::with_gs_at("é", 2), None);
    }

    #[test]
    fn each_read_states_the_identifier_of_what_it_transmits() {
        use rxing::BarcodeFormat as F;
        // rxing's identifier, or its absence, changes none of these
        let stated = |format, text: &str, identifier: &str, level: Option<&str>| {
            let d = observe(&other_result(format, text, identifier, level)).expect("a read");
            stated_wire(d.identifier)
        };
        for (format, text, level, expected) in [
            (F::EAN_13, "9506000134352", None, Some("]E0")),
            (F::UPC_A, "012345678905", None, Some("]E0")),
            (F::UPC_E, "01234565", None, Some("]E0")),
            (F::EAN_8, "95060002", None, Some("]E4")),
            (F::ITF, "09506000134352", None, Some("]I1")),
            (F::ITF, "09506000134351", None, Some("]I0")),
            (F::ITF, "1234567890", None, Some("]I0")),
            (F::CODE_39, "HELLO-4827", None, Some("]A0")),
            (F::CODE_93, "HELLO-4827", None, Some("]G0")),
            (F::CODABAR, "40156", None, Some("]F0")),
            (F::TELEPEN, "TELEPEN-4827", None, Some("]B0")),
            (F::PDF_417, "pdf", Some("2"), Some("]L2")),
            (F::MAXICODE, "maxi", Some("2"), Some("]U1")),
            (F::MAXICODE, "maxi", Some("3"), Some("]U1")),
            (F::MAXICODE, "maxi", Some("4"), Some("]U0")),
            (F::MAXICODE, "maxi", Some("6"), None),
            (F::MAXICODE, "maxi", None, None),
            (F::RSS_14, "09506000134352", None, Some("]e0")),
            (F::RSS_EXPANDED, "(01)09506000134352", None, Some("]e0")),
            (F::RSS_LIMITED, "09506000134352", None, Some("]e0")),
        ] {
            for identifier in ["", "]X9"] {
                assert_eq!(
                    stated(format, text, identifier, level).as_deref(),
                    expected,
                    "{format:?} {text:?} {identifier:?}"
                );
            }
        }
    }

    #[test]
    fn a_qr_read_states_only_a_model_1_symbol() {
        // the QR family's identifier follows the published FNC1 position
        // (`identifier::published`); a read states Model 1, nothing else
        for (identifier, expected) in [
            ("]Q0", Stated::One(crate::engine::identifier::QR_MODEL_1)),
            ("]Q1", Stated::Nothing),
            ("]Q3", Stated::Nothing),
            ("]Q5", Stated::Nothing),
            ("", Stated::Nothing),
        ] {
            let d = observe(&port_result("0109", b"0109".to_vec(), identifier)).expect("a QR read");
            assert_eq!(d.identifier, expected, "{identifier:?}");
        }
    }

    #[test]
    fn a_databar_text_is_exactly_fourteen_digits() {
        // DataBar (RSS-14) carries a GTIN-14: anything else is no DataBar the
        // reader decoded (0.9.3 can write a saturated fifteenth character)
        let read = |text: &str| {
            observe(&other_result(
                rxing::BarcodeFormat::RSS_14,
                text,
                "]e0",
                None,
            ))
        };
        let d = read("09506000134352").expect("a GTIN-14");
        assert_eq!(d.raw, b"09506000134352");
        assert!(!d.linked_composite);
        for text in [
            "095060001343520",
            "0950600013435",
            "0950600013435a",
            "09506000134352 ",
            "",
            "209506000134351",
            "1095060001343512",
            "10950600013435a",
        ] {
            assert!(read(text).is_none(), "{text:?}");
        }
    }

    #[test]
    fn a_databar_linked_to_a_composite_is_its_gtin_with_the_flag() {
        // ISO/IEC 24724 linkage flag: the symbol value is 10^13 + the 13 GTIN
        // data digits, and rxing 0.9.4 wrote those 14 digits followed by a
        // check digit over all of them — `109506000134351` for the GTIN
        // 09506000134352. The flag digit goes; the GTIN's check digit, `2`,
        // is computed from the 13 data digits: rxing's `1` decides nothing.
        // The pinned decoder takes the flag off and writes 14 digits; a
        // text like these is read the same way if one comes back.
        let read = |text: &str| {
            observe(&other_result(
                rxing::BarcodeFormat::RSS_14,
                text,
                "]e0",
                None,
            ))
        };
        for last in '0'..='9' {
            let d = read(&format!("10950600013435{last}")).expect("a linked DataBar");
            assert_eq!(d.raw, b"09506000134352", "rxing's last digit {last}");
            assert!(d.linked_composite);
            assert_eq!(d.fnc1, Fnc1::Unobserved);
            assert!(d.needs_confirmation, "a DataBar read waits as before");
        }
        let d = read("100000000000000").expect("a linked DataBar");
        assert_eq!(d.raw, b"00000000000000");
    }

    /// A Code 128 result as rxing 0.9.4 reports it under `AssumeGs1`: its
    /// text, its symbol character values (start, data, check, stop) and its
    /// identifier.
    fn code128_result(text: &str, codes: &[u8], identifier: &str) -> rxing::RXingResult {
        let mut result = rxing::RXingResult::new(
            text,
            codes.to_vec(),
            Vec::new(),
            rxing::BarcodeFormat::CODE_128,
        );
        result.putMetadata(
            MetaKey::SYMBOLOGY_IDENTIFIER,
            MetaValue::SymbologyIdentifier(identifier.to_owned()),
        );
        result
    }

    #[test]
    fn the_first_fnc1_of_a_code_128_symbol_is_placed_among_its_data() {
        use super::{Code128Fnc1, code128_fnc1};
        let letter = Some(Code128Fnc1::Second { digits: false });
        let digits = Some(Code128Fnc1::Second { digits: true });
        let neither = Some(Code128Fnc1::Neither);
        // every vector: start, data and function characters, then the check
        // character (0 here, never read) and STOP (106)
        for (codes, expected) in [
            (&[105, 102, 1, 9, 0, 106][..], Some(Code128Fnc1::First)),
            // a code-set change, FNC2 or FNC4 before it is no data
            (&[104, 99, 102, 1, 0, 106], Some(Code128Fnc1::First)),
            (&[103, 100, 102, 33, 0, 106], Some(Code128Fnc1::First)),
            (&[104, 97, 102, 17, 0, 106], Some(Code128Fnc1::First)),
            (&[104, 100, 102, 17, 0, 106], Some(Code128Fnc1::First)),
            // one letter of Code A or B (`A` 33, `Z` 58, Code B `a` 65,
            // `z` 90), also shifted or behind a code-set change
            (&[104, 33, 102, 17, 0, 106], letter),
            (&[103, 33, 102, 17, 0, 106], letter),
            (&[104, 58, 102, 0, 106], letter),
            (&[104, 65, 102, 0, 106], letter),
            (&[104, 90, 102, 0, 106], letter),
            (&[103, 98, 65, 102, 0, 106], letter),
            (&[105, 100, 33, 102, 0, 106], letter),
            (&[105, 101, 33, 102, 0, 106], letter),
            (&[104, 101, 33, 102, 0, 106], letter),
            // one Code C pair (`12`, `05`), also behind a code-set change,
            // the FNC1 read in Code C; zxing-cpp reads two Code B digits
            // before a change to Code C the same way
            (&[105, 12, 102, 34, 0, 106], digits),
            (&[105, 5, 102, 100, 33, 0, 106], digits),
            (&[104, 99, 12, 102, 34, 0, 106], digits),
            (&[104, 19, 23, 99, 102, 0, 106], digits),
            // but two Code B characters that are not both digits (`3A`, `A3`)
            // are no digit pair, even with the FNC1 read in Code C
            (&[104, 19, 33, 99, 102, 0, 106], neither),
            (&[104, 33, 19, 99, 102, 0, 106], neither),
            // one character that is no letter (Code B `5` 21, `!` 1, `@`
            // 32, `[` 59, `{` 91; Code A SOH 65), one extended by FNC4
            // (Code B `a` + 128, Code A `A` + 128) or latched FNC4, or a
            // shifted control character: a GS (ISO/IEC 15417 Annex B.3)
            (&[104, 21, 102, 33, 0, 106], neither),
            (&[104, 1, 102, 33, 0, 106], neither),
            (&[104, 32, 102, 0, 106], neither),
            (&[104, 59, 102, 0, 106], neither),
            (&[104, 91, 102, 0, 106], neither),
            (&[103, 65, 102, 34, 0, 106], neither),
            (&[104, 100, 65, 102, 0, 106], neither),
            (&[103, 101, 33, 102, 0, 106], neither),
            (&[104, 100, 100, 33, 102, 0, 106], neither),
            (&[104, 98, 65, 102, 0, 106], neither),
            // a change from Code C to Code A reads 65 as Code A's SOH, not Code B's `a`
            (&[105, 101, 65, 102, 0, 106], neither),
            // a latched FNC4 cancelled for one character: a letter again
            (&[104, 100, 100, 100, 33, 102, 0, 106], letter),
            // a pair whose FNC1 is read in Code A or B, a letter whose FNC1
            // is read in Code C
            (&[105, 37, 100, 102, 0, 106], neither),
            (&[104, 33, 99, 102, 0, 106], neither),
            // later, or none
            (&[104, 33, 34, 102, 35, 0, 106], neither),
            (&[105, 12, 34, 102, 0, 106], neither),
            (&[104, 33, 34, 0, 106], neither),
            // a check character of value 102 is no FNC1
            (&[104, 33, 102, 106], neither),
            // no start character, or too short to be a symbol
            (&[102, 102, 0, 106], None),
            (&[104, 106], None),
            (&[104], None),
            (&[], None),
            // values that are no character of their code set, and a SHIFT whose
            // shifted character is another SHIFT (98 in Code A and B alike)
            (&[105, 103, 102, 0, 106], None),
            (&[104, 106, 102, 0, 106], None),
            (&[104, 98, 98, 33, 102, 0, 106], None),
        ] {
            assert_eq!(code128_fnc1(codes), expected, "{codes:?}");
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one row per codeword case
    fn a_code_128_read_carries_what_iso_15417_transmits_of_its_fnc1() {
        // (text rxing writes, codes, rxing's identifier) → (bytes, FNC1
        // position, the identifier the scanner states)
        for (text, codes, identifier, raw, fnc1, stated) in [
            // GS1-128 `(01)09506000134352(10)ABC123(21)SER42`: no FNC1 in
            // first position, a GS for the later one (ISO/IEC 15417, GS1
            // General Specifications 5.4.6.4 / 5.4.7.4)
            (
                "]C1010950600013435210ABC123\u{1d}21SER42",
                &[
                    105, 102, 1, 9, 50, 60, 0, 13, 43, 52, 10, 100, 33, 34, 35, 17, 18, 19, 102,
                    99, 21, 100, 51, 37, 50, 20, 18, 0, 106,
                ][..],
                "]C1",
                &b"010950600013435210ABC123\x1d21SER42"[..],
                Fnc1::First,
                "]C1",
            ),
            // FNC1 first behind a code-set change
            (
                "]C10109",
                &[104, 99, 102, 1, 9, 0, 106],
                "]C1",
                b"0109",
                Fnc1::First,
                "]C1",
            ),
            // FNC1 after one Code B character: the application indicator
            // `A` comes first, no GS
            (
                "A\u{1d}12",
                &[104, 33, 102, 17, 18, 0, 106],
                "]C2",
                b"A12",
                Fnc1::Second,
                "]C2",
            ),
            // after a Code C pair: no GS either, and FNC1 in second position
            // (ISO/IEC 15417 Annex B), where rxing states `]C0` — zxing-cpp
            // transmits the same bytes as `]C2`
            (
                "12\u{1d}34",
                &[105, 12, 102, 34, 0, 106],
                "]C0",
                b"1234",
                Fnc1::Second,
                "]C2",
            ),
            // a later FNC1 is a GS, transmitted
            (
                "AB\u{1d}C",
                &[104, 33, 34, 102, 35, 0, 106],
                "]C0",
                b"AB\x1dC",
                Fnc1::None,
                "]C0",
            ),
            // no FNC1: the text as read, a literal `]C1` and a literal GS
            // (Code A) included
            (
                "AB",
                &[104, 33, 34, 0, 106],
                "]C0",
                b"AB",
                Fnc1::None,
                "]C0",
            ),
            (
                "]C1",
                &[104, 61, 35, 17, 0, 106],
                "]C0",
                b"]C1",
                Fnc1::None,
                "]C0",
            ),
            (
                "A\u{1d}B",
                &[103, 33, 93, 34, 0, 106],
                "]C0",
                b"A\x1dB",
                Fnc1::None,
                "]C0",
            ),
            // after a digit or a punctuation mark, which rxing states as
            // `]C2`: no application indicator, the FNC1 is a GS (`]C0`, as
            // zxing-cpp reads it)
            (
                "5\u{1d}ABC123",
                &[104, 21, 102, 33, 34, 35, 17, 18, 19, 0, 106],
                "]C2",
                b"5\x1dABC123",
                Fnc1::None,
                "]C0",
            ),
            (
                "!\u{1d}ABC",
                &[104, 1, 102, 33, 34, 35, 0, 106],
                "]C2",
                b"!\x1dABC",
                Fnc1::None,
                "]C0",
            ),
            // FNC2 (message append, Code B 97) states `]C4` in rxing: the
            // scanner transmits each message as read, `]C0`
            (
                "ABC",
                &[104, 97, 33, 34, 35, 0, 106],
                "]C4",
                b"ABC",
                Fnc1::None,
                "]C0",
            ),
            // nothing is taken off that rxing did not write
            (
                "0109",
                &[105, 102, 1, 9, 0, 106],
                "]C1",
                b"0109",
                Fnc1::First,
                "]C1",
            ),
            (
                "A12",
                &[104, 33, 102, 17, 18, 0, 106],
                "]C2",
                b"A12",
                Fnc1::Second,
                "]C2",
            ),
        ] {
            let d = observe(&code128_result(text, codes, identifier)).expect("a Code 128 read");
            assert_eq!(d.raw, raw, "{text:?}");
            assert_eq!(d.fnc1, fnc1, "{text:?}");
            assert_eq!(
                stated_wire(d.identifier).as_deref(),
                Some(stated),
                "{text:?}"
            );
            assert!(!d.linked_composite);
        }
    }

    /// The identifier a read states, as the wire writes it.
    fn stated_wire(stated: Stated) -> Option<String> {
        match stated {
            Stated::One(identifier) => Some(identifier.wire()),
            Stated::Nothing | Stated::Conflicting => None,
        }
    }

    #[test]
    fn every_pass_reads_one_gs1_128_symbol_as_the_same_bytes() {
        // the walk, a pass without the DataBar Expanded reader, a restricted
        // pass and the probes of the score cells all transmit the FNC1 the
        // same way: the content consensus never splits on it
        let luma = fixture("symbology/gs1-128-lot-then-serial.png");
        let expected: &[u8] = b"010950600013435210ABC123\x1d21SER42";
        // the distinct (bytes, FNC1) of the Code 128 reads: one, whatever
        // number of reads a pass makes of the symbol
        let code128 = |found: Vec<super::RawDetection>| -> Vec<(Vec<u8>, Fnc1)> {
            let mut reads: Vec<(Vec<u8>, Fnc1)> = found
                .into_iter()
                .filter(|d| d.symbology == Symbology::Code128)
                .map(|d| (d.raw, d.fnc1))
                .collect();
            reads.dedup();
            reads
        };
        for (name, found) in [
            ("all", decode(&luma, FormatFilter::All)),
            ("non-QR", decode(&luma, FormatFilter::NonQr)),
            (
                "without expanded",
                decode_without_expanded(&luma, FormatFilter::All),
            ),
            (
                "only Code 128",
                decode(&luma, FormatFilter::Only(Symbology::Code128)),
            ),
        ] {
            assert_eq!(
                code128(found),
                vec![(expected.to_vec(), Fnc1::First)],
                "{name}"
            );
        }
        let scored = |d: &crate::engine::RawDetection| d.raw == expected && d.fnc1 == Fnc1::First;
        assert!(super::probe(&luma, Symbology::Code128, &scored, &whole()));
    }

    #[test]
    fn invention_prone_reads_wait_for_confirmation() {
        use rxing::BarcodeFormat as F;
        let waits = |format, text: &str, identifier: &str, level: Option<&str>| {
            observe(&other_result(format, text, identifier, level))
                .expect("a read")
                .needs_confirmation
        };
        assert!(waits(F::UPC_E, "04917052", "]E0", None));
        assert!(waits(F::RSS_14, "09506000134352", "]e0", None));
        assert!(waits(F::RSS_EXPANDED, "(01)09955188000001", "]e0", None));
        assert!(waits(F::RSS_LIMITED, "09506000134352", "]e0", None));
        // PDF417 at level 0 or 1 (2 or 4 EC codewords) or no stated level
        for level in [Some("0"), Some("1"), None] {
            assert!(waits(F::PDF_417, "pdf", "]L2", level), "{level:?}");
        }
        for level in ["2", "5", "8"] {
            assert!(!waits(F::PDF_417, "pdf", "]L2", Some(level)), "{level}");
        }
        // the retail and 2D symbologies keep settling on one read
        assert!(!waits(F::EAN_13, "9506000134352", "]E0", None));
        assert!(!waits(F::CODE_128, "QRCAI-0042", "]C0", None));
        assert!(!waits(F::DATA_MATRIX, "abc", "]d1", None));
        // and QR-family reads never wait: their margins decide
        let found = decode(&render(b"plain", qrcode::EcLevel::M), FormatFilter::All);
        assert!(!qr(&found).needs_confirmation);
    }

    #[test]
    fn the_pdf417_fixtures_settle_on_one_read() {
        // rxing's writer default (level 2) and zxing-cpp's: neither is a
        // symbol the walk holds for confirmation
        for name in ["pdf417.png", "pdf417-utf8-cafe.png"] {
            let path = format!(
                "{}/../../fixtures/symbology/{name}",
                env!("CARGO_MANIFEST_DIR")
            );
            let bytes = std::fs::read(&path).unwrap();
            let img = image::load_from_memory(&bytes).unwrap().to_luma8();
            let (w, h) = (img.width(), img.height());
            let found = decode(&LumaImage::new(img.into_raw(), w, h), FormatFilter::All);
            let d = found
                .iter()
                .find(|d| d.symbology == Symbology::Pdf417)
                .unwrap_or_else(|| panic!("{name}: a PDF417 read"));
            assert!(!d.needs_confirmation, "{name}");
        }
    }

    /// A bit string (spaces ignored) packed most significant bit first, as
    /// rxing's raw bytes, and its bit count.
    fn aztec_bits(bits: &str) -> (Vec<u8>, usize) {
        let bits: Vec<bool> = bits
            .chars()
            .filter(|c| *c != ' ')
            .map(|c| c == '1')
            .collect();
        let mut bytes = vec![0u8; bits.len().div_ceil(8)];
        for (index, bit) in bits.iter().enumerate() {
            if *bit {
                bytes[index / 8] |= 0x80 >> (index % 8);
            }
        }
        (bytes, bits.len())
    }

    #[test]
    fn an_aztec_fnc1_stands_first_or_after_one_letter_or_two_digits() {
        use super::AztecFnc1::{AfterOne, First, None as Neither};
        // ISO/IEC 24778 Table 2: Upper P/S 00000, Punct FLG 00000 then n in 3
        // bits; FLG(0) is FNC1
        let position = |bits: &str| {
            let (bytes, n) = aztec_bits(bits);
            super::aztec_fnc1(&bytes, n)
        };
        let letter = AfterOne { digits: false };
        let digits = AfterOne { digits: true };
        for (bits, expected) in [
            ("00000 00000 000", First),
            ("00000 00000 000 00010", First),
            // a table change is no data: D/L, then Digit P/S (4 bits), FLG(0)
            ("11110 0000 00000 000", First),
            // L/L, then Lower U/S (a shift to Upper), then Upper P/S, FLG(0)
            ("11100 11100 00000 00000 000", First),
            // an ECI before it (FLG(1), one 4-bit digit) is no data either
            ("00000 00000 001 0011 00000 00000 000", First),
            // every latch and shift is no data either: M/L then Mixed P/S;
            // M/L, Mixed U/L, P/S; D/L, Digit U/L (4 bits), P/S; M/L, Mixed
            // P/L, then FLG(0) in Punct; M/L, P/L, Punct U/L, P/S
            ("11101 00000 00000 000", First),
            ("11101 11101 00000 00000 000", First),
            ("11110 1110 00000 00000 000", First),
            ("11101 11110 00000 000", First),
            ("11101 11110 11111 00000 00000 000", First),
            // an ECI of two digits (FLG(2), two 4-bit digits) before it
            ("00000 00000 010 0011 0100 00000 00000 000", First),
            // one letter first: Upper `A`, Lower `a` (L/L), a binary-shifted
            // `A` (B/S, length 1); ECI flags and table changes around it are
            // no data
            ("00010 00000 00000 000", letter),
            ("11100 00010 00000 00000 000", letter),
            ("11111 00001 01000001 00000 00000 000", letter),
            ("00000 00000 001 0011 00010 00000 00000 000", letter),
            ("00010 11100 11100 00000 00000 000", letter),
            // two digits first: D/L, `3`, `7` (Digit 0101, 1001), Digit P/S;
            // two binary-shifted digits
            ("11110 0101 1001 0000 00000 000", digits),
            ("11111 00010 00110011 00110111 00000 00000 000", digits),
            // then the data goes on
            ("11110 0101 1001 0000 00000 000 1110 00010", digits),
            // anything else first: one digit, two letters, a letter and a
            // digit, three digits, a space, Mixed GS (M/L, code 17), Punct
            // `!` (P/S, code 6), a binary-shifted GS
            ("11110 0101 0000 00000 000", Neither),
            ("00010 00011 00000 00000 000", Neither),
            ("00010 11110 0101 0000 00000 000", Neither),
            ("11110 0101 1001 0101 0000 00000 000", Neither),
            ("00001 00000 00000 000", Neither),
            ("11101 10001", Neither),
            ("00000 00110", Neither),
            ("11111 00001 00011101 00000 00000 000", Neither),
            // FLG(7), data that ends early, a binary shift cut short
            ("00000 00000 111", Neither),
            ("00000 00000", Neither),
            ("00000 00000 010 0011", Neither),
            ("11111 00001 01000001", Neither),
            ("11111 00010 0100000", Neither),
            ("11111 00000 0000000", Neither),
            ("", Neither),
        ] {
            assert_eq!(position(bits), expected, "{bits:?}");
        }
        // a binary shift past 31 bytes (0, then 11 bits: length - 31)
        // leaves no FNC1 position
        let long = format!("11111 00000 00000000001 {}", "01000001 ".repeat(32));
        assert_eq!(position(&(long + "00000 00000 000")), Neither);
        // the bit count bounds the walk, not the bytes
        let (bytes, _) = aztec_bits("00000 00000 000");
        assert_eq!(super::aztec_fnc1(&bytes, 12), Neither);
    }

    #[test]
    fn an_aztec_structured_append_header_opens_with_mixed_then_upper() {
        let header = |bits: &str| {
            let (bytes, n) = aztec_bits(bits);
            super::aztec_structured_append(&bytes, n)
        };
        // M/L U/L, then the header's data: longer than 20 bits
        assert!(header("11101 11101 00010 00011 0"));
        assert!(!header("11101 11101 00010 00011"));
        assert!(!header("11101 11100 00010 00011 0"));
        assert!(!header("00010 11101 11101 00011 0"));
        assert!(!header(""));
    }

    #[test]
    fn an_aztec_fnc1_at_its_positions_is_not_transmitted() {
        use std::borrow::Cow;
        let (first, first_len) = aztec_bits("00000 00000 000");
        let (literal, literal_len) = aztec_bits("11101 10001");
        let (letter, letter_len) = aztec_bits("00010 00000 00000 000");
        let (digits, digits_len) = aztec_bits("11110 0101 1001 0000 00000 000");
        let (header, header_len) = aztec_bits("11101 11101 00000 00000 000 00010");
        for (text, bits, num_bits, transmitted, fnc1) in [
            // rxing wrote the FNC1 as a GS: taken off, FNC1 first
            (
                "\u{1d}0109506000134352",
                &first,
                first_len,
                "0109506000134352",
                Fnc1::First,
            ),
            // a GS character that is data stays: no FNC1
            (
                "\u{1d}0109506000134352",
                &literal,
                literal_len,
                "\u{1d}0109506000134352",
                Fnc1::None,
            ),
            // after an initial letter or pair of digits: taken off, second
            ("A\u{1d}BC123", &letter, letter_len, "ABC123", Fnc1::Second),
            (
                "37\u{1d}ABC123",
                &digits,
                digits_len,
                "37ABC123",
                Fnc1::Second,
            ),
            // text that does not hold the FNC1 the bits put there: as read,
            // the position unknown
            (
                "0109506000134352",
                &first,
                first_len,
                "0109506000134352",
                Fnc1::Unobserved,
            ),
            ("ABC123", &letter, letter_len, "ABC123", Fnc1::Unobserved),
            (
                "3\u{1d}7ABC123",
                &digits,
                digits_len,
                "3\u{1d}7ABC123",
                Fnc1::Unobserved,
            ),
            // behind a structured-append header: as read, unknown
            ("\u{1d}A", &header, header_len, "\u{1d}A", Fnc1::Unobserved),
        ] {
            assert_eq!(
                super::aztec_transmitted(text, bits, num_bits),
                (Cow::Borrowed(transmitted), fnc1),
                "{text:?}"
            );
        }
    }

    #[test]
    fn the_aztec_fixtures_state_their_fnc1() {
        // bwip-js 4.11.4 (fixtures/symbology/CONTENT-FIXTURES.md): FNC1 in
        // first position (zxing-cpp `]z1`), a GS character as data
        // (zxing-cpp `]z0`), FNC1 after an initial letter or pair of digits
        // (zxing-cpp `]z2`)
        for (name, raw, fnc1, identifier) in [
            (
                "d7-aztec-fnc1.png",
                "010950600013435210ABC123\u{1d}21SER42",
                Fnc1::First,
                "]z1",
            ),
            (
                "d7-aztec-literal-gs.png",
                "\u{1d}010950600013435210ABC123",
                Fnc1::None,
                "]z0",
            ),
            ("sid-aztec-aim-letter.png", "ABC123", Fnc1::Second, "]z2"),
            ("sid-aztec-aim-digits.png", "37ABC123", Fnc1::Second, "]z2"),
        ] {
            let path = format!(
                "{}/../../fixtures/symbology/{name}",
                env!("CARGO_MANIFEST_DIR")
            );
            let bytes = std::fs::read(&path).unwrap();
            let img = image::load_from_memory(&bytes).unwrap().to_luma8();
            let (w, h) = (img.width(), img.height());
            let found = decode(&LumaImage::new(img.into_raw(), w, h), FormatFilter::All);
            let d = found
                .iter()
                .find(|d| d.symbology == Symbology::Aztec)
                .unwrap_or_else(|| panic!("{name}: an Aztec read"));
            assert_eq!(d.raw, raw.as_bytes(), "{name}");
            assert_eq!(d.fnc1, fnc1, "{name}");
            assert_eq!(
                stated_wire(d.identifier).as_deref(),
                Some(identifier),
                "{name}"
            );
        }
    }

    #[test]
    fn rxing_points_are_outer_corners_plus_half() {
        // the locked rxing release, 6 px modules, 4-module quiet zone: the
        // port's result points sit half a pixel inside the outer corners
        let luma = render(b"https://qrc-ai.com/points", qrcode::EcLevel::M);
        let found = decode(&luma, FormatFilter::All);
        let d = qr(&found);
        let modules = ((luma.width() / 6) - 8) as f32;
        let (lo, hi) = (24.5, 24.5 + 6.0 * modules);
        let expected = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)];
        let points = d.location.expect("the port's corner points");
        for (point, (x, y)) in points.iter().zip(expected) {
            assert!(
                (point.x - x).abs() < 0.01 && (point.y - y).abs() < 0.01,
                "{points:?} vs {expected:?}"
            );
        }
    }

    #[test]
    fn port_reads_get_the_re_read_their_modifier_and_shape_need() {
        // ]Q2 needs its declarations located (every version, at the port's
        // corners, in the polarity it read); ]Q1 ASCII and UTF-8 need none —
        // but at EC level L or M a margin to measure, on versions 1 and 2;
        // Q and H need nothing; Micro QR is never re-read
        let plain = decode(&render(b"plain", qrcode::EcLevel::M), FormatFilter::All);
        let hint = qr(&plain).locate.clone().expect("M: a margin to measure");
        assert!(!hint.declarations);
        assert_eq!(hint.versions, crate::engine::locate::MARGIN_VERSIONS);
        let utf8 = decode(
            &render("café".as_bytes(), qrcode::EcLevel::Q),
            FormatFilter::All,
        );
        assert!(qr(&utf8).locate.is_none());
        let high = decode(&render(b"plain", qrcode::EcLevel::H), FormatFilter::All);
        assert!(qr(&high).locate.is_none());
        let luma =
            test_symbols::from_segments(qrcode::Version::Normal(3), qrcode::EcLevel::M, |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            });
        let found = decode(&luma, FormatFilter::All);
        let hint = qr(&found)
            .locate
            .clone()
            .expect("]Q2: declarations to locate");
        assert!(hint.declarations);
        assert_eq!(hint.versions, 1..=40);
        assert_eq!(hint.modifier, 2);
        assert_eq!(hint.ec, EcLevel::M);
        assert!(!hint.inverted);
        assert_eq!(Some(hint.points), qr(&found).location);
        let micro =
            test_symbols::from_segments(qrcode::Version::Micro(3), qrcode::EcLevel::M, |b| {
                b.push_byte_data(&[0xE9])
            });
        let found = decode(&micro, FormatFilter::All);
        assert!(qr(&found).locate.is_none());
    }

    /// The data codewords of a symbol built from `push`, padded to the
    /// capacity of `version` at `ec` — what the general reader returns.
    fn codewords(
        version: i16,
        ec: qrcode::EcLevel,
        push: impl FnOnce(&mut qrcode::bits::Bits) -> qrcode::types::QrResult<()>,
    ) -> Vec<u8> {
        let mut bits = qrcode::bits::Bits::new(qrcode::Version::Normal(version));
        push(&mut bits).unwrap();
        bits.push_terminator(ec).unwrap();
        bits.into_bytes()
    }

    #[test]
    fn general_reader_codewords_expose_declarations_and_fnc1_positions() {
        let m = qrcode::EcLevel::M;
        // ECI 4 + byte A1: the designator is located where it takes effect
        let d = observe(&general_reader_result(
            codewords(1, m, |b| {
                b.push_eci_designator(4)?;
                b.push_byte_data(&[0xA1])
            }),
            "0",
            &[&[0xA1]],
        ))
        .expect("parses");
        assert_eq!(d.raw, vec![0xA1]);
        assert_eq!(
            d.eci,
            EciEvidence::Located(vec![EciMark { value: 4, start: 0 }])
        );
        assert_eq!(d.fnc1, Fnc1::None);
        // FNC1 first + alphanumeric "10AB%%C": '%%' transmits one '%'
        let d = observe(&general_reader_result(
            codewords(1, m, |b| {
                b.push_fnc1_first_position()?;
                b.push_alphanumeric_data(b"10AB%%C")
            }),
            "0",
            &[],
        ))
        .expect("parses");
        assert_eq!(d.raw, b"10AB%C");
        assert_eq!(d.fnc1, Fnc1::First);
        // FNC1 second (37) + byte "abc": the indicator leads, AIM not GS1
        let d = observe(&general_reader_result(
            codewords(1, m, |b| {
                b.push_fnc1_second_position(37)?;
                b.push_byte_data(b"abc")
            }),
            "0",
            &[b"abc"],
        ))
        .expect("parses");
        assert_eq!(d.raw, b"37abc");
        assert_eq!(d.fnc1, Fnc1::Second);
        assert!(d.parsed);
    }

    #[test]
    fn general_reader_ec_digits_resolve_to_their_level_and_version() {
        // each stream's length exists at its own level only (v1-L 19, v3-M
        // 44, v1-H 9, v1-Q 13 data codewords): under any other digit no
        // version matches and the read is refused, so a remapped digit can
        // never parse at the wrong version
        use qrcode::EcLevel as L;
        let cases = [
            ("0", L::M, 3),
            ("1", L::L, 1),
            ("2", L::H, 1),
            ("3", L::Q, 1),
        ];
        for (digit, level, version) in cases {
            let stream = codewords(version, level, |b| b.push_byte_data(b"abc"));
            let d = observe(&general_reader_result(stream.clone(), digit, &[b"abc"]))
                .unwrap_or_else(|| panic!("digit {digit}: v{version} {level:?} parses"));
            assert_eq!(d.raw, b"abc", "digit {digit}");
            for (other, ..) in cases.iter().filter(|(other, ..)| *other != digit) {
                assert!(
                    observe(&general_reader_result(stream.clone(), other, &[b"abc"])).is_none(),
                    "the v{version} {level:?} stream read under digit {other}"
                );
            }
        }
    }

    #[test]
    fn an_unparsable_identifier_observes_neither_eci_nor_fnc1() {
        let mut result = rxing::RXingResult::new(
            "abc",
            b"abc".to_vec(),
            Vec::new(),
            rxing::BarcodeFormat::QR_CODE,
        );
        result.putMetadata(
            MetaKey::ERROR_CORRECTION_LEVEL,
            MetaValue::ErrorCorrectionLevel("M".to_owned()),
        );
        let d = observe(&result).expect("a port read");
        assert_eq!((d.eci, d.fnc1), (EciEvidence::Unobserved, Fnc1::Unobserved));
        result.putMetadata(
            MetaKey::SYMBOLOGY_IDENTIFIER,
            MetaValue::SymbologyIdentifier("]Q1".to_owned()),
        );
        let d = observe(&result).expect("a port read");
        assert_eq!((d.eci, d.fnc1), (EciEvidence::NoEci, Fnc1::None));
    }

    #[test]
    fn reader_discrimination_is_pinned_on_real_rxing_readers() {
        // Invoke both QR readers directly on one render: the port states the
        // EC level as a letter, the general reader as its format-bits digit
        // (M = 0) — and both map to the same payload bytes.
        use rxing::Reader as _;
        let luma =
            test_symbols::from_segments(qrcode::Version::Normal(1), qrcode::EcLevel::M, |b| {
                b.push_numeric_data(b"12345")?;
                b.push_byte_data(b"abc")
            });
        let bitmap = || {
            let (w, h) = (luma.width() as usize, luma.height() as usize);
            let source = rxing::PlanarYUVLuminanceSource::new_with_all(
                luma.data().to_vec(),
                w,
                h,
                0,
                0,
                w,
                h,
                false,
                false,
            )
            .unwrap();
            rxing::BinaryBitmap::new(rxing::common::HybridBinarizer::new(source))
        };
        let port = rxing::qrcode::cpp_port::QrReader
            .decode(&mut bitmap())
            .unwrap();
        let general = rxing::qrcode::QRCodeReader.decode(&mut bitmap()).unwrap();
        let ec_level = |result: &rxing::RXingResult| match result
            .getRXingResultMetadata()
            .get(&MetaKey::ERROR_CORRECTION_LEVEL)
        {
            Some(MetaValue::ErrorCorrectionLevel(level)) => level.clone(),
            _ => String::new(),
        };
        assert_eq!(
            reader(Symbology::QrCode, Some(&ec_level(&port))),
            Some(Reader::Port)
        );
        assert_eq!(
            reader(Symbology::QrCode, Some(&ec_level(&general))),
            Some(Reader::Codewords(EcLevel::M))
        );
        assert_eq!(port.getRawBytes(), b"12345abc", "the port: the payload");
        assert_eq!(
            general.getRawBytes(),
            mixed_codewords(),
            "general: codewords"
        );
        assert_eq!(observe(&port).unwrap().raw, b"12345abc");
        assert_eq!(observe(&general).unwrap().raw, b"12345abc");
    }

    #[test]
    fn a_blank_image_yields_no_detection_and_never_panics() {
        // NotFound is a miss, not an error — the adapter returns empty. (The
        // catch_unwind boundary itself lives in engine::run_isolated, mod.rs.)
        let blank = LumaImage::new(vec![255u8; 48 * 48], 48, 48);
        assert!(decode(&blank, FormatFilter::All).is_empty());
    }

    #[test]
    fn parse_ec_maps_every_level_and_rejects_the_rest() {
        // parse_ec 47:9 / 48:9 / 50:9 — deleting the "L"/"M"/"H" arms drops the
        // level to the `_ => None` catch-all. Only "Q" was pinned (the clean-QR
        // decode uses Q); the other three arms were unexercised.
        assert_eq!(super::parse_ec("L"), Some(EcLevel::L));
        assert_eq!(super::parse_ec("M"), Some(EcLevel::M));
        assert_eq!(super::parse_ec("Q"), Some(EcLevel::Q));
        assert_eq!(super::parse_ec("H"), Some(EcLevel::H));
        assert_eq!(super::parse_ec("Z"), None);
        assert_eq!(super::parse_ec(""), None);
        assert_eq!(super::parse_ec("l"), None, "case-sensitive: only uppercase");
    }

    /// A committed fixture as a luma plane.
    fn fixture(rel: &str) -> LumaImage {
        let path = format!("{}/../../fixtures/{rel}", env!("CARGO_MANIFEST_DIR"));
        let img = image::open(&path).unwrap().to_luma8();
        let (w, h) = (img.width(), img.height());
        LumaImage::new(img.into_raw(), w, h)
    }

    /// The fixtures under `symbology/` holding several symbols: where the
    /// upstream post-filter and `multi_reader` are meant to differ.
    const SEVERAL_SYMBOLS: [&str; 7] = [
        "datamatrix-pair-japanese.png",
        "ean13-addon5-code128.png",
        "maxicode-over-code128.png",
        "mixed-code128-qr.png",
        "qr-small-beside-large.png",
        "qr-small-datamatrix.png",
        "qr-twins-code128.png",
    ];

    #[test]
    fn a_lone_symbol_reads_the_same_through_the_scanner_reader_and_upstream() {
        // multi_reader's local modifications (THIRD-PARTY.md) decide which
        // copies survive and where points lie, never what a lone symbol
        // reads: on every committed single-symbol fixture, the unrestricted
        // pass and rxing 0.9.3's own helper over the same plane (hybrid
        // binarizer, TryHarder on) read the same formats and texts
        let dir = format!("{}/../../fixtures/symbology", env!("CARGO_MANIFEST_DIR"));
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .filter(|name| {
                std::path::Path::new(name).extension().is_some_and(|ext| {
                    ext.eq_ignore_ascii_case("png") || ext.eq_ignore_ascii_case("jpg")
                }) && !SEVERAL_SYMBOLS.contains(&name.as_str())
            })
            .collect();
        names.sort();
        assert!(names.len() >= 30, "the single-symbol set: {names:?}");
        let reads = |results: &[rxing::RXingResult]| {
            let mut reads: Vec<(String, String)> = results
                .iter()
                .map(|r| {
                    (
                        format!("{:?}", r.getBarcodeFormat()),
                        r.getText().to_owned(),
                    )
                })
                .collect();
            reads.sort();
            reads.dedup();
            reads
        };
        let mut read = 0;
        for name in &names {
            let luma = fixture(&format!("symbology/{name}"));
            let ours = super::decode_all(
                &luma,
                &mut super::View::of(&mut super::bitmap(&luma).unwrap()),
                &mut rxing::DecodeHints::default(),
                &|_| false,
                &|_| super::Word::Kept,
                &whole(),
            )
            .unwrap_or_default();
            let upstream = rxing::helpers::detect_multiple_in_luma_with_hints(
                luma.data().to_vec(),
                luma.width(),
                luma.height(),
                &mut rxing::DecodeHints::default(),
            )
            .unwrap_or_default();
            assert_eq!(reads(&ours), reads(&upstream), "{name}");
            read += usize::from(!ours.is_empty());
        }
        assert!(read >= 25, "{read} of {} fixtures read", names.len());
    }

    #[test]
    fn an_rmqr_only_pass_reads_rmqr_and_nothing_else() {
        // The score cells and envelope probes of an rMQR symbol decode that
        // symbology alone. rxing 0.9.1's multi-use dispatcher has no rMQR
        // arm, so a pass restricted to it ran no reader at all and every
        // cell failed: the pass reads the committed rMQR fixture — the
        // content the unrestricted pass reads — and nothing of another
        // symbology.
        let rmqr = fixture("symbology/rmqr-url-kanji.png");
        let only = FormatFilter::Only(Symbology::RectangularMicroQrCode);
        let found = decode(&rmqr, only);
        let [d] = &found[..] else {
            panic!("one rMQR read: {found:?}");
        };
        assert_eq!(d.symbology, Symbology::RectangularMicroQrCode);
        assert_eq!(d.raw, b"https://qrc-ai.com/\x93\xfa\x96\x7b");
        let all = decode(&rmqr, FormatFilter::All);
        assert!(
            all.iter()
                .any(|a| a.symbology == d.symbology && a.raw == d.raw),
            "{all:?}"
        );
        for rel in ["symbology/microqr.png", "clean/gen_v2_l.png"] {
            assert!(decode(&fixture(rel), only).is_empty(), "{rel}");
        }
    }

    #[test]
    fn an_rmqr_only_pass_reads_a_light_on_dark_symbol() {
        // the pass of its own asks for inverted symbols as the general one
        // does
        let rmqr = fixture("symbology/rmqr-url-kanji.png");
        let inverted = LumaImage::new(
            rmqr.data().iter().map(|&p| 255 - p).collect(),
            rmqr.width(),
            rmqr.height(),
        );
        let only = FormatFilter::Only(Symbology::RectangularMicroQrCode);
        let found = decode(&inverted, only);
        assert!(
            found
                .iter()
                .any(|d| d.raw == b"https://qrc-ai.com/\x93\xfa\x96\x7b"),
            "{found:?}"
        );
    }

    #[test]
    fn a_set_of_rmqr_and_a_linear_format_reads_each_in_its_pass() {
        // rMQR without QR Code or Micro QR is read in a pass of its own; the
        // general pass still runs for the rest of the set
        let set = FormatFilter::Set(crate::engine::Formats::of(&[
            Symbology::RectangularMicroQrCode,
            Symbology::Ean13,
        ]));
        for (rel, symbology) in [
            ("symbology/ean13.png", Symbology::Ean13),
            (
                "symbology/rmqr-url-kanji.png",
                Symbology::RectangularMicroQrCode,
            ),
        ] {
            let found = decode(&fixture(rel), set);
            assert!(
                found.iter().any(|d| d.symbology == symbology),
                "{rel}: {found:?}"
            );
        }
    }

    #[test]
    fn a_part_laid_along_its_bars_is_read_by_its_rows_and_for_dark_bars() {
        // what is laid so has its bars upright and light around them: neither its
        // columns nor its opposite are read again, which a whole image needs
        let sheet = fixture("symbology/ean13.png");
        let (width, height) = (sheet.width(), sheet.height());
        let turned = (0..width).flat_map(|x| {
            let pixel = |y: u32| sheet.data()[(y * width + x) as usize];
            (0..height).map(pixel).collect::<Vec<_>>()
        });
        let turned = LumaImage::new(turned.collect(), height, width);
        let set = crate::engine::Formats::of(&[Symbology::Ean13]);
        let own = &decode(&sheet, FormatFilter::Set(set))[0];
        for (image, laid) in [
            (&sheet, true),
            (&turned, false),
            (&crate::transform::invert(&sheet), false),
        ] {
            for (filter, is_read) in [
                (FormatFilter::Set(set), true),
                (FormatFilter::Laid(set), laid),
            ] {
                let read = decode(image, filter);
                let read: Vec<_> = read.iter().map(|read| &read.raw).collect();
                let want = is_read.then_some(&own.raw);
                assert_eq!(read, Vec::from_iter(want), "{filter:?}");
            }
        }
    }

    #[test]
    fn databar_readers_preserve_content_at_independent_scales_and_respect_filters() {
        for (path, symbology, text) in [
            (
                "symbology/databar-small-regression.png",
                Symbology::DataBar,
                "09506000134352",
            ),
            (
                "symbology/databar-expanded-bwipp-regression.png",
                Symbology::DataBarExpanded,
                "(01)09506000134352(10)DEMO",
            ),
            (
                "symbology/databar-limited-gtin.png",
                Symbology::DataBarLimited,
                "09506000134352",
            ),
        ] {
            let original = fixture(path);
            let longest = original.width().max(original.height());
            let small = crate::transform::downscale_to(&original, longest * 3 / 4);
            assert!(longest * 4 >= small.width().max(small.height()) * 5);
            for plane in [&original, &small] {
                for filter in [FormatFilter::All, FormatFilter::Only(symbology)] {
                    let reads = decode(plane, filter);
                    assert!(!reads.is_empty(), "{path} {filter:?}");
                    assert!(
                        reads.iter().all(|read| read.symbology == symbology
                            && read.raw == text.as_bytes()
                            && read.needs_confirmation),
                        "{reads:?}"
                    );
                }
                assert!(decode(plane, FormatFilter::QrFamily).is_empty());
            }
        }
        assert!(
            decode(
                &fixture("symbology/ean13.png"),
                FormatFilter::Only(Symbology::DataBarExpanded)
            )
            .is_empty()
        );
    }

    #[test]
    fn only_filter_actually_excludes_other_symbologies() {
        // decode 92:55 — `Some(formats_for(sym)).filter(|set| !set.is_empty())`.
        // Deleting the `!` inverts the filter: the (never-empty) format set is
        // dropped, so `possible` becomes None → the pass decodes EVERYTHING.
        // The prior Only(QrCode) test could not catch this (a QR still decodes
        // unrestricted). Restrict a QR image to a NON-QR format: the original
        // returns the QR to nobody; the mutant leaks it through.
        let luma = render(b"only-qr", qrcode::EcLevel::M);
        let found = decode(&luma, FormatFilter::Only(Symbology::Ean13));
        assert!(
            found.iter().all(|d| d.symbology != Symbology::QrCode),
            "Only(Ean13) must NOT return a QR (mutant drops the restriction): {:?}",
            found.iter().map(|d| d.symbology).collect::<Vec<_>>()
        );
    }

    /// rxing result points at `pairs`.
    fn rxing_points(pairs: &[(f32, f32)]) -> Vec<rxing::Point> {
        pairs.iter().map(|&(x, y)| rxing::Point { x, y }).collect()
    }

    /// The footprint an rxing reader measured at `pairs`, before validation.
    fn measured(kind: super::Kind, pairs: &[(f32, f32)]) -> super::Footprint {
        super::Footprint {
            kind,
            points: pairs
                .iter()
                .map(|&(x, y)| crate::report::Point { x, y })
                .collect(),
            detector: Some(EngineKind::Rxing),
        }
    }

    #[test]
    fn only_the_samplers_exact_origin_default_is_unprojected() {
        // rxing 0.9.3's grid sampler leaves a corner no sampling region
        // covers at exactly (0,0); a corner on one edge of the image, or
        // anywhere else, is a measurement
        let at = |x, y| rxing::Point { x, y };
        assert!(super::unprojected(at(0.0, 0.0)));
        for (x, y) in [(0.0, 12.5), (12.5, 0.0), (0.5, 0.5), (12.5, 30.5)] {
            assert!(!super::unprojected(at(x, y)), "({x}, {y})");
        }
    }

    #[test]
    fn footprints_keep_what_each_reader_measured() {
        // never completed or extended: the port's four sampler corners (TL,
        // TR, BL, BR, half a pixel in) become the outer-corner quad TL, TR,
        // BR, BL; any other QR-family point set is partial as measured, an
        // unprojected corner dropped; each other symbology keeps its own
        // shape, and two points are a scan line only for a linear reader
        use super::Kind::{Partial, Quad, Segment};
        let footprint = |symbology, reader, pairs: &[(f32, f32)]| {
            super::footprint(symbology, reader, &rxing_points(pairs))
        };
        let port = Some(Reader::Port);
        let corners = [(10.5, 10.5), (50.5, 10.5), (10.5, 50.5), (50.5, 50.5)];
        let outer = [(10.0, 10.0), (50.0, 10.0), (50.0, 50.0), (10.0, 50.0)];
        for symbology in [
            Symbology::QrCode,
            Symbology::MicroQrCode,
            Symbology::RectangularMicroQrCode,
        ] {
            let quad = footprint(symbology, port, &corners);
            assert_eq!(quad, measured(Quad, &outer), "{symbology:?}");
        }
        let [top_left, top_right, _, bottom_right] = corners;
        assert_eq!(
            footprint(
                Symbology::QrCode,
                port,
                &[top_left, top_right, (0.0, 0.0), bottom_right]
            ),
            measured(Partial, &[top_left, top_right, bottom_right])
        );
        let three = &corners[..3];
        assert_eq!(
            footprint(Symbology::QrCode, port, three),
            measured(Partial, three)
        );
        // the lineage reader's finder centres (BL, TL, TR), then its
        // alignment pattern when found
        let lineage = Some(Reader::Codewords(EcLevel::M));
        let centres = [(20.5, 40.5), (20.5, 20.5), (40.5, 20.5), (37.5, 37.5)];
        for n in [3, 4] {
            let points = &centres[..n];
            assert_eq!(
                footprint(Symbology::QrCode, lineage, points),
                measured(Partial, points)
            );
        }
        // Data Matrix and Aztec: their four corners as measured
        let square = [(5.0, 5.0), (25.0, 5.0), (25.0, 25.0), (5.0, 25.0)];
        for symbology in [Symbology::DataMatrix, Symbology::Aztec] {
            assert_eq!(footprint(symbology, None, &square), measured(Quad, &square));
            let three = &square[..3];
            assert_eq!(footprint(symbology, None, three), measured(Partial, three));
        }
        // PDF417: TL, BL, TR, BR, then the codeword area's four vertices —
        // the symbol corners TL, TR, BR, BL when all eight are present
        let vertices = [
            (2.0, 3.0),
            (2.0, 30.0),
            (60.0, 3.0),
            (60.0, 30.0),
            (8.0, 3.0),
            (8.0, 30.0),
            (54.0, 3.0),
            (54.0, 30.0),
        ];
        let symbol = [(2.0, 3.0), (60.0, 3.0), (60.0, 30.0), (2.0, 30.0)];
        let pdf417 = |points: &[(f32, f32)]| footprint(Symbology::Pdf417, None, points);
        assert_eq!(pdf417(&vertices), measured(Quad, &symbol));
        assert_eq!(pdf417(&vertices[..4]), measured(Partial, &vertices[..4]));
        for symbology in [
            Symbology::DataMatrix,
            Symbology::Aztec,
            Symbology::Pdf417,
            Symbology::MaxiCode,
            Symbology::DataBar,
            Symbology::DataBarExpanded,
        ] {
            let two = &square[..2];
            let partial = footprint(symbology, None, two);
            assert_eq!(partial, measured(Partial, two), "{symbology:?}");
        }
        // linear symbologies: the scan line's two points; any other count
        // (an add-on's points appended) is partial
        let line = [(3.0, 20.0), (45.0, 20.0), (90.0, 20.0), (120.0, 20.0)];
        for symbology in [
            Symbology::Ean13,
            Symbology::Code128,
            Symbology::Itf,
            Symbology::DataBarLimited,
        ] {
            let two = &line[..2];
            assert_eq!(footprint(symbology, None, two), measured(Segment, two));
            for n in [1, 3, 4] {
                let points = &line[..n];
                assert_eq!(
                    footprint(symbology, None, points),
                    measured(Partial, points),
                    "{symbology:?} {n}"
                );
            }
        }
        for (symbology, reader) in [
            (Symbology::QrCode, port),
            (Symbology::Pdf417, None),
            (Symbology::Ean13, None),
        ] {
            let nothing = footprint(symbology, reader, &[]);
            assert_eq!(nothing, super::Footprint::unavailable(), "{symbology:?}");
        }
    }

    #[test]
    fn only_the_ports_four_projected_corners_frame_a_matrix_region() {
        // the matrix region masks a decoded QR symbol out of the non-QR
        // completion plane: only the port's four sampler corners measure its
        // outline. An unprojected (0,0) corner, three points, or the lineage
        // reader's finder centres (inside the outline, the fourth corner
        // completed) frame none. The port's sampler always returns four
        // corners: what three port points locate is recorded, not a contract
        let corner = |(x, y): (f32, f32)| crate::report::Point { x, y };
        let port = |pairs: &[(f32, f32)]| {
            let result = port_result("abc", b"abc".to_vec(), "]Q1").with_point(rxing_points(pairs));
            let read = observe(&result).expect("a plain port read of its own text");
            // rxing states no version: no grid beside the corners
            assert!(
                read.matrix_region
                    .is_none_or(|region| region.grid.is_none())
            );
            (
                read.location,
                read.matrix_region.map(|region| region.corners),
            )
        };
        // TL, TR, BL, BR as the port reports them; located TL, TR, BR, BL
        let [top_left, top_right, bottom_left, bottom_right] =
            [(10.5, 10.5), (50.5, 10.5), (10.5, 50.5), (50.5, 50.5)];
        let outline = [top_left, top_right, bottom_right, bottom_left].map(corner);
        assert_eq!(
            port(&[top_left, top_right, bottom_left, bottom_right]),
            (Some(outline), Some(outline))
        );
        let unprojected = [top_left, top_right, bottom_right, (0.0, 0.0)].map(corner);
        assert_eq!(
            port(&[top_left, top_right, (0.0, 0.0), bottom_right]),
            (Some(unprojected), None)
        );
        // incidental, not a completion: the lineage rule for finder centres
        // (BL, TL, TR) applied to the port's TL, TR, BL order
        let incidental = [top_left, top_right, (-29.5, 50.5), bottom_left].map(corner);
        assert_eq!(
            port(&[top_left, top_right, bottom_left]),
            (Some(incidental), None)
        );
        let lineage = |pairs: &[(f32, f32)]| {
            let result = general_reader_result(mixed_codewords(), "0", &[b"abc"])
                .with_point(rxing_points(pairs));
            let read = observe(&result).expect("the reader's own codewords");
            (
                read.location,
                read.matrix_region.map(|region| region.corners),
            )
        };
        // the finder centres BL, TL, TR, then an alignment pattern
        let centres = [(20.5, 40.5), (20.5, 20.5), (40.5, 20.5)];
        let [bottom_left, top_left, top_right] = centres;
        let completed = [bottom_left, top_left, top_right, (40.5, 40.5)].map(corner);
        assert_eq!(lineage(&centres), (Some(completed), None));
        let aligned = [bottom_left, top_left, top_right, (37.5, 37.5)];
        assert_eq!(lineage(&aligned), (Some(aligned.map(corner)), None));
    }

    /// The committed `DataBar` Expanded symbol, downscaled to `side` pixels
    /// along its longer side.
    fn databar_expanded(side: u32) -> LumaImage {
        let symbol = fixture("symbology/databar-expanded-bwipp-regression.png");
        crate::transform::downscale_to(&symbol, side)
    }

    /// What a pass read: each result's format and text, in order.
    fn reads(results: &[rxing::RXingResult]) -> Vec<(rxing::BarcodeFormat, &str)> {
        results
            .iter()
            .map(|result| (*result.getBarcodeFormat(), result.getText()))
            .collect()
    }

    /// No read at all.
    const NOTHING: [(rxing::BarcodeFormat, &str); 0] = [];

    const EXPANDED_TEXT: &str = "(01)09506000134352(10)DEMO";

    /// What the upstream reader stack alone reads under the hints `decode`
    /// builds for a pass restricted to `only` (`None`: every format).
    fn upstream(luma: &LumaImage, only: Option<rxing::BarcodeFormat>) -> Vec<rxing::RXingResult> {
        let mut hints = rxing::DecodeHints {
            AlsoInverted: Some(true),
            PossibleFormats: only.map(|format| std::collections::HashSet::from([format])),
            ..Default::default()
        };
        super::decode_all(
            luma,
            &mut super::View::of(&mut super::bitmap(luma).unwrap()),
            &mut hints,
            &|_| false,
            &|_| super::Word::Kept,
            &whole(),
        )
        .unwrap_or_default()
    }

    /// The modules of the EAN-8 of seven digits, `1` a bar.
    fn ean8(number: u32) -> String {
        const LEFT: [u8; 10] = [
            0b000_1101, 0b001_1001, 0b001_0011, 0b011_1101, 0b010_0011, 0b011_0001, 0b010_1111,
            0b011_1011, 0b011_0111, 0b000_1011,
        ];
        let mut digits: Vec<u32> = (0..7).rev().map(|i| number / 10u32.pow(i) % 10).collect();
        let sum: u32 = digits
            .iter()
            .zip([3, 1].into_iter().cycle())
            .map(|(d, w)| d * w)
            .sum();
        digits.push((10 - sum % 10) % 10);
        let drawn = |digits: &[u32], flip: u8| -> String {
            let one = |digit: &u32| format!("{:07b}", LEFT[*digit as usize] ^ flip);
            digits.iter().map(one).collect()
        };
        let (left, right) = (drawn(&digits[..4], 0), drawn(&digits[4..], 0b111_1111));
        format!("101{left}01010{right}101")
    }

    /// Light bars on a dark ground in a coarse grain. The row of pixels is
    /// sharpened before it is read, and the grain with it; the view that made
    /// the read is not, and reads the same number: it is asked too.
    #[test]
    fn a_light_band_is_asked_on_its_pixels_then_on_its_view() {
        use crate::engine::{decode_filtered, rxing_engine::rows_read, scan_line::SecondLines};
        let ean = fixture("symbology/ean13.png");
        let read = decode_filtered(&ean, FormatFilter::Only(Symbology::Ean13));
        let dark = read.detections.into_iter().next().unwrap();
        let mut light = dark.clone();
        light.inverted = true;
        let band = |grain: u64| {
            let mut state = 0x9E37_79B9_7F4A_7C15_u64;
            let pixels = ean.data().iter().map(|&grey| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                let bar = if grey < 128 { 160 } else { 60 };
                u8::try_from(bar + (state >> 32) % (2 * grain + 1) - grain).unwrap()
            });
            LumaImage::new(pixels.collect(), ean.width(), ean.height())
        };
        let (same, nothing) = (SecondLines::Same, SecondLines::Nothing);
        for (grain, pixels, both) in [
            (10, same, same),
            (30, nothing, same),
            (60, nothing, nothing),
        ] {
            let band = band(grain);
            assert_eq!(rows_read(&band, &light, false), both, "grain {grain}");
            // the pixels turned to their opposite, asked alone
            let turned = crate::transform::invert(&band);
            assert_eq!(rows_read(&turned, &dark, false), pixels, "grain {grain}");
        }
    }

    #[test]
    fn a_pass_goes_on_past_a_bounded_number_of_refused_reads() {
        // every row of the page says another number
        let (width, height) = (67 * 3 + 80usize, 600u32);
        let page = (0..height)
            .flat_map(|row| {
                let bars = ean8(1_234_567 + row * 7_919);
                (0..width).map(move |x| {
                    let module = x.checked_sub(40).map(|inside| inside / 3);
                    let bar = module.and_then(|i| bars.as_bytes().get(i)) == Some(&b'1');
                    if bar { 0u8 } else { 255 }
                })
            })
            .collect();
        let page = LumaImage::new(page, u32::try_from(width).expect("few pixels"), height);
        // what a pass that says `word` of each read is asked, and gives
        let pass = |word: super::Word| {
            let asked = std::cell::Cell::new(0usize);
            let keep = |_: &rxing::RXingResult| {
                asked.set(asked.get() + 1);
                word
            };
            let mut hints = rxing::DecodeHints {
                AlsoInverted: Some(true),
                PossibleFormats: Some(super::formats_for(Symbology::Ean8)),
                ..Default::default()
            };
            let read = super::decode_all(
                &page,
                &mut super::View::of(&mut super::bitmap(&page).unwrap()),
                &mut hints,
                &|_| false,
                &keep,
                &whole(),
            );
            let read = read.unwrap_or_default();
            let read = reads(&read).into_iter().map(|(_, text)| text.to_owned());
            (read.collect::<Vec<_>>(), asked.get())
        };
        // upstream's pass: one read a region
        let (kept, regions) = pass(super::Word::Kept);
        let (refused, asked) = pass(super::Word::Refused);
        assert_eq!(refused, kept, "the first read of each region comes back");
        let most = crate::engine::linear_rows::MOST_REFUSED;
        assert!(asked > most, "{asked} asked of {most}");
        assert!(asked < most + regions, "{asked} asked, {regions} regions");
    }

    /// `left` and `right` side by side on a white plane, top-aligned.
    fn beside(left: &LumaImage, right: &LumaImage) -> LumaImage {
        let width = left.width() + right.width();
        let height = left.height().max(right.height());
        let mut plane = vec![255u8; (width * height) as usize];
        for (image, offset) in [(left, 0), (right, left.width())] {
            let side = image.width() as usize;
            for y in 0..image.height() {
                let row = &image.data()[y as usize * side..][..side];
                let start = (y * width + offset) as usize;
                plane[start..start + side].copy_from_slice(row);
            }
        }
        LumaImage::new(plane, width, height)
    }

    #[test]
    fn the_patched_databar_expanded_pass_only_runs_when_no_expanded_symbol_was_read() {
        // At a quarter of the committed size both readers read the symbol:
        // the decode publishes one read, so the patched pass, which would
        // have added a second, did not run. At half the size the upstream
        // reader stops at an internal false finder and the patched pass reads
        // the symbol: one read again.
        use rxing::BarcodeFormat::RSS_EXPANDED;
        let quarter = databar_expanded(223);
        assert_eq!(
            reads(&upstream(&quarter, Some(RSS_EXPANDED))),
            [(RSS_EXPANDED, EXPANDED_TEXT)]
        );
        assert_eq!(
            reads(
                &super::decode_expanded(
                    &quarter,
                    &mut super::View::of(&mut super::bitmap(&quarter).unwrap()),
                    &|_| false,
                    &whole()
                )
                .unwrap()
            ),
            [(RSS_EXPANDED, EXPANDED_TEXT)],
            "the patched pass reads the quarter-size symbol as well"
        );
        let half = databar_expanded(446);
        assert_eq!(
            reads(&upstream(&half, Some(RSS_EXPANDED))),
            NOTHING,
            "the upstream reader misses the half-size symbol"
        );
        for plane in [&quarter, &half] {
            let found = decode(plane, FormatFilter::Only(Symbology::DataBarExpanded));
            let [read] = &found[..] else {
                panic!("one read of the {}-pixel symbol: {found:?}", plane.width());
            };
            assert_eq!(
                (read.symbology, read.raw.as_slice()),
                (Symbology::DataBarExpanded, EXPANDED_TEXT.as_bytes())
            );
        }
    }

    #[test]
    fn the_patched_databar_expanded_pass_reads_a_vertical_symbol() {
        // TryHarder gives the patched reader its quarter-turn pass: the
        // half-size symbol turned a quarter clockwise, which the upstream
        // reader misses in both orientations, is read with its element
        // string — the walk holds it for confirmation like any such read
        use rxing::BarcodeFormat::RSS_EXPANDED;
        let upright = databar_expanded(446);
        let (width, height) = (upright.width(), upright.height());
        let mut turned = vec![0u8; upright.data().len()];
        for y in 0..height {
            for x in 0..width {
                // (x, y) moves to (height - 1 - y, x) in a height-wide image
                turned[(x * height + (height - 1 - y)) as usize] =
                    upright.data()[(y * width + x) as usize];
            }
        }
        let vertical = LumaImage::new(turned, height, width);
        assert_eq!(
            reads(&upstream(&vertical, Some(RSS_EXPANDED))),
            NOTHING,
            "the upstream reader misses the vertical symbol"
        );
        let found = decode(&vertical, FormatFilter::Only(Symbology::DataBarExpanded));
        let [read] = &found[..] else {
            panic!("one read of the vertical symbol: {found:?}");
        };
        assert_eq!(
            (read.symbology, read.raw.as_slice(), read.needs_confirmation),
            (Symbology::DataBarExpanded, EXPANDED_TEXT.as_bytes(), true)
        );
    }

    #[test]
    fn the_patched_databar_expanded_pass_runs_beside_a_read_of_another_symbol() {
        // An unrestricted pass over the half-size symbol with a QR code to
        // its right: the upstream readers read the QR code and miss the
        // expanded symbol in the region left of it, so the patched pass still
        // runs and the decode publishes both symbols. A read of another
        // symbol never stands for the expanded symbol the upstream reader
        // missed.
        let qr = render(b"a second read", qrcode::EcLevel::M);
        let plane = beside(&databar_expanded(446), &qr);
        assert_eq!(
            reads(&upstream(&plane, None)),
            [(rxing::BarcodeFormat::QR_CODE, "a second read")]
        );
        let found = decode(&plane, FormatFilter::All);
        let published: Vec<_> = found
            .iter()
            .map(|read| (read.symbology, read.raw.as_slice()))
            .collect();
        assert_eq!(
            published,
            [
                (Symbology::QrCode, b"a second read".as_slice()),
                (Symbology::DataBarExpanded, EXPANDED_TEXT.as_bytes()),
            ]
        );
    }

    #[test]
    fn a_pass_without_the_databar_expanded_pass_keeps_every_other_read() {
        // the same plane: the general pass reads the QR code and misses the
        // expanded symbol, so a pass without the patched reader's own pass
        // reads the QR code alone, under every format as under a set of
        // both; a filter that does not read DataBar Expanded runs no such
        // pass either way
        let qr = render(b"a second read", qrcode::EcLevel::M);
        let plane = beside(&databar_expanded(446), &qr);
        let published = |found: Vec<super::RawDetection>| -> Vec<(Symbology, Vec<u8>)> {
            found
                .into_iter()
                .map(|read| (read.symbology, read.raw))
                .collect()
        };
        let qr_read = (Symbology::QrCode, b"a second read".to_vec());
        let expanded_read = (
            Symbology::DataBarExpanded,
            EXPANDED_TEXT.as_bytes().to_vec(),
        );
        let both = crate::engine::Formats::of(&[Symbology::QrCode, Symbology::DataBarExpanded]);
        for filter in [FormatFilter::All, FormatFilter::Set(both)] {
            assert_eq!(
                published(decode_without_expanded(&plane, filter)),
                std::slice::from_ref(&qr_read),
                "{filter:?}"
            );
            assert_eq!(
                published(decode(&plane, filter)),
                [qr_read.clone(), expanded_read.clone()],
                "{filter:?}"
            );
        }
        let qr_only = FormatFilter::Only(Symbology::QrCode);
        assert_eq!(
            published(decode(&plane, qr_only)),
            std::slice::from_ref(&qr_read)
        );
        assert_eq!(
            published(decode_without_expanded(&plane, qr_only)),
            [qr_read]
        );
    }
}
