//! Robustness: random strings biased towards GS1 syntax, and valid element strings of every AI
//! before and after random mutations.
//!
//! The parser must return without panicking; every element it reports must be a dictionary
//! AI whose AI and value stand together in the input; and whenever the syntax is clean the
//! elements must survive their own transmitted rendering unchanged.

use std::time::{Duration, Instant};

use proptest::prelude::*;

use super::generate::{Rng, Samples, ai_value, mutate, random_elements, render};
use super::{codes, pairs, syntax_codes};
use crate::dict::{entries, lookup};
use crate::element::Parsed;
use crate::issue::IssueCode;
use crate::parse::{check_value, parse_element_strings};
use crate::{Gs1Element, digital_link_of, parse_digital_link};

const MUTATED_CASES: usize = 20_000;

/// The length of the long texts, in bytes.
const LONG: usize = 1_000_000;

/// More time than an unoptimised build on a busy machine takes to read [`LONG`] bytes when each
/// byte and each element costs a bounded number of steps.
const LONG_READ: Duration = Duration::from_secs(15);

fn owned_pairs(parsed: &Parsed<'_>) -> Vec<(String, String)> {
    pairs(parsed)
        .into_iter()
        .map(|(ai, value)| (ai.to_owned(), value.to_owned()))
        .collect()
}

/// Checks the invariants of one result; returns whether its syntax was clean.
fn check(input: &str, parsed: &Parsed<'_>) -> bool {
    for element in &parsed.elements {
        assert!(lookup(element.ai()).is_some(), "{input:?}: {element:?}");
        assert!(
            input.contains(&format!("{}{}", element.ai(), element.value())),
            "{input:?}: {element:?}"
        );
    }
    if !syntax_codes(parsed).is_empty() {
        return false;
    }
    let expected = owned_pairs(parsed);
    let rendered = render(&expected);
    let again = parse_element_strings(&rendered);
    assert_eq!(syntax_codes(&again), [], "{input:?} -> {rendered:?}");
    assert_eq!(owned_pairs(&again), expected, "{input:?} -> {rendered:?}");
    true
}

#[test]
fn every_ai_round_trips_with_valid_values() {
    let samples = Samples::load();
    let mut rng = Rng::new(0x4753_3141_4C4C_4149);
    for entry in entries() {
        for _ in 0..8 {
            let value = ai_value(&mut rng, &samples, entry);
            let elements = vec![(entry.ai().to_owned(), value.clone())];
            let data = render(&elements);
            let parsed = parse_element_strings(&data);
            assert_eq!(syntax_codes(&parsed), [], "{data:?}: {:?}", parsed.issues);
            assert_eq!(owned_pairs(&parsed), elements, "{data:?}");
            assert_eq!(
                check_value(entry.ai(), &value),
                [],
                "({}){value}",
                entry.ai()
            );
        }
    }
}

#[test]
fn mutated_element_strings_never_panic_and_round_trip() {
    let samples = Samples::load();
    let mut rng = Rng::new(0x4753_3120_4D55_5441);
    let (mut valid_before, mut valid_after) = (0usize, 0usize);
    for index in 0..MUTATED_CASES {
        let elements = random_elements(&mut rng, &samples, 5);
        let mut data = render(&elements);
        // The unmutated rendering always parses back to the elements it came from.
        if index % 4 == 0 {
            let parsed = parse_element_strings(&data);
            assert_eq!(syntax_codes(&parsed), [], "{data:?}: {:?}", parsed.issues);
            assert_eq!(owned_pairs(&parsed), elements, "{data:?}");
            valid_before += 1;
        }
        for _ in 0..rng.range(1, 3) {
            data = mutate(&mut rng, &data);
        }
        if check(&data, &parse_element_strings(&data)) {
            valid_after += 1;
        }
    }
    assert_eq!(valid_before, MUTATED_CASES / 4);
    // Mutations break most strings but not all (a changed value can still be valid).
    assert!(valid_after > MUTATED_CASES / 50, "{valid_after}");
    assert!(valid_after < MUTATED_CASES / 2, "{valid_after}");
}

