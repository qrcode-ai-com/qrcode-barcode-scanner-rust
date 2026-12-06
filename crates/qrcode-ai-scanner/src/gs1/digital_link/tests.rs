//! GS1 Digital Link URI Syntax 1.7.0: recognition, the checks of a URI, the conversion both
//! ways, and the escapes. The vectors of the GS1 Syntax Engine's `dl.c` unit tests are
//! rewritten here with this module's semantics where the two differ: a primary key whose
//! value fails its checks makes the URL a plain URL (the reference reports an error), a
//! trailing slash is read with an issue (the reference refuses the URI), `;` separates query
//! parameters as `&` does (4.10.2), and generated query attributes are in the lexical order
//! of their AIs (4.12; the reference keeps the predefined-length ones first).

use proptest::prelude::*;

use super::*;
use crate::gs1::{check_digit_of, parse_element_string};

const GS: char = '\u{1d}';

/// The wire string of an issue this module raises.
fn wire(code: IssueCode, message: &str) -> String {
    Issue::new(code, message.to_owned()).to_wire()
}

/// The wire strings of the value checks of `(ai, value)`, as the element string parser
/// raises them.
fn value_issues(ai: &str, value: &str) -> Vec<String> {
    check_value(ai, value).iter().map(Issue::to_wire).collect()
}

/// An element string written with `|` where a GS separates two elements.
fn es(text: &str) -> String {
    text.replace('|', &GS.to_string())
}

#[track_caller]
fn link(uri: &str) -> DigitalLink {
    parse(uri, false).unwrap_or_else(|| panic!("{uri}: read as a plain URL"))
}

#[track_caller]
fn legacy_link(uri: &str) -> DigitalLink {
    parse(uri, true).unwrap_or_else(|| panic!("{uri}: read as a plain URL in legacy mode"))
}

fn pairs(dl: &DigitalLink) -> Vec<(&str, &str)> {
    dl.elements
        .iter()
        .map(|e| (e.ai.as_str(), e.value.as_str()))
        .collect()
}

/// A conformant URI: its elements, its element string and its canonical form.
#[track_caller]
fn assert_conformant(uri: &str, expected: &[(&str, &str)], element_string: &str, canon: &str) {
    let dl = link(uri);
    assert_eq!(dl.issues, Vec::<String>::new(), "{uri}");
    assert_eq!(pairs(&dl), expected, "{uri}");
    assert_eq!(
        dl.element_string.as_deref(),
        Some(es(element_string).as_str()),
        "{uri}"
    );
    assert_eq!(dl.canonical.as_deref(), Some(canon), "{uri}");
    assert!(!dl.compressed, "{uri}");
}

#[track_caller]
fn assert_plain(uri: &str) {
    assert_eq!(parse(uri, false), None, "{uri}");
}

fn elements(pairs: &[(&str, &str)]) -> Vec<Gs1Element> {
    pairs
        .iter()
        .map(|(ai, value)| Gs1Element {
            ai: (*ai).to_owned(),
            value: (*value).to_owned(),
        })
        .collect()
}

const GTIN_RULE: &str = "it takes [22] [10] [21] in this order, or [235] (in brackets: optional)";

// ---- recognition ------------------------------------------------------------------------

#[test]
fn the_standards_examples_are_conformant_on_any_host_and_stem() {
    let gtin = [("01", "09520123456788")];
    let canon = "https://id.gs1.org/01/09520123456788";
    for uri in [
        "https://id.gs1.org/01/09520123456788",
        "https://brand.example.com/some-extra/pathinfo/01/09520123456788",
        "HTTPS://EXAMPLE.COM/01/09520123456788",
        "http://example.com/01/09520123456788",
        "HTTP://example.com/01/09520123456788",
        // a fragment is no part of the Digital Link
        "https://example.com/01/09520123456788#frag",
        "https://example.com/01/09520123456788#",
        // segments before the key are the stem, whatever they look like
        "https://example.com/21/1234/01/09520123456788",
        "https://example.com/2024/01/09520123456788",
        "https://example.com/00/faux/01/09520123456788",
    ] {
        assert_conformant(uri, &gtin, "0109520123456788", canon);
        assert_eq!(link(uri).gtin.as_deref(), Some("09520123456788"), "{uri}");
    }
}

#[test]
fn any_host_form_is_accepted() {
    for host in [
        "a",
        "xn--fsq.xn--0zwm56d",
        "a.",
        "a:65535",
        "192.0.2.1",
        "3232235777",
        "0300.0250.01.01",
        "0xC0.0xA8.0x01.0x01",
        "[2001:db8::1]",
    ] {
        let uri = format!("https://{host}/01/12312312312333");
        assert_conformant(
            &uri,
            &[("01", "12312312312333")],
            "0112312312312333",
            "https://id.gs1.org/01/12312312312333",
        );
    }
}

#[test]
fn a_url_without_a_valid_primary_key_is_a_plain_url() {
    for uri in [
        "",
        "not a url",
        "ftp://example.com/01/09520123456788",
        "HtTp://a/b/00/006141411234567890",
        "http://",
        "http:///",
        "http://a",
        "http://a/",
        "http://a/b",
        "http://a/b/",
        "https://00/006141411234567890",
        "https://example.com/",
        // a check digit, a length, a character, a decoded NUL: the key value fails its checks
        "https://example.com/01/09520123456789",
        "https://example.com/2024/01/09520123456789",
        "https://a/01/2112345678900",
        "https://a/01/12312312312333<bad",
        "https://a/01/1231231231233%003",
        "https://a/253/1231231231232TEST56789012345678",
        "https://blog.example.com/2026/01/20261205-news",
        // a segment that names no AI stops the walk from the end
        "https://example.com/01/09520123456788/89/ABC123?99=XYZ",
        "https://example.com/0123/456789012340123",
        "https://example.com/2024/01/15/post",
        "https://a/01//12312312312333",
        // the convenience alphas are read only by the legacy option
        "https://a/gtin/12312312312333",
        "https://a/gtin/12312312312333/ser/ABC123",
    ] {
        assert_plain(uri);
    }
}

