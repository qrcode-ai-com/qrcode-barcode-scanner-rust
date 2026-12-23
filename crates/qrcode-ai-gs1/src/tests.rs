//! The scanner's GS1 surface: element strings as the report carries them (elements, GTIN,
//! issue strings), the check digit helpers, UPC-E expansion and Digital Link.

use super::*;

const GS_S: &str = "\u{1d}";

/// The issue string of an unmet requirement, as `assoc` writes it.
fn requires(ai: &str, wanted: &str) -> String {
    format!(
        "AI ({ai}) requires {wanted}: none is in this symbol; another symbol on the same item \
         may carry it (GenSpecs 4.13.2, Table 4-5)"
    )
}

#[test]
fn element_string_fixed_then_variable_then_fixed_no_separator_needed() {
    // 01 (predefined 16) + 10 batch (GS) + 17 expiry (predefined 8)
    let data = format!("010950600013435210ABC123{GS_S}17261231");
    let parsed = parse_element_string(&data);
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(parsed.gtin.as_deref(), Some("09506000134352"));
    assert_eq!(
        parsed.elements,
        vec![
            Gs1Element {
                ai: "01".into(),
                value: "09506000134352".into()
            },
            Gs1Element {
                ai: "10".into(),
                value: "ABC123".into()
            },
            Gs1Element {
                ai: "17".into(),
                value: "261231".into()
            },
        ]
    );
}

#[test]
fn element_string_last_variable_needs_no_terminator() {
    let parsed = parse_element_string("010950600013435221SER42");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(parsed.elements[1].ai, "21");
    assert_eq!(parsed.elements[1].value, "SER42");
}

#[test]
fn element_string_metric_ai_and_sscc() {
    // 3103 = net weight kg, 3 decimals (predefined total 10) · 00 SSCC 18+check. Both are
    // well formed; a net weight identifies nothing on its own and requires a GTIN, which
    // this symbol does not carry (another symbol on the item may).
    let parsed = parse_element_string("310300019500106141411234567897");
    assert_eq!(
        parsed.elements[0],
        Gs1Element {
            ai: "3103".into(),
            value: "000195".into()
        }
    );
    assert_eq!(parsed.elements[1].ai, "00");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(parsed.requisites, [requires("3103", "one of (01), (02)")]);
}

#[test]
fn element_string_bad_check_digit_names_the_criterion() {
    let parsed = parse_element_string("0109506000134353");
    assert_eq!(
        parsed.issues,
        [
            "AI (01) value '09506000134353': the numeric check digit is incorrect \
          (GenSpecs 7.9.1; GS1 Barcode Syntax Tests: csum)"
        ]
    );
    // gtin still extracted — consumers decide what to do with a bad one
    assert_eq!(parsed.gtin.as_deref(), Some("09506000134353"));
}

#[test]
fn element_string_bad_date_and_cset_violation() {
    // 17 269931: month 99 · 10 "sp ace": a space is outside CSET 82 · neither identifies an
    // item on its own
    let parsed = parse_element_string(&format!("17269931{GS_S}10sp ace"));
    assert_eq!(
        parsed.issues,
        [
            "AI (17) value '269931': the date contains an illegal month of the year \
             (GS1 Barcode Syntax Tests: yymmd0)"
                .to_owned(),
            "AI (10) value 'sp ace': a non-CSET 82 character was found where a CSET 82 \
             character is expected (GenSpecs 7.11, Table 7-20; GS1 Barcode Syntax Tests: \
             cset82)"
                .to_owned(),
        ]
    );
    assert_eq!(
        parsed.requisites,
        [
            requires("17", "one of (01), (02), (03), (255), (8006), (8026)"),
            requires("10", "one of (01), (02), (03), (8006), (8026)"),
        ]
    );
    // invalid values stay in the elements, as read
    assert_eq!(parsed.elements.len(), 2);
}

#[test]
fn element_string_unknown_ai_flagged_and_resyncs_at_gs() {
    let parsed = parse_element_string(&format!("4399XYZ{GS_S}10OK"));
    assert_eq!(
        parsed.issues,
        [
            "AI (4399) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 \
             (GenSpecs 3.2, Table 3-1)"
        ]
    );
    assert_eq!(
        parsed.requisites,
        [requires("10", "one of (01), (02), (03), (8006), (8026)")]
    );
    // the unknown element is left out; the parser reads on after the GS
    assert_eq!(
        parsed.elements,
        [Gs1Element {
            ai: "10".into(),
            value: "OK".into()
        }]
    );
}

#[test]
fn d5_ais_outside_the_dictionary_are_not_conformant() {
    // (418) and (3170) are not GS1 AIs: no element, one issue naming the dictionary release.
    let parsed = parse_element_string("4189506000134352");
    assert_eq!(
        parsed.issues,
        [
            "AI (418) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 \
          (GenSpecs 3.2, Table 3-1)"
        ]
    );
    assert_eq!(parsed.elements, []);
    // An unknown 4-digit AI after a valid GTIN: the GTIN is kept.
    let parsed = parse_element_string("01095060001343523170000750");
    assert_eq!(
        parsed.issues,
        [
            "AI (3170) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 \
          (GenSpecs 3.2, Table 3-1)"
        ]
    );
    assert_eq!(parsed.gtin.as_deref(), Some("09506000134352"));
    assert_eq!(parsed.elements.len(), 1);
}

#[test]
fn an_unknown_ai_takes_the_predefined_length_of_its_prefix() {
    // (3170) and (418) are not in the dictionary, but every element string of prefix 31 has
    // 10 characters and every one of prefix 41 has 16 (GenSpecs 7.8.3, Table 7-6): the value
    // ends there, and the element string after it is read with no separator between them
    let gtin_then_lot = [
        Gs1Element {
            ai: "01".into(),
            value: "09506000134352".into(),
        },
        Gs1Element {
            ai: "10".into(),
            value: "ABC".into(),
        },
    ];
    let parsed = parse_element_string("0109506000134352317000075010ABC");
    assert_eq!(
        parsed.issues,
        [
            "AI (3170) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 \
          (GenSpecs 3.2, Table 3-1)"
        ]
    );
    assert_eq!(parsed.elements, gtin_then_lot);
    let parsed = parse_element_string("0109506000134352418950600013435210ABC");
    assert_eq!(
        parsed.issues,
        [
            "AI (418) is not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 \
          (GenSpecs 3.2, Table 3-1)"
        ]
    );
    assert_eq!(parsed.elements, gtin_then_lot);
}

