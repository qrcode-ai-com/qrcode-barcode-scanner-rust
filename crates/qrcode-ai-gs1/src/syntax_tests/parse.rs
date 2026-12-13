//! Parser behaviour: the reference engine's parser and association tests, rewritten in the
//! transmitted form a reader reports (GS separators, FNC1 in first position already carried
//! by the symbology identifier); recovery; separators; UTF-8 safety.
//!
//! Cases of the reference that only exist in another notation (bracketed syntax errors,
//! retail and composite scan data) have no transmitted form and are left out; the scanner's
//! carrier routing covers them (`payload.rs`). Unknown AIs are strict errors here, so the
//! reference cases that permit them are reduced to the strict verdict. The reference's test
//! GTIN, 12312312312333, is a Restricted Circulation Number (GS1 Prefix 23 after the indicator
//! digit), which no AI may carry (General Specifications 1.2.2.2.1), a rule the reference does not check:
//! it is 19523123123336 here, a GTIN under GS1 Prefix 952, kept for examples.

use super::{GS, codes, from_bracketed, pairs, syntax_codes, transmitted};
use crate::issue::IssueCode;
use crate::lint::LintCode;
use crate::parse::{check_value, parse_element_strings};

const fn lint(code: LintCode) -> IssueCode {
    IssueCode::Lint(code)
}

fn first_syntax_code(data: &str) -> Option<IssueCode> {
    syntax_codes(&parse_element_strings(data)).first().copied()
}

// Ported from test_ai_parseAIdata in ai.c of the GS1 Syntax Engine (Apache-2.0): the cases
// that have a transmitted form, given by the reference as unbracketed data.
#[test]
fn reference_bracketed_cases_in_transmitted_form() {
    let ok = [
        "^0112345678901231",
        "^1012345",
        "^01123456789012311012345",
        "^31001234561012345",
        "^1012345^11991225",
        "^390012345^11991225",
        "^1012345(11)991225",
        "^1012345(",
        "^235ABC",
        "^0112345678901231235XYZ",
        "^0112345678901231235XYZ^10BATCH",
        "^235ABCDEFGHIJKLMNOPQRSTUVWXYZ12",
    ];
    for unbracketed in ok {
        let data = transmitted(unbracketed).unwrap();
        let parsed = parse_element_strings(&data);
        assert_eq!(syntax_codes(&parsed), [], "{data:?}: {:?}", parsed.issues);
    }
    let bad = [
        (
            "235ABCDEFGHIJKLMNOPQRSTUVWXYZ123".to_owned(),
            IssueCode::ValueTooLong,
        ),
        (format!("10{GS}1198765"), IssueCode::EmptyValue),
        (format!("1012345{GS}11"), IssueCode::EmptyValue),
        // The reference rejects "^" before linting; here it fails CSET 82.
        (
            "1012345^".to_owned(),
            lint(LintCode::InvalidCset82Character),
        ),
        (format!("179{GS}90217"), IssueCode::ValueTooShort),
    ];
    for (data, code) in bad {
        assert_eq!(first_syntax_code(&data), Some(code), "{data:?}");
    }
    let max = format!("99{}", "A".repeat(90));
    assert_eq!(first_syntax_code(&max), None);
    let over = format!("99{}", "A".repeat(91));
    assert_eq!(first_syntax_code(&over), Some(IssueCode::ValueTooLong));
}

