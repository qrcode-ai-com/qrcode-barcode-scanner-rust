//! Issues reported by the parser and the association rules, and their wire form.
//!
//! Every issue reaches the report as one string (`payload.issues`, spec/05): a sentence that
//! names the AI when there is one, then, in parentheses, the rule it breaks. A requirement
//! that the symbol does not meet ([`IssueCode::is_requisite`]) reaches `payload.requisites`
//! instead, in the same form: another symbol on the same item may meet it. Section numbers
//! are those of the GS1 General Specifications, Release 26.0 (January 2026), or, for a GS1
//! Digital Link URI, of the GS1 Digital Link URI Syntax 1.7.0; a linter is named as the GS1
//! Barcode Syntax Tests name it.

use super::lint::{LintCode, Linter};

/// What an issue is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum IssueCode {
    /// The input holds no element string.
    EmptyInput,
    /// The data starts with a separator.
    LeadingSeparator,
    /// A separator follows another separator.
    UnexpectedSeparator,
    /// The data at this position starts with no known AI and with no AI prefix whose length
    /// is defined, so it cannot be split.
    NoAiForPrefix,
    /// An AI that the dictionary does not define. The element is left out.
    UnknownAi,
    /// An AI has an empty value.
    EmptyValue,
    /// A value is shorter than the AI's minimum length.
    ValueTooShort,
    /// A value is longer than the AI's maximum length (for a separator-terminated AI,
    /// usually a missing separator).
    ValueTooLong,
    /// A component of the value is shorter than its minimum length.
    ComponentTooShort,
    /// A component failed a linter.
    Lint(LintCode),
    /// An implied decimal point position exceeds what the value's length allows.
    DecimalPositionOutOfRange,
    /// Two AIs that must not appear together (`ex=`).
    InvalidAiPair,
    /// An AI whose required companions (`req=`) are absent from the symbol.
    RequiredAiMissing,
    /// The same AI appears more than once with different values.
    RepeatedAiDifferentValues,
    /// AI (253), (255) or (8003) without its serial component next to a digital signature
    /// (8030).
    SerialNotPresent,
    /// A GTIN with indicator digit 9 without the variable measure (or, for AI 01, the
    /// made-to-order variation) that it requires.
    VariableMeasureWithoutMeasure,
    /// A made-to-order variation number (242) beside a GTIN whose first digit is not 9.
    MadeToOrderOfOtherIndicator,
    /// An AI that carries a GTIN holds a Restricted Circulation Number, which only an
    /// EAN/UPC symbol may carry and no AI.
    RestrictedCirculationNumber,
    /// A Digital Link URI holds a character outside the URI character set.
    DlIllegalCharacter,
    /// A Digital Link URI holds a `%` that two hexadecimal digits do not follow.
    DlInvalidEscape,
    /// A Digital Link value holds a sign that the URI must percent-encode, written as it is.
    DlUnescapedSign,
    /// A Digital Link URI's host holds a character that a domain name does not.
    DlIllegalDomain,
    /// A Digital Link URI's path ends with `/`.
    DlTrailingSlash,
    /// A Digital Link path names an AI by a convenience alpha (legacy option).
    DlLegacyAlpha,
    /// A Digital Link GTIN of 8, 12 or 13 digits (legacy option).
    DlLegacyShortGtin,
    /// A Digital Link query parameter whose all-numeric key the dictionary does not define.
    DlUnknownQueryAi,
    /// Percent-decoding a Digital Link value gives a NUL character.
    DlDecodedNul,
    /// The value of a Digital Link path's primary key is four digits and nothing after them:
    /// the URI is a plain URL, so this is only ever the reason it is refused.
    DlKeyTooShort,
    /// The key qualifiers of a Digital Link path are not a sequence its key allows.
    DlKeyQualifiers,
    /// The same AI appears more than once in a Digital Link URI.
    DlDuplicateAi,
    /// A Digital Link query string holds an AI that is not a data attribute.
    DlNotAnAttribute,
    /// A Digital Link query string holds a key qualifier of the path's key.
    DlAttributeInPath,
    /// A compressed Digital Link URI, decompressed offline: the URI grammar states its path
    /// uncompressed, and the compressed form carries no check digit, so its keys are
    /// unverified.
    DlCompressed,
}

