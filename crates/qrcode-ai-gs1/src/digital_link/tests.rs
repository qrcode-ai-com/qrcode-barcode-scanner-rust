//! GS1 Digital Link URI Syntax 1.7.0: recognition, the checks of a URI, the conversion both
//! ways, and the escapes. The vectors of the GS1 Syntax Engine's `dl.c` unit tests are
//! rewritten here with this module's semantics where the two differ: a primary key whose
//! value fails its checks makes the URL a plain URL (the reference reports an error), a
//! trailing slash is read with an issue (the reference refuses the URI), the scheme is
//! compared in any case (the reference takes four spellings), an invalid escape is an issue
//! of the URI's form (the reference keeps it literal without one), an SGTIN-96 compressed
//! path is decompressed with its keys unverified (the reference does not decompress), and
//! generated query attributes
//! are in the lexical order of their AIs (4.12; the reference keeps the predefined-length
//! ones first). Query parameters are separated by `&` or `;`, as the grammar of URI Syntax
//! 1.7.0 §4.11 allows (the reference separates them by `&` only). A primary key of four digits
//! and nothing after them is no Digital Link key (§6.1.1; the reference reads and writes one).
//!
//! The reference's test GTINs, 12312312312333 and 12312312312326, are Restricted Circulation
//! Numbers (GS1 Prefix 23 after the indicator digit, Table 1-4), which no AI may carry
//! (General Specifications 1.2.2.2.1), a rule the reference does not check: they are 19523123123336 and
//! 19523123123329 here, GTINs under GS1 Prefix 952, kept for examples.

use proptest::prelude::*;

use super::*;
use crate::parse_element_string;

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

/// The issue of a `%` that two hexadecimal digits do not follow.
fn escape_issue(escape: &str) -> String {
    wire(
        IssueCode::DlInvalidEscape,
        &format!(
            "the URI contains '{escape}', a '%' that two hexadecimal digits do not follow: the \
             value keeps it as written"
        ),
    )
}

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
        // the scheme and the host in any case (RFC 3986 §3.1, §3.2.2; RFC 5234 §2.3)
        "Https://ID.GS1.org/01/09520123456788",
        "hTtP://Example.Com/01/09520123456788",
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
        let uri = format!("https://{host}/01/19523123123336");
        assert_conformant(
            &uri,
            &[("01", "19523123123336")],
            "0119523123123336",
            "https://id.gs1.org/01/19523123123336",
        );
    }
}

#[test]
fn a_url_without_a_valid_primary_key_is_a_plain_url() {
    for uri in [
        "",
        "not a url",
        "ftp://example.com/01/09520123456788",
        "https:/example.com/01/09520123456788",
        "http://",
        "http:///",
        "http://a",
        "http://a/",
        "http://a/b",
        "http://a/b/",
        "https://00/006141411234567890",
        "https://example.com/",
        // an http(s) URI with an empty host is invalid (RFC 9110 §4.2.1), whatever its path
        "https:///01/09520123456788",
        "http:///2024/01/09520123456788",
        // the host ends at the first `/`, `?` or `#` (RFC 3986 §3.2): no path follows it
        "https://example.com?u=/01/09520123456788",
        "https://example.com?/01/09520123456788",
        "https://example.com#/01/09520123456788",
        "https://example.com#frag/01/09520123456788",
        // a check digit, a length, a character, a decoded NUL: the key value fails its checks
        "https://example.com/01/09520123456789",
        "https://example.com/2024/01/09520123456789",
        "https://a/01/2112345678900",
        "https://a/01/19523123123336<bad",
        "https://a/01/1231231231233%003",
        "https://a/253/1231231231232TEST56789012345678",
        "https://blog.example.com/2026/01/20261205-news",
        // a segment that names no AI stops the walk from the end
        "https://example.com/01/09520123456788/89/ABC123?99=XYZ",
        "https://example.com/0123/456789012340123",
        "https://example.com/2024/01/15/post",
        "https://a/01//19523123123336",
        "https://example.com/01/09520123456788/foo",
        "https://example.com/01/09520123456788/10",
        // the convenience alphas are read only by the legacy option
        "https://a/gtin/19523123123336",
        "https://a/gtin/19523123123336/ser/ABC123",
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
        "https://a/stem/01/19523123123336/22/TEST/10/ABC/21/XYZ",
        &[
            ("01", "19523123123336"),
            ("22", "TEST"),
            ("10", "ABC"),
            ("21", "XYZ"),
        ],
        "011952312312333622TEST|10ABC|21XYZ",
        "https://id.gs1.org/01/19523123123336/22/TEST/10/ABC/21/XYZ",
    );
}

#[test]
fn a_path_that_looks_like_a_free_text_key_is_a_digital_link() {
    // (401), (8004) and (8010) take any value of their set that starts with four digits and
    // goes on: nothing tells these paths from a Digital Link, as the standard reads them
    assert_conformant(
        "https://example.com/reports/8004/2024-q3",
        &[("8004", "2024-q3")],
        "80042024-q3",
        "https://id.gs1.org/8004/2024-q3",
    );
    assert_conformant(
        "https://blog.example.com/archive/401/2024-recap",
        &[("401", "2024-recap")],
        "4012024-recap",
        "https://id.gs1.org/401/2024-recap",
    );
    assert_conformant(
        "https://example.com/catalogue/8010/2024-Q3",
        &[("8010", "2024-Q3")],
        "80102024-Q3",
        "https://id.gs1.org/8010/2024-Q3",
    );
    // five digits: a company prefix of four and a reference of one
    assert_conformant(
        "https://example.com/401/20245",
        &[("401", "20245")],
        "40120245",
        "https://id.gs1.org/401/20245",
    );
    // three digits do not make a company prefix
    assert_plain("https://example.com/reports/8004/202-q3");
}

/// The reason of a primary key of four digits and nothing after them.
fn short_key(ai: &str, raw: &str) -> DigitalLinkRefusal {
    DigitalLinkRefusal::KeyValueRefused {
        ai: ai.to_owned(),
        issue: format!(
            "AI ({ai}) value '{raw}' is four digits and nothing after them: the key of a \
             Digital Link path starts with four digits and holds at least one more character \
             (DL URI Syntax 1.7.0 §6.1.1)"
        ),
    }
}