#[test]
fn the_rightmost_valid_primary_key_roots_the_path() {
    assert_conformant(
        "https://a/00/faux/00/006141411234567890",
        &[("00", "006141411234567890")],
        "00006141411234567890",
        "https://id.gs1.org/00/006141411234567890",
    );
    // a qualifier pair before the key is part of the stem
    assert_conformant(
        "https://example.com/21/1234/01/09524000059109",
        &[("01", "09524000059109")],
        "0109524000059109",
        "https://id.gs1.org/01/09524000059109",
    );
    // the walk passes over a qualifier pair to find the key
    assert_conformant(
        "https://a/stem/01/12312312312333/22/TEST/10/ABC/21/XYZ",
        &[
            ("01", "12312312312333"),
            ("22", "TEST"),
            ("10", "ABC"),
            ("21", "XYZ"),
        ],
        "011231231231233322TEST|10ABC|21XYZ",
        "https://id.gs1.org/01/12312312312333/22/TEST/10/ABC/21/XYZ",
    );
}

#[test]
fn every_primary_key_reads_with_its_qualifiers() {
    assert_conformant(
        "https://id.gs1.org/01/09520123456788/22/2A/10/ABC123/21/12345XYZ",
        &[
            ("01", "09520123456788"),
            ("22", "2A"),
            ("10", "ABC123"),
            ("21", "12345XYZ"),
        ],
        "0109520123456788222A|10ABC123|2112345XYZ",
        "https://id.gs1.org/01/09520123456788/22/2A/10/ABC123/21/12345XYZ",
    );
    assert_conformant(
        "https://a/01/12312312312333/235/TEST",
        &[("01", "12312312312333"), ("235", "TEST")],
        "0112312312312333235TEST",
        "https://id.gs1.org/01/12312312312333/235/TEST",
    );
    assert_conformant(
        "https://a/253/1231231231232",
        &[("253", "1231231231232")],
        "2531231231231232",
        "https://id.gs1.org/253/1231231231232",
    );
    assert_conformant(
        "https://a/253/1231231231232TEST5678901234567",
        &[("253", "1231231231232TEST5678901234567")],
        "2531231231231232TEST5678901234567",
        "https://id.gs1.org/253/1231231231232TEST5678901234567",
    );
    assert_conformant(
        "https://a/8018/123456789012345675/8019/123",
        &[("8018", "123456789012345675"), ("8019", "123")],
        "8018123456789012345675|8019123",
        "https://id.gs1.org/8018/123456789012345675/8019/123",
    );
    assert_conformant(
        "https://id.gs1.org/414/9520123456788/254/32a%2Fb",
        &[("414", "9520123456788"), ("254", "32a/b")],
        "414952012345678825432a/b",
        "https://id.gs1.org/414/9520123456788/254/32a%2Fb",
    );
    assert_conformant(
        "https://id.gs1.org/00/952012345678912345",
        &[("00", "952012345678912345")],
        "00952012345678912345",
        "https://id.gs1.org/00/952012345678912345",
    );
    assert_conformant(
        "https://a/stem/401/12345678?99=ABC",
        &[("401", "12345678"), ("99", "ABC")],
        "40112345678|99ABC",
        "https://id.gs1.org/401/12345678?99=ABC",
    );
    // the payment slip key with its required payment reference
    assert_conformant(
        "https://example.com/415/9520123456788/8020/REF123",
        &[("415", "9520123456788"), ("8020", "REF123")],
        "41595201234567888020REF123",
        "https://id.gs1.org/415/9520123456788/8020/REF123",
    );
}

// ---- the query string -------------------------------------------------------------------

#[test]
fn query_attributes_are_ais_in_the_uris_order_and_sorted_in_the_canonical_form() {
    assert_conformant(
        "https://id.gs1.org/01/09520123456788/10/ABC1/21/12345?17=180426",
        &[
            ("01", "09520123456788"),
            ("10", "ABC1"),
            ("21", "12345"),
            ("17", "180426"),
        ],
        "010952012345678810ABC1|2112345|17180426",
        "https://id.gs1.org/01/09520123456788/10/ABC1/21/12345?17=180426",
    );
    for uri in [
        "https://example.com/01/09520123456788?3103=000195&3922=0299&17=201225",
        "https://id.gs1.org/01/09520123456788?3103=000195&3922=0299&17=201225",
    ] {
        assert_conformant(
            uri,
            &[
                ("01", "09520123456788"),
                ("3103", "000195"),
                ("3922", "0299"),
                ("17", "201225"),
            ],
            "0109520123456788310300019539220299|17201225",
            "https://id.gs1.org/01/09520123456788?17=201225&3103=000195&3922=0299",
        );
    }
    assert_conformant(
        "https://id.gs1.org/01/09520123456788?17=201225&3103=000195&3922=0299",
        &[
            ("01", "09520123456788"),
            ("17", "201225"),
            ("3103", "000195"),
            ("3922", "0299"),
        ],
        "010952012345678817201225310300019539220299",
        "https://id.gs1.org/01/09520123456788?17=201225&3103=000195&3922=0299",
    );
    // a qualifier of a trade item is an attribute under an SSCC
    assert_conformant(
        "https://id.gs1.org/00/195201234567891232?02=09520123456788&37=25&10=ABC123",
        &[
            ("00", "195201234567891232"),
            ("02", "09520123456788"),
            ("37", "25"),
            ("10", "ABC123"),
        ],
        "0019520123456789123202095201234567883725|10ABC123",
        "https://id.gs1.org/00/195201234567891232?02=09520123456788&10=ABC123&37=25",
    );
    // a second primary key as an attribute
    assert_conformant(
        "https://example.com/8004/9520614141234567?01=09520123456788",
        &[("8004", "9520614141234567"), ("01", "09520123456788")],
        "80049520614141234567|0109520123456788",
        "https://id.gs1.org/8004/9520614141234567?01=09520123456788",
    );
    // an alternative qualifier leaves the other one to the query
    assert_conformant(
        "https://id.gs1.org/01/09520123456788/235/XYZ?10=ABC123",
        &[("01", "09520123456788"), ("235", "XYZ"), ("10", "ABC123")],
        "0109520123456788235XYZ|10ABC123",
        "https://id.gs1.org/01/09520123456788/235/XYZ?10=ABC123",
    );
}

