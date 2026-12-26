//! The element string parser: GS1 data as a reader transmits it, AIs concatenated, a group
//! separator (GS, 0x1D) after each variable-length element string.
//!
//! The parser recovers from errors: it reports an [`Issue`] and carries on at the next
//! element it can find, so one bad element does not hide the others. The rules follow GS1
//! General Specifications 7.8 (the AI lengths of Table 7-5, the predefined lengths of Table
//! 7-6, concatenation, the separator after a variable-length element string, tolerance of a
//! single separator after any element string) and the reference GS1 Syntax Engine where the
//! standard leaves room. Unknown AIs are errors and their elements are left out; no limit is
//! set on the number of AIs.

use super::assoc;
use super::dict::{
    self, AiEntry, Component, DICTIONARY_RELEASE, ai_length_for_prefix, lookup_prefix,
    predefined_total_length,
};
use super::element::{
    Element, Parsed, UNKNOWN_FIXED_6, UNKNOWN_FIXED_13, UNKNOWN_VARIABLE, last_component,
};
use super::issue::{Issue, IssueCode};
use super::prefix;

/// ASCII group separator: FNC1 as transmitted after a variable-length element string.
const GS_BYTE: u8 = 0x1D;

/// Parses element strings as a reader transmits them, after the symbology identifier, then
/// checks the association rules over the elements found, and that no AI carries a Restricted
/// Circulation Number.
///
/// A leading separator is skipped and reported: no element string precedes it.
pub(crate) fn parse_element_strings(input: &str) -> Parsed<'_> {
    let mut parsed = Parsed::default();
    let mut start = 0;
    if input.as_bytes().first() == Some(&GS_BYTE) {
        parsed.issues.push(Issue::new(
            IssueCode::LeadingSeparator,
            "the data starts with a separator: no element string precedes it".to_owned(),
        ));
        start = 1;
    }
    concatenated(input, start, &mut parsed);
    let associations = assoc::check_associations(&parsed.elements);
    parsed.issues.extend(associations);
    let restricted = prefix::restricted_circulation(&parsed.elements);
    parsed.issues.extend(restricted);
    parsed
}

/// Checks one `(AI, value)` pair whose boundaries are explicit (a GS1 Digital Link path or
/// query attribute): the AI must be in the dictionary and the value must pass its length,
/// character set and linter checks.
pub(crate) fn check_value(ai: &str, value: &str) -> Vec<Issue> {
    let mut issues = Vec::new();
    match dict::lookup(ai) {
        Some(entry) => {
            if validate_value(ai, entry.components(), value, true, &mut issues) {
                check_decimal_position(ai, entry.components(), value, &mut issues);
            }
        }
        None => issues.push(unknown_ai(ai)),
    }
    issues
}

fn unknown_ai(ai: &str) -> Issue {
    Issue::new(
        IssueCode::UnknownAi,
        format!(
            "AI ({ai}) is not defined in the GS1 Barcode Syntax Dictionary {DICTIONARY_RELEASE}"
        ),
    )
}

enum Recognised {
    Known(&'static AiEntry),
    Unknown {
        len: usize,
        components: &'static [Component],
    },
}

/// Component specification for an unknown AI, used to skip its value: CSET 82, with the
/// predefined length of Table 7-6 when its prefix has one and the AI has the length Table 7-5
/// gives its prefix, else up to 90 characters (as the reference engine vivifies unknown AIs).
fn unknown_components(a: u8, b: u8, ai_len: usize) -> &'static [Component] {
    if ai_length_for_prefix(a, b) != Some(ai_len) {
        return &UNKNOWN_VARIABLE;
    }
    match predefined_total_length(a, b).and_then(|total| total.checked_sub(ai_len)) {
        Some(6) => &UNKNOWN_FIXED_6,
        Some(13) => &UNKNOWN_FIXED_13,
        _ => &UNKNOWN_VARIABLE,
    }
}

/// Recognises the AI at the start of concatenated data.
fn recognise(rest: &[u8]) -> Option<Recognised> {
    if let Some(entry) = lookup_prefix(rest) {
        return Some(Recognised::Known(entry));
    }
    let (&a, &b) = (rest.first()?, rest.get(1)?);
    let len = ai_length_for_prefix(a, b)?;
    if !rest.get(..len)?.iter().all(u8::is_ascii_digit) {
        return None;
    }
    Some(Recognised::Unknown {
        len,
        components: unknown_components(a, b, len),
    })
}

