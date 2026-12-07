//! Check digit, check character pair and GS1 Company Prefix position linters.

use super::{LintCode, LintResult, digit, fail};

/// Minimum length of a GS1 Company Prefix.
const GCP_MIN_LENGTH: usize = 4;

/// The first 97 primes: weights of the check character pair, which therefore covers data of
/// up to 99 characters (the longest AI value).
const PRIMES: [u32; 97] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97,
    101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181, 191, 193,
    197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281, 283, 293, 307,
    311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397, 401, 409, 419, 421,
    431, 433, 439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503, 509,
];

/// CSET 32, ordered by value: the alphabet of the check character pair.
const CSET32: &[u8; 32] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// Value of a CSET 82 character: its position in the CSET 82 table.
#[inline]
const fn cset82_value(byte: u8) -> Option<u32> {
    match byte {
        b'!' => Some(0),
        b'"' => Some(1),
        b'%'..=b'?' => Some(2 + (byte - b'%') as u32),
        b'A'..=b'Z' => Some(29 + (byte - b'A') as u32),
        b'_' => Some(55),
        b'a'..=b'z' => Some(56 + (byte - b'a') as u32),
        _ => None,
    }
}

pub(crate) fn csum(data: &[u8]) -> LintResult {
    let Some((&check, body)) = data.split_last() else {
        return fail(LintCode::TooShortForCheckDigit, 0, 0);
    };
    // Weights alternate 3, 1, 3 … from the digit next to the check digit leftwards.
    let mut weight: u32 = if data.len().is_multiple_of(2) { 3 } else { 1 };
    let mut sum: u32 = 0;
    for (position, &byte) in body.iter().enumerate() {
        let Some(value) = digit(byte) else {
            return fail(LintCode::NonDigitCharacter, position, 1);
        };
        sum = (sum + weight * u32::from(value)) % 10;
        weight = 4 - weight;
    }
    let last = body.len();
    let Some(check) = digit(check) else {
        return fail(LintCode::NonDigitCharacter, last, 1);
    };
    if (10 - sum) % 10 != u32::from(check) {
        return fail(LintCode::IncorrectCheckDigit, last, 1);
    }
    Ok(())
}

pub(crate) fn csumalpha(data: &[u8]) -> LintResult {
    let len = data.len();
    if len > PRIMES.len() + 2 {
        return fail(LintCode::TooLongForCheckPairImplementation, 0, len);
    }
    let Some((body, pair)) = len.checked_sub(2).and_then(|at| data.split_at_checked(at)) else {
        return fail(LintCode::TooShortForCheckPair, 0, len);
    };
    let mut sum: u32 = 0;
    // The rightmost data character takes the first prime.
    for (position, (&byte, &prime)) in body
        .iter()
        .zip(PRIMES.iter().take(body.len()).rev())
        .enumerate()
    {
        let Some(value) = cset82_value(byte) else {
            return fail(LintCode::InvalidCset82Character, position, 1);
        };
        sum += value * prime;
    }
    sum %= 1021;
    let expected = [
        CSET32.get((sum >> 5) as usize).copied(),
        CSET32.get((sum & 31) as usize).copied(),
    ];
    if expected != [pair.first().copied(), pair.get(1).copied()] {
        return fail(LintCode::IncorrectCheckPair, body.len(), 2);
    }
    Ok(())
}

pub(crate) fn gcppos1(data: &[u8]) -> LintResult {
    if data.len() < GCP_MIN_LENGTH {
        return fail(LintCode::TooShortForGcp, 0, data.len());
    }
    match data
        .iter()
        .take(GCP_MIN_LENGTH)
        .position(|byte| !byte.is_ascii_digit())
    {
        Some(position) => fail(LintCode::InvalidGcpPrefix, position, 1),
        None => Ok(()),
    }
}

pub(crate) fn gcppos2(data: &[u8]) -> LintResult {
    match data.split_first() {
        Some((_, rest)) if !rest.is_empty() => gcppos1(rest).map_err(|error| error.shifted(1)),
        _ => fail(LintCode::TooShortForGcp, 0, data.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csum_checks_the_last_digit() {
        assert!(csum(b"12345678901231").is_ok());
        assert!(csum(b"95012345678903").is_ok());
        assert_eq!(
            csum(b"12345678901232").unwrap_err(),
            super::super::LintError::new(LintCode::IncorrectCheckDigit, 13, 1)
        );
        assert_eq!(
            csum(b"12a").unwrap_err(),
            super::super::LintError::new(LintCode::NonDigitCharacter, 2, 1)
        );
    }

    #[test]
    fn two_character_pair_is_22() {
        assert!(csumalpha(b"22").is_ok());
        assert_eq!(
            csumalpha(b"23").unwrap_err(),
            super::super::LintError::new(LintCode::IncorrectCheckPair, 0, 2)
        );
    }
}
