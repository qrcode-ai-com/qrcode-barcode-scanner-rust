//! Tests of the GS1 syntax layer: the generated table against the vendored dictionary text,
//! the reference linter vectors, the reference parser and association cases rewritten in the
//! transmitted form the scanner parses, and a robustness loop over every AI.

mod dictionary;
mod generate;
mod lint_vectors;
mod parse;
mod robustness;

use super::element::Parsed;
use super::issue::{Issue, IssueCode};

/// Group separator, as a reader transmits FNC1 after a variable-length element string.
const GS: char = '\u{1d}';

/// Whether an issue comes from the rules over the elements found (the association rules, and
/// the rule that no AI carries a Restricted Circulation Number) rather than from the syntax of
/// one element string.
const fn is_association(code: IssueCode) -> bool {
    matches!(
        code,
        IssueCode::InvalidAiPair
            | IssueCode::RequiredAiMissing
            | IssueCode::RepeatedAiDifferentValues
            | IssueCode::SerialNotPresent
            | IssueCode::VariableMeasureWithoutMeasure
            | IssueCode::MadeToOrderOfOtherIndicator
            | IssueCode::RestrictedCirculationNumber
    )
}

/// The codes of the syntax issues, in order, leaving out the association rules.
fn syntax_codes(parsed: &Parsed<'_>) -> Vec<IssueCode> {
    parsed
        .issues
        .iter()
        .map(|issue| issue.code)
        .filter(|code| !is_association(*code))
        .collect()
}

/// The codes of every issue, in order.
fn codes(issues: &[Issue]) -> Vec<IssueCode> {
    issues.iter().map(|issue| issue.code).collect()
}

/// The `(AI, value)` pairs found.
fn pairs<'p>(parsed: &'p Parsed<'_>) -> Vec<(&'p str, &'p str)> {
    parsed
        .elements
        .iter()
        .map(|element| (element.ai(), element.value()))
        .collect()
}

/// The transmitted form of the reference's unbracketed notation: the leading `^` (FNC1 in
/// first position, carried by the symbology identifier) is dropped and every other `^`
/// becomes a GS. `None` for data without the leading `^`, which a reader would not report
/// as GS1 data.
fn transmitted(unbracketed: &str) -> Option<String> {
    unbracketed
        .strip_prefix('^')
        .map(|rest| rest.replace('^', &GS.to_string()))
}

/// The transmitted form of bracketed notation (without escapes): each AI and its value, with a
/// GS after every value but the last unless the AI has a predefined length.
fn from_bracketed(bracketed: &str) -> String {
    let parts: Vec<(&str, &str)> = bracketed
        .split('(')
        .skip(1)
        .map(|part| part.split_once(')').expect("an AI in brackets"))
        .collect();
    let mut out = String::new();
    for (index, (ai, value)) in parts.iter().enumerate() {
        out.push_str(ai);
        out.push_str(value);
        let fixed =
            super::dict::lookup(ai).is_some_and(super::dict::AiEntry::has_predefined_length);
        if index + 1 < parts.len() && !fixed {
            out.push(GS);
        }
    }
    out
}
