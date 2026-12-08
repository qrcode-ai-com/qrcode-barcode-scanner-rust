//! ISO/IEC 15424 symbology identifiers (spec/01 § `symbology_identifier`):
//! `]`, the symbology's code character and a modifier character.
//!
//! An identifier names the symbology and the options of its transmission,
//! which carries no ECI escape sequence: it never has the ECI value (QR
//! `]Q2`/`]Q4`/`]Q6`, Data Matrix `]d4`-`]d6`, Aztec `]z3`-`]z5`, PDF417
//! `]L1`, `MaxiCode` `]U2`/`]U3`), which only a reader that transmits ECI
//! escapes reports. `content.raw` keeps the decoding engine's form where it
//! differs from that transmission (spec/01: `DataBar`, `DataBar` Expanded,
//! UPC-A, UPC-E, Codabar). The designators themselves are `content.eci`.
//! zxing-cpp reports the same identifiers outside its ECI text mode.
//!
//! The QR family's identifier is a function of the published FNC1 position
//! (ISO/IEC 18004 Annex F): it is computed once the reads are reconciled.
//! Every other symbology's comes from its read, where the scanner knows
//! what the symbol carries: the FNC1 position it located (Data Matrix,
//! Code 128, Aztec Code), the check digit (ITF), the mode (`MaxiCode`), and
//! what the reader is set to transmit (no check character validation, no
//! full ASCII decoding).

use super::content::Fnc1;
use crate::report::Symbology;

/// One symbology identifier: its code and modifier characters (ASCII).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SymbologyIdentifier {
    code: u8,
    modifier: u8,
}

/// A QR Code Model 1 symbol (ISO/IEC 18004 Annex F): it has no FNC1 or
/// ECI mode, whatever its data.
pub(crate) const QR_MODEL_1: SymbologyIdentifier = SymbologyIdentifier::new(b'Q', b'0');

impl SymbologyIdentifier {
    const fn new(code: u8, modifier: u8) -> Self {
        Self { code, modifier }
    }

    /// The three characters as the wire writes them, `]Q3`.
    pub(crate) fn wire(self) -> String {
        format!("]{}{}", char::from(self.code), char::from(self.modifier))
    }
}

/// What the reads folded into one content stated of its identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum Stated {
    /// No read stated one.
    #[default]
    Nothing,
    /// Every read that stated one stated this one.
    One(SymbologyIdentifier),
    /// Reads stated different identifiers: none is published.
    Conflicting,
}

impl Stated {
    /// A read's identifier, when it has one.
    #[cfg(any(feature = "engine-rxing", test))]
    pub(crate) fn of(identifier: Option<SymbologyIdentifier>) -> Self {
        identifier.map_or(Self::Nothing, Self::One)
    }

    /// The account of two reads of one content.
    #[must_use]
    pub(crate) fn join(self, other: Self) -> Self {
        match (self, other) {
            (Self::Nothing, stated) | (stated, Self::Nothing) => stated,
            (Self::One(a), Self::One(b)) if a == b => Self::One(a),
            _ => Self::Conflicting,
        }
    }
}

/// The identifier a detection publishes. QR family: Model 1 when a read
/// stated it, otherwise the modifier of its FNC1 position — `None` when the
/// position is unknown. Every other symbology: the one identifier its reads
/// stated, none when they disagree.
pub(crate) fn published(
    symbology: Symbology,
    fnc1: Fnc1,
    stated: Stated,
) -> Option<SymbologyIdentifier> {
    if symbology.is_qr_family() {
        if symbology == Symbology::QrCode && stated == Stated::One(QR_MODEL_1) {
            return Some(QR_MODEL_1);
        }
        return by_fnc1(b'Q', fnc1, *b"135");
    }
    match stated {
        Stated::One(identifier) => Some(identifier),
        Stated::Nothing | Stated::Conflicting => None,
    }
}