#[test]
fn a_path_that_ends_in_a_year_is_a_plain_url() {
    // §6.1.1: RE1 asks a key value for `\d{4}[^\/]+`, and a URI it does not match is no
    // uncompressed Digital Link URI: an archive page of a year is a web address
    for (uri, ai, raw) in [
        ("https://example.com/401/2024", "401", "2024"),
        ("https://example.com/8004/2024", "8004", "2024"),
        ("https://example.com/8010/2024", "8010", "2024"),
        ("https://blog.example.com/archive/401/2024", "401", "2024"),
        // the value is judged alone: neither a trailing slash, nor a query string, nor a
        // qualifier, nor an escape makes the reference it lacks
        ("https://example.com/401/2024/", "401", "2024"),
        ("https://example.com/8004/2024?page=2", "8004", "2024"),
        ("https://example.com/8004/2024?17=271231", "8004", "2024"),
        ("https://example.com/8004/2024#top", "8004", "2024"),
        ("https://example.com/8010/2024/8011/123", "8010", "2024"),
        ("https://example.com/8004/202%34", "8004", "202%34"),
    ] {
        assert_plain(uri);
        assert_eq!(parse(uri, true), None, "{uri}: the legacy option");
        assert_eq!(refusal(uri, false), Some(short_key(ai, raw)), "{uri}");
    }
    // the values of the AI keep their own reasons
    assert_eq!(
        refusal("https://example.com/8004/202", false),
        Some(refused_key("8004", "202"))
    );
    // the walk goes on to the key before it, as RE1 does
    let dl = link("https://example.com/01/09520123456788/401/2024");
    assert_eq!(
        dl.issues,
        [wire(
            IssueCode::DlKeyQualifiers,
            &format!("AI (01) does not take (401) in the path in this order: {GTIN_RULE}")
        )]
    );
    // the same four digits as a data attribute, or in an element string, are read as the
    // dictionary reads them: only a path has to be told from a web address
    assert_conformant(
        "https://example.com/01/09520123456788?8004=2024",
        &[("01", "09520123456788"), ("8004", "2024")],
        "010952012345678880042024",
        "https://id.gs1.org/01/09520123456788?8004=2024",
    );
    for ai in ["401", "8004", "8010"] {
        let data = parse_element_string(&format!("{ai}2024"));
        assert_eq!(data.issues, Vec::<String>::new(), "({ai})");
        // and no URI is written that would read back as a plain URL
        assert_eq!(generate(&data.elements, CANONICAL_STEM), None, "({ai})");
        let data = parse_element_string(&format!("{ai}20245"));
        assert_eq!(
            generate(&data.elements, CANONICAL_STEM),
            Some(format!("https://id.gs1.org/{ai}/20245")),
            "({ai})"
        );
    }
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
        "https://a/01/19523123123336/235/TEST",
        &[("01", "19523123123336"), ("235", "TEST")],
        "0119523123123336235TEST",
        "https://id.gs1.org/01/19523123123336/235/TEST",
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
fn ampersands_and_semicolons_separate_parameters_and_empty_ones_are_skipped() {
    let expected = [
        ("01", "09520123456788"),
        ("17", "271231"),
        ("3103", "000500"),
    ];
    for uri in [
        "https://example.com/01/09520123456788?17=271231&3103=000500",
        "https://example.com/01/09520123456788?&&17=271231&&3103=000500&&",
        // `queryStringDelim = "&" / ";"` (URI Syntax 1.7.0 §4.11): either, or both mixed
        "https://example.com/01/09520123456788?17=271231;3103=000500",
        "https://example.com/01/09520123456788?17=271231;&3103=000500",
        "https://example.com/01/09520123456788?;17=271231&;3103=000500;",
        "https://example.com/01/09520123456788?;;17=271231;;3103=000500;;",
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
    // a `;` inside a value is escaped, `%3B`, as the canonical form writes it (CSET 82
    // holds it): the URI reads back to the same value
    assert_conformant(
        "https://example.com/01/09520123456788?99=A%3BB",
        &[("01", "09520123456788"), ("99", "A;B")],
        "010952012345678899A;B",
        "https://id.gs1.org/01/09520123456788?99=A%3BB",
    );
    // a bare `;` ends the value: what follows is a parameter of its own, here no AI
    let dl = link("https://example.com/01/09520123456788?99=A;B");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(pairs(&dl), [("01", "09520123456788"), ("99", "A")]);
    assert_eq!(dl.ignored, ["B"]);
    // the elements of a `;`-separated query string convert back with `&`
    let dl = link("https://example.com/01/09520123456788?3103=000500;17=271231;src=mail");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.ignored, ["src=mail"]);
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/09520123456788?17=271231&3103=000500")
    );
}

