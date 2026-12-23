//! The generated table against the vendored dictionary text, read again here by an
//! independent parser, and against the AI length tables of the GS1 General Specifications.

use crate::assoc::UNSTATED_REQUIREMENTS;
use crate::dict::{
    AiEntry, Component, Cset, DICTIONARY_RELEASE, ai_length_for_prefix, entries, lookup,
    lookup_prefix, predefined_total_length, token_matches,
};
use crate::dict_generated::ENTRY_LINES;
use crate::lint::Linter;

const DICTIONARY: &str =
    include_str!("../../third_party/gs1-syntax-dictionary/gs1-syntax-dictionary.txt");

struct Line {
    number: usize,
    first: u32,
    last: u32,
    digits: usize,
    flags: String,
    spec: Vec<String>,
    keyvals: Vec<String>,
}

fn lines() -> Vec<Line> {
    DICTIONARY
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|(index, line)| {
            let body = line.split_once(" # ").map_or(line, |(body, _title)| body);
            let mut tokens = body.split_whitespace();
            let ais = tokens.next().unwrap();
            let (first, last) = ais.split_once('-').unwrap_or((ais, ais));
            let mut flags = String::new();
            let mut spec = Vec::new();
            let mut keyvals = Vec::new();
            for token in tokens {
                if token.chars().all(|c| c == '*' || c == '?') {
                    assert!(spec.is_empty(), "flags after spec on line {}", index + 1);
                    token.clone_into(&mut flags);
                } else if token.starts_with(['N', 'X', 'Y', 'Z', '[']) {
                    assert_eq!(keyvals, Vec::<String>::new(), "line {}", index + 1);
                    spec.push(token.to_owned());
                } else {
                    keyvals.push(token.to_owned());
                }
            }
            Line {
                number: index + 1,
                first: first.parse().unwrap(),
                last: last.parse().unwrap(),
                digits: first.len(),
                flags,
                spec,
                keyvals,
            }
        })
        .collect()
}

/// The dictionary's letter for a character set.
const fn letter(cset: Cset) -> char {
    match cset {
        Cset::Numeric => 'N',
        Cset::Cset82 => 'X',
        Cset::Cset39 => 'Y',
        Cset::Cset64 => 'Z',
    }
}

fn render_component(component: &Component) -> String {
    let letter = letter(component.cset());
    let length = if component.is_fixed_length() {
        format!("{}", component.max_length())
    } else {
        assert_eq!(component.min_length(), 1);
        format!("..{}", component.max_length())
    };
    let mut out = if component.is_optional() {
        format!("[{letter}{length}]")
    } else {
        format!("{letter}{length}")
    };
    for linter in component.linters() {
        out.push(',');
        out.push_str(linter.name());
    }
    out
}

#[test]
fn release_and_counts() {
    assert_eq!(DICTIONARY_RELEASE, "2026-01-27");
    assert!(DICTIONARY.contains("# Release: 2026-01-27"));
    let lines = lines();
    assert_eq!(lines.len(), ENTRY_LINES);
    assert_eq!(ENTRY_LINES, 224);
    let expanded: u32 = lines.iter().map(|line| line.last - line.first + 1).sum();
    assert_eq!(expanded as usize, entries().len());
    assert_eq!(entries().len(), 541);
}