#[test]
fn semicolons_separate_parameters_and_empty_ones_are_skipped() {
    let expected = [
        ("01", "09520123456788"),
        ("17", "271231"),
        ("3103", "000500"),
    ];
    for uri in [
        "https://example.com/01/09520123456788?17=271231;3103=000500",
        "https://example.com/01/09520123456788?17=271231&3103=000500",
        "https://example.com/01/09520123456788?&&17=271231&;&3103=000500&&",
    ] {
        assert_conformant(
            uri,
            &expected,
            "0109520123456788172712313103000500",
            "https://id.gs1.org/01/09520123456788?17=271231&3103=000500",
        );
    }
    assert_conformant(
        "https://a/stem/00/006141411234567890?",
        &[("00", "006141411234567890")],
        "00006141411234567890",
        "https://id.gs1.org/00/006141411234567890",
    );
}

#[test]
fn parameters_that_are_no_ai_are_ignored_and_listed() {
    let ais = [("01", "12312312312333"), ("99", "ABC"), ("98", "XYZ")];
    for (uri, ignored) in [
        (
            "https://a/01/12312312312333?99=ABC&unknown=666&98=XYZ",
            &["unknown=666"][..],
        ),
        (
            "https://a/01/12312312312333?unknown=666&99=ABC&98=XYZ",
            &["unknown=666"][..],
        ),
        (
            "https://a/01/12312312312333?99=ABC&singleton&98=XYZ",
            &["singleton"][..],
        ),
        (
            "https://a/01/12312312312333?singleton1&unknown1=555&99=ABC&singleton2&98=XYZ&23P=1",
            &["singleton1", "unknown1=555", "singleton2", "23P=1"][..],
        ),
        ("https://a/01/12312312312333?99=ABC&98=XYZ#f=1", &[][..]),
    ] {
        assert_conformant(
            uri,
            &ais,
            "011231231231233399ABC|98XYZ",
            "https://id.gs1.org/01/12312312312333?98=XYZ&99=ABC",
        );
        assert_eq!(link(uri).ignored, ignored, "{uri}");
    }
    // a key that starts with digits is no AI
    let dl = link("https://example.com/01/09520123456788?23P=12098");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.ignored, ["23P=12098"]);
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/09520123456788")
    );
    let dl = link("https://example.com/01/09520123456788?linkType=gs1:pip&context=dk");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.ignored, ["linkType=gs1:pip", "context=dk"]);
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/09520123456788")
    );
}

#[test]
fn an_all_numeric_key_outside_the_dictionary_is_an_issue() {
    let unknown = |key: &str| {
        wire(
            IssueCode::DlUnknownQueryAi,
            &format!(
                "query parameter '{key}' has an all-numeric key, so it names an AI, and AI \
                 ({key}) is not defined in the GS1 Barcode Syntax Dictionary {}",
                dict::DICTIONARY_RELEASE
            ),
        )
    };
    let dl = link("https://a/01/12312312312333?99=ABC&999=faux");
    assert_eq!(dl.issues, [unknown("999")]);
    assert_eq!(pairs(&dl), [("01", "12312312312333"), ("99", "ABC")]);
    assert_eq!(dl.element_string, None);
    assert_eq!(dl.canonical, None);
    let dl = link("https://example.com/01/09520123456788?99=XYZ&89=ABC123");
    assert_eq!(dl.issues, [unknown("89")]);
}

#[test]
fn a_qualifier_of_the_paths_key_belongs_in_the_path() {
    let dl = link("https://example.com/01/09520123456788?10=ABC123");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlAttributeInPath,
            "AI (10) qualifies the key (01) of this path: it belongs in the path, not in the \
             query string"
        )]
    );
    assert_eq!(dl.element_string, None);
    assert_eq!(dl.canonical, None);
    // an AI the dictionary does not permit as an attribute
    let dl = link("https://example.com/01/09520123456788?8200=https%3A%2F%2Fexample.com");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlNotAnAttribute,
            "AI (8200) is not permitted as a data attribute in the query string"
        )]
    );
}

#[test]
fn a_repeated_ai_is_an_issue_whatever_its_values() {
    for (uri, ai) in [
        (
            "https://id.gs1.org/01/09520123456788/10/ABC123?99=XYZ789&01=09520123456788",
            "01",
        ),
        (
            "https://id.gs1.org/01/09520123456788/10/ABC123?99=XYZ789&10=ABC123",
            "10",
        ),
        (
            "https://id.gs1.org/01/09520123456788/10/ABC123?99=XYZ789&99=XYZ789",
            "99",
        ),
    ] {
        let dl = link(uri);
        assert_eq!(
            dl.issues,
            [wire(
                IssueCode::DlDuplicateAi,
                &format!("AI ({ai}) appears more than once in the URI")
            )],
            "{uri}"
        );
        assert_eq!(dl.element_string, None, "{uri}");
    }
}

