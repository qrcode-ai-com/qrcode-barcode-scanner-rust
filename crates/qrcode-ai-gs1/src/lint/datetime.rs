//! Date and time linters.

use super::{LintCode, LintResult, fail, first_non_digit, two_digits};

/// Days in `month` (1 to 12) of `year`, Gregorian; `None` for a month out of range.
#[must_use]
pub(crate) const fn days_in_month(year: u32, month: u8) -> Option<u8> {
    let leap = (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 if leap => Some(29),
        2 => Some(28),
        _ => None,
    }
}

/// Year used by the linters to validate 29 February in a `YYMMDD` date.
///
/// The reference linter maps `YY` through a fixed horizon around 2021: `72` to `99` are
/// 1972 to 1999, `00` to `71` are 2000 to 2071. The only century year in that window is
/// 2000, a leap year, so the result equals "leap when `YY` is a multiple of four". The
/// clock-dependent century of GS1 General Specifications section 7.12 is not applied: the
/// linters, and the scanner, stay pure.
const fn lint_year(yy: u8) -> u32 {
    if yy >= 72 {
        1900 + yy as u32
    } else {
        2000 + yy as u32
    }
}

fn digits_of_length(
    data: &[u8],
    expected: usize,
    too_short: LintCode,
    too_long: LintCode,
) -> LintResult {
    if data.len() != expected {
        let code = if data.len() < expected {
            too_short
        } else {
            too_long
        };
        return fail(code, 0, data.len());
    }
    match first_non_digit(data) {
        Some(position) => fail(LintCode::NonDigitCharacter, position, 1),
        None => Ok(()),
    }
}

fn pair(data: &[u8], at: usize) -> u8 {
    match (data.get(at), data.get(at + 1)) {
        (Some(&high), Some(&low)) => two_digits(high, low).unwrap_or(u8::MAX),
        _ => u8::MAX,
    }
}

/// Month and day checks shared by the date linters; `month_at` is the byte offset of `MM`.
fn month_and_day(year: u32, month: u8, day: u8, month_at: usize) -> LintResult {
    let Some(max_day) = days_in_month(year, month) else {
        return fail(LintCode::IllegalMonth, month_at, 2);
    };
    if day > max_day {
        return fail(LintCode::IllegalDay, month_at + 2, 2);
    }
    Ok(())
}

pub(crate) fn yyyymmd0(data: &[u8]) -> LintResult {
    digits_of_length(data, 8, LintCode::DateTooShort, LintCode::DateTooLong)?;
    let year = u32::from(pair(data, 0)) * 100 + u32::from(pair(data, 2));
    month_and_day(year, pair(data, 4), pair(data, 6), 4)
}

pub(crate) fn yyyymmdd(data: &[u8]) -> LintResult {
    yyyymmd0(data)?;
    if pair(data, 6) == 0 {
        return fail(LintCode::IllegalDay, 6, 2);
    }
    Ok(())
}

pub(crate) fn yymmd0(data: &[u8]) -> LintResult {
    digits_of_length(data, 6, LintCode::DateTooShort, LintCode::DateTooLong)?;
    month_and_day(lint_year(pair(data, 0)), pair(data, 2), pair(data, 4), 2)
}

pub(crate) fn yymmdd(data: &[u8]) -> LintResult {
    yymmd0(data)?;
    if pair(data, 4) == 0 {
        return fail(LintCode::IllegalDay, 4, 2);
    }
    Ok(())
}

fn two_digit_field(
    data: &[u8],
    maximum: u8,
    too_short: LintCode,
    too_long: LintCode,
    illegal: LintCode,
) -> LintResult {
    digits_of_length(data, 2, too_short, too_long)?;
    if pair(data, 0) > maximum {
        return fail(illegal, 0, 2);
    }
    Ok(())
}

pub(crate) fn hh(data: &[u8]) -> LintResult {
    two_digit_field(
        data,
        23,
        LintCode::HourTooShort,
        LintCode::HourTooLong,
        LintCode::IllegalHour,
    )
}

pub(crate) fn mi(data: &[u8]) -> LintResult {
    two_digit_field(
        data,
        59,
        LintCode::MinuteTooShort,
        LintCode::MinuteTooLong,
        LintCode::IllegalMinute,
    )
}

pub(crate) fn ss(data: &[u8]) -> LintResult {
    two_digit_field(
        data,
        59,
        LintCode::SecondTooShort,
        LintCode::SecondTooLong,
        LintCode::IllegalSecond,
    )
}

pub(crate) fn hhmi(data: &[u8]) -> LintResult {
    let Some((hours, minutes)) = data.split_at_checked(2).filter(|_| data.len() == 4) else {
        let code = if data.len() < 4 {
            LintCode::HourWithMinuteTooShort
        } else {
            LintCode::HourWithMinuteTooLong
        };
        return fail(code, 0, data.len());
    };
    hh(hours)?;
    mi(minutes).map_err(|error| error.shifted(2))
}

#[cfg(test)]
mod tests {
    use super::lint_year;

    #[test]
    fn two_digit_years_map_through_the_reference_horizon() {
        // Both ends of both centuries of the window. A linter reads only whether the year is
        // a leap year, never the year itself, so the mapping is pinned here.
        for (yy, year) in [(72, 1972), (99, 1999), (0, 2000), (4, 2004), (71, 2071)] {
            assert_eq!(lint_year(yy), year, "{yy:02}");
        }
    }
}