// Ported from test_ai_processAIdata in ai.c of the GS1 Syntax Engine (Apache-2.0).
// Reference AI_DATA_HAS_INCORRECT_LENGTH maps to ValueTooShort or ComponentTooShort,
// AI_DATA_IS_TOO_LONG to ValueTooLong, AI_DATA_IS_EMPTY to EmptyValue, AI_DATA_EMPTY to
// EmptyInput and AI_LINTER_ERROR to the linter's own code. The two cases without FNC1 in
// first position ("" and "991234") are not GS1 data to a reader and are left out.
#[test]
#[allow(clippy::too_many_lines)] // one row per reference case
fn reference_unbracketed_cases() {
    let too_short = Some(IssueCode::ValueTooShort);
    let too_long = Some(IssueCode::ValueTooLong);
    let component = Some(IssueCode::ComponentTooShort);
    let check_digit = Some(lint(LintCode::IncorrectCheckDigit));
    let cases: &[(&str, Option<IssueCode>)] = &[
        ("^", Some(IssueCode::EmptyInput)),
        ("^891234", Some(IssueCode::NoAiForPrefix)),
        ("^991234", None),
        ("^99~ABC", Some(lint(LintCode::InvalidCset82Character))),
        ("^99ABC~", Some(lint(LintCode::InvalidCset82Character))),
        ("^0112345678901231", None),
        ("^01A2345678901231", Some(lint(LintCode::NonDigitCharacter))),
        ("^011234567890123A", Some(lint(LintCode::NonDigitCharacter))),
        ("^0112345678901234", check_digit),
        ("^011234567890123", too_short),
        ("^01123456789012312", Some(IssueCode::NoAiForPrefix)),
        ("^0112345678901231^", None),
        ("^011234567890123^", too_short),
        ("^01123456789012345^", check_digit),
        ("^01123456789012345^991234", check_digit),
        ("^0112345678901231991234", None),
        ("^0112345678901231^991234", None),
        ("^2421", None),
        ("^24212", None),
        ("^242123", None),
        ("^2421234", None),
        ("^24212345", None),
        ("^242123456", None),
        ("^242123456^10ABC123", None),
        ("^242123456^", None),
        ("^2421234567", too_long),
        ("^81111234", None),
        ("^8111123", too_short),
        ("^811112345", too_long),
        ("^81111234^10ABC123", None),
        ("^800112341234512398", None),
        ("^80011234123451239", too_short),
        ("^8001123412345123981", too_long),
        ("^800112341234512398^0112345678901231", None),
        ("^80011234123451239^0112345678901231", too_short),
        ("^8001123412345123981^01123456789012312", too_long),
        ("^7007211225211231", None),
        ("^7007211225", None),
        ("^70072112252", component),
        ("^700721122521", component),
        ("^7007211225211", component),
        ("^70072112252112", component),
        ("^700721122521123", component),
        ("^70072112252212311", too_long),
        ("^800302112345678900ABC", None),
        ("^800302112345678901ABC", check_digit),
        ("^800302112345678900", None),
        ("^800302112345678900^10ABC123", None),
        ("^800302112345678900ABCDEFGHIJKLMNOP", None),
        ("^800302112345678900ABCDEFGHIJKLMNOPQ", too_long),
        ("^7230121234567890123456789012345678", None),
        ("^72301212345678901234567890123456789", too_long),
        ("^7230123", None),
        ("^723012", too_short),
        ("^235ABC", None),
        ("^235ABCDEFGHIJKLMNOPQRSTUVWXYZ12", None),
        ("^235ABCDEFGHIJKLMNOPQRSTUVWXYZ123", too_long),
        ("^0112345678901231235XYZ", None),
        ("^0112345678901231235XYZ^10BATCH", None),
        ("^423", Some(IssueCode::EmptyValue)),
        ("^4235", too_short),
        ("^42352", too_short),
        ("^423528", None),
        ("^4235285", component),
        ("^42352852", component),
        ("^423528528", None),
        ("^4235285285", component),
        ("^42352852852", component),
        ("^423528528528", None),
        ("^4235285285285", component),
        ("^42352852852852", component),
        ("^423528528528528", None),
        ("^4235285285285285", component),
        ("^42352852852852852", component),
        ("^423528528528528528", None),
        ("^4235285285285285285", too_long),
    ];
    for (unbracketed, expected) in cases {
        let data = transmitted(unbracketed).unwrap();
        let parsed = parse_element_strings(&data);
        assert_eq!(
            syntax_codes(&parsed).first().copied(),
            *expected,
            "{unbracketed}: {:?}",
            parsed.issues
        );
        if expected.is_none() {
            // The elements survive a second pass over their transmitted rendering.
            let mut bracketed = String::new();
            for (ai, value) in pairs(&parsed) {
                bracketed.push('(');
                bracketed.push_str(ai);
                bracketed.push(')');
                bracketed.push_str(value);
            }
            let rendered = from_bracketed(&bracketed);
            let again = parse_element_strings(&rendered);
            assert_eq!(pairs(&again), pairs(&parsed), "{unbracketed}");
        }
    }

    // The reference stops at 64 AIs (TOO_MANY_AIS, an implementation limit of its fixed
    // buffers); the General Specifications set no such limit, so 65 are accepted here.
    let many = vec!["99XY"; 65].join(&GS.to_string());
    let parsed = parse_element_strings(&many);
    assert_eq!(parsed.issues, []);
    assert_eq!(parsed.elements.len(), 65);
}