// ---- the path's structure ---------------------------------------------------------------

#[test]
fn qualifiers_out_of_order_or_foreign_to_the_key_are_an_issue() {
    let dl = link("https://example.com/01/09520123456788/21/12345/10/ABC1");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlKeyQualifiers,
            &format!("AI (01) does not take (21) (10) in the path in this order: {GTIN_RULE}")
        )]
    );
    assert_eq!(
        pairs(&dl),
        [("01", "09520123456788"), ("21", "12345"), ("10", "ABC1")]
    );
    assert_eq!(dl.element_string, None);
    assert_eq!(dl.canonical, None);
    let dl = link("https://a/01/12312312312333/99/ABC");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlKeyQualifiers,
            &format!("AI (01) does not take (99) in the path in this order: {GTIN_RULE}")
        )]
    );
    // an SSCC takes no qualifier; the lot's requirement of a trade item stays a requisite
    let dl = link("https://id.gs1.org/00/106141411234567897/10/LOT1");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlKeyQualifiers,
            "AI (00) does not take (10) in the path in this order: it takes no key qualifier"
        )]
    );
    assert_eq!(dl.requisites.len(), 1, "{:?}", dl.requisites);
}

#[test]
fn a_payment_slip_key_requires_its_payment_reference_in_the_path() {
    let dl = link("https://example.com/415/9520123456788");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlKeyQualifiers,
            "AI (415) lacks a key qualifier its path requires: it takes (8020)"
        )]
    );
    // the same rule is not also listed as a requisite of the item
    assert_eq!(dl.requisites, Vec::<String>::new());
    assert_eq!(dl.gtin, None);
    // in the query string, the reference is still not in the path
    let dl = link("https://example.com/415/9520123456788?8020=REF123");
    assert_eq!(dl.issues.len(), 2, "{:?}", dl.issues);
    assert_eq!(
        dl.issues.first(),
        Some(&wire(
            IssueCode::DlKeyQualifiers,
            "AI (415) lacks a key qualifier its path requires: it takes (8020)"
        ))
    );
}

#[test]
fn key_qualifier_sequences_follow_the_dictionary() {
    for valid in [
        &["00"][..],
        &["01"],
        &["01", "21"],
        &["01", "10"],
        &["01", "10", "21"],
        &["01", "22"],
        &["01", "22", "21"],
        &["01", "22", "10"],
        &["01", "22", "10", "21"],
        &["01", "235"],
        &["253"],
        &["255"],
        &["401"],
        &["402"],
        &["414"],
        &["414", "254"],
        &["414", "7040"],
        &["415", "8020"],
        &["417"],
        &["417", "7040"],
        &["8003"],
        &["8004"],
        &["8004", "7040"],
        &["8006"],
        &["8006", "22", "10", "21"],
        &["8006", "10"],
        &["8010"],
        &["8010", "8011"],
        &["8013"],
        &["8017"],
        &["8017", "8019"],
        &["8018"],
        &["8018", "8019"],
    ] {
        assert!(is_key_qualifier_sequence(valid), "{valid:?}");
    }
    for invalid in [
        &[][..],
        &["10"],
        &["01", "21", "10"],
        &["01", "22", "235"],
        &["01", "235", "10"],
        &["01", "10", "10"],
        &["00", "10"],
        &["414", "254", "7040"],
        &["415"],
        &["8020"],
        &["99"],
    ] {
        assert!(!is_key_qualifier_sequence(invalid), "{invalid:?}");
    }
}

#[test]
fn there_are_sixteen_primary_keys() {
    let keys: Vec<&str> = dict::entries()
        .iter()
        .filter(|entry| entry.dl_key().is_some())
        .map(AiEntry::ai)
        .collect();
    assert_eq!(
        keys,
        [
            "00", "01", "253", "255", "401", "402", "414", "415", "417", "8003", "8004", "8006",
            "8010", "8013", "8017", "8018"
        ]
    );
}

// ---- values -----------------------------------------------------------------------------

#[test]
fn values_are_percent_decoded_then_checked() {
    assert_conformant(
        "https://a/01/12312312312333/22/ABC%2d123?99=ABC&98=XYZ%2f987",
        &[
            ("01", "12312312312333"),
            ("22", "ABC-123"),
            ("99", "ABC"),
            ("98", "XYZ/987"),
        ],
        "011231231231233322ABC-123|99ABC|98XYZ/987",
        "https://id.gs1.org/01/12312312312333/22/ABC-123?98=XYZ%2F987&99=ABC",
    );
    // `+` is a literal in the path
    assert_conformant(
        "https://a/01/12312312312333/10/A+B",
        &[("01", "12312312312333"), ("10", "A+B")],
        "011231231231233310A+B",
        "https://id.gs1.org/01/12312312312333/10/A%2BB",
    );
    // an escape that is no escape stays literal
    assert_conformant(
        "https://a/01/12312312312333/10/A%4gB",
        &[("01", "12312312312333"), ("10", "A%4gB")],
        "011231231231233310A%4gB",
        "https://id.gs1.org/01/12312312312333/10/A%254gB",
    );
    // `+` is a space in the query string, outside CSET 82
    let dl = link("https://a/01/12312312312333?99=A+B");
    assert_eq!(
        dl.issues,
        [
            "AI (99) value 'A B': a non-CSET 82 character was found where a CSET 82 character \
             is expected (GenSpecs 7.11, Table 7-20; GS1 Barcode Syntax Tests: cset82)"
        ]
    );
    assert_eq!(dl.element_string, None);
}