#[test]
fn parameters_that_are_no_ai_are_ignored_and_listed() {
    let ais = [("01", "19523123123336"), ("99", "ABC"), ("98", "XYZ")];
    for (uri, ignored) in [
        (
            "https://a/01/19523123123336?99=ABC&unknown=666&98=XYZ",
            &["unknown=666"][..],
        ),
        (
            "https://a/01/19523123123336?unknown=666&99=ABC&98=XYZ",
            &["unknown=666"][..],
        ),
        (
            "https://a/01/19523123123336?99=ABC&singleton&98=XYZ",
            &["singleton"][..],
        ),
        (
            "https://a/01/19523123123336?singleton1&unknown1=555&99=ABC&singleton2&98=XYZ&23P=1",
            &["singleton1", "unknown1=555", "singleton2", "23P=1"][..],
        ),
        ("https://a/01/19523123123336?99=ABC&98=XYZ#f=1", &[][..]),
    ] {
        assert_conformant(
            uri,
            &ais,
            "011952312312333699ABC|98XYZ",
            "https://id.gs1.org/01/19523123123336?98=XYZ&99=ABC",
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
    let dl = link("https://a/01/19523123123336?99=ABC&999=faux");
    assert_eq!(dl.issues, [unknown("999")]);
    assert_eq!(pairs(&dl), [("01", "19523123123336"), ("99", "ABC")]);
    assert_eq!(dl.element_string, None);
    assert_eq!(dl.canonical, None);
    let dl = link("https://example.com/01/09520123456788?99=XYZ&89=ABC123");
    assert_eq!(dl.issues, [unknown("89")]);
    // without `=` too
    let dl = link("https://a/01/19523123123336?999&99=ABC");
    assert_eq!(dl.issues, [unknown("999")]);
    assert_eq!(pairs(&dl), [("01", "19523123123336"), ("99", "ABC")]);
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
        ("https://a/01/19523123123336/10/A?10=B", "10"),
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
    let dl = link("https://a/01/19523123123336/10/A?10=B");
    assert_eq!(
        pairs(&dl),
        [("01", "19523123123336"), ("10", "A"), ("10", "B")]
    );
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
    let dl = link("https://a/01/19523123123336/99/ABC");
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
    assert_eq!(
        dl.requisites,
        [wire(
            IssueCode::RequiredAiMissing,
            "AI (10) requires one of (01), (02), (03), (8006), (8026): none is in this symbol; \
             another symbol on the same item may carry it"
        )]
    );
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
    assert_eq!(
        dl.issues,
        [
            wire(
                IssueCode::DlKeyQualifiers,
                "AI (415) lacks a key qualifier its path requires: it takes (8020)"
            ),
            wire(
                IssueCode::DlNotAnAttribute,
                "AI (8020) is not permitted as a data attribute in the query string"
            ),
        ]
    );
    assert_eq!(dl.requisites, Vec::<String>::new());
    // and an element string of the key alone has no Digital Link URI
    assert_eq!(
        generate(&elements(&[("415", "9520123456788")]), CANONICAL_STEM),
        None
    );
}

#[test]
fn a_payment_slip_gln_in_the_query_string_keeps_its_requisite() {
    // the payment reference (8020) a payment slip GLN (415) lacks is a key-qualifier issue,
    // not a requisite, only when (415) is the path's key; as a data attribute of another key,
    // (415) keeps its requisite
    let dl = link("https://example.com/01/09520123456788?415=9520123456788");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(
        dl.requisites,
        [wire(
            IssueCode::RequiredAiMissing,
            "AI (415) requires (8020): none is in this symbol; another symbol on the same item \
             may carry it"
        )]
    );
}

#[test]
fn the_payment_reference_qualifies_the_payment_slip_key_alone() {
    // the premise of the equivalence argued for allowed_qualifiers in
    // .cargo/mutants-dispositions.toml: (8020), the one required qualifier, is a key
    // qualifier of (415) only, and the only one (415) takes
    assert_eq!(REQUIRED_QUALIFIERS, [("415", "8020")]);
    let takers: Vec<&str> = dict::entries()
        .iter()
        .filter(|entry| {
            entry
                .dl_key()
                .unwrap_or_default()
                .iter()
                .any(|alternative| alternative.contains(&"8020"))
        })
        .map(AiEntry::ai)
        .collect();
    assert_eq!(takers, ["415"]);
    let alternatives = dict::lookup("415")
        .and_then(AiEntry::dl_key)
        .unwrap_or_default();
    assert_eq!(alternatives, [["8020"]]);
}

#[test]
fn an_attribute_belongs_in_the_path_where_the_keys_sequence_takes_it() {
    for (path, ai, belongs) in [
        (&["01"][..], "10", true),
        (&["01"], "235", true),
        (&["01", "10"], "22", true),
        (&["01", "10"], "21", true),
        (&["01", "22", "21"], "10", true),
        // already there, or the path's qualifiers fit no sequence that holds it
        (&["01", "10"], "10", false),
        (&["01", "235"], "10", false),
        (&["01", "21", "10"], "22", false),
        (&["01"], "99", false),
        (&["00"], "10", false),
        (&["414", "254"], "7040", false),
        (&["414"], "7040", true),
        // the required reference qualifies the payment slip key
        (&["415"], "8020", true),
        (&[], "10", false),
        (&["99"], "10", false),
    ] {
        assert_eq!(belongs_in_path(path, ai), belongs, "{path:?} + {ai}");
    }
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
        "https://a/01/19523123123336/22/ABC%2d123?99=ABC&98=XYZ%2f987",
        &[
            ("01", "19523123123336"),
            ("22", "ABC-123"),
            ("99", "ABC"),
            ("98", "XYZ/987"),
        ],
        "011952312312333622ABC-123|99ABC|98XYZ/987",
        "https://id.gs1.org/01/19523123123336/22/ABC-123?98=XYZ%2F987&99=ABC",
    );
    // `+` is a literal in the path, where the reference reads this vector without a word: the
    // value is its own, with the issue of a sign that §4.2 has the URI write as `%2B`
    let dl = link("https://a/01/19523123123336/10/A+B");
    assert_eq!(pairs(&dl), [("01", "19523123123336"), ("10", "A+B")]);
    assert_eq!(dl.issues, [unescaped_issue("10", "A+B", "'+' as '%2B'")]);
    assert_eq!(dl.element_string.as_deref(), Some("011952312312333610A+B"));
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/19523123123336/10/A%2BB")
    );
    assert_conformant(
        "https://a/01/19523123123336/10/A%2BB",
        &[("01", "19523123123336"), ("10", "A+B")],
        "011952312312333610A+B",
        "https://id.gs1.org/01/19523123123336/10/A%2BB",
    );
    // `+` is a space in the query string, outside CSET 82
    let dl = link("https://a/01/19523123123336?99=A+B");
    assert_eq!(
        dl.issues,
        [
            "AI (99) value 'A B': a non-CSET 82 character was found where a CSET 82 character \
             is expected (GenSpecs 7.11, Table 7-20; GS1 Barcode Syntax Tests: cset82)"
        ]
    );
    assert_eq!(dl.element_string, None);
}

/// The issue of a value whose signs the URI writes as they are.
fn unescaped_issue(ai: &str, raw: &str, signs: &str) -> String {
    format!(
        "AI ({ai}) value '{raw}': the URI must percent-encode {signs} (DL URI Syntax 1.7.0 §4.2)"
    )
}

#[test]
fn a_sign_the_uri_must_percent_encode_is_named_with_its_value() {
    // the signs of §4.2 that a path segment can hold as they are, each beside its escape
    for (sign, escape) in [
        ('&', "%26"),
        ('+', "%2B"),
        (',', "%2C"),
        ('!', "%21"),
        ('(', "%28"),
        (')', "%29"),
        ('*', "%2A"),
        ('\'', "%27"),
        (':', "%3A"),
        (';', "%3B"),
        ('=', "%3D"),
    ] {
        let value = format!("LOT{sign}1");
        let written = format!("https://example.com/01/09520123456788/10/{value}");
        let escaped = format!("https://example.com/01/09520123456788/10/LOT{escape}1");
        let canonical = format!("https://id.gs1.org/01/09520123456788/10/LOT{escape}1");
        let dl = link(&written);
        assert_eq!(
            dl.issues,
            [unescaped_issue(
                "10",
                &value,
                &format!("'{sign}' as '{escape}'")
            )],
            "{written}"
        );
        // the value, the element string and the URI to print are those of the escaped form
        let twin = link(&escaped);
        assert_eq!(twin.issues, Vec::<String>::new(), "{escaped}");
        assert_eq!(pairs(&dl), [("01", "09520123456788"), ("10", &*value)]);
        assert_eq!(pairs(&dl), pairs(&twin));
        assert_eq!(dl.gtin.as_deref(), Some("09520123456788"));
        assert_eq!(
            dl.element_string.as_deref(),
            Some(&*format!("010952012345678810{value}"))
        );
        assert_eq!(dl.element_string, twin.element_string);
        assert_eq!(dl.canonical.as_deref(), Some(&*canonical), "{written}");
        assert_eq!(dl.canonical, twin.canonical);
        assert_eq!(refusal(&written, false), None);
    }
    // the signs of one value are one issue, each sign once in the order it is met
    let dl = link("https://example.com/01/09520123456788/10/L(1)(2),3/21/A:B");
    assert_eq!(
        dl.issues,
        [
            unescaped_issue(
                "10",
                "L(1)(2),3",
                "'(' as '%28', ')' as '%29' and ',' as '%2C'"
            ),
            unescaped_issue("21", "A:B", "':' as '%3A'"),
        ]
    );
    // a value of the query string: `/` and `?` too, and `=` after the first
    for (raw, signs) in [
        ("XYZ/987", "'/' as '%2F'"),
        ("A?B", "'?' as '%3F'"),
        ("A=B", "'=' as '%3D'"),
        ("A(B", "'(' as '%28'"),
    ] {
        let dl = link(&format!("https://example.com/01/09520123456788?98={raw}"));
        assert_eq!(dl.issues, [unescaped_issue("98", raw, signs)], "{raw}");
        assert_eq!(pairs(&dl).get(1), Some(&("98", raw)));
        assert!(dl.canonical.is_some() && dl.element_string.is_some());
    }
    // the key itself
    let dl = link("https://example.com/8004/9520(24)");
    assert_eq!(
        dl.issues,
        [unescaped_issue(
            "8004",
            "9520(24)",
            "'(' as '%28' and ')' as '%29'"
        )]
    );
}