#[test]
fn a_long_element_string_is_read_in_time_proportional_to_its_length() {
    // each kind of element, again and again: its text, whether it is an element of the
    // dictionary, and the codes of the issues of the whole
    let kinds = [
        ("0109520123456788", true, vec![]),
        ("11261226", true, vec![IssueCode::RequiredAiMissing]),
        ("10A\u{1d}", true, vec![IssueCode::RequiredAiMissing]),
        ("3180261226", false, vec![IssueCode::UnknownAi; LONG / 10]),
        ("ZZZ\u{1d}", false, vec![IssueCode::NoAiForPrefix; LONG / 4]),
    ];
    let mut late = Vec::new();
    for (element, known, expected) in kinds {
        let count = LONG / element.len();
        let data = element.repeat(count);
        assert_eq!(data.len(), LONG, "{element:?}");
        let start = Instant::now();
        let parsed = parse_element_strings(&data);
        let taken = start.elapsed();
        assert_eq!(parsed.elements.len(), if known { count } else { 0 });
        assert!(codes(&parsed.issues) == expected, "{element:?}");
        if taken > LONG_READ {
            late.push((element, taken));
        }
    }
    assert_eq!(late, [], "each within {LONG_READ:?}");
}

#[test]
fn a_long_digital_link_is_read_in_time_proportional_to_its_length() {
    // each kind of path with each kind of query string, a pair of them again and again: the
    // pair, and how many AIs it holds
    let paths = [("", 0), ("/22/2A", 1), ("/21/A1", 1), ("/99/A1", 1)];
    let queries = [("", 0), ("17=261226&", 1), ("10=A&", 1), ("page=1&", 0)];
    let mut late = Vec::new();
    for (path, in_path) in paths {
        for (query, in_query) in queries {
            let parts = usize::from(!path.is_empty()) + usize::from(!query.is_empty());
            let times = |pair: &str| (LONG / parts.max(1)).checked_div(pair.len()).unwrap_or(0);
            let uri = format!(
                "https://example.com/01/09520123456788{}?{}",
                path.repeat(times(path)),
                query.repeat(times(query))
            );
            let start = Instant::now();
            let link = parse_digital_link(&uri, false).expect("a Digital Link URI");
            let taken = start.elapsed();
            assert_eq!(
                link.elements.len(),
                1 + in_path * times(path) + in_query * times(query)
            );
            assert_eq!(link.ignored.len(), (1 - in_query) * times(query));
            if taken > LONG_READ {
                late.push((path, query, taken));
            }
        }
    }
    assert_eq!(late, [], "each within {LONG_READ:?}");
}

#[test]
fn a_long_digital_link_is_written_in_time_proportional_to_its_length() {
    let attribute = |n: usize| Gs1Element {
        ai: "91".to_owned(),
        value: format!("{n:06}"),
    };
    let mut once = vec![Gs1Element {
        ai: "01".to_owned(),
        value: "09520123456788".to_owned(),
    }];
    once.extend((0..LONG / "&91=000000".len()).map(attribute));
    // every element twice: a repeat is written once
    let twice = [once.clone(), once.clone()].concat();
    let start = Instant::now();
    let uri = digital_link_of(&twice).expect("a primary key and its attributes");
    let taken = start.elapsed();
    let link = parse_digital_link(&uri, false).expect("a Digital Link URI");
    assert!(link.elements == once, "each element once, in its order");
    assert!(taken <= LONG_READ, "{taken:?}, more than {LONG_READ:?}");
}

/// Strings biased towards GS1 syntax: digits, separators, AIs that take any CSET 82 text, a
/// valid GTIN, and characters outside every character set.
fn biased() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        8 => proptest::sample::select(vec![
            "0", "1", "2", "3", "4", "7", "9", "A", "z", "-", "/", "%", "=", " ", "\u{1d}",
        ]),
        2 => proptest::sample::select(vec![
            "91", "99", "10", "17", "21", "3103", "8030", "0109521234543213", "\u{1d}\u{1d}", "é",
            "🦋", "\u{0}",
        ]),
    ];
    proptest::collection::vec(piece, 0..48).prop_map(|pieces| pieces.concat())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2048))]

    #[test]
    fn biased_strings_never_panic(data in biased()) {
        let parsed = parse_element_strings(&data);
        check(&data, &parsed);
    }

    #[test]
    fn arbitrary_strings_never_panic(data in ".*") {
        let parsed = parse_element_strings(&data);
        check(&data, &parsed);
        let _ = check_value("10", &data);
        let _ = check_value(&data, "1");
    }
}
