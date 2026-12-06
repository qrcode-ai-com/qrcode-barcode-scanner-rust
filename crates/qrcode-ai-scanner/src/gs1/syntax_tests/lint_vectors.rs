//! The reference linter unit-test vectors, run against the scanner's linters.
//!
//! Vectors: GS1 Barcode Syntax Dictionary, `src/lint_*.c` unit tests, tag 2026-01-27,
//! Copyright (c) 2022-2025 GS1 AISBL, Apache License 2.0, extracted into
//! `fixtures/gs1/lint-vectors.tsv` by `scripts/extract-gs1-lint-vectors.py`. The
//! loop-generated `gcppos1`/`gcppos2` cases are ported by hand below.

use std::collections::BTreeMap;

use crate::gs1::lint::{LintCode, Linter};

pub(super) const VECTORS: &str = include_str!("../../../../../fixtures/gs1/lint-vectors.tsv");

/// Cases where the scanner deliberately differs from the reference: the CSET 64 padding rule of
/// RFC 4648 (see `Linter::Cset64`). `None` expects acceptance.
type Expected = Option<(&'static str, &'static str)>;

const DEVIATIONS: &[(&str, &str, Expected)] = &[
    ("cset64", "12=", Some(("INVALID_CSET64_PADDING", "12*=*"))),
    ("cset64", "1==", Some(("INVALID_CSET64_PADDING", "1*==*"))),
    ("cset64", "123=", None),
    ("cset64", "12==", None),
];

/// Cases the reference vectors leave out, in their notation (`None` expects acceptance):
/// coupon data with more than one excess character (each reference case has exactly one), a
/// bad percent sequence right after a good one (no reference case has two), and years below
/// 100, whose century digits are zero.
const BEYOND_THE_REFERENCE: &[(&str, &str, Expected)] = &[
    (
        "couponcode",
        "012345612345611110123012",
        Some(("COUPON_EXCESS_DATA", "012345612345611110123*012*")),
    ),
    (
        "couponposoffer",
        "00123456123456012345678",
        Some(("COUPON_EXCESS_DATA", "001234561234560123456*78*")),
    ),
    (
        "pcenc",
        "ABC%20%fgXYZ",
        Some(("INVALID_PERCENT_SEQUENCE", "ABC%20*%fg*XYZ")),
    ),
    ("yyyymmd0", "00040229", None),
    ("yyyymmd0", "00010229", Some(("ILLEGAL_DAY", "000102*29*"))),
];

struct Vector {
    linter: String,
    data: Vec<u8>,
    expected: Option<(String, Vec<u8>)>,
    source: String,
}

fn unescape(field: &str) -> Vec<u8> {
    let bytes = field.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match (bytes[i], bytes.get(i + 1)) {
            (b'\\', Some(b'\\')) => {
                out.push(b'\\');
                i += 2;
            }
            (b'\\', Some(b'x')) => {
                let hex = std::str::from_utf8(&bytes[i + 2..i + 4]).unwrap();
                out.push(u8::from_str_radix(hex, 16).unwrap());
                i += 4;
            }
            (byte, _) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    out
}

fn vectors() -> Vec<Vector> {
    VECTORS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 6, "{line}");
            let expected = match fields[1] {
                "PASS" => None,
                "FAIL" => Some((fields[3].to_owned(), unescape(fields[4]))),
                other => panic!("bad verdict {other}"),
            };
            Vector {
                linter: fields[0].to_owned(),
                data: unescape(fields[2]),
                expected,
                source: fields[5].to_owned(),
            }
        })
        .collect()
}

fn code_for(reference: &str) -> LintCode {
    let name = format!("GS1_LINTER_{reference}");
    LintCode::ALL
        .into_iter()
        .find(|code| code.reference_name() == name)
        .unwrap_or_else(|| panic!("no code for {name}"))
}

fn markup(data: &[u8], position: usize, length: usize) -> Vec<u8> {
    let mut out = data[..position].to_vec();
    out.push(b'*');
    out.extend_from_slice(&data[position..position + length]);
    out.push(b'*');
    out.extend_from_slice(&data[position + length..]);
    out
}

fn check(linter_name: &str, data: &[u8], expected: Option<(&str, &[u8])>, source: &str) {
    let linter = Linter::from_name(linter_name).unwrap_or_else(|| panic!("{linter_name}"));
    let result = linter.check_bytes(data);
    let shown = String::from_utf8_lossy(data);
    match (expected, result) {
        (None, Ok(())) => {}
        (None, Err(error)) => panic!("{source}: {linter_name}({shown:?}) failed with {error:?}"),
        (Some((code, _)), Ok(())) => {
            panic!("{source}: {linter_name}({shown:?}) passed, expected {code}")
        }
        (Some((code, expected_markup)), Err(error)) => {
            assert_eq!(
                error.code(),
                code_for(code),
                "{source}: {linter_name}({shown:?})"
            );
            assert_eq!(
                markup(data, error.position(), error.length()),
                expected_markup,
                "{source}: {linter_name}({shown:?}) highlight"
            );
        }
    }
    // The &str entry point agrees on the verdict and code, and its range slices the input.
    if let Ok(text) = std::str::from_utf8(data) {
        match (linter.check(text), result) {
            (Ok(()), Ok(())) => {}
            (Err(widened), Err(exact)) => {
                assert_eq!(widened.code(), exact.code());
                assert!(text.get(widened.range()).is_some(), "{source}");
                assert!(widened.position() <= exact.position());
                assert!(widened.range().end >= exact.range().end);
            }
            (left, right) => panic!("{source}: &str and byte verdicts differ: {left:?} {right:?}"),
        }
    }
}