#[test]
fn a_sign_outside_the_values_or_written_as_the_grammar_writes_it_is_no_issue() {
    for uri in [
        // the path stem, a parameter that is no AI, and the fragment are the site's own
        "https://example.com/shop(eu)/a+b;c=1/01/09520123456788",
        "https://example.com/01/09520123456788?linkType=gs1:pip&next=/a,b(c)",
        "https://example.com/01/09520123456788#a(b)",
        // the unreserved signs
        "https://example.com/01/09520123456788/10/A-B.C_D",
        // `birthSequenceParameter = "7258=" 1DIGIT "/" 1DIGIT` (4.10) holds its slash as it is
        "https://example.com/8018/952012345678901233?7259=ANNA&7258=1/2",
        "https://example.com/8018/952012345678901233?7259=ANNA&7258=1%2F2",
    ] {
        assert_eq!(link(uri).issues, Vec::<String>::new(), "{uri}");
    }
    // a space of a query value is written `+`
    let dl = link("https://example.com/01/09520123456788?99=A+B");
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
    assert!(!dl.issues[0].contains("percent-encode"), "{:?}", dl.issues);
}

#[test]
fn an_empty_or_nul_value_is_an_issue() {
    let dl = link("https://a/01/19523123123336/10/");
    assert_eq!(
        dl.issues,
        [wire(IssueCode::EmptyValue, "AI (10) has an empty value")]
    );
    assert_eq!(dl.element_string, None);
    let dl = link("https://a/01/19523123123336?99=");
    assert_eq!(
        dl.issues,
        [wire(IssueCode::EmptyValue, "AI (99) has an empty value")]
    );
    // an all-numeric key without `=` names an AI whose value is empty
    for uri in [
        "https://a/01/19523123123336?17",
        "https://a/01/19523123123336?17&99=ABC",
    ] {
        let dl = link(uri);
        assert_eq!(
            dl.issues,
            [wire(IssueCode::EmptyValue, "AI (17) has an empty value")],
            "{uri}"
        );
        assert_eq!(pairs(&dl).get(1), Some(&("17", "")), "{uri}");
        assert_eq!(dl.ignored, Vec::<String>::new(), "{uri}");
        assert_eq!(dl.element_string, None, "{uri}");
    }
    for (uri, ai, raw) in [
        (
            "https://a/01/19523123123336?99=ABC%00DEF",
            "99",
            "ABC%00DEF",
        ),
        ("https://a/01/19523123123336/10/A%00B", "10", "A%00B"),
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
        assert_eq!(pairs(&dl), [("01", "19523123123336")], "{uri}");
    }
}

#[test]
fn an_attribute_value_that_fails_its_checks_is_an_issue() {
    let dl = link("https://a/8004/9520614141234567?01=2112345678900");
    assert_eq!(dl.issues, value_issues("01", "2112345678900"));
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
    assert_eq!(dl.element_string, None);
    let dl = link("https://a/01/19523123123336/22/ABC%2d123?99=ABC&98=XYZ+987");
    assert_eq!(dl.issues, value_issues("98", "XYZ 987"));
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
}

#[test]
fn the_uris_form_is_checked_and_leaves_its_data_readable() {
    // `<` and `>` are CSET 82 characters but no URI characters
    for c in ['<', '>', '{', '}', '\\', '^', '`'] {
        let uri = format!("https://a/01/19523123123336/10/A{c}B");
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
    let dl = link("https://a/01/19523123123336/10/A<B");
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/19523123123336/10/A%3CB")
    );
    // a `%` that two hexadecimal digits do not follow: no percent-encoding, kept literal
    for (uri, escape, value, canon) in [
        (
            "https://a/01/19523123123336/10/A%4gB",
            "%4g",
            "A%4gB",
            "https://id.gs1.org/01/19523123123336/10/A%254gB",
        ),
        (
            "https://a/01/19523123123336/10/AB%",
            "%",
            "AB%",
            "https://id.gs1.org/01/19523123123336/10/AB%25",
        ),
        (
            "https://a/01/19523123123336?99=A%2",
            "%2",
            "A%2",
            "https://id.gs1.org/01/19523123123336?99=A%252",
        ),
    ] {
        let dl = link(uri);
        assert_eq!(dl.issues, [escape_issue(escape)], "{uri}");
        assert_eq!(pairs(&dl).get(1).map(|(_, v)| *v), Some(value), "{uri}");
        assert_eq!(dl.canonical.as_deref(), Some(canon), "{uri}");
    }
    // in the stem or an ignored parameter too, though no value holds it
    for (uri, escape) in [
        ("https://a/100%/01/19523123123336", "%/0"),
        ("https://a/01/19523123123336?q=100%", "%"),
    ] {
        let dl = link(uri);
        assert_eq!(dl.issues, [escape_issue(escape)], "{uri}");
        assert_eq!(
            dl.element_string.as_deref(),
            Some("0119523123123336"),
            "{uri}"
        );
    }
    for (host, c) in [
        ("[fe80::1%25lo]", '%'),
        ("$a", '$'),
        ("a$", '$'),
        ("a_b", '_'),
    ] {
        let uri = format!("https://{host}/01/19523123123336");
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
            Some("https://id.gs1.org/01/19523123123336"),
            "{uri}"
        );
    }
}