// After test_ai_lookupAIentry in ai.c of the GS1 Syntax Engine (Apache-2.0): unknown AIs are
// strict errors and their elements are left out, but the parser still skips their value by
// the AI length of Table 7-5 and the predefined length of Table 7-6, and reads on.
#[test]
fn unknown_ais_are_errors_and_parsing_reads_on() {
    let data = transmitted("^2367ABC^3999XYZ^419123456789012310X").unwrap();
    let parsed = parse_element_strings(&data);
    assert_eq!(
        syntax_codes(&parsed),
        [
            IssueCode::UnknownAi,
            IssueCode::UnknownAi,
            IssueCode::UnknownAi
        ]
    );
    assert_eq!(pairs(&parsed), [("10", "X")]);
    let messages: Vec<&str> = parsed
        .issues
        .iter()
        .take(3)
        .map(|issue| issue.message.as_str())
        .collect();
    assert_eq!(
        messages,
        [
            "AI (236) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27",
            "AI (3999) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27",
            "AI (419) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27",
        ]
    );
    // An AI prefix without a Table 7-5 length cannot be split out of concatenated data.
    assert_eq!(first_syntax_code("891234"), Some(IssueCode::NoAiForPrefix));
    assert_eq!(first_syntax_code("23XABC"), Some(IssueCode::NoAiForPrefix));
    // Explicit boundaries (a Digital Link attribute): unknown too.
    for ai in ["89", "3999", "236", "419", "418", "3170", "011"] {
        assert_eq!(
            codes(&check_value(ai, "123")),
            [IssueCode::UnknownAi],
            "{ai}"
        );
    }
}

// Ported from test_scandata_processScanData in scandata.c of the GS1 Syntax Engine
// (Apache-2.0): the GS1 data cases, after the symbology identifier a reader reports first.
#[test]
fn reference_scan_data_cases() {
    for data in [
        "011952312312333610ABC123\u{1d}99TESTING",
        "011952312312333610ABC123\u{1d}99TESTING\u{1d}98XYZ",
        "011952312312333610ABC123\u{1d}1199122598TESTING\u{1d}97XYZ",
        "0119523123123336235XYZ\u{1d}10ABC",
        "0119523123123336235XYZ",
    ] {
        let parsed = parse_element_strings(data);
        assert_eq!(parsed.issues, [], "{data:?}");
    }
    let parsed = parse_element_strings("");
    assert_eq!(codes(&parsed.issues), [IssueCode::EmptyInput]);
}