/// The identifier of a read outside the QR family, from what the scanner
/// knows of it: its FNC1 position (Data Matrix, Code 128, Aztec Code; `None`
/// when unknown), its bytes (ITF) and, for `MaxiCode`, the mode rxing states
/// as its error-correction level. `None`: the QR family, whose identifier
/// is decided after reconciliation ([`published`]), or nothing known.
#[cfg(any(feature = "engine-rxing", test))]
pub(crate) fn of_read(
    symbology: Symbology,
    fnc1: Fnc1,
    raw: &[u8],
    maxicode_mode: Option<&str>,
) -> Option<SymbologyIdentifier> {
    let fixed = |code, modifier| Some(SymbologyIdentifier::new(code, modifier));
    match symbology {
        Symbology::QrCode | Symbology::MicroQrCode | Symbology::RectangularMicroQrCode => None,
        // ISO/IEC 16022: ECC 200, FNC1 in first (or fifth) and in second (or
        // sixth) position
        Symbology::DataMatrix => by_fnc1(b'd', fnc1, *b"123"),
        // ISO/IEC 15417: `]C1` GS1-128, `]C2` an application indicator first
        Symbology::Code128 => by_fnc1(b'C', fnc1, *b"012"),
        // ISO/IEC 24778: FLG(0) before the data, or after an initial letter
        // or digit pair
        Symbology::Aztec => by_fnc1(b'z', fnc1, *b"012"),
        // EAN-13, UPC-A and UPC-E `]E0`, EAN-8 `]E4` (ISO/IEC 15420): the
        // published bytes carry no add-on, whose combined packet is `]E3`
        Symbology::Ean13 | Symbology::UpcA | Symbology::UpcE => fixed(b'E', b'0'),
        Symbology::Ean8 => fixed(b'E', b'4'),
        // ISO/IEC 16390: the reader validates the check digit of an ITF-14
        // (the GS1 payload routing does) and transmits it, `]I1`; any other
        // ITF symbol is transmitted unchecked, `]I0`
        Symbology::Itf => fixed(b'I', if itf_14(raw) { b'1' } else { b'0' }),
        // the reader neither validates a check character nor decodes full
        // ASCII (ISO/IEC 16388 `]A0`)
        Symbology::Code39 => fixed(b'A', b'0'),
        Symbology::Code93 => fixed(b'G', b'0'),
        // start and stop characters are not in `raw` (spec/01 § raw)
        Symbology::Codabar => fixed(b'F', b'0'),
        // read in full ASCII mode
        Symbology::Telepen => fixed(b'B', b'0'),
        // ISO/IEC 15438 basic channel: no escape sequence, no doubled
        // backslash in `raw`
        Symbology::Pdf417 => fixed(b'L', b'2'),
        // ISO/IEC 16023 defines `]U1` for modes 2 and 3 (a structured
        // carrier message) and `]U0` for modes 4 and 5; mode 6 (reader
        // programming) has no identifier there
        Symbology::MaxiCode => match maxicode_mode? {
            "2" | "3" => fixed(b'U', b'1'),
            "4" | "5" => fixed(b'U', b'0'),
            _ => None,
        },
        // ISO/IEC 24724: every GS1 DataBar symbol, Limited included
        Symbology::DataBar | Symbology::DataBarExpanded | Symbology::DataBarLimited => {
            fixed(b'e', b'0')
        }
    }
}

/// The identifier of `code` whose modifier is `modifiers[0]` without FNC1,
/// `[1]` with FNC1 in first position, `[2]` in second; `None` when the
/// position is unknown.
fn by_fnc1(code: u8, fnc1: Fnc1, modifiers: [u8; 3]) -> Option<SymbologyIdentifier> {
    let [none, first, second] = modifiers;
    let modifier = match fnc1 {
        Fnc1::None => none,
        Fnc1::First => first,
        Fnc1::Second => second,
        Fnc1::Unobserved => return None,
    };
    Some(SymbologyIdentifier::new(code, modifier))
}

/// Exactly fourteen ASCII digits whose last is their GS1 check digit.
#[cfg(any(feature = "engine-rxing", test))]
fn itf_14(raw: &[u8]) -> bool {
    raw.len() == 14
        && std::str::from_utf8(raw).is_ok_and(|digits| {
            digits.bytes().all(|b| b.is_ascii_digit()) && crate::gs1::check_digit_ok(digits)
        })
}

#[cfg(test)]
mod tests {
    use super::{QR_MODEL_1, Stated, SymbologyIdentifier, of_read, published};
    use crate::engine::content::Fnc1;
    use crate::report::Symbology;

    fn wire(identifier: Option<SymbologyIdentifier>) -> Option<String> {
        identifier.map(SymbologyIdentifier::wire)
    }

