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
    // RFC 4648 padding: one or two `=` completing a group of four characters. The reference
    // linter tests `data_len % 3` here; see the deviation note on `Linter::Cset64`.
    if pads > 2 || (pads > 0 && !data.len().is_multiple_of(4)) {
        return fail(LintCode::InvalidCset64Padding, len, pads);
    }
    match data.iter().take(len).position(|&byte| !is_cset64(byte)) {
        Some(position) => fail(LintCode::InvalidCset64Character, position, 1),
        None => Ok(()),
    }
}
