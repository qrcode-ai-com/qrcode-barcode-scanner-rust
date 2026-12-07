//! Code-list linters: ISO 3166, ISO 4217, IBAN, AIDC media types and package types.

use super::tables::{ISO3166, ISO3166_ALPHA2, ISO4217, MEDIA_TYPES, PACKAGE_TYPES};
use super::{LintCode, LintResult, bit_u8, bit_u64, digit, fail};

/// IBAN length bounds of the reference linter: longer than 10, at most 34 characters.
const IBAN_MIN_LENGTH: usize = 10;
const IBAN_MAX_LENGTH: usize = 34;

/// The value of exactly three ASCII digits.
fn three_digits(data: &[u8]) -> Option<usize> {
    match data {
        [a, b, c] => Some(
            usize::from(digit(*a)?) * 100 + usize::from(digit(*b)?) * 10 + usize::from(digit(*c)?),
        ),
        _ => None,
    }
}

/// Whether `data` is an assigned ISO 3166-1 numeric country code.
pub(crate) fn is_iso3166(data: &[u8]) -> bool {
    three_digits(data).is_some_and(|value| bit_u64(&ISO3166, value))
}

/// Whether `data` is an assigned ISO 3166-1 alpha-2 country code.
pub(crate) fn is_iso3166_alpha2(data: &[u8]) -> bool {
    match data {
        [a @ b'A'..=b'Z', b @ b'A'..=b'Z'] => bit_u64(
            &ISO3166_ALPHA2,
            usize::from(a - b'A') * 26 + usize::from(b - b'A'),
        ),
        _ => false,
    }
}

/// Whether `data` is an assigned ISO 4217 numeric currency code.
pub(crate) fn is_iso4217(data: &[u8]) -> bool {
    three_digits(data).is_some_and(|value| bit_u64(&ISO4217, value))
}

pub(crate) fn iso3166(data: &[u8]) -> LintResult {
    if !is_iso3166(data) {
        return fail(LintCode::NotIso3166, 0, data.len());
    }
    Ok(())
}

pub(crate) fn iso3166999(data: &[u8]) -> LintResult {
    if data != b"999" && !is_iso3166(data) {
        return fail(LintCode::NotIso3166Or999, 0, data.len());
    }
    Ok(())
}

pub(crate) fn iso3166alpha2(data: &[u8]) -> LintResult {
    if !is_iso3166_alpha2(data) {
        return fail(LintCode::NotIso3166Alpha2, 0, data.len());
    }
    Ok(())
}

pub(crate) fn iso4217(data: &[u8]) -> LintResult {
    if !is_iso4217(data) {
        return fail(LintCode::NotIso4217, 0, data.len());
    }
    Ok(())
}

pub(crate) fn mediatype(data: &[u8]) -> LintResult {
    let valid = match data {
        [a, b] => {
            super::two_digits(*a, *b).is_some_and(|value| bit_u8(&MEDIA_TYPES, usize::from(value)))
        }
        _ => false,
    };
    if !valid {
        return fail(LintCode::InvalidMediaType, 0, data.len());
    }
    Ok(())
}

pub(crate) fn packagetype(data: &[u8]) -> LintResult {
    if PACKAGE_TYPES
        .binary_search_by(|code| code.as_bytes().cmp(data))
        .is_err()
    {
        return fail(LintCode::InvalidPackageType, 0, data.len());
    }
    Ok(())
}

/// IBAN character value: `0`-`9` are 0 to 9, `A`-`Z` are 10 to 35.
const fn iban_value(byte: u8) -> Option<u32> {
    match byte {
        b'0'..=b'9' => Some((byte - b'0') as u32),
        b'A'..=b'Z' => Some((byte - b'A') as u32 + 10),
        _ => None,
    }
}

pub(crate) fn iban(data: &[u8]) -> LintResult {
    let len = data.len();
    let Some((head, tail)) = data.split_at_checked(4) else {
        return fail(LintCode::IbanTooShort, 0, len);
    };
    if !is_iso3166_alpha2(head.get(..2).unwrap_or_default()) {
        return fail(LintCode::IllegalIbanCountryCode, 0, 2);
    }
    if len > IBAN_MAX_LENGTH {
        return fail(LintCode::IbanTooLong, 0, len);
    }
    if len <= IBAN_MIN_LENGTH {
        return fail(LintCode::IbanTooShort, 0, len);
    }
    // ISO 13616: move the first four characters to the end, read letters as two digits and
    // require the number to be 1 modulo 97.
    let mut remainder: u32 = 0;
    let rotated = tail.iter().zip(4..).chain(head.iter().zip(0..));
    for (&byte, position) in rotated {
        let Some(value) = iban_value(byte) else {
            return fail(LintCode::InvalidIbanCharacter, position, 1);
        };
        remainder = (remainder * if value < 10 { 10 } else { 100 } + value) % 97;
    }
    if remainder != 1 {
        return fail(LintCode::IncorrectIbanChecksum, 2, 2);
    }
    Ok(())
}
