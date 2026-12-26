//! Association rules between the element strings of one symbol.
//!
//! - `ex=`: AIs that must not appear together (an AI never excludes itself), GS1 General
//!   Specifications 4.13.1;
//! - `req=`: AIs that must accompany another (an AI never satisfies its own requirement),
//!   4.13.2;
//! - repeated AIs must carry the same value, 4.13;
//! - AIs (253), (255) and (8003) must carry their serial component next to a digital
//!   signature (8030), 2.6.16;
//! - a GTIN with indicator digit 9 needs a variable measure, or for AI (01) a made-to-order
//!   variation, 4.13.2 Table 4-5.
//!
//! The dictionary of release 2026-01-27 leaves out some of what Table 4-5 (4.13.2) states. The
//! General Specifications win, and these are the differences:
//!
//! - an amount payable (393n) and an amount payable per unit of measure (395n) occur with the
//!   GTIN (01) they are the price of, as (392n) does (3.6.9, 3.6.11): the dictionary gives
//!   them their count or measure and no `req=01` ([`UNSTATED_REQUIREMENTS`]);
//! - a made-to-order variation number (242) goes only with a GTIN whose first digit is 9
//!   (2.6.8.1.5, 3.5.7): the dictionary's `req=01,02,8006,8026` does not look at the digit
//!   ([`made_to_order`]).
//!
//! The first three rules and the digital signature rule follow the reference GS1 Syntax
//! Engine (validateAImutex, validateAIrequisites, validateAIrepeats,
//! validateDigSigRequiresSerialisedKey). Unlike the reference, every violation is reported,
//! not only the first.
//!
//! A scanner reads one symbol, and another symbol on the same item may carry what a
//! requirement asks for: an unmet requirement (`req=`, indicator digit 9) says so, and the
//! report lists it among the item's requisites, not among the symbol's issues
//! ([`IssueCode::is_requisite`]). Exclusions, repeats, the digital signature rule and a (242)
//! beside a GTIN of another indicator digit are wrong within one symbol whatever the item: they
//! stay issues.

use std::collections::{BTreeMap, BTreeSet};

use super::dict::{Requirement, token_matches};
use super::element::Element;
use super::issue::{Issue, IssueCode};

/// The end of the sentence of a requirement that the symbol does not meet.
const ELSEWHERE: &str = "none is in this symbol; another symbol on the same item may carry it";

/// AIs whose value must include its serial component when AI (8030) is present.
const SERIALISED_KEYS: [&str; 3] = ["253", "255", "8003"];

/// AIs that complete a variable measure GTIN: variable count and trade measures (GS1 General
/// Specifications 4.13.2 Table 4-5, "30 OR 3nnn OR 8001", trade measures being 31nn, 32nn,
/// 35nn and 36nn).
const VARIABLE_MEASURE_TOKENS: [&str; 6] = ["30", "31nn", "32nn", "35nn", "36nn", "8001"];

/// The AIs that Table 4-5 lets a made-to-order variation number (242) accompany: the value of
/// each starts with a GTIN of 14 digits. (03) is not one of them.
const MADE_TO_ORDER_GTINS: [&str; 4] = ["01", "02", "8006", "8026"];

/// The companions Table 4-5 asks for and the dictionary leaves out, by the AIs that need them:
/// checked as a `req=` of the dictionary is, ahead of the ones it states. A row goes once a
/// dictionary release states it, or the same requirement would be said twice
/// (`syntax_tests::dictionary` fails then).
pub(crate) const UNSTATED_REQUIREMENTS: [(&str, Requirement); 2] =
    [("393n", REQUIRES_GTIN), ("395n", REQUIRES_GTIN)];

/// `req=01`.
const REQUIRES_GTIN: Requirement = Requirement {
    alternatives: &[&["01"]],
};

/// Checks the association rules over the elements of one symbol.
pub(crate) fn check_associations(elements: &[Element<'_>]) -> Vec<Issue> {
    let mut issues = Vec::new();
    let firsts = first_of_each_ai(elements);
    exclusions(&firsts, &mut issues);
    requirements(&firsts, &mut issues);
    repeats(elements, &firsts, &mut issues);
    digital_signature(elements, &mut issues);
    variable_measure(elements, &mut issues);
    made_to_order(elements, &mut issues);
    issues
}

/// The first element of each AI, in their order. The rules that look at the AIs alone read
/// these: a second element of an AI breaks no rule that the first does not, and there are never
/// more of them than AIs in the dictionary.
fn first_of_each_ai<'a>(elements: &[Element<'a>]) -> Vec<Element<'a>> {
    let mut seen = BTreeSet::new();
    elements
        .iter()
        .filter(|element| seen.insert(element.ai()))
        .cloned()
        .collect()
}

/// First element other than AI `own` that matches `token`.
fn find_other<'e, 'a>(
    elements: &'e [Element<'a>],
    token: &str,
    own: &str,
) -> Option<&'e Element<'a>> {
    elements
        .iter()
        .find(|element| element.ai() != own && token_matches(token, element.ai()))
}

