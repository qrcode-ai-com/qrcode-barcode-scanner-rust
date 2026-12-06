//! The GS1 Barcode Syntax Tests ("linters") named by the Syntax Dictionary.
//!
//! Each linter is a pure function over the bytes of one AI component. It allocates nothing and
//! reports the first problem it finds as a [`LintError`]: a [`LintCode`] plus the byte range of
//! the offending data. The behaviour (codes, positions and the order of the checks) follows the
//! reference linters of the GS1 Barcode Syntax Dictionary, release 2026-01-27, except
//! [`Linter::Cset64`], which follows a later commit of the reference (see there); the reference
//! unit-test vectors check it (`fixtures/gs1/lint-vectors.tsv`).

mod checksum;
mod code;
mod coupon;
mod cset;
mod datetime;
mod lookup;
mod simple;
mod tables;

pub(crate) use code::LintCode;

use core::fmt;
#[cfg(test)]
use core::ops::Range;

/// A linter's verdict on bad data: what is wrong and where.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LintError {
    code: LintCode,
    position: usize,
    length: usize,
}

impl LintError {
    pub(crate) const fn new(code: LintCode, position: usize, length: usize) -> Self {
        Self {
            code,
            position,
            length,
        }
    }

    /// Why the data was rejected.
    pub(crate) const fn code(&self) -> LintCode {
        self.code
    }

    /// Byte offset of the offending data within the linted component.
    #[cfg(test)]
    pub(crate) const fn position(&self) -> usize {
        self.position
    }

    /// Length in bytes of the offending data (zero when the data is missing).
    #[cfg(test)]
    pub(crate) const fn length(&self) -> usize {
        self.length
    }

    /// `position..position + length`.
    #[cfg(test)]
    pub(crate) const fn range(&self) -> Range<usize> {
        self.position..self.position.saturating_add(self.length)
    }

    pub(crate) const fn shifted(self, by: usize) -> Self {
        Self {
            code: self.code,
            position: self.position.saturating_add(by),
            length: self.length,
        }
    }
}

/// Result of one linter run.
pub(crate) type LintResult = Result<(), LintError>;

/// Shorthand for an error return.
#[inline]
pub(crate) const fn fail(code: LintCode, position: usize, length: usize) -> LintResult {
    Err(LintError::new(code, position, length))
}