    #[test]
    fn the_qr_family_states_its_fnc1_position_and_never_an_eci() {
        // ISO/IEC 18004 Annex F, modifiers 1, 3 and 5: the ECI values 2, 4
        // and 6 describe a transmission with ECI escapes, which raw is not
        for symbology in [
            Symbology::QrCode,
            Symbology::MicroQrCode,
            Symbology::RectangularMicroQrCode,
        ] {
            for (fnc1, expected) in [
                (Fnc1::None, Some("]Q1")),
                (Fnc1::First, Some("]Q3")),
                (Fnc1::Second, Some("]Q5")),
                (Fnc1::Unobserved, None),
            ] {
                assert_eq!(
                    wire(published(symbology, fnc1, Stated::Nothing)).as_deref(),
                    expected,
                    "{symbology:?} {fnc1:?}"
                );
            }
        }
        // a stated Model 1 symbol is Model 1; nothing else a read states
        // changes the QR family's identifier
        let model_1 = Stated::One(QR_MODEL_1);
        assert_eq!(
            wire(published(Symbology::QrCode, Fnc1::None, model_1)).as_deref(),
            Some("]Q0")
        );
        assert_eq!(
            wire(published(Symbology::MicroQrCode, Fnc1::None, model_1)).as_deref(),
            Some("]Q1")
        );
        let other = Stated::One(SymbologyIdentifier::new(b'Q', b'3'));
        assert_eq!(
            wire(published(Symbology::QrCode, Fnc1::None, other)).as_deref(),
            Some("]Q1")
        );
        assert_eq!(
            wire(published(
                Symbology::QrCode,
                Fnc1::First,
                Stated::Conflicting
            ))
            .as_deref(),
            Some("]Q3")
        );
    }

    #[test]
    fn other_symbologies_publish_the_one_identifier_their_reads_stated() {
        let e0 = SymbologyIdentifier::new(b'E', b'0');
        let e4 = SymbologyIdentifier::new(b'E', b'4');
        assert_eq!(Stated::of(None), Stated::Nothing);
        assert_eq!(Stated::of(Some(e0)), Stated::One(e0));
        for (a, b, joined) in [
            (Stated::Nothing, Stated::Nothing, Stated::Nothing),
            (Stated::Nothing, Stated::One(e0), Stated::One(e0)),
            (Stated::One(e0), Stated::Nothing, Stated::One(e0)),
            (Stated::One(e0), Stated::One(e0), Stated::One(e0)),
            (Stated::One(e0), Stated::One(e4), Stated::Conflicting),
            (Stated::Conflicting, Stated::One(e0), Stated::Conflicting),
            (Stated::One(e0), Stated::Conflicting, Stated::Conflicting),
            (Stated::Nothing, Stated::Conflicting, Stated::Conflicting),
        ] {
            assert_eq!(a.join(b), joined, "{a:?} + {b:?}");
        }
        for (stated, expected) in [
            (Stated::One(e4), Some("]E4")),
            (Stated::Nothing, None),
            (Stated::Conflicting, None),
        ] {
            // the FNC1 position decides nothing here: it was read with it
            assert_eq!(
                wire(published(Symbology::Ean8, Fnc1::First, stated)).as_deref(),
                expected
            );
        }
    }

