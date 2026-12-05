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

/// The last component of `components` and its data in `value`, for a value that passed
/// validation: the components before it took their maximum length (validation checked that
/// they are complete), so the last one starts after them. `None` when `value` is shorter.
pub(crate) fn last_component<'v>(
    components: &'static [Component],
    value: &'v str,
) -> Option<(&'static Component, &'v str)> {
    let (last, before) = components.split_last()?;
    let start: usize = before.iter().map(Component::max_length).sum();
    Some((last, value.get(start..)?))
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