#[test]
fn an_empty_or_nul_value_is_an_issue() {
    let dl = link("https://a/01/12312312312333/10/");
    assert_eq!(
        dl.issues,
        [wire(IssueCode::EmptyValue, "AI (10) has an empty value")]
    );
    assert_eq!(dl.element_string, None);
    let dl = link("https://a/01/12312312312333?99=");
    assert_eq!(
        dl.issues,
        [wire(IssueCode::EmptyValue, "AI (99) has an empty value")]
    );
    for (uri, ai, raw) in [
        (
            "https://a/01/12312312312333?99=ABC%00DEF",
            "99",
            "ABC%00DEF",
        ),
        ("https://a/01/12312312312333/10/A%00B", "10", "A%00B"),
    ] {
        let dl = link(uri);
        assert_eq!(
            dl.issues,
            [wire(
                IssueCode::DlDecodedNul,
                &format!("AI ({ai}) value '{raw}': percent-decoding gives a NUL character")
            )],
            "{uri}"
        );
        // the element is dropped: no AI value holds a NUL
        assert_eq!(pairs(&dl), [("01", "12312312312333")], "{uri}");
    }
}

#[test]
fn an_attribute_value_that_fails_its_checks_is_an_issue() {
    let dl = link("https://a/8004/9520614141234567?01=2112345678900");
    assert_eq!(dl.issues, value_issues("01", "2112345678900"));
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
    assert_eq!(dl.element_string, None);
    let dl = link("https://a/01/12312312312333/22/ABC%2d123?99=ABC&98=XYZ+987");
    assert_eq!(dl.issues, value_issues("98", "XYZ 987"));
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
}

#[test]
fn the_uris_form_is_checked_and_leaves_its_data_readable() {
    // `<` and `>` are CSET 82 characters but no URI characters
    for c in ['<', '>', '{', '}', '\\', '^', '`'] {
        let uri = format!("https://a/01/12312312312333/10/A{c}B");
        let dl = link(&uri);
        assert_eq!(
            dl.issues.first(),
            Some(&wire(
                IssueCode::DlIllegalCharacter,
                &format!("the URI contains {c:?}, a character outside the URI character set")
            )),
            "{uri}"
        );
        let in_cset82 = matches!(c, '<' | '>');
        assert_eq!(dl.issues.len(), if in_cset82 { 1 } else { 2 }, "{uri}");
        assert_eq!(dl.element_string.is_some(), in_cset82, "{uri}");
    }
    let dl = link("https://a/01/12312312312333/10/A<B");
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/12312312312333/10/A%3CB")
    );
    for (host, c) in [
        ("[fe80::1%25lo]", '%'),
        ("$a", '$'),
        ("a$", '$'),
        ("a_b", '_'),
    ] {
        let uri = format!("https://{host}/01/12312312312333");
        let dl = link(&uri);
        assert_eq!(
            dl.issues,
            [wire(
                IssueCode::DlIllegalDomain,
                &format!("the host '{host}' contains {c:?}, which a domain name does not hold")
            )],
            "{uri}"
        );
        assert_eq!(
            dl.canonical.as_deref(),
            Some("https://id.gs1.org/01/12312312312333"),
            "{uri}"
        );
    }
}

#[test]
fn a_trailing_slash_is_read_with_an_issue() {
    for uri in [
        "https://a/stem/00/006141411234567890/",
        "https://a/stem/00/006141411234567890/?99=ABC",
    ] {
        let dl = link(uri);
        assert_eq!(
            dl.issues,
            [wire(IssueCode::DlTrailingSlash, "the path ends with '/'")],
            "{uri}"
        );
        assert_eq!(
            pairs(&dl).first(),
            Some(&("00", "006141411234567890")),
            "{uri}"
        );
        assert!(dl.element_string.is_some(), "{uri}");
        assert!(dl.canonical.is_some(), "{uri}");
    }
    // an empty qualifier value is no trailing slash
    let dl = link("https://a/01/12312312312333/10/");
    assert_eq!(
        dl.issues,
        [wire(IssueCode::EmptyValue, "AI (10) has an empty value")]
    );
}

// ---- the legacy option ------------------------------------------------------------------

#[test]
fn the_legacy_option_reads_a_short_gtin_with_an_issue() {
    for (uri, written, gtin) in [
        (
            "https://a/01/2112345678900",
            "2112345678900",
            "02112345678900",
        ),
        (
            "https://a/01/416000336108",
            "416000336108",
            "00416000336108",
        ),
        ("https://a/01/02345673", "02345673", "00000002345673"),
        (
            "https://brand.example.com/some-extra/pathinfo/01/9520123456788",
            "9520123456788",
            "09520123456788",
        ),
    ] {
        assert_plain(uri);
        let dl = legacy_link(uri);
        assert_eq!(
            dl.issues,
            [wire(
                IssueCode::DlLegacyShortGtin,
                &format!(
                    "AI (01) value '{written}': a GTIN of {} digits, read as '{gtin}' by the \
                     legacy option: the URI states a GTIN in 14 digits",
                    written.len()
                )
            )],
            "{uri}"
        );
        assert_eq!(dl.gtin.as_deref(), Some(gtin), "{uri}");
        assert_eq!(dl.element_string, Some(format!("01{gtin}")), "{uri}");
        assert_eq!(
            dl.canonical,
            Some(format!("https://id.gs1.org/01/{gtin}")),
            "{uri}"
        );
    }
    // in the query string too
    let dl = legacy_link("https://a/8004/9520614141234567?01=02345673");
    assert_eq!(
        pairs(&dl),
        [("8004", "9520614141234567"), ("01", "00000002345673")]
    );
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
    // a GTIN-14 is unaffected
    let dl = legacy_link("https://a/8004/9520614141234567?01=09521234543213");
    assert_eq!(dl.issues, Vec::<String>::new());
    let dl = legacy_link("https://example.com/01/9520123456788?3103=000195&3922=0299&17=201225");
    assert_eq!(
        dl.element_string.as_deref(),
        Some(es("0109520123456788310300019539220299|17201225").as_str())
    );
}