// Ported from test_ai_validateAIs in ai.c of the GS1 Syntax Engine (Apache-2.0), with the
// canonical CSET 64 values of (8030), "DIGSIGNATURE" and "ABCD1234", that its commit
// 06adc21c044d7ad24e9c2d5413bee32aeb655c05 gives. The rows that need unknown AIs ((89)
// repeated) are left out: unknown AIs are strict errors here.
// Each reference case checks one rule, so these check only that rule's code. The parse must
// be clean except for the decimal-position check, a warning in the reference that one case
// trips ((3929)123: 9 implied decimals in 3 digits) and that test_ai_validateAIs never runs.
#[test]
#[allow(clippy::too_many_lines)] // one row per reference case
fn reference_association_cases() {
    let has = |bracketed: &str, code: IssueCode| {
        let data = from_bracketed(bracketed);
        let parsed = parse_element_strings(&data);
        let mut syntax = syntax_codes(&parsed);
        syntax.retain(|code| *code != IssueCode::DecimalPositionOutOfRange);
        assert_eq!(syntax, [], "{bracketed}: {:?}", parsed.issues);
        parsed.issues.iter().any(|issue| issue.code == code)
    };
    let repeats: &[(&str, bool)] = &[
        ("(400)ABC", false),
        ("(400)ABC(400)ABC", false),
        ("(400)ABC(99)DEF(400)ABC", false),
        ("(99)ABC(400)XYZ(400)XYZ", false),
        ("(400)ABC(400)AB", true),
        ("(400)ABC(400)ABCD", true),
        ("(400)ABC(400)ABC(400)XYZ", true),
        ("(400)ABC(400)XYZ(400)ABC", true),
        ("(400)ABC(400)XYZ(400)XYZ", true),
        ("(400)ABC(99)DEF(400)XYZ", true),
        ("(99)ABC(400)ABC(400)XYZ", true),
    ];
    for (input, fails) in repeats {
        assert_eq!(
            has(input, IssueCode::RepeatedAiDifferentValues),
            *fails,
            "{input}"
        );
    }
    let exclusions = [
        "(01)12345678901231(02)12345678901231",
        "(99)ABC123(01)12345678901231(02)12345678901231",
        "(01)12345678901231(99)ABC123(02)12345678901231",
        "(01)12345678901231(02)12345678901231(99)ABC123",
        "(01)12345678901231(255)5412345000150",
        "(01)12345678901231(37)123",
        "(21)ABC123(235)XYZ",
        "(3940)1234(8111)9999",
        "(3940)1234(3941)9999",
        "(3955)123456(3929)123",
        // The reference pairs (3333) with (3338), which the dictionary does not define (333n
        // stops at 3335) and which is an error here: the same `ex=333n` rule, with (3335).
        "(3333)333333(3335)030333",
        "(01)12345678901231(3333)333333(3335)030333",
        "(3335)030333(3333)333333",
        "(3300)000000(3333)333333(3335)030333",
    ];
    for input in exclusions {
        assert!(has(input, IssueCode::InvalidAiPair), "{input}");
    }
    // The one case whose parse trips the decimal-position check, and only that check.
    let data = from_bracketed("(3955)123456(3929)123");
    assert_eq!(
        syntax_codes(&parse_element_strings(&data)),
        [IssueCode::DecimalPositionOutOfRange]
    );
    let requirements: &[(&str, bool)] = &[
        ("(02)12345678901231", true),
        ("(02)12345678901231(37)123", true),
        ("(99)AAA(02)12345678901231(37)123", true),
        ("(02)12345678901231(99)AAA(37)123", true),
        ("(02)12345678901231(37)123(99)AAA", true),
        ("(02)12345678901231(37)123(00)123456789012345675", false),
        (
            "(91)XXX(02)12345678901231(92)YYY(37)123(93)ZZZ(00)123456789012345675",
            false,
        ),
        ("(21)ABC123", true),
        ("(21)ABC123(01)12345678901231", false),
        ("(21)ABC123(8006)123456789012310510", false),
        ("(01)12345678901231(250)ABC123", true),
        ("(01)12345678901231(21)XYZ999(250)ABC123", false),
        ("(01)12345678901231(3925)12599", true),
        ("(01)12345678901231(3925)12599(30)123", false),
        ("(01)12345678901231(3925)12599(3100)654321", false),
        ("(01)12345678901231(3925)12599(3105)654321", false),
        ("(01)12345678901231(3925)12599(3160)654321", false),
        ("(01)12345678901231(3925)12599(3165)654321", false),
        ("(01)12345678901231(3925)12599(3295)654321", false),
        ("(01)12345678901231(3925)12599(3500)654321", false),
        ("(01)12345678901231(3925)12599(3575)654321", false),
        ("(01)12345678901231(3925)12599(3600)654321", false),
        ("(01)12345678901231(3925)12599(3695)654321", false),
        ("(8030)DIGSIGNATURE", true),
        ("(8030)DIGSIGNATURE(00)123456789012345675", false),
        ("(8030)DIGSIGNATURE(01)12345678901231", true),
        ("(8030)DIGSIGNATURE(01)12345678901231(21)ABC123", false),
        ("(8030)DIGSIGNATURE(253)1234567890128X", false),
        ("(8030)DIGSIGNATURE(255)12345678901280", false),
        ("(8030)DIGSIGNATURE(8003)01234567890128X", false),
        ("(8030)DIGSIGNATURE(8004)01234567890", false),
        ("(8030)DIGSIGNATURE(8006)123456789012310102", true),
        (
            "(8030)DIGSIGNATURE(8006)123456789012310102(21)ABC123",
            false,
        ),
        ("(8030)DIGSIGNATURE(8010)1234567890", true),
        (
            "(8030)DIGSIGNATURE(8010)1234567890(8011)123456789012",
            false,
        ),
        ("(8030)DIGSIGNATURE(8017)123456789012345675", false),
        ("(8030)DIGSIGNATURE(8018)123456789012345675", false),
    ];
    for (input, fails) in requirements {
        // Only the requirement of the case's subject AI is under test; others (for example
        // (01) of (8030)…(01)… needing nothing) must not mask it.
        let data = from_bracketed(input);
        let parsed = parse_element_strings(&data);
        let subject = if input.contains("(8030)") {
            "8030"
        } else if input.contains("(3925)") {
            "3925"
        } else if input.contains("(250)") {
            "250"
        } else if input.starts_with("(21)") {
            "21"
        } else {
            "02"
        };
        let prefix = format!("AI ({subject}) requires");
        let unmet = parsed.issues.iter().any(|issue| {
            issue.code == IssueCode::RequiredAiMissing
                && (issue.message.starts_with(&prefix) || subject == "02")
        });
        assert_eq!(unmet, *fails, "{input}: {:?}", parsed.issues);
    }
    let serials: &[(&str, bool)] = &[
        ("(253)1234567890128", false),
        ("(253)1234567890128(8030)ABCD1234", true),
        ("(253)1234567890128X(8030)ABCD1234", false),
        ("(255)1234567890128", false),
        ("(255)1234567890128(8030)ABCD1234", true),
        ("(255)12345678901280(8030)ABCD1234", false),
        ("(8003)01234567890128", false),
        ("(8003)01234567890128(8030)ABCD1234", true),
        ("(8003)01234567890128X(8030)ABCD1234", false),
    ];
    for (input, fails) in serials {
        assert_eq!(has(input, IssueCode::SerialNotPresent), *fails, "{input}");
    }
}

