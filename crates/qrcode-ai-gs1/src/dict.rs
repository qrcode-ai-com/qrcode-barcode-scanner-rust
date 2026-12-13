//! The Application Identifier dictionary and the AI length tables of the General
//! Specifications.
//!
//! [`TABLE`] is the GS1 Barcode Syntax Dictionary (release [`DICTIONARY_RELEASE`]) with every
//! AI range expanded, sorted by AI. [`lookup`] finds an entry by binary search.
//! [`ai_length_for_prefix`] (GS1 General Specifications 7.8.2, Table 7-5) and
//! [`predefined_total_length`] (7.8.3, Table 7-6) let the parser split AIs that the dictionary
//! does not know.

use super::dict_generated::{RELEASE, TABLE};
use super::lint::Linter;

/// Release tag of the vendored GS1 Barcode Syntax Dictionary (upstream tag on
/// `gs1/gs1-syntax-dictionary`, formatted `YYYY-MM-DD`). Re-exported at the
/// crate root as [`crate::DICTIONARY_RELEASE`] so a consumer can cite the
/// release its build decided with, without hardcoding it.
///
/// ```
/// use qrcode_ai_gs1::DICTIONARY_RELEASE;
///
/// // the tag follows `YYYY-MM-DD`
/// assert_eq!(DICTIONARY_RELEASE.len(), 10);
/// assert_eq!(DICTIONARY_RELEASE.as_bytes()[4], b'-');
/// assert_eq!(DICTIONARY_RELEASE.as_bytes()[7], b'-');
/// ```
pub const DICTIONARY_RELEASE: &str = RELEASE;

/// Character set of an AI component.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Cset {
    /// `N`: digits.
    Numeric,
    /// `X`: GS1 AI encodable character set 82.
    Cset82,
    /// `Y`: GS1 AI encodable character set 39.
    Cset39,
    /// `Z`: GS1 AI encodable character set 64 (file-safe, URI-safe base64).
    Cset64,
}

impl Cset {
    /// The linter that checks this character set.
    pub(crate) const fn linter(self) -> Linter {
        match self {
            Cset::Numeric => Linter::Csetnumeric,
            Cset::Cset82 => Linter::Cset82,
            Cset::Cset39 => Linter::Cset39,
            Cset::Cset64 => Linter::Cset64,
        }
    }
}

/// One component of an AI's value, as specified by the dictionary (for example
/// `N14,csum,gcppos2` or `[X..17]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Component {
    pub(crate) cset: Cset,
    pub(crate) min: u8,
    pub(crate) max: u8,
    pub(crate) optional: bool,
    pub(crate) linters: &'static [Linter],
}

impl Component {
    /// Character set of the component.
    pub(crate) const fn cset(&self) -> Cset {
        self.cset
    }

    /// Minimum length in characters when the component is present.
    pub(crate) const fn min_length(&self) -> usize {
        self.min as usize
    }

    /// Maximum length in characters.
    pub(crate) const fn max_length(&self) -> usize {
        self.max as usize
    }

    /// Whether the component has a fixed length (`N6`, as opposed to `N..6`).
    pub(crate) const fn is_fixed_length(&self) -> bool {
        self.min == self.max
    }

    /// Whether the component may be absent (`[N6]` in the dictionary).
    pub(crate) const fn is_optional(&self) -> bool {
        self.optional
    }

    /// The linters that apply after the character set check, in dictionary order.
    pub(crate) const fn linters(&self) -> &'static [Linter] {
        self.linters
    }
}

/// One `req=` attribute: satisfied when at least one alternative is satisfied, and an
/// alternative is satisfied when every AI of its group is present.
///
/// An AI token may be a pattern whose trailing `n` characters stand for any digit
/// (`31nn` matches every four-digit AI starting with `31`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Requirement {
    pub(crate) alternatives: &'static [&'static [&'static str]],
}

impl Requirement {
    /// The alternatives (`,`-separated in the dictionary), each a group of AIs or patterns
    /// (`+`-joined in the dictionary).
    pub(crate) const fn alternatives(&self) -> &'static [&'static [&'static str]] {
        self.alternatives
    }
}

/// A dictionary entry for one AI: what the validator needs of its line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AiEntry {
    pub(crate) ai: &'static str,
    pub(crate) predefined_length: bool,
    pub(crate) components: &'static [Component],
    pub(crate) requirements: &'static [Requirement],
    pub(crate) exclusions: &'static [&'static str],
    pub(crate) dl_attribute: bool,
    pub(crate) dl_key: Option<&'static [&'static [&'static str]]>,
}