macro_rules! linters {
    ($( $(#[$doc:meta])* $variant:ident => $name:literal, $imp:path; )*) => {
        /// A linter named by the GS1 Barcode Syntax Dictionary.
        ///
        /// The variants are the 39 linters of the reference (`gs1syntaxdictionary.h`), in
        /// alphabetical order of their dictionary names. The dictionary release 2026-01-27
        /// names 38 of them: no AI uses `yyyymmd0` yet.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub(crate) enum Linter {
            $( $(#[$doc])* $variant, )*
        }

        impl Linter {
            /// Every linter, sorted by [`Linter::name`].
            #[cfg(test)]
            pub(crate) const ALL: [Linter; 39] = [ $( Linter::$variant, )* ];

            /// The linter's name in the Syntax Dictionary (for example `"csum"`).
            pub(crate) const fn name(self) -> &'static str {
                match self { $( Linter::$variant => $name, )* }
            }

            /// Runs the linter over raw bytes; positions are byte offsets.
            ///
            /// # Errors
            ///
            /// Returns the first problem found, as the reference linter would report it.
            pub(crate) fn check_bytes(self, data: &[u8]) -> Result<(), LintError> {
                match self { $( Linter::$variant => $imp(data), )* }
            }
        }
    };
}

linters! {
    /// North American coupon code carried in AI (8110).
    Couponcode => "couponcode", coupon::couponcode;
    /// Positive offer file coupon code carried in AI (8112).
    Couponposoffer => "couponposoffer", coupon::couponposoffer;
    /// Every character is in CSET 39.
    Cset39 => "cset39", cset::cset39;
    /// Every character is in CSET 64, and the data is a canonical base64url encoding.
    ///
    /// RFC 4648, which the General Specifications cite for CSET 64, with optional padding: at
    /// most two `=`, completing the final group of four characters; no final group of one
    /// character, which no encoding produces; and, in a final group of two or three
    /// characters, zero bits beyond the final octet in the last character (§3.5).
    ///
    /// These rules are those of the reference linter after release 2026-01-27, as at commit
    /// 022da73889ef5347928b376d383d8d77171a8f69 of gs1/gs1-syntax-dictionary: the padding
    /// rule of 8106e0d97d0a825946708422db72192536f84c5d (the release tests for a multiple of
    /// three, accepting `12=` and rejecting `12==`), and the `LintCode::InvalidCset64Length`
    /// and `LintCode::InvalidCset64Encoding` checks of b612510bf1e18afd70dfabcc7540a399645d8b27
    /// and e9b7c7cbd2686357f47c7caa935ac21ca1d098c6.
    Cset64 => "cset64", cset::cset64;
    /// Every character is in CSET 82.
    Cset82 => "cset82", cset::cset82;
    /// Every character is a digit.
    Csetnumeric => "csetnumeric", cset::csetnumeric;
    /// The last digit is a correct GS1 mod-10 check digit.
    Csum => "csum", checksum::csum;
    /// The last two characters are a correct GS1 check character pair.
    Csumalpha => "csumalpha", checksum::csumalpha;
    /// The data starts with the digits of a minimum-length GS1 Company Prefix.
    Gcppos1 => "gcppos1", checksum::gcppos1;
    /// As `gcppos1`, from the second character (after an indicator or extension digit).
    Gcppos2 => "gcppos2", checksum::gcppos2;
    /// The data contains at least one non-digit character.
    Hasnondigit => "hasnondigit", simple::hasnondigit;
    /// An hour, `00` to `23`.
    Hh => "hh", datetime::hh;
    /// An hour and minute, `HHMI`.
    Hhmi => "hhmi", datetime::hhmi;
    /// Only hyphens.
    Hyphen => "hyphen", simple::hyphen;
    /// An International Bank Account Number with a correct check.
    Iban => "iban", lookup::iban;
    /// An importer index: one character of `-`, `0-9`, `A-Z`, `_`, `a-z`.
    Importeridx => "importeridx", simple::importeridx;
    /// An ISO 3166-1 numeric country code.
    Iso3166 => "iso3166", lookup::iso3166;
    /// An ISO 3166-1 numeric country code or `999`.
    Iso3166999 => "iso3166999", lookup::iso3166999;
    /// An ISO 3166-1 alpha-2 country code.
    Iso3166alpha2 => "iso3166alpha2", lookup::iso3166alpha2;
    /// An ISO 4217 numeric currency code.
    Iso4217 => "iso4217", lookup::iso4217;
    /// An ISO/IEC 5218 biological sex code: `0`, `1`, `2` or `9`.
    Iso5218 => "iso5218", simple::iso5218;
    /// A latitude, ten digits up to `1800000000`.
    Latitude => "latitude", simple::latitude;
    /// A longitude, ten digits up to `3600000000`.
    Longitude => "longitude", simple::longitude;
    /// An AIDC media type.
    Mediatype => "mediatype", lookup::mediatype;
    /// A minute, `00` to `59`.
    Mi => "mi", datetime::mi;
    /// Digits that are not all zero.
    Nonzero => "nonzero", simple::nonzero;
    /// Digits without a leading zero.
    Nozeroprefix => "nozeroprefix", simple::nozeroprefix;
    /// A `PackageTypeCode`.
    Packagetype => "packagetype", lookup::packagetype;
    /// Every `%` starts a valid `%hh` percent-encoded sequence.
    Pcenc => "pcenc", simple::pcenc;
    /// A piece number and total of equal length, neither zero, piece not above total.
    Pieceoftotal => "pieceoftotal", simple::pieceoftotal;
    /// A position in a sequence, `<pos>/<end>`.
    Posinseqslash => "posinseqslash", simple::posinseqslash;
    /// A second, `00` to `59`.
    Ss => "ss", datetime::ss;
    /// A winding direction: `0`, `1` or `9`.
    Winding => "winding", simple::winding;
    /// `0` or `1`.
    Yesno => "yesno", simple::yesno;
    /// A `YYMMDD` date whose day may be `00`.
    Yymmd0 => "yymmd0", datetime::yymmd0;
    /// A `YYMMDD` date.
    Yymmdd => "yymmdd", datetime::yymmdd;
    /// A `YYYYMMDD` date whose day may be `00`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "no AI of the dictionary release uses it; its reference vectors test it"
        )
    )]
    Yyyymmd0 => "yyyymmd0", datetime::yyyymmd0;
    /// A `YYYYMMDD` date.
    Yyyymmdd => "yyyymmdd", datetime::yyyymmdd;
    /// Only zeros (at least one).
    Zero => "zero", simple::zero;
}