#[test]
fn reference_vectors_pass() {
    let vectors = vectors();
    assert_eq!(vectors.len(), 5657);
    let mut deviations_seen = 0;
    let mut per_linter: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for vector in &vectors {
        let counts = per_linter.entry(vector.linter.as_str()).or_default();
        if vector.expected.is_some() {
            counts.1 += 1;
        } else {
            counts.0 += 1;
        }
        if let Some((_, _, ours)) = DEVIATIONS
            .iter()
            .find(|(linter, data, _)| *linter == vector.linter && data.as_bytes() == vector.data)
        {
            deviations_seen += 1;
            let ours = ours.map(|(code, markup)| (code, markup.as_bytes()));
            check(&vector.linter, &vector.data, ours, &vector.source);
            continue;
        }
        let expected = vector
            .expected
            .as_ref()
            .map(|(code, markup)| (code.as_str(), markup.as_slice()));
        check(&vector.linter, &vector.data, expected, &vector.source);
    }
    assert_eq!(deviations_seen, DEVIATIONS.len());
    // Every linter except the loop-tested gcppos1/gcppos2 has vectors, passing and failing.
    for linter in Linter::ALL {
        if matches!(linter, Linter::Gcppos1 | Linter::Gcppos2) {
            continue;
        }
        let (pass, fail) = per_linter.get(linter.name()).copied().unwrap_or_default();
        assert!(pass > 0 && fail > 0, "{linter}: {pass} pass, {fail} fail");
    }
    assert_eq!(per_linter.len(), Linter::ALL.len() - 2);
}

/// Runs first and alone (`.config/nextest.toml`): a step over a percent sequence that stays at
/// the start of the data spins every test that lints a value starting with one, while this
/// check, whose sequences start further in, fails at once.
#[test]
fn cases_beyond_the_reference_pass() {
    for (linter, data, expected) in BEYOND_THE_REFERENCE {
        let expected = expected.map(|(code, markup)| (code, markup.as_bytes()));
        check(linter, data.as_bytes(), expected, "beyond the reference");
    }
}

// Ported from lint_gcppos1.c and lint_gcppos2.c (GS1 Barcode Syntax Dictionary, tag
// 2026-01-27, Apache-2.0), whose cases the reference generates in loops.
#[test]
fn gcppos_vectors_pass() {
    for data in ["01234", "0123", "0123A"] {
        check("gcppos1", data.as_bytes(), None, "lint_gcppos1.c");
    }
    let short1 = [("012", "*012*"), ("01", "*01*"), ("0", "*0*"), ("", "**")];
    for (data, markup) in short1 {
        let expected = Some(("TOO_SHORT_FOR_GCP", markup.as_bytes()));
        check("gcppos1", data.as_bytes(), expected, "lint_gcppos1.c");
    }
    let bad1 = [
        ("012AA", "012*A*A"),
        ("01AAA", "01*A*AA"),
        ("0AAAA", "0*A*AAA"),
        ("AAAAA", "*A*AAAA"),
    ];
    for (data, markup) in bad1 {
        let expected = Some(("INVALID_GCP_PREFIX", markup.as_bytes()));
        check("gcppos1", data.as_bytes(), expected, "lint_gcppos1.c");
    }

    for data in ["I01234", "I0123", "I0123A"] {
        check("gcppos2", data.as_bytes(), None, "lint_gcppos2.c");
    }
    let short2 = [
        ("I012", "I*012*"),
        ("I01", "I*01*"),
        ("I0", "I*0*"),
        ("I", "*I*"),
        ("", "**"),
    ];
    for (data, markup) in short2 {
        let expected = Some(("TOO_SHORT_FOR_GCP", markup.as_bytes()));
        check("gcppos2", data.as_bytes(), expected, "lint_gcppos2.c");
    }
    let bad2 = [
        ("I012AA", "I012*A*A"),
        ("I01AAA", "I01*A*AA"),
        ("I0AAAA", "I0*A*AAA"),
        ("IAAAAA", "I*A*AAAA"),
    ];
    for (data, markup) in bad2 {
        let expected = Some(("INVALID_GCP_PREFIX", markup.as_bytes()));
        check("gcppos2", data.as_bytes(), expected, "lint_gcppos2.c");
    }
}

#[test]
fn linter_errors_stay_inside_arbitrary_input() {
    // Every linter over every short byte string of a small alphabet: no panic, and every
    // error range lies within the data.
    let alphabet: &[u8] = b"09A=-/%_\xC3\xA9 ";
    let mut data = Vec::new();
    for len in 0..=4u32 {
        let total = alphabet.len().pow(len);
        for mut index in 0..total {
            data.clear();
            for _ in 0..len {
                data.push(alphabet[index % alphabet.len()]);
                index /= alphabet.len();
            }
            for linter in Linter::ALL {
                if let Err(error) = linter.check_bytes(&data) {
                    assert!(
                        error.range().end <= data.len(),
                        "{linter} {data:?} {error:?}"
                    );
                }
                if let Ok(text) = std::str::from_utf8(&data)
                    && let Err(error) = linter.check(text)
                {
                    assert!(text.get(error.range()).is_some(), "{linter} {text:?}");
                }
            }
        }
    }
}