#[test]
fn the_legacy_option_reads_the_convenience_alphas_with_an_issue() {
    let alpha = |segment: &str, ai: &str| {
        wire(
            IssueCode::DlLegacyAlpha,
            &format!(
                "path segment '{segment}' is the convenience alpha of AI ({ai}), read by the \
                 legacy option: the URI names AIs by their digits"
            ),
        )
    };
    let dl = legacy_link("https://a/gtin/12312312312333");
    assert_eq!(dl.issues, [alpha("gtin", "01")]);
    assert_eq!(pairs(&dl), [("01", "12312312312333")]);
    let dl = legacy_link("https://a/gtin/12312312312333/ser/ABC123");
    assert_eq!(dl.issues, [alpha("gtin", "01"), alpha("ser", "21")]);
    assert_eq!(
        dl.element_string.as_deref(),
        Some("011231231231233321ABC123")
    );
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/12312312312333/21/ABC123")
    );
    let dl = legacy_link("https://a/sscc/006141411234567890");
    assert_eq!(pairs(&dl), [("00", "006141411234567890")]);
    // an alpha outside the table, a prefix of one: no AI
    assert_eq!(parse("https://a/zzz/12312312312333", true), None);
    assert_eq!(parse("https://a/cps/12312312312333", true), None);
    assert!(CONVENIENCE_ALPHAS.is_sorted_by_key(|(alpha, _)| *alpha));
    for (alpha, ai) in CONVENIENCE_ALPHAS {
        assert!(dict::lookup(ai).is_some(), "{alpha} → {ai}");
    }
}

// ---- compressed URIs --------------------------------------------------------------------

#[test]
fn a_compressed_uri_is_recognised_and_left_unverified() {
    for (uri, segment) in [
        (
            "https://example.com/eh30164596f40c0e5cbe991a83",
            "eh30164596f40c0e5cbe991a83",
        ),
        (
            "https://example.com/exMBZFlvQMDly-mRqD",
            "exMBZFlvQMDly-mRqD",
        ),
        (
            "https://example.com/stem/exMBZFlvQMDly-mRqD?linkType=all",
            "exMBZFlvQMDly-mRqD",
        ),
    ] {
        let dl = link(uri);
        assert_eq!(
            dl,
            DigitalLink {
                issues: vec![wire(
                    IssueCode::DlCompressed,
                    &format!(
                        "the final path segment '{segment}' is a compressed GS1 Digital Link URI \
                         (an EPC binary string, header 0x30): the scanner does not decompress \
                         it, so its identifiers are not verified"
                    )
                )],
                compressed: true,
                ..DigitalLink::default()
            },
            "{uri}"
        );
    }
    for uri in [
        "https://example.com/explore",
        "https://example.com/exhibition",
        "https://example.com/excellent-products-catalogue",
        "https://example.com/eh3016",
        "https://example.com/eh000000000000000000000000",
        "https://example.com/EH30164596F40C0E5CBE991A83",
        "https://example.com/eh30164596f40c0e5cbe991a8",
        "https://example.com/eh30164596f40c0e5cbe991a83/",
    ] {
        assert_plain(uri);
    }
}

// ---- conversion -------------------------------------------------------------------------

/// A stem, the elements, and the URI generated from them.
type GenerationCase = (
    &'static str,
    &'static [(&'static str, &'static str)],
    Option<&'static str>,
);