impl Linter {
    /// Looks a linter up by its dictionary name.
    #[cfg(test)]
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .binary_search_by(|linter| linter.name().cmp(name))
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
    }

    /// Runs the linter over a string.
    ///
    /// # Errors
    ///
    /// Returns the first problem found. Its range is widened to whole UTF-8 characters, so it
    /// can always be used to slice `data`.
    #[cfg(test)]
    pub(crate) fn check(self, data: &str) -> Result<(), LintError> {
        self.check_bytes(data.as_bytes())
            .map_err(|error| widen_to_chars(data, error))
    }
}

impl fmt::Display for Linter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Moves the start of an error back, and its end forward, to UTF-8 character boundaries.
#[cfg(test)]
fn widen_to_chars(data: &str, error: LintError) -> LintError {
    let mut start = error.position.min(data.len());
    while !data.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = error.position.saturating_add(error.length).min(data.len());
    while !data.is_char_boundary(end) {
        end += 1;
    }
    LintError::new(error.code, start, end - start)
}

/// The numeric value of an ASCII digit.
#[inline]
pub(crate) const fn digit(byte: u8) -> Option<u8> {
    if byte.is_ascii_digit() {
        Some(byte - b'0')
    } else {
        None
    }
}

/// The value of two ASCII digits, or `None` when either is not a digit.
#[inline]
pub(crate) const fn two_digits(high: u8, low: u8) -> Option<u8> {
    match (digit(high), digit(low)) {
        (Some(h), Some(l)) => Some(h * 10 + l),
        _ => None,
    }
}

/// Position of the first non-digit byte.
#[inline]
pub(crate) fn first_non_digit(data: &[u8]) -> Option<usize> {
    data.iter().position(|byte| !byte.is_ascii_digit())
}

/// Reads bit `index` of a most-significant-bit-first bit field of `u64` words.
#[inline]
pub(crate) fn bit_u64(field: &[u64], index: usize) -> bool {
    field
        .get(index / 64)
        .is_some_and(|word| (word >> (63 - index % 64)) & 1 == 1)
}

/// Reads bit `index` of a most-significant-bit-first bit field of bytes.
#[inline]
pub(crate) fn bit_u8(field: &[u8], index: usize) -> bool {
    field
        .get(index / 8)
        .is_some_and(|byte| (byte >> (7 - index % 8)) & 1 == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_is_sorted_by_name_and_from_name_round_trips() {
        for pair in Linter::ALL.windows(2) {
            assert!(pair[0].name() < pair[1].name(), "{pair:?}");
        }
        for linter in Linter::ALL {
            assert_eq!(Linter::from_name(linter.name()), Some(linter));
        }
        assert_eq!(Linter::from_name("key"), None);
        assert_eq!(Linter::from_name(""), None);
    }

    #[test]
    fn string_errors_are_widened_to_characters() {
        let error = Linter::Cset82.check("ab\u{e9}cd").unwrap_err();
        assert_eq!(error.code(), LintCode::InvalidCset82Character);
        assert_eq!(error.range(), 2..4);
        let bytes = Linter::Cset82
            .check_bytes("ab\u{e9}cd".as_bytes())
            .unwrap_err();
        assert_eq!(bytes.range(), 2..3);
        let data = "\u{1F600}x";
        let error = Linter::Csetnumeric.check(data).unwrap_err();
        assert_eq!(&data[error.range()], "\u{1F600}");
    }

    #[test]
    fn codes_have_distinct_identifiers() {
        let mut seen = std::collections::HashSet::new();
        for code in LintCode::ALL {
            assert!(seen.insert(code.as_str()), "{}", code.as_str());
            assert!(code.reference_name().starts_with("GS1_LINTER_"));
            assert!(code.message().ends_with('.'));
            assert!(
                code.as_str()
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            );
        }
    }
}