#[test]
fn every_line_is_in_the_table() {
    for line in lines() {
        for number in line.first..=line.last {
            let ai = format!("{number:0width$}", width = line.digits);
            let entry = lookup(&ai).unwrap_or_else(|| panic!("AI {ai} missing"));
            let at = format!("line {} AI {ai}", line.number);
            assert_eq!(entry.ai(), ai);
            assert_eq!(
                entry.has_predefined_length(),
                line.flags.contains('*'),
                "{at}"
            );
            let rendered: Vec<String> = entry.components().iter().map(render_component).collect();
            assert_eq!(rendered, line.spec, "{at}");

            assert_eq!(entry.is_dl_attribute(), line.flags.contains('?'), "{at}");

            let mut requirements = Vec::new();
            let mut exclusions = Vec::new();
            let mut dl_key: Option<Vec<Vec<String>>> = None;
            for keyval in &line.keyvals {
                match keyval.split_once('=') {
                    Some(("req", value)) => requirements.push(value.to_owned()),
                    Some(("ex", value)) => exclusions.extend(value.split(',').map(str::to_owned)),
                    Some(("dlpkey", value)) => {
                        dl_key = Some(
                            value
                                .split('|')
                                .map(|sequence| sequence.split(',').map(str::to_owned).collect())
                                .collect(),
                        );
                    }
                    None if keyval == "dlpkey" => dl_key = Some(Vec::new()),
                    _ => panic!("{at}: unknown attribute {keyval}"),
                }
            }
            let table_dl_key: Option<Vec<Vec<String>>> = entry.dl_key().map(|alternatives| {
                alternatives
                    .iter()
                    .map(|sequence| sequence.iter().map(|ai| (*ai).to_owned()).collect())
                    .collect()
            });
            assert_eq!(table_dl_key, dl_key, "{at}");
            let table_requirements: Vec<String> = entry
                .requirements()
                .iter()
                .map(|requirement| {
                    requirement
                        .alternatives()
                        .iter()
                        .map(|group| group.join("+"))
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .collect();
            assert_eq!(table_requirements, requirements, "{at}");
            assert_eq!(entry.exclusions(), exclusions.as_slice(), "{at}");
        }
    }
}

#[test]
fn the_dictionary_still_leaves_out_what_the_parser_adds() {
    // General Specifications 26.0, Table 4-5, asks for (01) beside (392n), (393n) and (395n).
    // When a release states it for a row of `UNSTATED_REQUIREMENTS` too, this test fails: drop
    // the row, or the report says the same requirement twice.
    let states_gtin = |entry: &AiEntry| {
        entry
            .requirements()
            .iter()
            .flat_map(|requirement| requirement.alternatives())
            .any(|group| group.contains(&"01"))
    };
    let of = |token: &str| -> Vec<&AiEntry> {
        entries()
            .iter()
            .filter(|entry| token_matches(token, entry.ai()))
            .collect()
    };
    assert_eq!(of("392n").len(), 10);
    assert!(of("392n").into_iter().all(states_gtin));
    for (token, requirement) in UNSTATED_REQUIREMENTS {
        assert_eq!(requirement.alternatives(), [["01"]], "{token}");
        assert!(!of(token).is_empty(), "{token} names no AI");
        for entry in of(token) {
            assert!(!states_gtin(entry), "AI {} states its GTIN", entry.ai());
        }
    }
}

#[test]
fn table_is_sorted_and_prefix_free() {
    let all = entries();
    for pair in all.windows(2) {
        assert!(pair[0].ai() < pair[1].ai());
    }
    for a in all {
        for b in all {
            if a.ai() != b.ai() {
                assert!(
                    !b.ai().starts_with(a.ai()),
                    "{} is a prefix of {}",
                    a.ai(),
                    b.ai()
                );
            }
        }
        let data = format!("{}123456789", a.ai());
        assert_eq!(lookup_prefix(data.as_bytes()), Some(a));
    }
}

fn prefix(entry: &AiEntry) -> (u8, u8) {
    let bytes = entry.ai().as_bytes();
    (bytes[0], bytes[1])
}

#[test]
fn ai_lengths_agree_with_table_7_5() {
    for entry in entries() {
        let (a, b) = prefix(entry);
        assert_eq!(
            ai_length_for_prefix(a, b),
            Some(entry.ai().len()),
            "AI {}: every prefix of this release has a Table 7-5 length",
            entry.ai()
        );
    }
    assert_eq!(ai_length_for_prefix(b'0', b'1'), Some(2));
    assert_eq!(ai_length_for_prefix(b'2', b'3'), Some(3));
    assert_eq!(ai_length_for_prefix(b'3', b'9'), Some(4));
    assert_eq!(ai_length_for_prefix(b'8', b'9'), None);
    assert_eq!(ai_length_for_prefix(b'0', b'A'), None);
}

#[test]
fn predefined_length_flag_agrees_with_table_7_6() {
    for entry in entries() {
        let (a, b) = prefix(entry);
        let total = predefined_total_length(a, b);
        if entry.has_predefined_length() {
            assert!(
                entry
                    .components()
                    .iter()
                    .all(|c| c.is_fixed_length() && !c.is_optional()),
                "AI {}",
                entry.ai()
            );
            assert_eq!(
                total,
                Some(entry.ai().len() + entry.max_length()),
                "AI {}",
                entry.ai()
            );
        } else {
            assert_eq!(total, None, "AI {} has a Table 7-6 prefix", entry.ai());
        }
    }
}

#[test]
fn components_are_well_formed() {
    for entry in entries() {
        // One to five components: (423), (425) and (8001) have the most.
        assert!(
            (1..=5).contains(&entry.components().len()),
            "AI {}: {} components",
            entry.ai(),
            entry.components().len()
        );
        assert!(entry.max_length() <= 90, "AI {}", entry.ai());
        assert!(entry.min_length() >= 1, "AI {}", entry.ai());
        for component in entry.components() {
            assert!(component.min_length() >= 1);
            assert!(component.min_length() <= component.max_length());
            // A component's character set linter never repeats in its linter list.
            assert!(!component.linters().contains(&component.cset().linter()));
        }
        // Requirements and exclusions name AIs or patterns of two to four characters.
        for token in entry.exclusions().iter().chain(
            entry
                .requirements()
                .iter()
                .flat_map(|r| r.alternatives().iter().copied().flatten()),
        ) {
            assert!((2..=4).contains(&token.len()), "{token}");
        }
    }
    // Spot checks of well-known AIs.
    let gtin = lookup("01").unwrap();
    assert_eq!(gtin.components()[0].cset(), Cset::Numeric);
    assert_eq!(
        gtin.components()[0].linters(),
        &[Linter::Csum, Linter::Gcppos2]
    );
    assert_eq!(gtin.exclusions(), &["255", "37"]);
    let net_weight = lookup("3103").unwrap();
    assert!(net_weight.has_predefined_length());
    assert_eq!(net_weight.max_length(), 6);
    assert!(lookup("3106").is_none());
    // The AIs of the defects this layer fixes: (418) and (3170) are not defined.
    assert!(lookup("418").is_none());
    assert!(lookup("3170").is_none());
    assert_eq!(
        lookup("17").unwrap().components()[0].linters(),
        &[Linter::Yymmd0]
    );
}
