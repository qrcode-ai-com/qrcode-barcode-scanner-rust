//! Small structural linters: flags, codes, coordinates, sequences and percent-encoding.

use super::{LintCode, LintResult, digit, fail, first_non_digit};

pub(crate) fn hasnondigit(data: &[u8]) -> LintResult {
    if data.iter().all(u8::is_ascii_digit) {
        return fail(LintCode::RequiresNonDigitCharacter, 0, data.len());
    }
    Ok(())
}

pub(crate) fn hyphen(data: &[u8]) -> LintResult {
    if data.is_empty() || data.iter().any(|&byte| byte != b'-') {
        return fail(LintCode::NotHyphen, 0, data.len());
    }
    Ok(())
}

pub(crate) fn importeridx(data: &[u8]) -> LintResult {
    let [byte] = data else {
        return fail(LintCode::ImporterIdxMustBeOneCharacter, 0, data.len());
    };
    if !matches!(byte, b'-' | b'0'..=b'9' | b'A'..=b'Z' | b'_' | b'a'..=b'z') {
        return fail(LintCode::InvalidImportIdxCharacter, 0, 1);
    }
    Ok(())
}

/// One character out of `allowed`, with distinct codes for a bad length and a bad value that
/// share the same reference code.
fn one_of(data: &[u8], allowed: &[u8], code: LintCode) -> LintResult {
    let [byte] = data else {
        return fail(code, 0, data.len());
    };
    if !allowed.contains(byte) {
        return fail(code, 0, 1);
    }
    Ok(())
}

pub(crate) fn iso5218(data: &[u8]) -> LintResult {
    one_of(data, b"0129", LintCode::InvalidBiologicalSexCode)
}

pub(crate) fn winding(data: &[u8]) -> LintResult {
    one_of(data, b"019", LintCode::InvalidWindingDirection)
}

pub(crate) fn yesno(data: &[u8]) -> LintResult {
    one_of(data, b"01", LintCode::NotZeroOrOne)
}

fn coordinate(data: &[u8], maximum: u64, bad_length: LintCode, bad_value: LintCode) -> LintResult {
    if data.len() != 10 {
        return fail(bad_length, 0, data.len());
    }
    let mut value: u64 = 0;
    for (position, &byte) in data.iter().enumerate() {
        let Some(d) = digit(byte) else {
            return fail(LintCode::NonDigitCharacter, position, 1);
        };
        value = value * 10 + u64::from(d);
    }
    if value > maximum {
        return fail(bad_value, 0, 10);
    }
    Ok(())
}

pub(crate) fn latitude(data: &[u8]) -> LintResult {
    coordinate(
        data,
        1_800_000_000,
        LintCode::LatitudeInvalidLength,
        LintCode::InvalidLatitude,
    )
}

pub(crate) fn longitude(data: &[u8]) -> LintResult {
    coordinate(
        data,
        3_600_000_000,
        LintCode::LongitudeInvalidLength,
        LintCode::InvalidLongitude,
    )
}

pub(crate) fn nonzero(data: &[u8]) -> LintResult {
    if let Some(position) = first_non_digit(data) {
        return fail(LintCode::NonDigitCharacter, position, 1);
    }
    if data.iter().all(|&byte| byte == b'0') {
        return fail(LintCode::IllegalZeroValue, 0, data.len());
    }
    Ok(())
}

pub(crate) fn nozeroprefix(data: &[u8]) -> LintResult {
    if data.first() == Some(&b'0') {
        return fail(LintCode::IllegalZeroPrefix, 0, 1);
    }
    match first_non_digit(data) {
        Some(position) => fail(LintCode::NonDigitCharacter, position, 1),
        None => Ok(()),
    }
}

pub(crate) fn zero(data: &[u8]) -> LintResult {
    if data.is_empty() || data.iter().any(|&byte| byte != b'0') {
        return fail(LintCode::NotZero, 0, data.len());
    }
    Ok(())
}

pub(crate) fn pcenc(data: &[u8]) -> LintResult {
    let mut position = 0;
    while let Some(&byte) = data.get(position) {
        if byte == b'%' {
            match (data.get(position + 1), data.get(position + 2)) {
                (Some(high), Some(low)) => {
                    if !high.is_ascii_hexdigit() || !low.is_ascii_hexdigit() {
                        return fail(LintCode::InvalidPercentSequence, position, 3);
                    }
                    position += 3;
                    continue;
                }
                _ => {
                    return fail(
                        LintCode::InvalidPercentSequence,
                        position,
                        data.len() - position,
                    );
                }
            }
        }
        position += 1;
    }
    Ok(())
}

pub(crate) fn pieceoftotal(data: &[u8]) -> LintResult {
    if let Some(position) = first_non_digit(data) {
        return fail(LintCode::NonDigitCharacter, position, 1);
    }
    let len = data.len();
    if len == 0 || !len.is_multiple_of(2) {
        return fail(LintCode::InvalidLengthForPieceOfTotal, 0, len);
    }
    let Some((piece, total)) = data.split_at_checked(len / 2) else {
        return fail(LintCode::InvalidLengthForPieceOfTotal, 0, len);
    };
    if piece.iter().all(|&byte| byte == b'0') {
        return fail(LintCode::ZeroPieceNumber, 0, piece.len());
    }
    if total.iter().all(|&byte| byte == b'0') {
        return fail(LintCode::ZeroTotalPieces, piece.len(), total.len());
    }
    // Equal-length digit strings compare like their values.
    if piece > total {
        return fail(LintCode::PieceNumberExceedsTotal, 0, len);
    }
    Ok(())
}

pub(crate) fn posinseqslash(data: &[u8]) -> LintResult {
    let len = data.len();
    let malformed = || fail(LintCode::PositionInSequenceMalformed, 0, len);
    let slash = data.iter().take_while(|byte| byte.is_ascii_digit()).count();
    if slash == 0 || data.get(slash) != Some(&b'/') {
        return malformed();
    }
    let (position, end) = (
        data.get(..slash).unwrap_or_default(),
        data.get(slash + 1..).unwrap_or_default(),
    );
    if end.is_empty() || first_non_digit(end).is_some() {
        return malformed();
    }
    if position.first() == Some(&b'0') {
        return fail(LintCode::IllegalZeroPrefix, 0, slash);
    }
    if end.first() == Some(&b'0') {
        return fail(LintCode::IllegalZeroPrefix, slash + 1, end.len());
    }
    // Without leading zeros, the longer number is the larger one.
    if position.len() > end.len() || (position.len() == end.len() && position > end) {
        return fail(LintCode::PositionExceedsEnd, 0, len);
    }
    Ok(())
}