#[test]
fn a_trailing_slash_is_read_with_an_issue() {
    for (uri, expected, element_string, canon) in [
        (
            "https://a/stem/00/006141411234567890/",
            &[("00", "006141411234567890")][..],
            "00006141411234567890",
            "https://id.gs1.org/00/006141411234567890",
        ),
        (
            "https://a/stem/00/006141411234567890/?99=ABC",
            &[("00", "006141411234567890"), ("99", "ABC")],
            "0000614141123456789099ABC",
            "https://id.gs1.org/00/006141411234567890?99=ABC",
        ),
    ] {
        let dl = link(uri);
        assert_eq!(
            dl.issues,
            [wire(IssueCode::DlTrailingSlash, "the path ends with '/'")],
            "{uri}"
        );
        assert_eq!(pairs(&dl), expected, "{uri}");
        assert_eq!(dl.element_string.as_deref(), Some(element_string), "{uri}");
        assert_eq!(dl.canonical.as_deref(), Some(canon), "{uri}");
    }
    // an empty qualifier value is no trailing slash
    let dl = link("https://a/01/19523123123336/10/");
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
            "https://a/01/9523456789011",
            "9523456789011",
            "09523456789011",
        ),
        (
            "https://a/01/952345678904",
            "952345678904",
            "00952345678904",
        ),
        ("https://a/01/95234564", "95234564", "00000095234564"),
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
    // the reference's short GTINs, 2112345678900, 416000336108 and 02345673, are Restricted
    // Circulation Numbers, which an EAN/UPC symbol carries and no AI (GenSpecs 1.2.2.2.1):
    // under (01) the legacy option reads them with that issue too, and derives nothing
    for (uri, gtin) in [
        ("https://a/01/2112345678900", "02112345678900"),
        ("https://a/01/416000336108", "00416000336108"),
        ("https://a/01/02345673", "00000002345673"),
    ] {
        let dl = legacy_link(uri);
        assert_eq!(dl.issues.len(), 2, "{uri}: {:?}", dl.issues);
        assert!(
            dl.issues[1].starts_with(&format!(
                "AI (01) value '{gtin}' is a Restricted Circulation Number"
            )),
            "{uri}: {:?}",
            dl.issues
        );
        assert_eq!(dl.gtin.as_deref(), Some(gtin), "{uri}");
        assert_eq!(dl.element_string, None, "{uri}");
        assert_eq!(dl.canonical, None, "{uri}");
    }
    // in the query string too
    let dl = legacy_link("https://a/8004/9520614141234567?01=95234564");
    assert_eq!(
        pairs(&dl),
        [("8004", "9520614141234567"), ("01", "00000095234564")]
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
    let dl = legacy_link("https://a/gtin/19523123123336");
    assert_eq!(dl.issues, [alpha("gtin", "01")]);
    assert_eq!(pairs(&dl), [("01", "19523123123336")]);
    let dl = legacy_link("https://a/gtin/19523123123336/ser/ABC123");
    assert_eq!(dl.issues, [alpha("gtin", "01"), alpha("ser", "21")]);
    assert_eq!(
        dl.element_string.as_deref(),
        Some("011952312312333621ABC123")
    );
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/19523123123336/21/ABC123")
    );
    let dl = legacy_link("https://a/sscc/006141411234567890");
    assert_eq!(pairs(&dl), [("00", "006141411234567890")]);
    // an alpha outside the table, a prefix of one: no AI
    assert_eq!(parse("https://a/zzz/19523123123336", true), None);
    assert_eq!(parse("https://a/cps/19523123123336", true), None);
    assert!(CONVENIENCE_ALPHAS.is_sorted_by_key(|(alpha, _)| *alpha));
    for (alpha, ai) in CONVENIENCE_ALPHAS {
        assert!(dict::lookup(ai).is_some(), "{alpha} → {ai}");
    }
}

// ---- compressed URIs --------------------------------------------------------------------

/// The issue of a compressed path.
fn compressed_issue(segment: &str) -> String {
    wire(
        IssueCode::DlCompressed,
        &format!(
            "the final path segment '{segment}' is a compressed path, an EPC binary string \
             (SGTIN-96) decompressed offline: the URI grammar states the path uncompressed, \
             and the compressed form carries no check digit, so verify the decoded keys"
        ),
    )
}

/// A compressed URI as this module reads it: the decompressed keys and the issues, nothing
/// derived from the keys (they carry no check): no GTIN, no requisite, no element string or
/// canonical URI.
fn compressed_link(gtin: &str, serial: &str, issues: Vec<String>, ignored: &[&str]) -> DigitalLink {
    DigitalLink {
        elements: elements(&[("01", gtin), ("21", serial)]),
        gtin: None,
        issues,
        requisites: Vec::new(),
        element_string: None,
        canonical: None,
        ignored: ignored.iter().map(|p| (*p).to_owned()).collect(),
        compressed: true,
    }
}

#[test]
fn an_sgtin_96_compressed_uri_is_decompressed_offline() {
    // the worked examples of GS1 Digital Link compression of EPC binary strings 1.0.0, §4.2,
    // and the SGTIN-96 example of the GS1 EPC Tag Data Standard (filter 3, partition 5)
    for (uri, segment, gtin, serial, ignored) in [
        (
            "https://example.com/eh30164596f40c0e5cbe991a83",
            "eh30164596f40c0e5cbe991a83",
            "09528765123457",
            "123456789123",
            &[][..],
        ),
        (
            "https://example.com/exMBZFlvQMDly-mRqD",
            "exMBZFlvQMDly-mRqD",
            "09528765123457",
            "123456789123",
            &[],
        ),
        (
            "https://example.com/eh3074257bf7194e4000001a85",
            "eh3074257bf7194e4000001a85",
            "80614141123458",
            "6789",
            &[],
        ),
        (
            "HTTPS://EXAMPLE.COM/stem/exMHQle_cZTkAAABqF#top",
            "exMHQle_cZTkAAABqF",
            "80614141123458",
            "6789",
            &[],
        ),
        // the query string is no part of the compression: every parameter is ignored,
        // numeric keys included
        (
            "https://example.com/stem/exMBZFlvQMDly-mRqD?linkType=all&17=271231&10",
            "exMBZFlvQMDly-mRqD",
            "09528765123457",
            "123456789123",
            &["linkType=all", "17=271231", "10"],
        ),
    ] {
        assert_eq!(
            link(uri),
            compressed_link(gtin, serial, vec![compressed_issue(segment)], ignored),
            "{uri}"
        );
    }
    // the decompressed path holds the elements of the uncompressed URI, which alone has an
    // element string and a canonical URI
    let plain = link("https://example.com/01/09528765123457/21/123456789123");
    let compressed = link("https://example.com/exMBZFlvQMDly-mRqD");
    assert_eq!(compressed.elements, plain.elements);
    assert_eq!(
        plain.canonical.as_deref(),
        Some("https://id.gs1.org/01/09528765123457/21/123456789123")
    );
    assert_eq!(
        plain.element_string.as_deref(),
        Some("010952876512345721123456789123")
    );
}

#[test]
fn base64url_characters_decode_to_their_rfc_4648_values() {
    let alphabet = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let decoded: Vec<Option<u8>> = alphabet.iter().map(|&b| base64url_value(b)).collect();
    let expected: Vec<Option<u8>> = (0..64).map(Some).collect();
    assert_eq!(decoded, expected);
    // base64's `+` and `/`, the pad, and the neighbours of each range
    for b in [
        b'+', b'/', b'=', b'@', b'[', b'`', b'{', b':', b'.', b'~', 0x80,
    ] {
        assert_eq!(base64url_value(b), None, "{b:#04x}");
    }
}