/// Concatenated element strings from `start` to the end, separated by GS.
fn concatenated<'a>(input: &'a str, start: usize, parsed: &mut Parsed<'a>) {
    let bytes = input.as_bytes();
    let end = bytes.len();
    if start >= end {
        parsed.issues.push(Issue::new(
            IssueCode::EmptyInput,
            "there is no element string to parse".to_owned(),
        ));
        return;
    }
    // the first separator from `from` on, before `limit`: `limit` when there is none
    let separator_before = |limit: usize, from: usize| {
        bytes
            .get(from..limit)
            .and_then(|rest| rest.iter().position(|&byte| byte == GS_BYTE))
            .map_or(limit, |offset| from + offset)
    };
    let mut pos = start;
    while pos < end {
        if bytes.get(pos) == Some(&GS_BYTE) {
            parsed.issues.push(Issue::new(
                IssueCode::UnexpectedSeparator,
                "two separators in a row: a separator may only follow an element string".to_owned(),
            ));
            pos += 1;
            continue;
        }
        let rest = bytes.get(pos..end).unwrap_or_default();
        let Some(recognised) = recognise(rest) else {
            let stop = separator_before(end, pos);
            let shown: String = input
                .get(pos..stop)
                .unwrap_or_default()
                .chars()
                .take(4)
                .collect();
            parsed.issues.push(Issue::new(
                IssueCode::NoAiForPrefix,
                format!("no AI can be read at '{shown}'"),
            ));
            pos = if stop < end { stop + 1 } else { end };
            continue;
        };
        let (ai_len, entry, components) = match recognised {
            Recognised::Known(entry) => (entry.ai().len(), Some(entry), entry.components()),
            Recognised::Unknown { len, components } => (len, None, components),
        };
        let value_start = pos + ai_len;
        let fixed = match entry {
            Some(entry) => entry.has_predefined_length().then(|| entry.max_length()),
            None => components
                .first()
                .filter(|component| component.is_fixed_length())
                .map(Component::max_length),
        };
        let limit = fixed.map_or(end, |len| end.min(value_start + len));
        let mut value_end = separator_before(limit, value_start);
        while value_end < end && !input.is_char_boundary(value_end) {
            value_end += 1;
        }
        let ai = input.get(pos..value_start).unwrap_or_default();
        let value = input.get(value_start..value_end).unwrap_or_default();
        match entry {
            Some(entry) => {
                let components = entry.components();
                if validate_value(ai, components, value, false, &mut parsed.issues) {
                    check_decimal_position(ai, components, value, &mut parsed.issues);
                }
                parsed.elements.push(Element { ai, value, entry });
            }
            None => parsed.issues.push(unknown_ai(ai)),
        }
        pos = value_end;
        if bytes.get(pos) == Some(&GS_BYTE) {
            pos += 1;
        }
    }
}

/// `1 character`, `2 characters`.
fn characters(count: usize) -> String {
    if count == 1 {
        "1 character".to_owned()
    } else {
        format!("{count} characters")
    }
}

/// Checks the length, character set and linters of a value; pushes at most one issue.
///
/// `length_first`: whether the value's total length is checked before its components, as for
/// a value whose end is explicit. Concatenated data is checked component by component first,
/// as the reference does, so that a wrong character is reported before the overrun it causes.
fn validate_value(
    ai: &str,
    components: &'static [Component],
    value: &str,
    length_first: bool,
    issues: &mut Vec<Issue>,
) -> bool {
    let len = value.len();
    if len == 0 {
        issues.push(Issue::new(
            IssueCode::EmptyValue,
            format!("AI ({ai}) has an empty value"),
        ));
        return false;
    }
    let min: usize = components
        .iter()
        .filter(|component| !component.is_optional())
        .map(Component::min_length)
        .sum();
    let max: usize = components.iter().map(Component::max_length).sum();
    let shown = characters(value.chars().count());
    let too_short = |issues: &mut Vec<Issue>| {
        issues.push(Issue::new(
            IssueCode::ValueTooShort,
            format!("AI ({ai}) value '{value}': {shown}, at least {min} required"),
        ));
        false
    };
    let too_long = |issues: &mut Vec<Issue>| {
        issues.push(Issue::new(
            IssueCode::ValueTooLong,
            format!(
                "AI ({ai}) value '{value}': {shown}, at most {max} allowed; a separator may be missing"
            ),
        ));
        false
    };
    // Lengths count bytes, which are characters only in ASCII: a value with any other
    // character is checked component by component, so that the character is reported.
    let length_first = length_first && value.is_ascii();
    if length_first && len < min {
        return too_short(issues);
    }
    if length_first && len > max {
        return too_long(issues);
    }
    let bytes = value.as_bytes();
    let mut offset = 0;
    for (index, component) in components.iter().enumerate() {
        let take = (len - offset).min(component.max_length());
        if take == 0 && component.is_optional() {
            continue;
        }
        if take < component.min_length() {
            if len < min {
                return too_short(issues);
            }
            issues.push(Issue::new(
                IssueCode::ComponentTooShort,
                format!(
                    "AI ({ai}) value '{value}': component {} has {}, at least {} required",
                    index + 1,
                    characters(take),
                    component.min_length()
                ),
            ));
            return false;
        }
        let data = bytes.get(offset..offset + take).unwrap_or_default();
        let linters =
            std::iter::once(component.cset().linter()).chain(component.linters().iter().copied());
        for linter in linters {
            if let Err(error) = linter.check_bytes(data) {
                issues.push(Issue::lint(ai, value, linter, error.code()));
                return false;
            }
        }
        offset += take;
    }
    if len > max {
        return too_long(issues);
    }
    true
}