impl AiEntry {
    /// The AI, two to four digits.
    pub(crate) const fn ai(&self) -> &'static str {
        self.ai
    }

    /// Whether the AI has a predefined length (`*` flag; GS1 General Specifications 7.8.3,
    /// Table 7-6), so that no separator is needed after its value.
    pub(crate) const fn has_predefined_length(&self) -> bool {
        self.predefined_length
    }

    /// The value's components, in order.
    pub(crate) const fn components(&self) -> &'static [Component] {
        self.components
    }

    /// Shortest valid value length: the sum of the minimum lengths of the mandatory
    /// components.
    pub(crate) fn min_length(&self) -> usize {
        self.components
            .iter()
            .filter(|component| !component.optional)
            .map(Component::min_length)
            .sum()
    }

    /// Longest valid value length: the sum of the maximum lengths of all components.
    pub(crate) fn max_length(&self) -> usize {
        self.components.iter().map(Component::max_length).sum()
    }

    /// The `req=` attributes; each must be satisfied.
    pub(crate) const fn requirements(&self) -> &'static [Requirement] {
        self.requirements
    }

    /// The `ex=` attribute: AIs or patterns that must not appear with this AI.
    pub(crate) const fn exclusions(&self) -> &'static [&'static str] {
        self.exclusions
    }

    /// Whether the AI is permitted as a GS1 Digital Link data attribute, in the query string
    /// (the `?` flag).
    pub(crate) const fn is_dl_attribute(&self) -> bool {
        self.dl_attribute
    }

    /// The `dlpkey` attribute: `Some` when the AI is a GS1 Digital Link primary key, with its
    /// alternative sequences of key qualifiers. Each qualifier of a sequence is optional and
    /// they keep their order; a key with no sequence takes no qualifier.
    pub(crate) const fn dl_key(&self) -> Option<&'static [&'static [&'static str]]> {
        self.dl_key
    }
}

/// Every dictionary entry, one per AI, sorted by AI.
#[cfg(test)]
pub(crate) fn entries() -> &'static [AiEntry] {
    &TABLE
}

/// Finds the entry for an AI given as its digits.
pub(crate) fn lookup(ai: &str) -> Option<&'static AiEntry> {
    lookup_bytes(ai.as_bytes())
}

fn lookup_bytes(ai: &[u8]) -> Option<&'static AiEntry> {
    TABLE
        .binary_search_by(|entry| entry.ai.as_bytes().cmp(ai))
        .ok()
        .and_then(|index| TABLE.get(index))
}

/// Finds the dictionary AI that starts `data`, if any.
///
/// AIs form a prefix-free set, so at most one AI matches.
pub(crate) fn lookup_prefix(data: &[u8]) -> Option<&'static AiEntry> {
    (2..=4).find_map(|len| data.get(..len).and_then(lookup_bytes))
}

/// Length of the AIs that start with the two-digit prefix `a` `b` (GS1 General
/// Specifications 7.8.2, Table 7-5), or `None` when the prefix is not assigned a length.
pub(crate) fn ai_length_for_prefix(a: u8, b: u8) -> Option<usize> {
    let prefix = super::lint::two_digits(a, b)?;
    match prefix {
        0..=3 | 10..=13 | 15..=17 | 20..=22 | 30 | 37 | 90..=99 => Some(2),
        23..=25 | 40..=42 | 71 => Some(3),
        31..=36 | 39 | 43 | 70 | 72 | 80..=82 => Some(4),
        _ => None,
    }
}

/// Total length (AI plus data) of every element string whose AI starts with the two-digit
/// prefix `a` `b` (GS1 General Specifications 7.8.3, Table 7-6), or `None` for other prefixes.
///
/// The table includes the prefixes reserved for future predefined-length AIs (04, 14, 18,
/// 19) and is fixed by the standard.
pub(crate) fn predefined_total_length(a: u8, b: u8) -> Option<usize> {
    match super::lint::two_digits(a, b)? {
        0 => Some(20),
        1..=3 | 41 => Some(16),
        4 => Some(18),
        11..=19 => Some(8),
        20 => Some(4),
        31..=36 => Some(10),
        _ => None,
    }
}