#[test]
fn an_ordinary_segment_can_decompress_so_its_keys_stay_unverified() {
    // 96 bits hold no check: a word in base64url, or hexadecimal digits, that starts with
    // the SGTIN-96 header and gives a valid partition decompresses to a GTIN whose check
    // digit the decoder computes. The issue says to verify the keys.
    for (uri, segment, gtin, serial) in [
        (
            "https://example.com/exMAGAZINEARCHIVES",
            "exMAGAZINEARCHIVES",
            "44127384414729",
            "70986584338",
        ),
        (
            "https://example.com/eh3012345678901234567890ab",
            "eh3012345678901234567890ab",
            "17396888164560",
            "224789041323",
        ),
    ] {
        assert_eq!(
            link(uri),
            compressed_link(gtin, serial, vec![compressed_issue(segment)], &[]),
            "{uri}"
        );
    }
}

#[test]
fn nothing_is_derived_from_the_keys_of_a_compressed_uri() {
    // a GTIN with indicator digit 9 (a variable measure trade item): the uncompressed URI
    // states its GTIN and the measure it requires; the compressed one, whose keys carry no
    // check, states neither
    let plain = link("https://example.com/01/99506000134355/21/42");
    assert_eq!(plain.gtin.as_deref(), Some("99506000134355"));
    assert_eq!(
        plain.requisites,
        [
            "AI (01) with indicator digit 9 identifies a variable measure trade item and requires \
             (30), a trade measure (31nn, 32nn, 35nn, 36nn) or (8001), or (242) for a \
             made-to-order variation: none is in this symbol; another symbol on the same item \
             may carry it (GenSpecs 4.13.2, Table 4-5)"
        ]
    );
    for segment in ["eh30364433437c06c00000002a", "exMDZEM0N8BsAAAAAq"] {
        let uri = format!("https://example.com/{segment}");
        assert_eq!(
            link(&uri),
            compressed_link("99506000134355", "42", vec![compressed_issue(segment)], &[]),
            "{uri}"
        );
    }
}

#[test]
fn every_sgtin_filter_value_but_the_reserved_one_decompresses() {
    // the first worked example with each filter value: 5, reserved in every Tag Data
    // Standard version, leaves a plain URL; 3, reserved today, still reads (earlier versions
    // assigned it, and the standard's SGTIN-96 example uses it)
    for (filter, hex, base64url) in [
        (0, "eh30164596f40c0e5cbe991a83", "exMBZFlvQMDly-mRqD"),
        (1, "eh30364596f40c0e5cbe991a83", "exMDZFlvQMDly-mRqD"),
        (2, "eh30564596f40c0e5cbe991a83", "exMFZFlvQMDly-mRqD"),
        (3, "eh30764596f40c0e5cbe991a83", "exMHZFlvQMDly-mRqD"),
        (4, "eh30964596f40c0e5cbe991a83", "exMJZFlvQMDly-mRqD"),
        (5, "eh30b64596f40c0e5cbe991a83", "exMLZFlvQMDly-mRqD"),
        (6, "eh30d64596f40c0e5cbe991a83", "exMNZFlvQMDly-mRqD"),
        (7, "eh30f64596f40c0e5cbe991a83", "exMPZFlvQMDly-mRqD"),
    ] {
        for segment in [hex, base64url] {
            let uri = format!("https://example.com/{segment}");
            let expected = (filter != 5).then(|| {
                compressed_link(
                    "09528765123457",
                    "123456789123",
                    vec![compressed_issue(segment)],
                    &[],
                )
            });
            assert_eq!(parse(&uri, false), expected, "{uri}");
        }
    }
    // filter 5 with another prefix, item reference and serial number
    assert_plain("https://example.com/eh30a1b2c3d4e5f60718293a4b");
    assert_plain("https://example.com/exMKGyw9Tl9gcYKTpL");
}

#[test]
fn a_trailing_slash_after_a_compressed_segment_reads_as_without_it() {
    let trailing = wire(IssueCode::DlTrailingSlash, "the path ends with '/'");
    assert_eq!(
        link("https://example.com/eh30164596f40c0e5cbe991a83/"),
        compressed_link(
            "09528765123457",
            "123456789123",
            vec![
                trailing.clone(),
                compressed_issue("eh30164596f40c0e5cbe991a83")
            ],
            &[],
        )
    );
    assert_eq!(
        link("https://example.com/stem/exMBZFlvQMDly-mRqD/?src=mail#top"),
        compressed_link(
            "09528765123457",
            "123456789123",
            vec![trailing, compressed_issue("exMBZFlvQMDly-mRqD")],
            &["src=mail"],
        )
    );
    // one trailing slash only, as for an uncompressed path
    assert_plain("https://example.com/eh30164596f40c0e5cbe991a83//");
    assert_plain("https://example.com/01/09528765123457//");
}