impl IssueCode {
    /// Whether the issue is a requirement of the trade item rather than an error of the
    /// symbol: GS1 General Specifications 4.13.2 states the mandatory associations per trade
    /// item, and a scanner reads one symbol, so another symbol on the same item may carry
    /// what is missing (the SSCC of a logistic label next to its content, count and lot).
    pub(crate) const fn is_requisite(self) -> bool {
        matches!(
            self,
            Self::RequiredAiMissing | Self::VariableMeasureWithoutMeasure
        )
    }

    /// Whether the issue is about the form of a Digital Link URI rather than its GS1 data:
    /// the element string and the canonical URI are still stated.
    pub(crate) const fn is_uri_form(self) -> bool {
        matches!(
            self,
            Self::DlIllegalCharacter
                | Self::DlInvalidEscape
                | Self::DlUnescapedSign
                | Self::DlIllegalDomain
                | Self::DlTrailingSlash
                | Self::DlLegacyAlpha
                | Self::DlLegacyShortGtin
                | Self::DlCompressed
        )
    }
}

/// One problem found in GS1 data.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Issue {
    pub(crate) code: IssueCode,
    /// The linter that failed, for [`IssueCode::Lint`].
    pub(crate) linter: Option<Linter>,
    /// The sentence, without the rule it cites.
    pub(crate) message: String,
}

impl Issue {
    pub(crate) fn new(code: IssueCode, message: String) -> Self {
        Self {
            code,
            linter: None,
            message,
        }
    }

    /// A linter failure on the value of `ai`.
    pub(crate) fn lint(ai: &str, value: &str, linter: Linter, code: LintCode) -> Self {
        Self {
            code: IssueCode::Lint(code),
            linter: Some(linter),
            message: format!("AI ({ai}) value '{value}': {}", sentence(code.message())),
        }
    }

    /// The report's string: the sentence and the rule it cites.
    pub(crate) fn to_wire(&self) -> String {
        let rule = match (self.code, self.linter) {
            (IssueCode::Lint(_), Some(linter)) => match genspecs_of(linter) {
                Some(section) => {
                    format!("GenSpecs {section}; GS1 Barcode Syntax Tests: {linter}")
                }
                None => format!("GS1 Barcode Syntax Tests: {linter}"),
            },
            (code, _) => citation(code).to_owned(),
        };
        format!("{} ({rule})", self.message)
    }
}

/// The section of the General Specifications behind a linter, for the linters that check a
/// rule the General Specifications state themselves.
fn genspecs_of(linter: Linter) -> Option<&'static str> {
    Some(match linter {
        Linter::Csum => "7.9.1",
        Linter::Csumalpha => "7.9.5",
        Linter::Cset82 => "7.11, Table 7-20",
        Linter::Cset39 => "7.11, Table 7-21",
        Linter::Cset64 => "7.11, Table 7-22",
        _ => return None,
    })
}