fn exclusions(firsts: &[Element<'_>], issues: &mut Vec<Issue>) {
    let mut reported = BTreeSet::new();
    for element in firsts {
        for token in element.entry().exclusions() {
            for other in firsts
                .iter()
                .filter(|other| other.ai() != element.ai() && token_matches(token, other.ai()))
            {
                let pair = (element.ai().min(other.ai()), element.ai().max(other.ai()));
                if reported.insert(pair) {
                    let (first, second) = pair;
                    issues.push(Issue::new(
                        IssueCode::InvalidAiPair,
                        format!("AI ({first}) must not appear with AI ({second})"),
                    ));
                }
            }
        }
    }
}

fn requirements(firsts: &[Element<'_>], issues: &mut Vec<Issue>) {
    for element in firsts {
        let unstated = UNSTATED_REQUIREMENTS
            .iter()
            .filter(|(token, _)| token_matches(token, element.ai()))
            .map(|(_, requirement)| requirement);
        for requirement in unstated.chain(element.entry().requirements()) {
            let satisfied = requirement.alternatives().iter().any(|group| {
                group
                    .iter()
                    .all(|token| find_other(firsts, token, element.ai()).is_some())
            });
            if satisfied {
                continue;
            }
            let wanted: Vec<String> = requirement
                .alternatives()
                .iter()
                .map(|group| {
                    group
                        .iter()
                        .map(|token| format!("({token})"))
                        .collect::<Vec<_>>()
                        .join(" + ")
                })
                .collect();
            issues.push(Issue::new(
                IssueCode::RequiredAiMissing,
                format!(
                    "AI ({}) requires {}{}: {ELSEWHERE}",
                    element.ai(),
                    if wanted.len() > 1 { "one of " } else { "" },
                    wanted.join(", ")
                ),
            ));
        }
    }
}

fn repeats(elements: &[Element<'_>], firsts: &[Element<'_>], issues: &mut Vec<Issue>) {
    let values: BTreeMap<&str, &str> = firsts
        .iter()
        .map(|element| (element.ai(), element.value()))
        .collect();
    let conflicting: BTreeSet<&str> = elements
        .iter()
        .filter(|element| values.get(element.ai()) != Some(&element.value()))
        .map(Element::ai)
        .collect();
    for element in firsts {
        if conflicting.contains(element.ai()) {
            issues.push(Issue::new(
                IssueCode::RepeatedAiDifferentValues,
                format!(
                    "AI ({}) appears more than once with different values",
                    element.ai()
                ),
            ));
        }
    }
}

fn digital_signature(elements: &[Element<'_>], issues: &mut Vec<Issue>) {
    if !elements.iter().any(|element| element.ai() == "8030") {
        return;
    }
    for element in elements {
        if SERIALISED_KEYS.contains(&element.ai())
            && element.value().len() == element.entry().min_length()
        {
            issues.push(Issue::new(
                IssueCode::SerialNotPresent,
                format!(
                    "AI ({}) must include its serial component when a digital signature (8030) is present",
                    element.ai()
                ),
            ));
        }
    }
}

fn variable_measure(elements: &[Element<'_>], issues: &mut Vec<Issue>) {
    let mut reported = BTreeSet::new();
    for element in elements {
        let ai = element.ai();
        if !matches!(ai, "01" | "02")
            || element.value().len() != 14
            || !element.value().starts_with('9')
            || !reported.insert(ai)
        {
            continue;
        }
        let measured = VARIABLE_MEASURE_TOKENS
            .iter()
            .any(|token| find_other(elements, token, ai).is_some());
        let made_to_order = ai == "01" && find_other(elements, "242", ai).is_some();
        if !measured && !made_to_order {
            issues.push(Issue::new(
                IssueCode::VariableMeasureWithoutMeasure,
                format!(
                    "AI ({ai}) with indicator digit 9 identifies a variable measure trade item and requires (30), a trade measure (31nn, 32nn, 35nn, 36nn) or (8001){}: {ELSEWHERE}",
                    if ai == "01" {
                        ", or (242) for a made-to-order variation"
                    } else {
                        ""
                    }
                ),
            ));
        }
    }
}

/// A made-to-order variation number (242) identifies a custom trade item together with its
/// GTIN, whose first digit is 9 (Table 4-5: (01), (02), (8006) or (8026) "with N1 = 9"), and
/// may not be used with a GTIN-8, a GTIN-12, a GTIN-13 or a GTIN-14 of another indicator digit.
/// An issue rather than a requisite: every occurrence of the GTIN on one item has the same value
/// (4.13), so no other symbol on it can bring the one this rule asks for. Without a GTIN in the
/// symbol, the dictionary's own requirement of (242) stays open; a value that does not start with
/// 14 digits is left to the checks of its value.
fn made_to_order(elements: &[Element<'_>], issues: &mut Vec<Issue>) {
    if !elements.iter().any(|element| element.ai() == "242") {
        return;
    }
    let gtins: Vec<(&str, &str)> = elements
        .iter()
        .filter(|element| MADE_TO_ORDER_GTINS.contains(&element.ai()))
        .filter_map(|element| Some((element.ai(), element.value().get(..14)?)))
        .filter(|(_, gtin)| gtin.bytes().all(|byte| byte.is_ascii_digit()))
        .collect();
    if gtins.iter().any(|(_, gtin)| gtin.starts_with('9')) {
        return;
    }
    if let Some((ai, gtin)) = gtins.first() {
        issues.push(Issue::new(
            IssueCode::MadeToOrderOfOtherIndicator,
            format!(
                "AI (242) goes only with the GTIN of a made-to-order trade item, whose first digit is 9: the GTIN of AI ({ai}) is '{gtin}'"
            ),
        ));
    }
}