#[test]
fn a_segment_that_is_no_sgtin_96_leaves_a_plain_url() {
    for uri in [
        // words
        "https://example.com/explore",
        "https://example.com/exhibition",
        "https://example.com/exPloreOurProducts",
        "https://example.com/excellent-products-catalogue",
        // lengths other than 96 bits, upper-case hexadecimal, characters outside the alphabet
        "https://example.com/eh3016",
        "https://example.com/eh30164596f40c0e5cbe991a8",
        "https://example.com/eh30164596f40c0e5cbe991a830",
        "https://example.com/exMBZFlvQMDly-mRq",
        "https://example.com/exMBZFlvQMDly-mRqDA",
        "https://example.com/EH30164596F40C0E5CBE991A83",
        "https://example.com/eh30164596F40C0E5CBE991A83",
        "https://example.com/exMBZFlvQMDly+mRqD",
        // not the final segment
        "https://example.com/eh30164596f40c0e5cbe991a83/more",
        // header 0x00, another scheme's header (SSCC-96, 0x31), partition 7
        "https://example.com/eh000000000000000000000000",
        "https://example.com/eh31164596f40c0e5cbe991a83",
        "https://example.com/eh301e4596f40c0e5cbe991a83",
        // a prefix of 1048575 in the 6 digits of partition 6, an item reference of 15 in
        // the 1 digit of partition 0
        "https://example.com/eh303bffffc4b5a1c00000002a",
        "https://example.com/eh3023776f76d167c00000002a",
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
        &[("01", "19523123123329"), ("21", "abc123")],
        Some("https://id.gs1.org/01/19523123123329/21/abc123"),
    ),
    (
        "https://example.com",
        &[("01", "19523123123329"), ("21", "abc123")],
        Some("https://example.com/01/19523123123329/21/abc123"),
    ),
    (
        "https://example.com/",
        &[("01", "19523123123329")],
        Some("https://example.com/01/19523123123329"),
    ),
    (
        "https://example.com",
        &[
            ("01", "19523123123329"),
            ("22", "ABC"),
            ("10", "DEF"),
            ("21", "GHI"),
            ("95", "INT"),
        ],
        Some("https://example.com/01/19523123123329/22/ABC/10/DEF/21/GHI?95=INT"),
    ),
    // the key need not come first, the qualifiers take their order
    (
        "https://example.com",
        &[
            ("21", "XYZ"),
            ("01", "19523123123336"),
            ("10", "ABC123"),
            ("99", "XYZ"),
        ],
        Some("https://example.com/01/19523123123336/10/ABC123/21/XYZ?99=XYZ"),
    ),
    // `+` is escaped in both places
    (
        "https://example.com",
        &[
            ("01", "19523123123336"),
            ("10", "ABC+123"),
            ("99", "XYZ+QWERTY"),
        ],
        Some("https://example.com/01/19523123123336/10/ABC%2B123?99=XYZ%2BQWERTY"),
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
            ("01", "19523123123329"),
            ("10", "DEF"),
            ("95", "INT"),
        ],
        Some(
            "https://example.com/253/9526064000028000001?01=19523123123329&10=DEF&95=INT&99=000001",
        ),
    ),
    // repeated elements are written once
    (
        "https://example.com",
        &[
            ("01", "19523123123329"),
            ("01", "19523123123329"),
            ("10", "ABC123"),
            ("10", "ABC123"),
            ("99", "XYZ789"),
            ("99", "XYZ789"),
        ],
        Some("https://example.com/01/19523123123329/10/ABC123?99=XYZ789"),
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
        // the reference writes `/8010/0200?01=…`: four digits and nothing after them, which
        // RE1 (§6.1.1) says is no Digital Link URI
        None,
    ),
    // the same data with a key that holds a reference
    (
        "https://example.com",
        &[
            ("8010", "0200A"),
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
        Some("https://example.com/8010/0200A?01=04065093955756&10=0&3133=333333&3300=000000&99=57"),
    ),
    // no primary key
    ("https://example.com", &[("99", "XYZ789")], None),
    // an AI no attribute may be
    (
        "https://example.com",
        &[
            ("01", "19523123123329"),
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
            ("01", "19523123123329"),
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
            ("01", "19523123123329"),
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
        &[("01", "19523123123329"), ("235", "ABC"), ("10", "DEF")],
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
fn query_attributes_follow_the_lexical_order_of_their_ais_both_ways() {
    // 4.12 sorts the attributes by AI, as strings (`3103` before `99`); the reference engine
    // writes the predefined-length ones first in the element string's order, then the
    // others: `?3103=000195&17=201225&99=INT&3922=0299`
    let canon = "https://id.gs1.org/01/09520123456788?17=201225&3103=000195&3922=0299&99=INT";
    let data = elements(&[
        ("01", "09520123456788"),
        ("99", "INT"),
        ("3922", "0299"),
        ("3103", "000195"),
        ("17", "201225"),
    ]);
    assert_eq!(generate(&data, CANONICAL_STEM).as_deref(), Some(canon));
    let dl = link("https://example.com/01/09520123456788?99=INT&3922=0299&3103=000195&17=201225");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.canonical.as_deref(), Some(canon));
    assert_eq!(
        dl.element_string.as_deref(),
        Some(es("010952012345678899INT|39220299|310300019517201225").as_str())
    );
}

#[test]
fn a_uris_canonical_form_keeps_its_own_path() {
    // generation from the elements alone would put (10) in the path and refuse (235)
    let uri = "https://example.com/01/19523123123329/235/ABC?10=DEF";
    let dl = link(uri);
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/19523123123329/235/ABC?10=DEF")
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
        // the second digit keeps the GTIN out of the GS1 Prefixes of Restricted
        // Circulation Numbers (02, 04, 20 to 29 and the zero-filled GTIN-8s), an issue
        body in "[0-9][13-9][0-9]{11}",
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
            "/(01/09520123456788|00/006141411234567890|414/9520123456788|gtin/09520123456788\
             |(401|8004|8010)/[0-9]{3,6})"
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
            prop_assert!(!dl.compressed);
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

    #[test]
    fn a_generated_uri_is_one_the_crate_reads(
        ai in proptest::sample::select(vec!["401", "8004", "8010"]),
        value in "[0-9]{4,7}[A-Z]{0,2}",
        lot in proptest::option::of("[A-Z0-9]{1,5}"),
    ) {
        let mut data = vec![(ai, value.as_str())];
        data.extend(lot.as_deref().map(|lot| ("99", lot)));
        let uri = generate(&elements(&data), CANONICAL_STEM);
        prop_assert_eq!(uri.is_some(), value.len() > 4, "{:?}", uri);
        if let Some(uri) = uri {
            let again = parse(&uri, false);
            prop_assert_eq!(again.and_then(|again| again.canonical), Some(uri));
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

// --- why a URI is a plain URL ---------------------------------------------------------------

/// The reason of a refused primary key value: the first check its value fails.
fn refused_key(ai: &str, raw: &str) -> DigitalLinkRefusal {
    let issue = value_issues(ai, raw)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("({ai}) {raw}: the value passes its checks"));
    DigitalLinkRefusal::KeyValueRefused {
        ai: ai.to_owned(),
        issue,
    }
}

fn not_a_key(ai: &str) -> DigitalLinkRefusal {
    DigitalLinkRefusal::NotAPrimaryKey { ai: ai.to_owned() }
}

#[test]
fn each_refused_form_says_why() {
    let cases = [
        // a convenience alpha, removed in URI Syntax 1.3.0, read only by the legacy option
        (
            "https://example.com/gtin/09520123456788",
            DigitalLinkRefusal::RemovedForm,
        ),
        // (02), (03) and (8026) have no dlpkey: they name no Digital Link primary key
        (
            "https://example.com/02/09520123456788?37=10",
            not_a_key("02"),
        ),
        ("https://example.com/03/09520123456788", not_a_key("03")),
        (
            "https://example.com/8026/095201234567880102?37=1",
            not_a_key("8026"),
        ),
        // (8006) piece 03 of a total of 02: the pieceoftotal check refuses the key
        (
            "https://example.com/8006/095201234567880302",
            refused_key("8006", "095201234567880302"),
        ),
        // an SSCC whose check digit is wrong
        (
            "https://example.com/00/195201234567891235",
            refused_key("00", "195201234567891235"),
        ),
    ];
    for (uri, reason) in cases {
        assert_eq!(parse(uri, false), None, "{uri}");
        assert_eq!(refusal(uri, false), Some(reason), "{uri}");
    }
}

#[test]
fn a_uri_without_an_allowed_scheme_or_a_host_says_so() {
    for uri in [
        "",
        "not a url",
        "example.com/01/09520123456788",
        "ftp://example.com/01/09520123456788",
        "https:/example.com/01/09520123456788",
        "http://",
        "https:///01/09520123456788",
    ] {
        assert_eq!(
            refusal(uri, false),
            Some(DigitalLinkRefusal::NoSchemeOrHost),
            "{uri}"
        );
    }
}

#[test]
fn a_path_that_does_not_end_in_ai_pairs_names_no_ai() {
    for uri in [
        "https://example.com",
        "https://example.com/",
        "https://example.com/about/us",
        "https://example.com?01=09520123456788",
        "https://example.com#/01/09520123456788",
        "https://example.com/01/09520123456788/foo",
        // without the legacy option, `gtin` is no AI
        "https://a/gtin/123",
    ] {
        assert_eq!(
            refusal(uri, false),
            Some(DigitalLinkRefusal::NoApplicationIdentifier),
            "{uri}"
        );
    }
    // the walk reads `/15/post` as a pair, as parse_digital_link's walk does: (15) is an AI
    assert_eq!(
        refusal("https://example.com/2024/01/15/post", false),
        Some(not_a_key("15"))
    );
}

#[test]
fn the_rightmost_refused_key_outranks_an_ai_that_is_no_key() {
    // (10) is no primary key, but the (01) left of it is one, and its check digit is wrong
    assert_eq!(
        refusal("https://example.com/01/09520123456787/10/LOT1", false),
        Some(refused_key("01", "09520123456787"))
    );
    // two keys, both refused: the rightmost one is the reason
    assert_eq!(
        refusal(
            "https://example.com/00/195201234567891235/01/09520123456787",
            false
        ),
        Some(refused_key("01", "09520123456787"))
    );
}

#[test]
fn a_trailing_slash_keeps_the_more_telling_reason() {
    // read as written, (01) has an empty value; read without the slash, no pair is left
    assert_eq!(
        refusal("https://example.com/01/", false),
        Some(refused_key("01", ""))
    );
    // read as written, the walk stops at once; read without the slash, the key is refused
    assert_eq!(
        refusal("https://example.com/01/09520123456787/", false),
        Some(refused_key("01", "09520123456787"))
    );
    assert_eq!(
        refusal("https://example.com/02/09520123456788/", false),
        Some(not_a_key("02"))
    );
    // a tie keeps the reading as written: as written the pairs are (10)"" and (10)21, whose
    // rightmost AI is (10); without the slash the pair is (21)10. Both name an AI that is no
    // key, so neither tells more
    assert_eq!(
        refusal("https://example.com/10/21/10/", false),
        Some(not_a_key("10"))
    );
}

#[test]
fn a_decoded_nul_in_a_key_value_is_the_reason() {
    let raw = "1231231231233%003";
    assert_eq!(
        refusal(&format!("https://a/01/{raw}"), false),
        Some(DigitalLinkRefusal::KeyValueRefused {
            ai: "01".to_owned(),
            issue: wire(
                IssueCode::DlDecodedNul,
                &format!("AI (01) value '{raw}': percent-decoding gives a NUL character"),
            ),
        })
    );
}

#[test]
fn the_legacy_option_walks_its_own_forms() {
    // read by the legacy option: nothing refused it there
    assert_eq!(
        refusal("https://example.com/gtin/09520123456788", true),
        None
    );
    assert_eq!(refusal("https://example.com/01/9520123456788", true), None);
    // a GTIN of 13 digits is a removed form without the option
    assert_eq!(
        refusal("https://example.com/01/9520123456788", false),
        Some(DigitalLinkRefusal::RemovedForm)
    );
    // under the option, a convenience alpha names its AI, whose value can still be refused
    assert_eq!(
        refusal("https://a/gtin/123", true),
        Some(refused_key("01", "123"))
    );
}

#[test]
fn the_reasons_read_as_stable_sentences() {
    let cases = [
        (
            DigitalLinkRefusal::NoSchemeOrHost,
            "not a GS1 Digital Link URI: no http or https scheme, or no host",
        ),
        (
            DigitalLinkRefusal::NoApplicationIdentifier,
            "not a GS1 Digital Link URI: the path does not end in /AI/value pairs",
        ),
        (
            not_a_key("02"),
            "not a GS1 Digital Link URI: the path names AI (02), which is not a Digital Link \
             primary key",
        ),
        (
            DigitalLinkRefusal::KeyValueRefused {
                ai: "00".to_owned(),
                issue: "an issue".to_owned(),
            },
            "not a GS1 Digital Link URI: the path names the primary key (00), whose value is \
             refused: an issue",
        ),
        (
            DigitalLinkRefusal::RemovedForm,
            "a form GS1 Digital Link URI Syntax 1.3.0 removed (a convenience alpha, or a GTIN \
             of 8, 12 or 13 digits): the legacy option reads it",
        ),
    ];
    for (reason, text) in cases {
        assert_eq!(reason.to_string(), text);
    }
}

/// Every URI this module's tests write, read from its own source.
fn uris_of_this_module() -> Vec<&'static str> {
    include_str!("tests.rs")
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|literal| literal.starts_with("http"))
        .collect()
}

#[test]
fn a_reason_is_given_exactly_when_a_uri_is_not_read() {
    let uris = uris_of_this_module();
    assert!(uris.len() > 150, "{} URIs", uris.len());
    for uri in uris {
        for legacy in [false, true] {
            assert_eq!(
                refusal(uri, legacy).is_none(),
                parse(uri, legacy).is_some(),
                "{uri} legacy={legacy}"
            );
        }
    }
}

proptest! {
    #[test]
    fn a_reason_is_given_exactly_when_a_walked_path_is_not_read(
        scheme in "(https?://|HTTPS://|ftp://|)",
        host in "(example\\.com|a|)",
        path in proptest::collection::vec(
            "(01|02|03|00|8006|8026|10|21|414|gtin|ser|about|09520123456788|09520123456787|\
             9520123456788|095201234567880302|195201234567891235|006141411234567890|LOT1|%00|)",
            0..6,
        ),
        query in proptest::option::of("(37=10|17=271231;3103=000500|utm_source=x|01=1)"),
        legacy in any::<bool>(),
    ) {
        let mut uri = format!("{scheme}{host}");
        for segment in &path {
            uri.push('/');
            uri.push_str(segment);
        }
        if let Some(query) = query {
            uri.push('?');
            uri.push_str(&query);
        }
        let reason = refusal(&uri, legacy);
        prop_assert_eq!(reason.is_none(), parse(&uri, legacy).is_some(), "{}", uri);
        if reason == Some(DigitalLinkRefusal::RemovedForm) {
            prop_assert!(!legacy);
            prop_assert!(parse(&uri, true).is_some());
        }
    }
}