/// Generation cases of the reference engine, rewritten with this module's query order.
const GENERATION_CASES: &[GenerationCase] = &[
    (
        CANONICAL_STEM,
        &[("01", "12312312312326"), ("21", "abc123")],
        Some("https://id.gs1.org/01/12312312312326/21/abc123"),
    ),
    (
        "https://example.com",
        &[("01", "12312312312326"), ("21", "abc123")],
        Some("https://example.com/01/12312312312326/21/abc123"),
    ),
    (
        "https://example.com/",
        &[("01", "12312312312326")],
        Some("https://example.com/01/12312312312326"),
    ),
    (
        "https://example.com",
        &[
            ("01", "12312312312326"),
            ("22", "ABC"),
            ("10", "DEF"),
            ("21", "GHI"),
            ("95", "INT"),
        ],
        Some("https://example.com/01/12312312312326/22/ABC/10/DEF/21/GHI?95=INT"),
    ),
    // the key need not come first, the qualifiers take their order
    (
        "https://example.com",
        &[
            ("21", "XYZ"),
            ("01", "12312312312333"),
            ("10", "ABC123"),
            ("99", "XYZ"),
        ],
        Some("https://example.com/01/12312312312333/10/ABC123/21/XYZ?99=XYZ"),
    ),
    // `+` is escaped in both places
    (
        "https://example.com",
        &[
            ("01", "12312312312333"),
            ("10", "ABC+123"),
            ("99", "XYZ+QWERTY"),
        ],
        Some("https://example.com/01/12312312312333/10/ABC%2B123?99=XYZ%2BQWERTY"),
    ),
    // the first primary key wins, the others are attributes in lexical order
    (
        "https://example.com",
        &[
            ("8017", "795260646688514634"),
            ("99", "000001"),
            ("253", "9526064000028000001"),
        ],
        Some("https://example.com/8017/795260646688514634?253=9526064000028000001&99=000001"),
    ),
    (
        "https://example.com",
        &[
            ("98", "ABC"),
            ("253", "9526064000028000001"),
            ("99", "000001"),
            ("8017", "795260646688514634"),
        ],
        Some(
            "https://example.com/253/9526064000028000001?8017=795260646688514634&98=ABC&99=000001",
        ),
    ),
    (
        "https://example.com",
        &[
            ("253", "9526064000028000001"),
            ("99", "000001"),
            ("01", "12312312312326"),
            ("10", "DEF"),
            ("95", "INT"),
        ],
        Some(
            "https://example.com/253/9526064000028000001?01=12312312312326&10=DEF&95=INT&99=000001",
        ),
    ),
    // repeated elements are written once
    (
        "https://example.com",
        &[
            ("01", "12312312312326"),
            ("01", "12312312312326"),
            ("10", "ABC123"),
            ("10", "ABC123"),
            ("99", "XYZ789"),
            ("99", "XYZ789"),
        ],
        Some("https://example.com/01/12312312312326/10/ABC123?99=XYZ789"),
    ),
    (
        "https://example.com",
        &[
            ("8010", "0200"),
            ("3133", "333333"),
            ("3300", "000000"),
            ("99", "57"),
            ("3133", "333333"),
            ("3300", "000000"),
            ("01", "04065093955756"),
            ("10", "0"),
            ("3133", "333333"),
            ("3300", "000000"),
            ("01", "04065093955756"),
        ],
        Some("https://example.com/8010/0200?01=04065093955756&10=0&3133=333333&3300=000000&99=57"),
    ),
    // no primary key
    ("https://example.com", &[("99", "XYZ789")], None),
    // an AI no attribute may be
    (
        "https://example.com",
        &[
            ("01", "12312312312326"),
            ("99", "000001"),
            ("8200", "http://example.com"),
            ("95", "INT"),
        ],
        None,
    ),
    // (22) goes in the path, so (235) cannot be an attribute
    (
        "https://example.com",
        &[
            ("01", "12312312312326"),
            ("235", "TPX9526064"),
            ("99", "000001"),
            ("22", "ABC"),
            ("95", "INT"),
        ],
        None,
    ),
    (
        "https://example.com",
        &[
            ("01", "12312312312326"),
            ("22", "ABC"),
            ("10", "DEF"),
            ("99", "000001"),
            ("235", "TPX9526064"),
            ("95", "INT"),
        ],
        None,
    ),
    // (10) wins the tie with (235) in lexical order
    (
        "https://example.com",
        &[("01", "12312312312326"), ("235", "ABC"), ("10", "DEF")],
        None,
    ),
];

#[test]
fn generation_puts_the_longest_qualifier_sequence_in_the_path() {
    for (stem, data, expected) in GENERATION_CASES {
        assert_eq!(
            generate(&elements(data), stem).as_deref(),
            *expected,
            "{data:?}"
        );
    }
}

#[test]
fn a_uris_canonical_form_keeps_its_own_path() {
    // generation from the elements alone would put (10) in the path and refuse (235)
    let uri = "https://example.com/01/12312312312326/235/ABC?10=DEF";
    let dl = link(uri);
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/12312312312326/235/ABC?10=DEF")
    );
    assert_eq!(generate(&dl.elements, CANONICAL_STEM), None);
}

#[test]
fn a_canonical_uri_converts_to_its_element_string_and_back() {
    for uri in [
        "https://id.gs1.org/01/09520123456788/22/2A/10/ABC123/21/12345XYZ",
        "https://example.com/stem/01/09520123456788/10/ABC1/21/12345?17=180426",
        "https://example.com/01/09520123456788?3103=000195&3922=0299&17=201225",
        "https://id.gs1.org/00/195201234567891232?02=09520123456788&37=25&10=ABC123",
        "https://id.gs1.org/414/9520123456788/254/32a%2Fb",
        "https://example.com/8004/9520614141234567?01=09520123456788",
        "https://a/8018/123456789012345675/8019/123",
    ] {
        let dl = link(uri);
        let canon = dl.canonical.clone().unwrap_or_else(|| panic!("{uri}"));
        let element_string = dl.element_string.clone().unwrap_or_else(|| panic!("{uri}"));
        let data = parse_element_string(&element_string);
        assert_eq!(data.issues, Vec::<String>::new(), "{uri}");
        assert_eq!(data.elements, dl.elements, "{uri}");
        assert_eq!(
            generate(&data.elements, CANONICAL_STEM),
            Some(canon.clone()),
            "{uri}"
        );
        // the canonical form reads back to itself, with the same elements: its data
        // attributes in the lexical order of their AIs
        let again = link(&canon);
        assert_eq!(again.canonical, Some(canon), "{uri}");
        let sorted = |elements: &[Gs1Element]| {
            let mut pairs: Vec<(String, String)> = elements
                .iter()
                .map(|e| (e.ai.clone(), e.value.clone()))
                .collect();
            pairs.sort();
            pairs
        };
        assert_eq!(sorted(&again.elements), sorted(&dl.elements), "{uri}");
    }
}

/// The characters of CSET 82, the set of most AI values.
const CSET82: &str =
    "!\"%&'()*+,-./0123456789:;<=>?ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";

fn cset82(max: usize) -> impl Strategy<Value = String> {
    proptest::collection::vec(
        proptest::sample::select(CSET82.chars().collect::<Vec<_>>()),
        1..=max,
    )
    .prop_map(|chars| chars.into_iter().collect())
}