#[test]
fn data_no_ai_can_be_read_at_is_skipped_to_the_next_separator() {
    // no AI starts with `XY`, and Table 7-5 assigns it no AI length (GenSpecs 7.8.2): one
    // issue, and the parser reads on after the separator, which raises none of its own
    let parsed = parse_element_string(&format!("XY12{GS_S}0109506000134352"));
    assert_eq!(
        parsed.issues,
        ["no AI can be read at 'XY12' (GenSpecs 7.8.2, Table 7-5)"]
    );
    assert_eq!(
        parsed.elements,
        [Gs1Element {
            ai: "01".into(),
            value: "09506000134352".into()
        }]
    );
    // at the end of the data, nothing follows it
    let parsed = parse_element_string(&format!("0109506000134352{GS_S}5012"));
    assert_eq!(
        parsed.issues,
        ["no AI can be read at '5012' (GenSpecs 7.8.2, Table 7-5)"]
    );
    assert_eq!(parsed.gtin.as_deref(), Some("09506000134352"));
}

#[test]
fn d6_dates_are_checked_against_their_month() {
    let date = |yymmdd: &str| parse_element_string(&format!("010950600013435217{yymmdd}"));
    // 31 February does not exist
    assert_eq!(
        date("270231").issues,
        [
            "AI (17) value '270231': the date contains an illegal day of the month \
          (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    // day 00 is allowed for AI (17) (GenSpecs Table 3-1, footnote 2)
    assert_eq!(date("271200").issues, Vec::<String>::new());
    // month 13 does not exist
    assert_eq!(
        date("271331").issues,
        [
            "AI (17) value '271331': the date contains an illegal month of the year \
          (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    // 29 February in a leap year and not; 31 April
    assert_eq!(date("280229").issues, Vec::<String>::new());
    assert_eq!(date("270229").issues.len(), 1);
    assert_eq!(date("270431").issues.len(), 1);
}

#[test]
fn separators_follow_genspecs_7_8_6_3() {
    // a leading separator makes the data non-conformant, the elements are still read
    let parsed = parse_element_string(&format!("{GS_S}0109506000134352"));
    assert_eq!(
        parsed.issues,
        ["the data starts with a separator: no element string precedes it (GenSpecs 7.8.6.3)"]
    );
    assert_eq!(parsed.gtin.as_deref(), Some("09506000134352"));
    // two separators in a row are an error
    let parsed = parse_element_string(&format!("10ABC{GS_S}{GS_S}0109506000134352"));
    assert_eq!(
        parsed.issues,
        [
            "two separators in a row: a separator may only follow an element string \
          (GenSpecs 7.8.6.3)"
        ]
    );
    assert_eq!(parsed.elements.len(), 2);
    // one after a predefined-length element, or at the end, is tolerated
    let parsed = parse_element_string(&format!("0109506000134352{GS_S}10ABC{GS_S}"));
    assert_eq!(parsed.issues, Vec::<String>::new());
}

#[test]
fn element_string_multibyte_utf8_never_panics() {
    // attacker-controlled FNC1 payloads can carry arbitrary UTF-8 —
    // byte-index slicing must never cross a char boundary (live DoS
    // class: "01é" panicked at known_ai_at's s[..3] pre-fix)
    for hostile in [
        "01é",
        "é0109506000134352",
        "0109506000134352é10ABC\u{1d}é",
        "010950600013435é",
        "10\u{e9}\u{1d}21x",
        "🦋",
        "9é",
    ] {
        let parsed = parse_element_string(hostile);
        // non-conformant every time; panicking would be the bug
        assert!(!parsed.issues.is_empty(), "{hostile}");
    }
}

proptest::proptest! {
    #[test]
    fn element_string_parser_never_panics(s in ".*") {
        let _ = parse_element_string(&s);
    }

    #[test]
    fn digital_link_parser_never_panics(s in ".*") {
        let _ = parse_digital_link(&s, false);
        let _ = parse_digital_link(&s, true);
    }
}

#[test]
fn check_digit_known_goods() {
    for good in ["09506000134352", "00614141123452", "106141411234567897"] {
        assert!(check_digit_ok(good), "{good}");
    }
    assert!(!check_digit_ok("09506000134353"));
    assert!(!check_digit_ok(""));
    assert!(!check_digit_ok("12a4"));
    // a letter among the data digits is refused even where the sum of its code point would
    // complete to the check digit (`a` counts 97 - 48 = 49: 1, 2, 49 complete to 8)
    assert!(!check_digit_ok("12a8"));
    assert!(check_digit_ok("0"));
    assert!(!check_digit_ok("1"));
}

#[test]
fn check_digit_of_completes_what_check_digit_ok_accepts() {
    // the same known goods, their check digit computed from the data
    // digits alone (GTIN-14, GTIN-13, SSCC-18), and every 13-digit data
    // run of one GTIN body completed to a GTIN-14 check_digit_ok accepts
    for (data, check) in [
        ("0950600013435", '2'),
        ("0061414112345", '2'),
        ("10614141123456789", '7'),
        ("950600013435", '2'),
        ("0", '0'),
        ("1", '7'),
    ] {
        assert_eq!(check_digit_of(data), Some(check), "{data}");
        assert!(check_digit_ok(&format!("{data}{check}")), "{data}{check}");
    }
    for last in '0'..='9' {
        let data = format!("095060001343{last}");
        let check = check_digit_of(&data).unwrap();
        assert!(check_digit_ok(&format!("{data}{check}")), "{data}{check}");
        for other in ('0'..='9').filter(|other| *other != check) {
            assert!(!check_digit_ok(&format!("{data}{other}")), "{data}{other}");
        }
    }
    assert_eq!(check_digit_of(""), None);
    assert_eq!(check_digit_of("12a4"), None);
    assert_eq!(check_digit_of("１２"), None);
}

#[test]
fn upce_expands_to_upca_per_the_gs1_zero_suppression_table() {
    // 8-digit UPC-E (numsys · 6 data · check) → 12-digit UPC-A. Each
    // expansion is computed BY HAND from the split table; the last data
    // digit picks the case. The first pair is the Wikipedia UPC worked
    // example (external anchor); the rest cover the 3, 4 and 5-9 splits.
    for (upce, upca) in [
        ("04252614", "042100005264"), // last data digit 1 → {0,1,2} split
        ("03456733", "034500000673"), // last data digit 3 → 3-split
        ("03456741", "034560000071"), // last data digit 4 → 4-split
        ("02345680", "023456000080"), // last data digit 8 → {5-9} split
    ] {
        assert_eq!(expand_upce_to_upca(upce).as_deref(), Some(upca), "{upce}");
        // the expansion is internally consistent — its own mod-10 holds…
        assert!(check_digit_ok(upca), "{upca} check digit");
        // …and the UPC-E's 8th digit IS that expansion's check digit
        assert_eq!(upce.as_bytes()[7], upca.as_bytes()[11], "{upce}");
    }
    // ill-formed input yields None rather than a fabricated GTIN
    assert_eq!(expand_upce_to_upca("0123"), None);
    assert_eq!(expand_upce_to_upca("0123456a"), None);
    assert_eq!(expand_upce_to_upca("012345678"), None); // 9 digits
}

#[test]
fn digital_link_canonical_example_is_conformant() {
    // the GS1 DL URI Syntax worked example
    let dl = parse_digital_link(
        "https://id.gs1.org/01/09506000134352/10/ABC123/21/456789?17=261231",
        false,
    )
    .expect("DL-shaped");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.gtin.as_deref(), Some("09506000134352"));
    let ais: Vec<&str> = dl.elements.iter().map(|e| e.ai.as_str()).collect();
    assert_eq!(ais, vec!["01", "10", "21", "17"]);
}

#[test]
fn digital_link_works_on_any_domain() {
    let dl = parse_digital_link("https://qrc-ai.com/01/09506000134352", false).expect("DL");
    assert_eq!(dl.issues.len(), 0);
    assert_eq!(dl.gtin.as_deref(), Some("09506000134352"));
}

#[test]
fn digital_link_refusal_says_why_a_url_is_read_as_a_plain_url() {
    // (02) is no Digital Link primary key: the URL is plain, and the reason names (02)
    assert_eq!(
        digital_link_refusal("https://example.com/02/09520123456788?37=10", false),
        Some(DigitalLinkRefusal::NotAPrimaryKey {
            ai: "02".to_owned()
        })
    );
    // no scheme or host: nothing to walk
    assert_eq!(
        digital_link_refusal("example.com/01/09520123456788", false),
        Some(DigitalLinkRefusal::NoSchemeOrHost)
    );
    // a Digital Link URI is read, so nothing refused it
    assert_eq!(
        digital_link_refusal("https://example.com/01/09520123456788", false),
        None
    );
}

#[test]
fn digital_link_qualifier_order_violation_flagged() {
    let dl = parse_digital_link(
        "https://id.gs1.org/01/09506000134352/21/456789/10/ABC123",
        false,
    )
    .expect("DL-shaped");
    assert_eq!(
        dl.issues,
        [
            "AI (01) does not take (21) (10) in the path in this order: it takes [22] [10] [21] \
             in this order, or [235] (in brackets: optional) (DL URI Syntax 1.7.0 §4.3, §4.4, \
             §4.9)"
        ]
    );
}

#[test]
fn digital_link_reads_short_gtins_and_alphas_only_in_legacy_mode() {
    // URI Syntax 1.3.0 removed both forms: a plain URL by default
    assert!(parse_digital_link("https://id.gs1.org/01/9506000134352", false).is_none());
    assert!(parse_digital_link("https://id.gs1.org/gtin/09506000134352", false).is_none());
    // the legacy option reads them, never as conformant
    for url in [
        "https://id.gs1.org/01/9506000134352",
        "https://id.gs1.org/gtin/09506000134352",
    ] {
        let dl = parse_digital_link(url, true).expect("legacy DL");
        assert_eq!(dl.gtin.as_deref(), Some("09506000134352"), "{url}");
        assert_eq!(dl.issues.len(), 1, "{url}: {:?}", dl.issues);
        assert_eq!(
            dl.canonical.as_deref(),
            Some("https://id.gs1.org/01/09506000134352"),
            "{url}"
        );
    }
}

#[test]
fn digital_link_blog_path_false_positive_guard() {
    for url in [
        "https://example.com/2024/01/15/post",
        "https://example.com/",
        "not a url",
        // a key value that fails its checks: fourteen digits in a blog path
        "https://example.com/2024/01/09506000134353",
    ] {
        assert!(parse_digital_link(url, false).is_none(), "{url}");
    }
    // a valid GTIN after a date-like stem is a Digital Link
    let dl = parse_digital_link("https://example.com/2024/01/09506000134352", false).expect("DL");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.gtin.as_deref(), Some("09506000134352"));
}

#[test]
fn digital_link_bad_values_cite_their_rule() {
    // a bad date in a query attribute, an unknown query AI
    let dl = parse_digital_link("https://id.gs1.org/01/09506000134352?17=269931", false)
        .expect("DL-shaped");
    assert_eq!(
        dl.issues,
        [
            "AI (17) value '269931': the date contains an illegal month of the year \
          (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    // a bad check digit in the key: a plain URL
    assert!(parse_digital_link("https://id.gs1.org/01/09506000134353", false).is_none());
    let dl = parse_digital_link(
        "https://id.gs1.org/01/09506000134352?4399=X&17=270231",
        false,
    )
    .expect("DL");
    assert_eq!(
        dl.issues,
        [
            "query parameter '4399' has an all-numeric key, so it names an AI, and AI (4399) is \
             not defined in the GS1 Barcode Syntax Dictionary 2026-01-27 (DL URI Syntax 1.7.0 \
             §4.10.1)",
            "AI (17) value '270231': the date contains an illegal day of the month \
             (GS1 Barcode Syntax Tests: yymmd0)"
        ]
    );
    // a qualifier value outside CSET 82
    let dl = parse_digital_link("https://id.gs1.org/01/09506000134352/10/A~B", false).expect("DL");
    assert_eq!(
        dl.issues,
        [
            "AI (10) value 'A~B': a non-CSET 82 character was found where a CSET 82 character \
          is expected (GenSpecs 7.11, Table 7-20; GS1 Barcode Syntax Tests: cset82)"
        ]
    );
}

#[test]
fn values_with_an_explicit_end_are_checked_like_the_old_shapes() {
    // the former hand-written date check (GenSpecs §3.4 at the time), through the dictionary
    // linter of AI (17), yymmd0
    use super::issue::IssueCode;
    use super::lint::LintCode;
    let code = |ai: &str, value: &str| {
        parse::check_value(ai, value)
            .first()
            .map(|issue| issue.code)
    };
    assert_eq!(code("17", "261231"), None);
    assert_eq!(code("17", "000101"), None);
    assert_eq!(code("17", "261200"), None);
    let month = Some(IssueCode::Lint(LintCode::IllegalMonth));
    assert_eq!(code("17", "261301"), month);
    assert_eq!(code("17", "260001"), month);
    assert_eq!(
        code("17", "261232"),
        Some(IssueCode::Lint(LintCode::IllegalDay))
    );
    assert_eq!(code("17", "2612"), Some(IssueCode::ValueTooShort));
    assert_eq!(code("17", "26123100"), Some(IssueCode::ValueTooLong));
    assert_eq!(
        code("17", "ab1231"),
        Some(IssueCode::Lint(LintCode::NonDigitCharacter))
    );
    // each former shape: right length with a wrong character, all digits with a wrong length
    let non_digit = Some(IssueCode::Lint(LintCode::NonDigitCharacter));
    assert_eq!(code("20", "1a"), non_digit);
    assert_eq!(code("01", "123"), Some(IssueCode::ValueTooShort));
    assert_eq!(code("30", "12a"), non_digit);
    assert_eq!(code("20", "42"), None);
    assert_eq!(code("01", "09506000134352"), None);
    assert_eq!(code("30", "12345"), None);
}

#[test]
fn the_former_hand_written_subset_is_in_the_dictionary_except_418() {
    // the AIs the scanner validated by hand before the dictionary; (418) was among them by
    // mistake: it is not a GS1 AI
    for ai in [
        "00", "01", "02", "10", "11", "12", "13", "15", "16", "17", "20", "21", "22", "30", "37",
        "235", "240", "241", "250", "251", "410", "411", "414", "417", "3103", "3600", "8005",
        "8011", "8019", "8020", "8200", "90", "91", "95", "99",
    ] {
        assert!(dict::lookup(ai).is_some(), "AI {ai}");
    }
    for unknown in ["418", "409", "419", "4100", "42", "8000", "8201", "3170"] {
        assert!(
            dict::lookup(unknown).is_none(),
            "AI {unknown} must be unknown"
        );
    }
}

#[test]
fn element_string_one_short_of_its_predefined_length_is_too_short() {
    // the AI's length and the value's add up to the predefined total: one character short
    // of it is too short, for a two-digit AI and a four-digit one alike
    let parsed = parse_element_string("010950600013435");
    assert_eq!(
        parsed.issues,
        [
            "AI (01) value '0950600013435': 13 characters, at least 14 required \
          (GenSpecs 3.2, Table 3-1)"
        ]
    );
    let parsed = parse_element_string("310300019");
    assert_eq!(
        parsed.issues,
        ["AI (3103) value '00019': 5 characters, at least 6 required (GenSpecs 3.2, Table 3-1)"]
    );
    assert_eq!(parsed.requisites, [requires("3103", "one of (01), (02)")]);
}

#[test]
fn the_symbol_errors_and_the_item_requisites_are_split() {
    // exclusions, repeats and the digital signature rule are wrong within one symbol: issues
    let parsed = parse_element_string("01095060001343520209506000134352");
    assert_eq!(
        parsed.issues,
        ["AI (01) must not appear with AI (02) (GenSpecs 4.13.1, Table 4-4)"]
    );
    assert_eq!(parsed.requisites, [requires("02", "(37)")]);
    let parsed = parse_element_string(&format!("10A{GS_S}10B{GS_S}0109506000134352"));
    assert_eq!(
        parsed.issues,
        ["AI (10) appears more than once with different values (GenSpecs 4.13)"]
    );
    assert_eq!(parsed.requisites, Vec::<String>::new());
    // a GTIN with indicator digit 9: its measure is a requisite, met by a measure in the symbol
    let parsed = parse_element_string("0199506000134355");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(
        parsed.requisites,
        [
            "AI (01) with indicator digit 9 identifies a variable measure trade item and requires \
             (30), a trade measure (31nn, 32nn, 35nn, 36nn) or (8001), or (242) for a \
             made-to-order variation: none is in this symbol; another symbol on the same item \
             may carry it (GenSpecs 4.13.2, Table 4-5)"
        ]
    );
    for companion in [
        "3012",
        "3103000750",
        "3202000750",
        "3512000050",
        "3642000050",
        "800112345678901203",
        "242123",
    ] {
        let parsed = parse_element_string(&format!("0199506000134355{companion}"));
        assert_eq!(parsed.issues, Vec::<String>::new(), "{companion}");
        assert_eq!(parsed.requisites, Vec::<String>::new(), "{companion}");
    }
    // (242) is a made-to-order variation of a GTIN (01) only, not of a content (02)
    let parsed = parse_element_string(&format!("0299506000134355242123{GS_S}3712"));
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(
        parsed.requisites,
        [
            requires("37", "(00)"),
            "AI (02) with indicator digit 9 identifies a variable measure trade item and requires \
             (30), a trade measure (31nn, 32nn, 35nn, 36nn) or (8001): none is in this symbol; \
             another symbol on the same item may carry it (GenSpecs 4.13.2, Table 4-5)"
                .to_owned(),
        ]
    );
}

#[test]
fn an_amount_payable_requires_the_gtin_it_is_the_price_of() {
    // Table 4-5 (4.13.2) gives (392n), (393n) and (395n) the same companions, (01) and a count
    // or trade measure; the dictionary states the (01) of (392n) alone
    let measure = "one of (30), (31nn), (32nn), (35nn), (36nn)";
    for (ai, data) in [
        ("3922", "3922599"),
        ("3930", "3930978599"),
        ("3932", "3932978599"),
        ("3939", "39399781234567890"),
        ("3950", "3950001299"),
        ("3952", "3952001299"),
        ("3955", "3955001299"),
    ] {
        let parsed = parse_element_string(data);
        assert_eq!(parsed.issues, Vec::<String>::new(), "{data}");
        assert_eq!(
            parsed.requisites,
            [requires(ai, "(01)"), requires(ai, measure)],
            "{data}"
        );
        // the measure alone leaves the GTIN open, once for a repeated AI
        let parsed = parse_element_string(&format!("3103000750{data}{GS_S}{data}"));
        assert_eq!(parsed.issues, Vec::<String>::new(), "{data}");
        assert!(
            parsed.requisites.contains(&requires(ai, "(01)")),
            "{data}: {:?}",
            parsed.requisites
        );
        assert_eq!(
            parsed
                .requisites
                .iter()
                .filter(|requisite| requisite.starts_with(&format!("AI ({ai})")))
                .count(),
            1,
            "{data}: {:?}",
            parsed.requisites
        );
        // the GTIN of contained trade items is another AI: it is not the one the table asks for
        let parsed = parse_element_string(&format!(
            "0299506000134355310300075000106141411234567897371{GS_S}{data}"
        ));
        assert_eq!(parsed.issues, Vec::<String>::new(), "{data}");
        assert_eq!(parsed.requisites, [requires(ai, "(01)")], "{data}");
        // the GTIN and its measure meet both
        let parsed = parse_element_string(&format!("01995060001343553103000750{data}"));
        assert_eq!(parsed.issues, Vec::<String>::new(), "{data}");
        assert_eq!(parsed.requisites, Vec::<String>::new(), "{data}");
    }
    // the amounts and the percentage of a payment slip or a coupon ask for no GTIN
    for (data, wanted) in [
        ("3902599", requires("3902", "one of (255), (8020)")),
        ("3912978599", requires("3912", "(8020)")),
        ("39421234", requires("3942", "(255)")),
    ] {
        let parsed = parse_element_string(data);
        assert_eq!(parsed.issues, Vec::<String>::new(), "{data}");
        assert_eq!(parsed.requisites, [wanted], "{data}");
    }
}

/// The issue of a made-to-order variation number beside a GTIN without indicator digit 9.
fn not_made_to_order(ai: &str, gtin: &str) -> String {
    format!(
        "AI (242) goes only with the GTIN of a made-to-order trade item, whose first digit is 9: \
         the GTIN of AI ({ai}) is '{gtin}' (GenSpecs 4.13.2, Table 4-5)"
    )
}

#[test]
fn a_made_to_order_variation_goes_only_with_indicator_digit_9() {
    // Table 4-5, row (242): (01), (02), (8006) or (8026), each with N1 = 9; 2.6.8.1.5 and 3.5.7
    // exclude a GTIN-8, a GTIN-12, a GTIN-13 and a GTIN-14 with indicator digit 1 to 8
    for (data, ai, gtin) in [
        // a GTIN-13, a GTIN-12, a GTIN-8 and a GTIN-14 with indicator digit 1
        ("0109520123456788242123", "01", "09520123456788"),
        ("0100614141123452242123", "01", "00614141123452"),
        ("0100000095012346242123", "01", "00000095012346"),
        ("0119520123456785242123", "01", "19520123456785"),
    ] {
        let parsed = parse_element_string(data);
        assert_eq!(parsed.issues, [not_made_to_order(ai, gtin)], "{data}");
        assert_eq!(parsed.requisites, Vec::<String>::new(), "{data}");
        assert_eq!(parsed.elements.len(), 2, "{data}");
        // whatever the order of the two
        let turned = parse_element_string(&format!("242123{GS_S}01{gtin}"));
        assert_eq!(turned.issues, parsed.issues, "{data}");
    }
    // the GTIN of contained trade items, and the GTIN part of an individual piece and of
    // contained pieces: the value is named by its GTIN
    let parsed = parse_element_string(&format!("0209520123456788242123{GS_S}3712"));
    assert_eq!(parsed.issues, [not_made_to_order("02", "09520123456788")]);
    assert_eq!(parsed.requisites, [requires("37", "(00)")]);
    let parsed = parse_element_string("8006095201234567880102\u{1d}242123");
    assert_eq!(parsed.issues, [not_made_to_order("8006", "09520123456788")]);
    let parsed = parse_element_string(&format!("8026095201234567880102{GS_S}242123{GS_S}3712"));
    assert_eq!(parsed.issues, [not_made_to_order("8026", "09520123456788")]);
    // the GTIN of a made-to-order trade item takes its variation without a word
    for data in [
        "0199520123456781242123",
        "2421\u{1d}0199520123456781",
        "8006995201234567810102\u{1d}242123",
    ] {
        let parsed = parse_element_string(data);
        assert_eq!(parsed.issues, Vec::<String>::new(), "{data}");
        assert_eq!(parsed.requisites, Vec::<String>::new(), "{data}");
    }
    // no GTIN in this symbol: another symbol may carry it, a requisite as before
    let parsed = parse_element_string("242123");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(
        parsed.requisites,
        [requires("242", "one of (01), (02), (8006), (8026)")]
    );
    // a GTIN that is no GTIN is left to the checks of its value, which say what is wrong
    let parsed = parse_element_string("010952012345678X242123");
    assert_eq!(
        parsed.issues,
        [
            "AI (01) value '0952012345678X': a non-digit character was found where a digit is \
             expected (GS1 Barcode Syntax Tests: csetnumeric)"
        ]
    );
    // the same rule over the elements of a Digital Link
    let dl = parse_digital_link("https://example.com/01/09520123456788?242=123", false)
        .expect("DL-shaped");
    assert_eq!(dl.issues, [not_made_to_order("01", "09520123456788")]);
    assert_eq!((dl.element_string, dl.canonical), (None, None));
    let dl = parse_digital_link("https://example.com/01/99520123456781?242=123", false)
        .expect("DL-shaped");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(
        dl.canonical.as_deref(),
        Some("https://id.gs1.org/01/99520123456781?242=123")
    );
}

#[test]
fn digital_link_lists_the_requisites_its_ais_leave_open() {
    // a lot attribute under an SSCC: (10) qualifies a trade item key the URI does not carry
    let dl = parse_digital_link("https://id.gs1.org/00/106141411234567897?10=LOT1", false)
        .expect("DL-shaped");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(
        dl.requisites,
        [requires("10", "one of (01), (02), (03), (8006), (8026)")]
    );
    // a GTIN with indicator digit 9 needs its measure; a measure attribute meets it
    let dl = parse_digital_link("https://id.gs1.org/01/99506000134355", false).expect("DL-shaped");
    assert_eq!(dl.requisites.len(), 1, "{:?}", dl.requisites);
    let dl = parse_digital_link("https://id.gs1.org/01/99506000134355?3103=000750", false)
        .expect("DL-shaped");
    assert_eq!(dl.requisites, Vec::<String>::new());
    // an AI outside the dictionary takes no part: it carries its own issue
    let dl = parse_digital_link("https://id.gs1.org/01/09506000134352?4399=1", false)
        .expect("DL-shaped");
    assert_eq!(dl.issues.len(), 1, "{:?}", dl.issues);
    assert_eq!(dl.requisites, Vec::<String>::new());
    // every association rule applies: a content GTIN excludes the trade item's own
    let dl = parse_digital_link(
        "https://id.gs1.org/01/09506000134352?02=09506000134352",
        false,
    )
    .expect("DL-shaped");
    assert_eq!(
        dl.issues,
        ["AI (01) must not appear with AI (02) (GenSpecs 4.13.1, Table 4-4)"]
    );
    assert_eq!(dl.requisites, [requires("02", "(37)")]);
}

#[test]
fn digital_link_reads_every_qualifier_in_its_place() {
    // all three key qualifiers, CPV first: each takes the segment after
    // its own, 22 at rank 0 is in order, the third one is still read,
    // and a query key that is not all digits is no AI attribute
    let dl = parse_digital_link(
        "https://id.gs1.org/01/09506000134352/22/CPV1/10/LOT1/21/SER1?src=mail&17=261231",
        false,
    )
    .expect("DL-shaped");
    assert_eq!(dl.issues, Vec::<String>::new());
    assert_eq!(dl.ignored, ["src=mail"]);
    let pairs: Vec<(&str, &str)> = dl
        .elements
        .iter()
        .map(|e| (e.ai.as_str(), e.value.as_str()))
        .collect();
    assert_eq!(
        pairs,
        vec![
            ("01", "09506000134352"),
            ("22", "CPV1"),
            ("10", "LOT1"),
            ("21", "SER1"),
            ("17", "261231"),
        ]
    );
}

#[test]
fn a_character_outside_ascii_is_reported_by_its_component() {
    // AI (253): N13 then an optional X..17. The 13th byte falls inside "é" (bytes 12 and 13):
    // lengths count bytes, so a value that is not ASCII is checked component by component
    let parsed = parse_element_string("253950600013435\u{e9}X");
    assert_eq!(
        parsed.elements,
        [Gs1Element {
            ai: "253".into(),
            value: "950600013435\u{e9}X".into()
        }]
    );
    // the character is in the numeric component, not in the X..17 one where CSET 82 would
    // name it instead
    assert_eq!(
        parsed.issues,
        [
            "AI (253) value '950600013435\u{e9}X': a non-digit character was found where a digit \
             is expected (GS1 Barcode Syntax Tests: csetnumeric)"
        ]
    );
}

#[test]
fn only_a_well_formed_gtin_of_ai_01_or_02_needs_a_variable_measure() {
    // AI (03) starting with 9 is no variable measure GTIN
    let parsed = parse_element_string("0399506000134355");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(parsed.requisites, Vec::<String>::new());
    // a GTIN one digit short is an error of its own, not a variable measure trade item
    let parsed = parse_element_string("019950600013435");
    assert_eq!(parsed.issues.len(), 1, "{:?}", parsed.issues);
    assert_eq!(parsed.requisites, Vec::<String>::new());
    // the same GTIN twice needs its measure once
    let parsed = parse_element_string("01995060001343550199506000134355");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(parsed.requisites.len(), 1, "{:?}", parsed.requisites);
}

#[test]
fn a_serialised_key_beside_a_digital_signature_needs_its_serial() {
    let serial = |ai: &str| {
        format!(
            "AI ({ai}) must include its serial component when a digital signature (8030) is \
             present (GenSpecs 2.6.16, 3.9.19)"
        )
    };
    // GDTI (253) without and with its serial, before a signature
    let parsed = parse_element_string("2539506000134352\u{1d}8030DIGSIGNATURE");
    assert_eq!(parsed.issues, [serial("253")]);
    let parsed = parse_element_string("2539506000134352X\u{1d}8030DIGSIGNATURE");
    assert_eq!(parsed.issues, Vec::<String>::new());
    // a key of the same length that is no serialised key is left alone
    let parsed = parse_element_string("0109506000134352218\u{1d}8030DIGSIGNATURE");
    assert_eq!(parsed.issues, Vec::<String>::new());
    // without a signature a GDTI needs no serial
    let parsed = parse_element_string("2539506000134352");
    assert_eq!(parsed.issues, Vec::<String>::new());
}

#[test]
fn linters_the_general_specifications_state_cite_their_section() {
    // csumalpha (GenSpecs 7.9.5), CSET 39 (Table 7-21) and CSET 64 (Table 7-22), with the
    // key each AI needs so that only the linter speaks
    let cases = [
        (
            "801312345678901234567890",
            "AI (8013) value '12345678901234567890': the alphanumeric check-character pair are \
             incorrect (GenSpecs 7.9.5; GS1 Barcode Syntax Tests: csumalpha)",
        ),
        (
            "8010ab",
            "AI (8010) value 'ab': a non-CSET 39 character was found where a CSET 39 character is \
             expected (GenSpecs 7.11, Table 7-21; GS1 Barcode Syntax Tests: cset39)",
        ),
        (
            "0109506000134352\u{1d}8030DIG!SIG",
            "AI (8030) value 'DIG!SIG': a non-CSET 64 character was found where a CSET 64 \
             character is expected (GenSpecs 7.11, Table 7-22; GS1 Barcode Syntax Tests: cset64)",
        ),
        (
            "0109506000134352\u{1d}803012345",
            "AI (8030) value '12345': the CSET 64 data has a length that no encoding produces \
             (GenSpecs 7.11, Table 7-22; GS1 Barcode Syntax Tests: cset64)",
        ),
        (
            "0109506000134352\u{1d}8030123=",
            "AI (8030) value '123=': the final CSET 64 character has unused bits that are not \
             zero (GenSpecs 7.11, Table 7-22; GS1 Barcode Syntax Tests: cset64)",
        ),
    ];
    let actual: Vec<(&str, Vec<String>)> = cases
        .iter()
        .map(|(data, _)| (*data, parse_element_string(data).issues))
        .collect();
    let expected: Vec<(&str, Vec<String>)> = cases
        .iter()
        .map(|(data, issue)| (*data, vec![(*issue).to_owned()]))
        .collect();
    assert_eq!(actual, expected);
}

/// Elements written `AI=value`, one pair per word.
fn elements_of(pairs: &str) -> Vec<Gs1Element> {
    pairs
        .split_whitespace()
        .filter_map(|pair| pair.split_once('='))
        .map(|(ai, value)| Gs1Element {
            ai: ai.to_owned(),
            value: value.to_owned(),
        })
        .collect()
}

#[test]
fn element_string_of_separates_only_a_variable_length_value_that_another_follows() {
    let string_of = |pairs: &str| element_string_of(&elements_of(pairs));
    // (01) and (17) have predefined lengths (Table 7-6): no separator
    let fixed = string_of("01=09506000134352 17=271231");
    assert_eq!(fixed, "010950600013435217271231");
    // (10) has none: a GS ends it before the (17) that follows
    let lot = string_of("01=09506000134352 10=L4827 17=271231");
    assert_eq!(lot, "010950600013435210L4827\u{1d}17271231");
    // nothing follows the last value: no trailing GS
    let last = string_of("01=09506000134352 10=L4827");
    assert_eq!(last, "010950600013435210L4827");
    // the elements' own order, whatever it is
    let reversed = string_of("17=271231 01=09506000134352");
    assert_eq!(reversed, "172712310109506000134352");
    // a four-digit AI of a predefined-length prefix (32)
    let weight = string_of("01=09506000134352 3202=000125 17=271231");
    assert_eq!(weight, "0109506000134352320200012517271231");
    // two variable lengths in a row
    let both = string_of("10=L4827 21=S1001 17=271231");
    assert_eq!(both, "10L4827\u{1d}21S1001\u{1d}17271231");
    // an AI outside the dictionary is judged by its prefix (31: predefined), and an AI
    // without two digits gets the separator
    let unknown = string_of("3170=000750 1=X 01=09506000134352");
    assert_eq!(unknown, "31700007501X\u{1d}0109506000134352");
    assert_eq!(string_of(""), "");
}

#[test]
fn element_string_of_is_the_digital_link_element_string() {
    // the URI's elements in its order, path then query, give the element string the URI
    // states, byte for byte
    for (uri, element_string) in [
        (
            "https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231",
            "010950600013435210L4827\u{1d}21S1001\u{1d}17271231",
        ),
        (
            "https://example.com/01/19523123123336/22/TEST/10/ABC/21/XYZ",
            "011952312312333622TEST\u{1d}10ABC\u{1d}21XYZ",
        ),
        (
            "https://id.gs1.org/01/09506000134352?17=271231&3103=000125",
            "0109506000134352172712313103000125",
        ),
    ] {
        let link = parse_digital_link(uri, false).expect("a Digital Link URI");
        assert_eq!(link.issues, Vec::<String>::new(), "{uri}");
        assert_eq!(
            link.element_string.as_deref(),
            Some(element_string),
            "{uri}"
        );
        assert_eq!(element_string_of(&link.elements), element_string, "{uri}");
    }
}

/// Valid elements of distinct AIs, fixed and variable lengths mixed, as `AI=value`.
const ROUND_TRIP: [&str; 9] = [
    "01=09506000134352",
    "10=L4827",
    "17=271231",
    "21=S1001",
    "3103=000125",
    "240=ADD-1",
    "11=261130",
    "400=PO77",
    "90=MUTUAL",
];

proptest::proptest! {
    #[test]
    fn element_string_of_reads_back_to_its_elements(
        picks in proptest::sample::subsequence(ROUND_TRIP.to_vec(), 0..=ROUND_TRIP.len()),
        turn in 0..ROUND_TRIP.len(),
    ) {
        // a subsequence keeps the table's order: turning it varies which AI comes first
        let mut picks = picks;
        let len = picks.len().max(1);
        picks.rotate_left(turn % len);
        let elements = elements_of(&picks.join(" "));
        let data = element_string_of(&elements);
        proptest::prop_assert_eq!(parse_element_string(&data).elements, elements, "{:?}", data);
    }
}

/// The issue string of a Restricted Circulation Number under `ai`, as `prefix` writes it.
fn rcn(subject: &str, scope: &str) -> String {
    format!(
        "{subject} is a Restricted Circulation Number for use within {scope}, not a GTIN: no AI \
         may carry one (GenSpecs 1.2.2.2.1)"
    )
}

#[test]
fn no_ai_may_carry_a_restricted_circulation_number() {
    let region = "a geographic region";
    let company = "a company";
    // AI (01), (02) and (03): the whole value is the GTIN, read after its indicator digit
    let cases = [
        ("0102012345000001", "AI (01) value '02012345000001'", region),
        ("0100212345000007", "AI (01) value '00212345000007'", region),
        ("0112012345000008", "AI (01) value '12012345000008'", region),
        (
            "0100412345678903",
            "AI (01) value '00412345678903'",
            company,
        ),
        // zero-filled GTIN-8s under GS1-8 Prefixes 000 to 099 and 200 to 299 (Table 1-5)
        (
            "0100000002345673",
            "AI (01) value '00000002345673'",
            company,
        ),
        (
            "0100000023456785",
            "AI (01) value '00000023456785'",
            company,
        ),
        (
            "0100000001234565",
            "AI (01) value '00000001234565'",
            company,
        ),
        ("0392012345000004", "AI (03) value '92012345000004'", region),
        // the GS1 Syntax Engine's test GTIN: GS1 Prefix 23 after its indicator digit
        ("0112312312312333", "AI (01) value '12312312312333'", region),
    ];
    for (data, subject, scope) in cases {
        let parsed = parse_element_string(data);
        assert_eq!(parsed.issues, [rcn(subject, scope)], "{data}");
        assert_eq!(parsed.elements.len(), 1, "{data}");
    }
    // AI (02) with its count: one issue, the requisite of (02) left as it was
    let parsed = parse_element_string("020201234500000137012");
    assert_eq!(
        parsed.issues,
        [rcn("AI (02) value '02012345000001'", region)]
    );
    // the GTIN part of (8006) and (8026): the 14 digits before the piece numbers
    for ai in ["8006", "8026"] {
        let parsed = parse_element_string(&format!("{ai}020123450000010102"));
        assert_eq!(
            parsed.issues,
            [rcn(
                &format!("AI ({ai}) value '020123450000010102': its GTIN part '02012345000001'"),
                region
            )],
            "{ai}"
        );
    }
    // a variable measure GTIN with a measure: the RCN is the one issue
    let parsed = parse_element_string("01920123450000043103000750");
    assert_eq!(
        parsed.issues,
        [rcn("AI (01) value '92012345000004'", region)]
    );
    assert_eq!(parsed.requisites, Vec::<String>::new());
}

#[test]
fn a_gtin_and_the_other_ais_carry_no_restricted_circulation_issue() {
    for data in [
        // GS1 Company Prefixes, a U.P.C. Company Prefix, a GTIN-8, demonstration numbers
        "0109506000134352",
        "0100012345678905",
        "0100000095012346",
        "0109520123456788",
        // an SSCC and a GLN under GS1 Prefix 02 are no GTIN: the rule leaves them
        "00002123456789012347",
        "4140212345678909",
    ] {
        let parsed = parse_element_string(data);
        assert!(
            parsed
                .issues
                .iter()
                .all(|issue| !issue.contains("Restricted Circulation")),
            "{data}: {:?}",
            parsed.issues
        );
    }
    for data in [
        "0109506000134352",
        "00002123456789012347",
        "4140212345678909",
    ] {
        assert_eq!(
            parse_element_string(data).issues,
            Vec::<String>::new(),
            "{data}"
        );
    }
}

#[test]
fn a_restricted_circulation_number_is_reported_once_beside_its_other_issues() {
    // a wrong check digit is still read for its prefix: both issues, in the order found
    let parsed = parse_element_string("0102012345000002");
    assert_eq!(parsed.issues.len(), 2, "{:?}", parsed.issues);
    assert!(
        parsed.issues[0].contains("check digit"),
        "{:?}",
        parsed.issues
    );
    assert_eq!(
        parsed.issues[1],
        rcn("AI (01) value '02012345000002'", "a geographic region")
    );
    // the same AI and value twice: one issue
    let parsed = parse_element_string("01020123450000010102012345000001");
    assert_eq!(
        parsed.issues,
        [rcn("AI (01) value '02012345000001'", "a geographic region")]
    );
    // a value too short to hold a GTIN is left to its own checks
    let parsed = parse_element_string("01020123450000");
    assert!(
        parsed
            .issues
            .iter()
            .all(|issue| !issue.contains("Restricted Circulation")),
        "{:?}",
        parsed.issues
    );
}

#[test]
fn an_ean_upc_symbol_may_carry_a_restricted_circulation_number() {
    // EAN-13 2012345000001, UPC-A 412345678903, EAN-8 02345673, each zero-filled to 14
    for gtin14 in ["02012345000001", "00412345678903", "00000002345673"] {
        let ean = parse_ean_upc(gtin14);
        assert_eq!(ean.issues, Vec::<String>::new(), "{gtin14}");
        assert_eq!(ean.gtin.as_deref(), Some(gtin14));
        assert_eq!(
            ean.elements,
            [Gs1Element {
                ai: "01".into(),
                value: gtin14.into()
            }]
        );
        // the same digits under AI (01), as GS1 DataBar and ITF-14 carry them: an issue
        let databar = parse_gtin(gtin14);
        assert_eq!(databar.issues.len(), 1, "{gtin14}: {:?}", databar.issues);
        assert!(
            databar.issues[0].ends_with("(GenSpecs 1.2.2.2.1)"),
            "{:?}",
            databar.issues
        );
    }
    // every other rule still applies to an EAN/UPC symbol's digits
    let wrong = parse_ean_upc("02012345000002");
    assert_eq!(wrong.issues.len(), 1, "{:?}", wrong.issues);
    assert!(
        wrong.issues[0].contains("check digit"),
        "{:?}",
        wrong.issues
    );
    assert_eq!(
        parse_ean_upc("09506000134352"),
        parse_gtin("09506000134352")
    );
}

#[test]
fn a_digital_link_may_carry_no_restricted_circulation_number() {
    let dl = parse_digital_link("https://id.gs1.org/01/02012345000001", false).expect("DL-shaped");
    assert_eq!(
        dl.issues,
        [rcn("AI (01) value '02012345000001'", "a geographic region")]
    );
    assert_eq!(dl.gtin.as_deref(), Some("02012345000001"));
    assert_eq!(dl.element_string, None);
    assert_eq!(dl.canonical, None);
    // a GTIN-8 RCN in a query attribute, (02) of a logistic unit
    let dl = parse_digital_link(
        "https://id.gs1.org/00/106141411234567897?02=00000023456785&37=5",
        false,
    )
    .expect("DL-shaped");
    assert_eq!(
        dl.issues,
        [rcn("AI (02) value '00000023456785'", "a company")]
    );
    // the same URIs with a GTIN: conformant
    let dl = parse_digital_link("https://id.gs1.org/01/09506000134352", false).expect("DL-shaped");
    assert_eq!(dl.issues, Vec::<String>::new());
}

// ---------------------------------------------------------------------------
// GSCN 25-306 regression watch (issue #418)
//
// The vendored GS1 Barcode Syntax Dictionary is release 2026-01-27. GSCN 25-306,
// "Mandatory associations for (03)", is on the dictionary's main branch
// (commit a8864066, 27 July 2026) under the unreleased heading of its CHANGES
// file; no dictionary release carries it yet.
//
// The tests below pin the pre-GSCN behavior so a silent dictionary bump fails,
// and each test names what to change once the next dictionary release is
// vendored. The release string on `dict_generated::RELEASE` and every "2026-01-27"
// in error messages move with the vendored file.
// ---------------------------------------------------------------------------

#[test]
fn gscn_25_306_watch_dictionary_release_is_pinned() {
    // Guard against a silent bump. Change this string, and every "2026-01-27"
    // literal in this test file and in the error-message tests above, when the
    // vendored dictionary moves to the release that carries GSCN 25-306.
    assert_eq!(crate::dict::DICTIONARY_RELEASE, "2026-01-27");
}

#[test]
fn gscn_25_306_watch_ai_03_with_7021_is_an_unmet_requisite_today() {
    // (03) with (7021) and no other AI. Pre-GSCN the dictionary says (7021)
    // requires (01) or (8006), so the pair fails a requisite without issues.
    //
    // Post-GSCN: `req=01,03,8006`. The requisite disappears and the pair becomes
    // conformant. When the vendored dictionary moves, this test must flip to
    //     assert_eq!(parsed.requisites, Vec::<String>::new());
    let parsed = parse_element_string("03995060001343557021ABCD");
    assert_eq!(parsed.issues, Vec::<String>::new());
    assert_eq!(parsed.requisites, [requires("7021", "one of (01), (8006)")]);
}

#[test]
fn gscn_25_306_watch_ai_03_with_8006_is_conformant_today() {
    // (03) with (8006): pre-GSCN neither excludes the other, and (8006)
    // has no `req=`. The pair is conformant in one symbol.
    //
    // Post-GSCN: (8006) excludes (03). The pair becomes a mutex issue; when
    // the vendored dictionary moves, replace the assertions with
    //     assert_eq!(parsed.issues.len(), 1);
    //     assert!(parsed.issues[0].contains("(8006)") && parsed.issues[0].contains("(03)"));
    // and keep `requisites` empty.
    let parsed = parse_element_string("03995060001343558006995060001343550101");
    assert_eq!(parsed.issues, Vec::<String>::new(), "issues");
    assert_eq!(parsed.requisites, Vec::<String>::new(), "requisites");
}