#[test]
fn unmet_requirements_say_another_symbol_may_carry_them() {
    let parsed = parse_element_strings("21ABC123");
    assert_eq!(pairs(&parsed), [("21", "ABC123")]);
    assert_eq!(codes(&parsed.issues), [IssueCode::RequiredAiMissing]);
    assert_eq!(
        parsed.issues[0].to_wire(),
        "AI (21) requires one of (01), (03), (8006): none is in this symbol; another symbol \
         on the same item may carry it (GenSpecs 4.13.2, Table 4-5)"
    );
    // A group of AIs that must come together is joined with "+".
    let parsed = parse_element_strings("8030DIGSIGNATURE");
    assert!(
        parsed.issues[0]
            .message
            .starts_with("AI (8030) requires one of (00), (01) + (21), (253),"),
        "{:?}",
        parsed.issues
    );
    // Exclusions are errors in one symbol.
    let data = from_bracketed("(01)12345678901231(02)12345678901231");
    let parsed = parse_element_strings(&data);
    assert_eq!(
        parsed.issues[0].to_wire(),
        "AI (01) must not appear with AI (02) (GenSpecs 4.13.1, Table 4-4)"
    );
}

#[test]
fn indicator_digit_9_needs_a_measure() {
    let parsed = parse_element_strings("0198712345678909");
    assert_eq!(
        codes(&parsed.issues),
        [IssueCode::VariableMeasureWithoutMeasure]
    );
    assert_eq!(
        parsed.issues[0].to_wire(),
        "AI (01) with indicator digit 9 identifies a variable measure trade item and requires \
         (30), a trade measure (31nn, 32nn, 35nn, 36nn) or (8001), or (242) for a made-to-order \
         variation: none is in this symbol; another symbol on the same item may carry it \
         (GenSpecs 4.13.2, Table 4-5)"
    );
    for companion in ["(3103)001250", "(30)12", "(8001)12341234512398", "(242)7"] {
        let input = from_bracketed(&format!("(01)98712345678909{companion}"));
        let parsed = parse_element_strings(&input);
        assert!(
            !parsed
                .issues
                .iter()
                .any(|issue| issue.code == IssueCode::VariableMeasureWithoutMeasure),
            "{input:?}"
        );
    }
    // (242) is a made-to-order variation of (01) only.
    let data = from_bracketed("(02)98712345678909(37)5(00)123456789012345675(242)7");
    let parsed = parse_element_strings(&data);
    assert!(
        parsed
            .issues
            .iter()
            .any(|issue| issue.code == IssueCode::VariableMeasureWithoutMeasure)
    );
}