proptest! {
    #[test]
    fn escaped_values_round_trip_through_the_uri(
        body in "[0-9]{13}",
        lot in cset82(20),
        serial in cset82(20),
        extra in cset82(30),
    ) {
        let check = check_digit_of(&body).unwrap_or('0');
        let gtin = format!("{body}{check}");
        let mut uri = format!("https://example.com/01/{gtin}/10/");
        escape_into(&lot, Place::Path, &mut uri);
        uri.push_str("/21/");
        escape_into(&serial, Place::Path, &mut uri);
        uri.push_str("?99=");
        escape_into(&extra, Place::Query, &mut uri);
        let dl = link(&uri);
        prop_assert_eq!(&dl.issues, &Vec::<String>::new());
        prop_assert_eq!(
            pairs(&dl),
            vec![("01", gtin.as_str()), ("10", lot.as_str()), ("21", serial.as_str()),
                 ("99", extra.as_str())]
        );
        let canon = dl.canonical.clone().unwrap_or_default();
        let again = link(&canon);
        prop_assert_eq!(again.canonical, Some(canon));
        prop_assert_eq!(&again.elements, &dl.elements);
        let data = parse_element_string(&dl.element_string.clone().unwrap_or_default());
        prop_assert_eq!(&data.elements, &dl.elements);
    }

    #[test]
    fn a_canonical_form_is_conformant_and_reads_back_to_itself(
        stem in "(/[a-z0-9]{1,4}){0,2}",
        key in proptest::option::of(
            "/(01/09520123456788|00/006141411234567890|414/9520123456788|gtin/09520123456788)"
        ),
        tail in "(/(10|21|22|235|254|99|17|01|8020|gtin|lot|[0-9A-Za-z%+~<]{0,6})){0,6}",
        query in proptest::option::of("[0-9A-Za-z=&;%+]{0,24}"),
        legacy in any::<bool>(),
    ) {
        let uri = format!(
            "https://example.com{stem}{}{tail}{}",
            key.unwrap_or_default(),
            query.map(|q| format!("?{q}")).unwrap_or_default()
        );
        if let Some(dl) = parse(&uri, legacy) {
            prop_assert_eq!(dl.element_string.is_some(), dl.canonical.is_some());
            if dl.issues.is_empty() {
                prop_assert!(dl.canonical.is_some(), "{} has no issue and no canonical form", uri);
            }
            if dl.compressed {
                prop_assert!(dl.elements.is_empty());
            }
            if let Some(canon) = dl.canonical {
                let again = parse(&canon, false);
                prop_assert_eq!(
                    again.as_ref().map(|again| again.issues.clone()),
                    Some(Vec::new()),
                    "{} → {}", uri, canon
                );
                prop_assert_eq!(again.and_then(|again| again.canonical), Some(canon));
            }
        }
    }
}

// ---- escapes ----------------------------------------------------------------------------

#[test]
fn percent_decoding_follows_the_place_of_the_value() {
    for (raw, path, query) in [
        ("", "", ""),
        ("test", "test", "test"),
        ("+", "+", " "),
        ("%20", " ", " "),
        ("%20AB", " AB", " AB"),
        ("A%20B", "A B", "A B"),
        ("AB%20", "AB ", "AB "),
        ("ABC%2", "ABC%2", "ABC%2"),
        ("ABCD%", "ABCD%", "ABCD%"),
        ("%4", "%4", "%4"),
        ("A%20%20B", "A  B", "A  B"),
        ("A%01B", "A\u{1}B", "A\u{1}B"),
        ("A%4FB", "AOB", "AOB"),
        ("A%4fB", "AOB", "AOB"),
        ("%2B", "+", "+"),
        ("A%4gB", "A%4gB", "A%4gB"),
        ("A%4GB", "A%4GB", "A%4GB"),
        ("A%g4B", "A%g4B", "A%g4B"),
        ("A%G4B", "A%G4B", "A%G4B"),
        ("A%C3%A9B", "A\u{e9}B", "A\u{e9}B"),
        // a byte that is not UTF-8 is no character of any AI set
        ("A%ffB", "A\u{fffd}B", "A\u{fffd}B"),
        ("A%00B", "A\0B", "A\0B"),
    ] {
        assert_eq!(percent_decode(raw, Place::Path), path, "{raw}");
        assert_eq!(percent_decode(raw, Place::Query), query, "{raw}");
    }
}

#[test]
fn escaping_keeps_the_unreserved_characters_only() {
    let escaped = |value: &str, place: Place| {
        let mut out = String::new();
        escape_into(value, place, &mut out);
        out
    };
    for (value, path, query) in [
        ("", "", ""),
        (
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~",
        ),
        (
            "!\"#%&'()*+,/:;<=>?",
            "%21%22%23%25%26%27%28%29%2A%2B%2C%2F%3A%3B%3C%3D%3E%3F",
            "%21%22%23%25%26%27%28%29%2A%2B%2C%2F%3A%3B%3C%3D%3E%3F",
        ),
        (" ", "%20", "+"),
        (" AB", "%20AB", "+AB"),
        ("A B", "A%20B", "A+B"),
        ("AB ", "AB%20", "AB+"),
        ("A  B", "A%20%20B", "A++B"),
        ("\u{e9}", "%C3%A9", "%C3%A9"),
    ] {
        assert_eq!(escaped(value, Place::Path), path, "{value}");
        assert_eq!(escaped(value, Place::Query), query, "{value}");
        assert_eq!(percent_decode(path, Place::Path), value, "{value}");
        assert_eq!(percent_decode(query, Place::Query), value, "{value}");
    }
}