    #[test]
    #[allow(clippy::too_many_lines)] // one row per symbology and position
    fn each_symbology_outside_the_qr_family_has_its_identifier() {
        let read = |symbology, fnc1, raw: &[u8], mode| wire(of_read(symbology, fnc1, raw, mode));
        for (symbology, fnc1, raw, mode, expected) in [
            (
                Symbology::DataMatrix,
                Fnc1::None,
                &b"ab"[..],
                None,
                Some("]d1"),
            ),
            (Symbology::DataMatrix, Fnc1::First, b"01", None, Some("]d2")),
            (
                Symbology::DataMatrix,
                Fnc1::Second,
                b"A1",
                None,
                Some("]d3"),
            ),
            (Symbology::DataMatrix, Fnc1::Unobserved, b"ab", None, None),
            (Symbology::Code128, Fnc1::None, b"AB", None, Some("]C0")),
            (Symbology::Code128, Fnc1::First, b"01", None, Some("]C1")),
            (Symbology::Code128, Fnc1::Second, b"A1", None, Some("]C2")),
            (Symbology::Code128, Fnc1::Unobserved, b"AB", None, None),
            (Symbology::Aztec, Fnc1::None, b"AB", None, Some("]z0")),
            (Symbology::Aztec, Fnc1::First, b"01", None, Some("]z1")),
            (Symbology::Aztec, Fnc1::Second, b"A1", None, Some("]z2")),
            (Symbology::Aztec, Fnc1::Unobserved, b"AB", None, None),
            (
                Symbology::Ean13,
                Fnc1::Unobserved,
                b"9506000134352",
                None,
                Some("]E0"),
            ),
            (
                Symbology::UpcA,
                Fnc1::Unobserved,
                b"012345678905",
                None,
                Some("]E0"),
            ),
            (
                Symbology::UpcE,
                Fnc1::Unobserved,
                b"01234565",
                None,
                Some("]E0"),
            ),
            (
                Symbology::Ean8,
                Fnc1::Unobserved,
                b"95060002",
                None,
                Some("]E4"),
            ),
            (
                Symbology::Itf,
                Fnc1::Unobserved,
                b"09506000134352",
                None,
                Some("]I1"),
            ),
            (
                Symbology::Itf,
                Fnc1::Unobserved,
                b"09506000134351",
                None,
                Some("]I0"),
            ),
            (
                Symbology::Itf,
                Fnc1::Unobserved,
                b"0950600013435",
                None,
                Some("]I0"),
            ),
            (
                Symbology::Itf,
                Fnc1::Unobserved,
                b"095060001343520",
                None,
                Some("]I0"),
            ),
            (
                Symbology::Itf,
                Fnc1::Unobserved,
                b"1234567890",
                None,
                Some("]I0"),
            ),
            (
                Symbology::Code39,
                Fnc1::Unobserved,
                b"HELLO",
                None,
                Some("]A0"),
            ),
            (
                Symbology::Code93,
                Fnc1::Unobserved,
                b"HELLO",
                None,
                Some("]G0"),
            ),
            (
                Symbology::Codabar,
                Fnc1::Unobserved,
                b"40156",
                None,
                Some("]F0"),
            ),
            (
                Symbology::Telepen,
                Fnc1::Unobserved,
                b"TELEPEN",
                None,
                Some("]B0"),
            ),
            (
                Symbology::Pdf417,
                Fnc1::Unobserved,
                b"pdf",
                None,
                Some("]L2"),
            ),
            (
                Symbology::MaxiCode,
                Fnc1::Unobserved,
                b"m",
                Some("2"),
                Some("]U1"),
            ),
            (
                Symbology::MaxiCode,
                Fnc1::Unobserved,
                b"m",
                Some("3"),
                Some("]U1"),
            ),
            (
                Symbology::MaxiCode,
                Fnc1::Unobserved,
                b"m",
                Some("4"),
                Some("]U0"),
            ),
            (
                Symbology::MaxiCode,
                Fnc1::Unobserved,
                b"m",
                Some("5"),
                Some("]U0"),
            ),
            (Symbology::MaxiCode, Fnc1::Unobserved, b"m", Some("6"), None),
            (Symbology::MaxiCode, Fnc1::Unobserved, b"m", Some("7"), None),
            (Symbology::MaxiCode, Fnc1::Unobserved, b"m", None, None),
            (
                Symbology::DataBar,
                Fnc1::Unobserved,
                b"09506000134352",
                None,
                Some("]e0"),
            ),
            (
                Symbology::DataBarExpanded,
                Fnc1::Unobserved,
                b"(01)1",
                None,
                Some("]e0"),
            ),
            (
                Symbology::DataBarLimited,
                Fnc1::Unobserved,
                b"09506000134352",
                None,
                Some("]e0"),
            ),
            (Symbology::QrCode, Fnc1::First, b"01", None, None),
            (Symbology::MicroQrCode, Fnc1::None, b"1", None, None),
            (
                Symbology::RectangularMicroQrCode,
                Fnc1::None,
                b"1",
                None,
                None,
            ),
        ] {
            assert_eq!(
                read(symbology, fnc1, raw, mode).as_deref(),
                expected,
                "{symbology:?} {fnc1:?} {raw:?} {mode:?}"
            );
        }
        // an ITF-14 is ASCII digits: anything else is transmitted unchecked
        assert_eq!(
            read(Symbology::Itf, Fnc1::Unobserved, b"0950600013435\xff", None).as_deref(),
            Some("]I0")
        );
    }
}