#[test]
fn decimal_position_out_of_range() {
    // (3909) with a 5-digit amount: 9 decimals exceed the 4 that 5 digits allow.
    let data = from_bracketed("(01)12345678901231(3909)12345");
    let parsed = parse_element_strings(&data);
    assert_eq!(
        syntax_codes(&parsed),
        [IssueCode::DecimalPositionOutOfRange]
    );
    assert_eq!(
        parsed.issues[0].to_wire(),
        "AI (3909) value '12345': 9 implied decimal places exceed the 4 that a field of 5 \
         digits allows (GenSpecs 7.8.7)"
    );
    assert_eq!(syntax_codes(&parse_element_strings("39091234567890")), []);
    // (3919): the currency is not counted.
    assert_eq!(
        syntax_codes(&parse_element_strings("3919978123")),
        [IssueCode::DecimalPositionOutOfRange]
    );
}

#[test]
fn recovery_reports_every_bad_element() {
    let data = format!("0112345678901234{GS}17991232{GS}4399XYZ{GS}10OK{GS}21sp ace");
    let parsed = parse_element_strings(&data);
    assert_eq!(
        syntax_codes(&parsed),
        [
            lint(LintCode::IncorrectCheckDigit),
            lint(LintCode::IllegalDay),
            IssueCode::UnknownAi,
            lint(LintCode::InvalidCset82Character),
        ]
    );
    assert_eq!(
        pairs(&parsed),
        [
            ("01", "12345678901234"),
            ("17", "991232"),
            ("10", "OK"),
            ("21", "sp ace")
        ]
    );
}

#[test]
fn separators() {
    // A leading separator is reported (it makes the data non-conformant) and skipped; one
    // after a fixed-length element, or at the end, is tolerated (GenSpecs 7.8.6.3). Every
    // code is checked here, so the GTIN is one no rule over the elements reports (the
    // reference's 12345678901231 is under GS1 Prefix 23, a range of Restricted Circulation
    // Numbers).
    let data = format!("{GS}0119523456789018{GS}10ABC{GS}");
    let parsed = parse_element_strings(&data);
    assert_eq!(codes(&parsed.issues), [IssueCode::LeadingSeparator]);
    assert_eq!(
        parsed.issues[0].to_wire(),
        "the data starts with a separator: no element string precedes it (GenSpecs 7.8.6.3)"
    );
    assert_eq!(pairs(&parsed), [("01", "19523456789018"), ("10", "ABC")]);
    // Two separators in a row are an error; the elements are still read.
    let data = format!("0119523456789018{GS}{GS}10ABC");
    let parsed = parse_element_strings(&data);
    assert_eq!(codes(&parsed.issues), [IssueCode::UnexpectedSeparator]);
    assert_eq!(
        parsed.issues[0].to_wire(),
        "two separators in a row: a separator may only follow an element string \
         (GenSpecs 7.8.6.3)"
    );
    assert_eq!(pairs(&parsed), [("01", "19523456789018"), ("10", "ABC")]);
    // A missing separator after a variable-length AI runs into the next AI.
    let parsed = parse_element_strings("10ABC21XYZ");
    assert_eq!(pairs(&parsed), [("10", "ABC21XYZ")]);
    // ... and is caught when the value overruns.
    let data = format!("10{}21XYZ", "A".repeat(18));
    let parsed = parse_element_strings(&data);
    assert_eq!(syntax_codes(&parsed), [IssueCode::ValueTooLong]);
    assert_eq!(
        parsed.issues[0].to_wire(),
        "AI (10) value 'AAAAAAAAAAAAAAAAAA21XYZ': 23 characters, at most 20 allowed; a \
         separator may be missing (GenSpecs 3.2, Table 3-1)"
    );
}

