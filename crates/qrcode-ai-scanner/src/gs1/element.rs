//! Parsed element strings.

use super::dict::{AiEntry, Component, Cset};
use super::issue::Issue;

/// Component specification used to skip the value of an unknown AI: CSET 82 up to 90
/// characters, or the predefined length of Table 7-6.
pub(crate) static UNKNOWN_VARIABLE: [Component; 1] = [Component {
    cset: Cset::Cset82,
    min: 1,
    max: 90,
    optional: false,
    linters: &[],
}];
pub(crate) static UNKNOWN_FIXED_6: [Component; 1] = [Component {
    cset: Cset::Cset82,
    min: 6,
    max: 6,
    optional: false,
    linters: &[],
}];
pub(crate) static UNKNOWN_FIXED_13: [Component; 1] = [Component {
    cset: Cset::Cset82,
    min: 13,
    max: 13,
    optional: false,
    linters: &[],
}];

/// One AI of the dictionary and its value, as found in the data (valid or not).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Element<'a> {
    pub(crate) ai: &'a str,
    pub(crate) value: &'a str,
    pub(crate) entry: &'static AiEntry,
}

impl<'a> Element<'a> {
    /// The AI digits.
    pub(crate) const fn ai(&self) -> &'a str {
        self.ai
    }

    /// The value as written.
    pub(crate) const fn value(&self) -> &'a str {
        self.value
    }

    /// The dictionary entry.
    pub(crate) const fn entry(&self) -> &'static AiEntry {
        self.entry
    }
}

/// Splits `value` into its components: each takes up to its maximum length; an optional
/// component that receives no data is skipped.
pub(crate) fn split_components<'v>(
    components: &'static [Component],
    value: &'v str,
) -> impl Iterator<Item = (usize, &'static Component, &'v str)> + 'v {
    let mut offset = 0;
    components
        .iter()
        .enumerate()
        .filter_map(move |(index, component)| {
            let remaining = value.len().saturating_sub(offset);
            let mut end = offset + remaining.min(component.max_length());
            while end < value.len() && !value.is_char_boundary(end) {
                end += 1;
            }
            let data = value.get(offset..end).unwrap_or_default();
            offset = end;
            if data.is_empty() && component.is_optional() {
                None
            } else {
                Some((index, component, data))
            }
        })
}

/// The result of parsing: the element strings found and every issue.
///
/// Elements whose AI is not in the dictionary are absent; elements with invalid values are
/// present. Issues come in the order found: syntax issues in input order, then the
/// association rules.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Parsed<'a> {
    pub(crate) elements: Vec<Element<'a>>,
    pub(crate) issues: Vec<Issue>,
}