/// Number of implied decimal places of an AI, for the AIs that have them (31nn to 36nn and
/// 390n to 395n).
fn implied_decimals(ai: &str) -> Option<u8> {
    match ai.as_bytes() {
        [b'3', b'1'..=b'6', _, n] | [b'3', b'9', b'0'..=b'5', n] if n.is_ascii_digit() => {
            Some(n - b'0')
        }
        _ => None,
    }
}

/// GS1 General Specifications 7.8.7: at most `min(length - 1, 9)` decimal places, where the
/// length is that of the numeric field (the encoded data for variable-length AIs).
fn check_decimal_position(
    ai: &str,
    components: &'static [Component],
    value: &str,
    issues: &mut Vec<Issue>,
) {
    let Some(decimals) = implied_decimals(ai) else {
        return;
    };
    // only a valid value reaches here, and no AI with implied decimals has an optional
    // component: the numeric field is the last component
    let Some((component, field)) = last_component(components, value) else {
        return;
    };
    if component.cset() != dict::Cset::Numeric {
        return;
    }
    let allowed = field.len().saturating_sub(1).min(9);
    if usize::from(decimals) > allowed {
        issues.push(Issue::new(
            IssueCode::DecimalPositionOutOfRange,
            format!(
                "AI ({ai}) value '{value}': {decimals} implied decimal places exceed the {allowed} that a field of {} digits allows",
                field.len()
            ),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A variable-length component before a fixed one, a shape no entry of the vendored
    /// dictionary has: the first takes every character it can, and can leave the second none.
    static VARIABLE_THEN_FIXED: [Component; 2] = [
        Component {
            cset: dict::Cset::Cset82,
            min: 1,
            max: 3,
            optional: false,
            linters: &[],
        },
        Component {
            cset: dict::Cset::Numeric,
            min: 2,
            max: 2,
            optional: false,
            linters: &[],
        },
    ];

    /// Whether `value` passes as a value of [`VARIABLE_THEN_FIXED`] in concatenated data, and
    /// the codes of the issues it raises.
    fn verdict(value: &str) -> (bool, Vec<IssueCode>) {
        let mut issues = Vec::new();
        let valid = validate_value("99", &VARIABLE_THEN_FIXED, value, false, &mut issues);
        (valid, issues.into_iter().map(|issue| issue.code).collect())
    }

    #[test]
    fn a_value_as_long_as_its_components_need_names_the_component_left_short() {
        // three characters, the least the components need: the first takes all three
        assert_eq!(verdict("AB1"), (false, vec![IssueCode::ComponentTooShort]));
        // two: shorter than any value may be
        assert_eq!(verdict("AB"), (false, vec![IssueCode::ValueTooShort]));
        // five: each component complete
        assert_eq!(verdict("ABC12"), (true, Vec::new()));
    }

    #[test]
    fn implied_decimals_are_the_last_digit_of_the_ais_that_have_them() {
        for (ai, decimals) in [
            ("3103", Some(3)),
            ("3695", Some(5)),
            ("3920", Some(0)),
            ("3955", Some(5)),
            ("3965", None),
            ("3703", None),
            ("01", None),
            // a fourth character that is no digit states no decimal places
            ("310A", None),
            ("392A", None),
        ] {
            assert_eq!(implied_decimals(ai), decimals, "{ai}");
        }
    }
}