#[test]
fn hostile_utf8_never_panics() {
    let hostile = [
        "01é",
        "é0109506000134352",
        "0109506000134352é10ABC\u{1d}é",
        "010950600013435é",
        "10\u{e9}\u{1d}21x",
        "🦋",
        "9é",
        "01\u{1d}é",
        "\u{1d}é",
        "4199é",
        "331331776\u{e9}",
        "3103é00001",
    ];
    for data in hostile {
        let parsed = parse_element_strings(data);
        assert!(!parsed.issues.is_empty(), "{data:?}");
        for element in &parsed.elements {
            assert!(data.contains(&format!("{}{}", element.ai(), element.value())));
        }
    }
    for (ai, value) in [("01", "é"), ("10", "é"), ("3103", "12345é"), ("é", "1")] {
        assert!(!check_value(ai, value).is_empty(), "({ai}){value}");
    }
}

// Ported from the (8030) rows of test_ai_linters in ai.c of the GS1 Syntax Engine
// (Apache-2.0), commit 06adc21c044d7ad24e9c2d5413bee32aeb655c05: one value per CSET 64 check
// of the digital signature, and a canonical one.
#[test]
fn reference_cset64_cases_of_a_digital_signature() {
    let cases = [
        ("ABC:123", vec![lint(LintCode::InvalidCset64Character)]),
        ("12=", vec![lint(LintCode::InvalidCset64Padding)]),
        ("12345", vec![lint(LintCode::InvalidCset64Length)]),
        ("123=", vec![lint(LintCode::InvalidCset64Encoding)]),
        ("12w=", vec![]),
    ];
    for (value, expected) in cases {
        assert_eq!(
            codes(&check_value("8030", value)),
            expected,
            "(8030){value}"
        );
    }
}

#[test]
fn check_order_follows_the_reference() {
    // Values with an explicit end (Digital Link attributes): the length is checked first, as
    // the reference's parseAIdata does (gs1_aiValLengthContentCheck).
    assert_eq!(
        codes(&check_value("3939", "737")),
        [IssueCode::ValueTooShort]
    );
    // Concatenated values are checked component by component first, then for overrun, as the
    // reference's processAIdata does: the wrong currency code is reported before the missing
    // amount, the wrong digit before the overrun it causes.
    assert_eq!(
        syntax_codes(&parse_element_strings("3939737")),
        [lint(LintCode::NotIso4217)]
    );
    assert_eq!(
        syntax_codes(&parse_element_strings("253908972935488CRD")),
        [lint(LintCode::NonDigitCharacter)]
    );
    // A multibyte character in a predefined-length value: the character is reported rather
    // than the byte overrun it causes, in concatenated data and with an explicit end alike.
    assert_eq!(
        syntax_codes(&parse_element_strings("331331776\u{e9}")),
        [lint(LintCode::NonDigitCharacter)]
    );
    assert_eq!(
        codes(&check_value("3313", "31776\u{e9}")),
        [lint(LintCode::NonDigitCharacter)]
    );
}

#[test]
fn dates_follow_the_dictionary_linters() {
    // AI (17) is N6,yymmd0: a day that does not exist in its month is an error, day 00 is
    // allowed (GenSpecs Table 3-1, footnote 2), month 13 is an error. No clock is read: the
    // linters' fixed century window decides 29 February.
    let wire = |data: &str| -> Vec<String> {
        parse_element_strings(data)
            .issues
            .iter()
            .map(crate::issue::Issue::to_wire)
            .collect()
    };
    assert_eq!(
        wire("010950600013435217270231"),
        [
            "AI (17) value '270231': the date contains an illegal day of the month \
          (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    assert_eq!(wire("010950600013435217271200"), Vec::<String>::new());
    assert_eq!(
        wire("010950600013435217271331"),
        [
            "AI (17) value '271331': the date contains an illegal month of the year \
          (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    assert_eq!(wire("010950600013435217280229"), Vec::<String>::new());
    assert_eq!(
        wire("010950600013435217270229"),
        [
            "AI (17) value '270229': the date contains an illegal day of the month \
          (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    // AI (7007) is N6,yymmdd [N6],yymmdd: day 00 is an error there.
    assert_eq!(
        syntax_codes(&parse_element_strings("01095060001343527007271200")),
        [lint(LintCode::IllegalDay)]
    );
    // A short date is reported as such, not as a bad day.
    assert_eq!(
        syntax_codes(&parse_element_strings("0109506000134352172712")),
        [IssueCode::ValueTooShort]
    );
}