/// Whether a dictionary token (`"21"` or a pattern such as `"31nn"`) matches an AI.
///
/// A pattern is at least one digit followed by `n` characters: the digits are a prefix and
/// each `n` one more digit, so the AI must have the token's length and start with its digits.
/// A token with an `n` before a digit, or with no digit at all, matches nothing (as in the
/// reference engine's `existsInAIdata`).
pub(crate) fn token_matches(token: &str, ai: &str) -> bool {
    let token = token.as_bytes();
    let digits = token
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    let Some((prefix, mask)) = token.split_at_checked(digits) else {
        return false;
    };
    digits > 0
        && mask.iter().all(|&byte| byte == b'n')
        && token.len() == ai.len()
        && ai.as_bytes().starts_with(prefix)
        && ai.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_finds_every_entry() {
        for entry in entries() {
            assert_eq!(lookup(entry.ai()), Some(entry));
        }
        assert!(lookup("").is_none());
        assert!(lookup("0").is_none());
        assert!(lookup("019").is_none());
        assert!(lookup("3106").is_none());
    }

    // GS1 General Specifications 7.8.3, Table 7-6, row by row: every prefix it lists, the
    // four reserved for future AIs (04, 14, 18, 19) included, and no other.
    #[test]
    fn predefined_total_lengths_follow_table_7_6() {
        const TABLE_7_6: [(&str, usize); 22] = [
            ("00", 20),
            ("01", 16),
            ("02", 16),
            ("03", 16),
            ("04", 18),
            ("11", 8),
            ("12", 8),
            ("13", 8),
            ("14", 8),
            ("15", 8),
            ("16", 8),
            ("17", 8),
            ("18", 8),
            ("19", 8),
            ("20", 4),
            ("31", 10),
            ("32", 10),
            ("33", 10),
            ("34", 10),
            ("35", 10),
            ("36", 10),
            ("41", 16),
        ];
        for a in b'0'..=b'9' {
            for b in b'0'..=b'9' {
                let expected = TABLE_7_6
                    .iter()
                    .find(|(prefix, _)| *prefix.as_bytes() == [a, b])
                    .map(|&(_, total)| total);
                let prefix = [char::from(a), char::from(b)];
                assert_eq!(predefined_total_length(a, b), expected, "{prefix:?}");
            }
        }
        assert_eq!(predefined_total_length(b'0', b'A'), None);
    }

    #[test]
    fn tokens_match_patterns() {
        assert!(token_matches("31nn", "3103"));
        assert!(token_matches("310n", "3109"));
        assert!(!token_matches("310n", "3110"));
        assert!(!token_matches("31nn", "310"));
        assert!(token_matches("21", "21"));
        assert!(!token_matches("21", "22"));
    }

    // Ported from test_ai_existsInAIdata in ai.c of the GS1 Syntax Engine (Apache-2.0):
    // which tokens match the AIs of "(01)…", "(98)(97)(96)(95)" and "(01)(235)(8002)".
    #[test]
    fn tokens_match_like_the_reference() {
        let cases: &[(&str, &[&str], bool)] = &[
            ("01", &["01"], true),
            ("02", &["01"], false),
            ("0n", &["01"], true),
            ("0nn", &["01"], false),
            ("0nnn", &["01"], false),
            ("01n", &["01"], false),
            ("01nn", &["01"], false),
            ("n0", &["01"], false),
            ("n0n", &["01"], false),
            ("01", &["98", "97", "96", "95"], false),
            ("94", &["98", "97", "96", "95"], false),
            ("95", &["98", "97", "96", "95"], true),
            ("99", &["98", "97", "96", "95"], false),
            ("9n", &["98", "97", "96", "95"], true),
            ("nn", &["01", "235", "8002"], false),
            ("235", &["01", "235", "8002"], true),
            ("23", &["01", "235", "8002"], false),
            ("2n", &["01", "235", "8002"], false),
            ("23n", &["01", "235", "8002"], true),
            ("2nn", &["01", "235", "8002"], true),
            ("nnn", &["01", "235", "8002"], false),
            ("800n", &["01", "235", "8002"], true),
            ("80nn", &["01", "235", "8002"], true),
            ("8nnn", &["01", "235", "8002"], true),
            ("nnnn", &["01", "235", "8002"], false),
            ("800", &["01", "235", "8002"], false),
            ("80n", &["01", "235", "8002"], false),
            ("80", &["01", "235", "8002"], false),
            ("8n", &["01", "235", "8002"], false),
        ];
        for (token, ais, expected) in cases {
            let found = ais.iter().any(|ai| token_matches(token, ai));
            assert_eq!(found, *expected, "{token} in {ais:?}");
        }
    }
}
