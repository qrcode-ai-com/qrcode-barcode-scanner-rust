//! Character set linters: CSET numeric, CSET 82, CSET 39 and CSET 64.

use super::{LintCode, LintResult, fail, first_non_digit};

/// CSET 82: `!"%&'()*+,-./0-9:;<=>?A-Z_a-z`.
#[inline]
pub(crate) const fn is_cset82(byte: u8) -> bool {
    matches!(byte, b'!' | b'"' | b'%'..=b'?' | b'A'..=b'Z' | b'_' | b'a'..=b'z')
}

/// CSET 39: `#-/0-9A-Z`.
#[inline]
pub(crate) const fn is_cset39(byte: u8) -> bool {
    matches!(byte, b'#' | b'-' | b'/' | b'0'..=b'9' | b'A'..=b'Z')
}

/// CSET 64 data characters (the file-safe, URI-safe base64 alphabet, without padding).
#[inline]
pub(crate) const fn is_cset64(byte: u8) -> bool {
    matches!(byte, b'-' | b'0'..=b'9' | b'A'..=b'Z' | b'_' | b'a'..=b'z')
}

/// CSET 64 data characters in the order of the six-bit values they encode (RFC 4648 §5).
const CSET64_BY_VALUE: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub(crate) fn csetnumeric(data: &[u8]) -> LintResult {
    match first_non_digit(data) {
        Some(position) => fail(LintCode::NonDigitCharacter, position, 1),
        None => Ok(()),
    }
}

pub(crate) fn cset82(data: &[u8]) -> LintResult {
    match data.iter().position(|&byte| !is_cset82(byte)) {
        Some(position) => fail(LintCode::InvalidCset82Character, position, 1),
        None => Ok(()),
    }
}

pub(crate) fn cset39(data: &[u8]) -> LintResult {
    match data.iter().position(|&byte| !is_cset39(byte)) {
        Some(position) => fail(LintCode::InvalidCset39Character, position, 1),
        None => Ok(()),
    }
}

pub(crate) fn cset64(data: &[u8]) -> LintResult {
    let pads = data.iter().rev().take_while(|&&byte| byte == b'=').count();
    let len = data.len() - pads;
    // RFC 4648 padding: one or two `=` completing the final group of four characters.
    if pads > 2 || (pads > 0 && !data.len().is_multiple_of(4)) {
        return fail(LintCode::InvalidCset64Padding, len, pads);
    }
    if let Some(position) = data.iter().take(len).position(|&byte| !is_cset64(byte)) {
        return fail(LintCode::InvalidCset64Character, position, 1);
    }
    // A final group of one character carries six bits, too few for an octet, so no encoding
    // produces it. Padded data cannot have one, having passed the padding check.
    if len % 4 == 1 {
        return fail(LintCode::InvalidCset64Length, len - 1, 1);
    }
    // The last character of a final group of two characters carries four bits beyond the
    // final octet, that of a group of three carries two: a canonical encoding (RFC 4648
    // §3.5) sets them to zero, so each octet string has exactly one encoding.
    let unused_bits = match len % 4 {
        2 => 0x0f,
        3 => 0x03,
        _ => return Ok(()),
    };
    let value = data
        .get(len - 1)
        .and_then(|&last| CSET64_BY_VALUE.iter().position(|&byte| byte == last))
        .unwrap_or_default();
    if (value & unused_bits) != 0 {
        return fail(LintCode::InvalidCset64Encoding, len - 1, 1);
    }
    Ok(())
}