/// The rule an issue other than a linter failure breaks.
fn citation(code: IssueCode) -> &'static str {
    match code {
        IssueCode::EmptyInput => "GenSpecs 7.8",
        IssueCode::LeadingSeparator | IssueCode::UnexpectedSeparator => "GenSpecs 7.8.6.3",
        IssueCode::NoAiForPrefix => "GenSpecs 7.8.2, Table 7-5",
        IssueCode::UnknownAi
        | IssueCode::EmptyValue
        | IssueCode::ValueTooShort
        | IssueCode::ValueTooLong
        | IssueCode::ComponentTooShort
        | IssueCode::Lint(_) => "GenSpecs 3.2, Table 3-1",
        IssueCode::DecimalPositionOutOfRange => "GenSpecs 7.8.7",
        IssueCode::InvalidAiPair => "GenSpecs 4.13.1, Table 4-4",
        IssueCode::RequiredAiMissing
        | IssueCode::VariableMeasureWithoutMeasure
        | IssueCode::MadeToOrderOfOtherIndicator => "GenSpecs 4.13.2, Table 4-5",
        IssueCode::RepeatedAiDifferentValues => "GenSpecs 4.13",
        IssueCode::SerialNotPresent => "GenSpecs 2.6.16, 3.9.19",
        IssueCode::RestrictedCirculationNumber => "GenSpecs 1.2.2.2.1",
        IssueCode::DlIllegalCharacter | IssueCode::DlUnescapedSign | IssueCode::DlDecodedNul => {
            "DL URI Syntax 1.7.0 §4.2"
        }
        IssueCode::DlKeyTooShort => "DL URI Syntax 1.7.0 §6.1.1",
        IssueCode::DlInvalidEscape => "DL URI Syntax 1.7.0 §4.2; RFC 3986 §2.1",
        IssueCode::DlIllegalDomain | IssueCode::DlTrailingSlash => "DL URI Syntax 1.7.0 §4.11",
        IssueCode::DlLegacyAlpha => "DL URI Syntax 1.7.0 §4.1",
        IssueCode::DlLegacyShortGtin => "DL URI Syntax 1.7.0 §4.1, §4.5",
        IssueCode::DlUnknownQueryAi => "DL URI Syntax 1.7.0 §4.10.1",
        IssueCode::DlKeyQualifiers => "DL URI Syntax 1.7.0 §4.3, §4.4, §4.9",
        IssueCode::DlDuplicateAi => "DL URI Syntax 1.7.0 §4.10; GenSpecs 4.13",
        IssueCode::DlNotAnAttribute => "DL URI Syntax 1.7.0 §4.10",
        IssueCode::DlAttributeInPath => "DL URI Syntax 1.7.0 §4.9, §4.10",
        IssueCode::DlCompressed => {
            "DL URI Syntax 1.7.0 §4, §6.1.2; DL compression of EPC binary strings 1.0.0 §4.2"
        }
    }
}

/// A reference lint message as the middle of a sentence: the first letter in lower case
/// unless it starts an acronym ("The date…" becomes "the date…", "IBAN…" stays), no final
/// period.
fn sentence(message: &str) -> String {
    let message = message.strip_suffix('.').unwrap_or(message);
    let mut chars = message.chars();
    let (Some(first), Some(second)) = (chars.next(), chars.next()) else {
        return message.to_owned();
    };
    if first.is_ascii_uppercase() && !second.is_ascii_uppercase() {
        let mut out = String::with_capacity(message.len());
        out.push(first.to_ascii_lowercase());
        out.push_str(message.get(1..).unwrap_or_default());
        out
    } else {
        message.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lint_messages_become_mid_sentence_clauses() {
        assert_eq!(
            sentence("The numeric check digit is incorrect."),
            "the numeric check digit is incorrect"
        );
        assert_eq!(sentence("IBAN is too short."), "IBAN is too short");
        assert_eq!(
            sentence("A non-zero value is required."),
            "a non-zero value is required"
        );
        assert_eq!(sentence("."), "");
        assert_eq!(sentence(""), "");
    }

    #[test]
    fn every_lint_message_reads_as_a_clause() {
        for code in LintCode::ALL {
            let clause = sentence(code.message());
            assert!(!clause.ends_with('.'), "{clause}");
            let first = clause.chars().next().unwrap_or(' ');
            let second = clause.chars().nth(1).unwrap_or(' ');
            assert!(
                first.is_ascii_lowercase() || second.is_ascii_uppercase() || first == '"',
                "{clause}"
            );
        }
    }

    #[test]
    fn wire_strings_cite_their_rule() {
        let csum = Issue::lint(
            "01",
            "09506000134353",
            Linter::Csum,
            LintCode::IncorrectCheckDigit,
        );
        assert_eq!(
            csum.to_wire(),
            "AI (01) value '09506000134353': the numeric check digit is incorrect \
             (GenSpecs 7.9.1; GS1 Barcode Syntax Tests: csum)"
        );
        let day = Issue::lint("17", "270231", Linter::Yymmd0, LintCode::IllegalDay);
        assert_eq!(
            day.to_wire(),
            "AI (17) value '270231': the date contains an illegal day of the month \
             (GS1 Barcode Syntax Tests: yymmd0)"
        );
        let pair = Issue::new(
            IssueCode::InvalidAiPair,
            "AI (01) must not appear with AI (02)".to_owned(),
        );
        assert_eq!(
            pair.to_wire(),
            "AI (01) must not appear with AI (02) (GenSpecs 4.13.1, Table 4-4)"
        );
    }
}
