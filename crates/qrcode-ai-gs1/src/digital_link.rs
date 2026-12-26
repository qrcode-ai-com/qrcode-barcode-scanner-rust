//! GS1 Digital Link URIs (GS1 Digital Link URI Syntax 1.7.0): recognition, validation, and
//! the offline conversion both ways between a URI and its element string.
//!
//! Recognition follows the reference GS1 Syntax Engine's walk: the path is read from its end
//! as `/AI/value` pairs, and the walk stops at the first segment that names no AI. The
//! rightmost primary key whose value is valid roots the Digital Link path; whatever precedes
//! it is the path stem, and any host is accepted. A URL whose walk finds no such key is a
//! plain URL: a key value that fails its own checks (a check digit, a length) is evidence that
//! the segments are not a Digital Link (`/2024/01/` and fourteen digits in a blog path).
//!
//! The primary keys and the order of their qualifiers come from the `dlpkey` attributes of
//! the GS1 Barcode Syntax Dictionary, and the AIs permitted in the query string from its `?`
//! flag. Two rules of the URI Syntax that the dictionary does not state are added here:
//!
//! - a payment slip key (415) takes its payment reference (8020) in the path (4.9,
//!   `payTo-path`);
//! - a key holds at least one character after its first four digits (6.1.1, RE1), or the URI
//!   is an ordinary web address: `/401/2024` ends in a year. A GS1 Company Prefix takes four
//!   digits at least (General Specifications 1.2.3.3), so four digits alone hold no reference.
//!   The grammar of the values (4.5, `1*30XCHAR`) is looser, and the reference engine reads
//!   such a path; RE1 is the text's own test of what a Digital Link URI is not, and the web is
//!   full of paths that end in a year.
//!
//! Values are percent-decoded (`+` is a literal in the path and a space in the query string,
//! an invalid escape stays literal and is an issue of the URI's form), then checked like
//! element string values. Parameters whose key is not all digits are ignored and reported.
//!
//! §4.2 says which signs a URI must percent-encode in a value. One that is written as it is gets
//! an issue of the URI's form that names it ([`unescaped_signs`]); the value, the element string
//! and the canonical URI are those of the encoded form. The reference engine reads these signs
//! without a word, and §6.1.4 warns that the tools GS1 publishes may not detect a character the
//! URI should not hold. The issue is there for whoever is about to print the URI. A browser
//! keeps the signs in a path, but the software that finds an address in a text may cut it at a
//! parenthesis, or leave out a comma or an exclamation mark at its end; in a query string `+`
//! is a space, `&` ends the value, and a browser rewrites `'`.
//!
//! Nothing here touches the network: a compressed URI (an EPC binary string, `eh` or `ex`)
//! is decompressed offline when it holds an SGTIN-96, and is a plain URL otherwise.

use std::collections::{BTreeMap, BTreeSet};

use super::dict::{self, AiEntry};
use super::element::Element;
use super::issue::{Issue, IssueCode};
use super::parse::check_value;
use super::{Gs1Element, assoc, check_digit_of, prefix};

/// The stem of the canonical URI (4.12).
pub(crate) const CANONICAL_STEM: &str = "https://id.gs1.org";

/// The schemes the grammar allows (4.11), compared in any case: the grammar's strings are
/// case-insensitive (RFC 5234 §2.3), and so is a scheme (RFC 3986 §3.1).
const SCHEMES: [&str; 2] = ["https://", "http://"];

/// Key qualifiers the URI grammar requires although the dictionary marks every qualifier
/// optional: `payTo-path = payTo-comp refNo-comp` (4.9).
const REQUIRED_QUALIFIERS: [(&str, &str); 1] = [("415", "8020")];

/// The digits every primary key starts with, and what RE1 (6.1.1, `\d{4}[^\/]+`) asks a key
/// value to go beyond.
const KEY_LEADING_DIGITS: usize = 4;

/// The signs that a URI must percent-encode in a value (4.2) and that a value written as it is
/// can hold: `#` would start the fragment, `%` is an escape of its own
/// ([`IssueCode::DlInvalidEscape`]), and `<` and `>` are outside the URI character set
/// ([`IssueCode::DlIllegalCharacter`]).
const ENCODED_SIGNS: &str = "!&'()*+,/:;=?";

/// The convenience alphas of GS1 Digital Link 1.1, removed in URI Syntax 1.3.0 (4.1), read
/// only by the legacy option. Sorted by alpha.
const CONVENIENCE_ALPHAS: [(&str, &str); 22] = [
    ("cpid", "8010"),
    ("cpsn", "8011"),
    ("cpv", "22"),
    ("gcn", "255"),
    ("gdti", "253"),
    ("giai", "8004"),
    ("ginc", "401"),
    ("gln", "414"),
    ("glnx", "254"),
    ("gmn", "8013"),
    ("grai", "8003"),
    ("gsin", "402"),
    ("gsrn", "8018"),
    ("gsrnp", "8017"),
    ("gtin", "01"),
    ("itip", "8006"),
    ("lot", "10"),
    ("party", "417"),
    ("refno", "8020"),
    ("ser", "21"),
    ("srin", "8019"),
    ("sscc", "00"),
];

/// The EPC header of an SGTIN-96 (GS1 EPC Tag Data Standard 2.3).
const SGTIN96_HEADER: u128 = 0x30;

/// The SGTIN filter value every Tag Data Standard version reserves. Filter 3, reserved today,
/// is still read: earlier versions assigned it, and the standard's SGTIN-96 example uses it.
const SGTIN_RESERVED_FILTER: u128 = 5;

/// The SGTIN partition table (GS1 EPC Tag Data Standard 2.3, Table 14-16), by partition
/// value: the bits and digits of the GS1 Company Prefix, then those of the indicator digit
/// and item reference.
const SGTIN_PARTITIONS: [(u32, usize, u32, usize); 7] = [
    (40, 12, 4, 1),
    (37, 11, 7, 2),
    (34, 10, 10, 3),
    (30, 9, 14, 4),
    (27, 8, 17, 5),
    (24, 7, 20, 6),
    (20, 6, 24, 7),
];

/// What a Digital Link URI holds, once read and checked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct DigitalLink {
    /// The path elements, primary key first, then the query string's AIs in their order.
    /// Values are percent-decoded.
    pub elements: Vec<Gs1Element>,
    /// The value of the primary key when it is a GTIN (01). `None` for a compressed URI,
    /// whose keys carry no check.
    pub gtin: Option<String>,
    /// Errors of the URI: conformant exactly when this is empty.
    pub issues: Vec<String>,
    /// Requirements of the trade item that the URI's AIs do not meet. Empty for a compressed
    /// URI, whose keys carry no check.
    pub requisites: Vec<String>,
    /// The element string the URI states, as a reader transmits it: the AIs in the URI's
    /// order, a GS after each variable-length value that another follows. `None` when the
    /// URI's GS1 data has an error, and for a compressed URI, whose keys carry no check.
    pub element_string: Option<String>,
    /// The canonical URI (4.12). `None` when the URI's GS1 data has an error, and for a
    /// compressed URI, whose keys carry no check.
    pub canonical: Option<String>,
    /// The query string parameters that are no AI, as written: every parameter of a
    /// compressed URI.
    pub ignored: Vec<String>,
    /// A compressed URI, whose path was decompressed offline from its final segment: its
    /// keys carry no check digit of their own, so they are unverified and only `elements`
    /// and `issues` are filled.
    pub compressed: bool,
}

/// Where a URI states an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Path,
    Query,
}

/// How the path the walk reads stands in the URI: as written when neither is set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shape<'a> {
    /// Written with a trailing slash, read without it.
    trailing_slash: bool,
    /// Decompressed from this final path segment.
    compressed: Option<&'a str>,
}

/// One element of the URI, its AI resolved against the dictionary.
struct Found {
    entry: &'static AiEntry,
    value: String,
    place: Place,
}

/// Why a URI is read as a plain URL rather than as a GS1 Digital Link URI
/// ([`crate::digital_link_refusal`]). The text of each reason is stable wording: callers may
/// match it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(tag = "reason", rename_all = "snake_case")
)]
#[non_exhaustive]
pub enum DigitalLinkRefusal {
    /// The URI has no `http` or `https` scheme (4.11), or no host after it.
    NoSchemeOrHost,
    /// The path does not end in `/AI/value` pairs: walked from its end, it reaches a segment
    /// that names no AI before any AI (an ordinary web address), or it is empty.
    NoApplicationIdentifier,
    /// The path names this AI, which is no Digital Link primary key (the dictionary gives it
    /// no `dlpkey`), and names no primary key.
    NotAPrimaryKey {
        /// The AI, in digits.
        ai: String,
    },
    /// The path names this primary key, but its value fails a check of the AI, or is four
    /// digits and nothing after them (6.1.1): `/401/2024` ends in a year.
    KeyValueRefused {
        /// The primary key's AI, in digits.
        ai: String,
        /// The first check its value fails, as the crate words it in an issue.
        issue: String,
    },
    /// A form URI Syntax 1.3.0 removed (a convenience alpha such as `/gtin/`, or a GTIN of 8,
    /// 12 or 13 digits), which the legacy option reads.
    RemovedForm,
}

impl std::fmt::Display for DigitalLinkRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoSchemeOrHost => {
                f.write_str("not a GS1 Digital Link URI: no http or https scheme, or no host")
            }
            Self::NoApplicationIdentifier => {
                f.write_str("not a GS1 Digital Link URI: the path does not end in /AI/value pairs")
            }
            Self::NotAPrimaryKey { ai } => write!(
                f,
                "not a GS1 Digital Link URI: the path names AI ({ai}), which is not a Digital \
                 Link primary key"
            ),
            Self::KeyValueRefused { ai, issue } => write!(
                f,
                "not a GS1 Digital Link URI: the path names the primary key ({ai}), whose value \
                 is refused: {issue}"
            ),
            Self::RemovedForm => f.write_str(
                "a form GS1 Digital Link URI Syntax 1.3.0 removed (a convenience alpha, or a \
                 GTIN of 8, 12 or 13 digits): the legacy option reads it",
            ),
        }
    }
}

/// The parts of a URI with an allowed scheme and a host (RFC 3986 §3).
struct Parts<'a> {
    host: &'a str,
    /// Empty when no path follows the host, a query or a fragment included.
    path: &'a str,
    query: Option<&'a str>,
}

/// The parts of `uri`; `None` without an allowed scheme or a host.
fn parts(uri: &str) -> Option<Parts<'_>> {
    let after_scheme = SCHEMES.iter().find_map(|scheme| {
        let (head, rest) = uri.split_at_checked(scheme.len())?;
        head.eq_ignore_ascii_case(scheme).then_some(rest)
    })?;
    // the authority ends at the first `/`, `?` or `#` (RFC 3986 §3.2): a Digital Link's path
    // starts there, so a query or a fragment right after the host leaves no path
    let host_end = after_scheme
        .find(['/', '?', '#'])
        .unwrap_or(after_scheme.len());
    let (host, path_and_more) = after_scheme.split_at_checked(host_end)?;
    if host.is_empty() {
        return None;
    }
    let before_fragment = path_and_more
        .split_once('#')
        .map_or(path_and_more, |(before, _)| before);
    let (path, query) = match before_fragment.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (before_fragment, None),
    };
    Some(Parts { host, path, query })
}

/// Why [`parse`] reads `uri` as a plain URL under `legacy`; `None` exactly when it reads it
/// as a Digital Link URI. The path is walked as [`parse`] walks it, as written and, after a
/// trailing slash, without it; the more telling of the two reasons is kept.
pub(crate) fn refusal(uri: &str, legacy: bool) -> Option<DigitalLinkRefusal> {
    if parse(uri, legacy).is_some() {
        return None;
    }
    if !legacy && parse(uri, true).is_some() {
        return Some(DigitalLinkRefusal::RemovedForm);
    }
    let Some(parts) = parts(uri) else {
        return Some(DigitalLinkRefusal::NoSchemeOrHost);
    };
    let all: Vec<&str> = parts
        .path
        .strip_prefix('/')
        .unwrap_or(parts.path)
        .split('/')
        .collect();
    let mut reason = walk_refusal(&all, legacy);
    if let Some((last, rest)) = all.split_last()
        && last.is_empty()
        && !rest.is_empty()
    {
        let trimmed = walk_refusal(rest, legacy);
        if specificity(&trimmed) > specificity(&reason) {
            reason = trimmed;
        }
    }
    Some(reason)
}

/// The reason [`find_root`]'s walk gives for `segments` when it finds no root: from the end,
/// `/AI/value` pairs until a segment names no AI; the rightmost primary key whose value is
/// refused, else the rightmost AI that is no primary key.
fn walk_refusal(segments: &[&str], legacy: bool) -> DigitalLinkRefusal {
    let mut not_a_key = None;
    let mut end = segments.len();
    while let Some(start) = end.checked_sub(2) {
        let (Some(ai), Some(value)) = (segments.get(start), segments.get(start + 1)) else {
            break;
        };
        let Some((entry, _)) = resolve_ai(ai, legacy) else {
            break;
        };
        if entry.dl_key().is_some() {
            if let Some(issue) = key_value_issues(entry, value, legacy).first() {
                return DigitalLinkRefusal::KeyValueRefused {
                    ai: entry.ai().to_owned(),
                    issue: issue.to_wire(),
                };
            }
        } else if not_a_key.is_none() {
            not_a_key = Some(entry.ai().to_owned());
        }
        end = start;
    }
    not_a_key.map_or(DigitalLinkRefusal::NoApplicationIdentifier, |ai| {
        DigitalLinkRefusal::NotAPrimaryKey { ai }
    })
}

/// How much a walk's reason says: a refused key value, then an AI that is no key, then none.
fn specificity(reason: &DigitalLinkRefusal) -> u8 {
    match reason {
        DigitalLinkRefusal::KeyValueRefused { .. } => 2,
        DigitalLinkRefusal::NotAPrimaryKey { .. } => 1,
        _ => 0,
    }
}

/// Read `uri` as a GS1 Digital Link URI. `None`: no allowed scheme, no host, no path after
/// the host, or no path whose walk finds a primary key with a valid value (and no compressed
/// segment that decompresses to one) — a plain URL. `legacy` also reads GTINs of 8, 12 or 13
/// digits (zero-filled to 14) and the convenience alphas, each with an issue.
pub(crate) fn parse(uri: &str, legacy: bool) -> Option<DigitalLink> {
    let Parts { host, path, query } = parts(uri)?;
    if !path.starts_with('/') {
        return None;
    }
    let all: Vec<&str> = path.strip_prefix('/').unwrap_or(path).split('/').collect();
    let (segments, root, shape) = if let Some(root) = find_root(&all, legacy) {
        (all.as_slice(), root, Shape::default())
    } else {
        // resolvers tolerate a trailing slash (an empty final segment): read the path
        // without it, and say so; a compressed path too
        let Some((_, rest)) = all
            .split_last()
            .filter(|(last, rest)| last.is_empty() && !rest.is_empty())
        else {
            return compressed(uri, host, path, query, false);
        };
        let Some(root) = find_root(rest, legacy) else {
            let stem = path.strip_suffix('/')?;
            return compressed(uri, host, stem, query, true);
        };
        let shape = Shape {
            trailing_slash: true,
            compressed: None,
        };
        (rest, root, shape)
    };
    Some(read(
        uri,
        host,
        segments.get(root..).unwrap_or_default(),
        query,
        shape,
        legacy,
    ))
}

/// The index of the segment holding the rightmost primary key with a valid value, walking
/// `/AI/value` pairs back from the end until a segment names no AI.
fn find_root(segments: &[&str], legacy: bool) -> Option<usize> {
    let mut end = segments.len();
    while let Some(start) = end.checked_sub(2) {
        let (Some(ai), Some(value)) = (segments.get(start), segments.get(start + 1)) else {
            break;
        };
        let (entry, _) = resolve_ai(ai, legacy)?;
        if entry.dl_key().is_some() && key_value_is_valid(entry, value, legacy) {
            return Some(start);
        }
        end = start;
    }
    None
}

/// The dictionary entry a path segment names, and whether it named it by a convenience
/// alpha (legacy option only).
fn resolve_ai(segment: &str, legacy: bool) -> Option<(&'static AiEntry, bool)> {
    if legacy
        && (3..=5).contains(&segment.len())
        && !segment.starts_with(|c: char| c.is_ascii_digit())
        && let Ok(index) = CONVENIENCE_ALPHAS.binary_search_by(|(alpha, _)| (*alpha).cmp(segment))
    {
        return CONVENIENCE_ALPHAS
            .get(index)
            .and_then(|(_, ai)| dict::lookup(ai))
            .map(|entry| (entry, true));
    }
    dict::lookup(segment).map(|entry| (entry, false))
}

/// Whether the path value of a primary key passes its checks once decoded.
fn key_value_is_valid(entry: &AiEntry, raw: &str, legacy: bool) -> bool {
    key_value_issues(entry, raw, legacy).is_empty()
}

/// The checks the path value of a primary key fails once decoded: none when it can root a
/// Digital Link path.
fn key_value_issues(entry: &AiEntry, raw: &str, legacy: bool) -> Vec<Issue> {
    let decoded = percent_decode(raw, Place::Path);
    if decoded.contains('\0') {
        return vec![decoded_nul(entry, raw)];
    }
    let (value, _) = legacy_gtin(entry, decoded, legacy);
    let issues = check_value(entry.ai(), &value);
    if issues.is_empty() && !is_long_enough_for_a_key(&value) {
        return vec![Issue::new(
            IssueCode::DlKeyTooShort,
            format!(
                "AI ({}) value '{raw}' is four digits and nothing after them: the key of a \
                 Digital Link path starts with four digits and holds at least one more character",
                entry.ai()
            ),
        )];
    }
    issues
}

/// Whether a primary key's value goes beyond its first four digits (6.1.1, RE1). The value is
/// judged alone: RE1 runs on into a query string (`/401/2024?page=2` matches it), which adds no
/// reference to the key. Only the keys of free text (401, 8004, 8010) have values this short.
fn is_long_enough_for_a_key(value: &str) -> bool {
    value.len() > KEY_LEADING_DIGITS
}

/// The issue of a value whose percent-decoding gives a NUL, which no AI value holds.
fn decoded_nul(entry: &AiEntry, raw: &str) -> Issue {
    Issue::new(
        IssueCode::DlDecodedNul,
        format!(
            "AI ({}) value '{raw}': percent-decoding gives a NUL character",
            entry.ai()
        ),
    )
}

/// A GTIN of 8, 12 or 13 characters zero-filled to 14 when the legacy option reads it, and
/// whether it was.
fn legacy_gtin(entry: &AiEntry, value: String, legacy: bool) -> (String, bool) {
    if legacy && entry.ai() == "01" && matches!(value.len(), 8 | 12 | 13) {
        (format!("{value:0>14}"), true)
    } else {
        (value, false)
    }
}

/// Read and check the Digital Link part of a URI whose root the walk found: `path` holds the
/// `/AI/value` pairs from the primary key on. The query string of a compressed URI is no
/// part of its compression: every parameter is ignored.
fn read(
    uri: &str,
    host: &str,
    path: &[&str],
    query: Option<&str>,
    shape: Shape<'_>,
    legacy: bool,
) -> DigitalLink {
    let mut issues = form_issues(uri, host, shape);
    let mut found: Vec<Found> = Vec::new();
    let path_ais = read_path(path, legacy, &mut found, &mut issues);
    let ignored = if shape.compressed.is_some() {
        parameters(query).map(str::to_owned).collect()
    } else {
        read_query(query, legacy, &mut found, &mut issues)
    };
    structure_issues(&path_ais, &found, &mut issues);
    // a compressed path's keys carry no check of their own (any 96 bits with the SGTIN-96
    // header and a valid partition give a GTIN): nothing is derived from them, neither a
    // GTIN, nor the item's requirements, nor an element string or canonical URI to suggest
    let verified = shape.compressed.is_none();
    let requisites = if verified {
        associations(&path_ais, &found, &mut issues)
    } else {
        Vec::new()
    };
    let convertible = verified && issues.iter().all(|issue| issue.code.is_uri_form());
    let (element_string, canonical) = if convertible {
        (Some(element_string(&found)), Some(canonical(&found)))
    } else {
        (None, None)
    };
    let gtin = found
        .first()
        .filter(|f| verified && f.place == Place::Path && f.entry.ai() == "01")
        .map(|f| f.value.clone());
    DigitalLink {
        elements: found
            .iter()
            .map(|f| Gs1Element {
                ai: f.entry.ai().to_owned(),
                value: f.value.clone(),
            })
            .collect(),
        gtin,
        issues: issues.iter().map(Issue::to_wire).collect(),
        requisites,
        element_string,
        canonical,
        ignored,
        compressed: shape.compressed.is_some(),
    }
}

/// The issues of the URI's form: its characters and escapes, its host, a trailing slash, a
/// compressed path.
fn form_issues(uri: &str, host: &str, shape: Shape<'_>) -> Vec<Issue> {
    let mut issues = Vec::new();
    if let Some(c) = uri.chars().find(|&c| !is_uri_char(c)) {
        issues.push(Issue::new(
            IssueCode::DlIllegalCharacter,
            format!("the URI contains {c:?}, a character outside the URI character set"),
        ));
    }
    if let Some(escape) = invalid_escape(uri) {
        issues.push(Issue::new(
            IssueCode::DlInvalidEscape,
            format!(
                "the URI contains '{escape}', a '%' that two hexadecimal digits do not follow: \
                 the value keeps it as written"
            ),
        ));
    }
    if let Some(c) = host.chars().find(|&c| is_bad_domain_char(c)) {
        issues.push(Issue::new(
            IssueCode::DlIllegalDomain,
            format!("the host '{host}' contains {c:?}, which a domain name does not hold"),
        ));
    }
    if shape.trailing_slash {
        issues.push(Issue::new(
            IssueCode::DlTrailingSlash,
            "the path ends with '/'".to_owned(),
        ));
    }
    if let Some(segment) = shape.compressed {
        issues.push(Issue::new(
            IssueCode::DlCompressed,
            format!(
                "the final path segment '{segment}' is a compressed path, an EPC binary string \
                 (SGTIN-96) decompressed offline: the URI grammar states the path uncompressed, \
                 and the compressed form carries no check digit, so verify the decoded keys"
            ),
        ));
    }
    issues
}

/// The first `%` of `uri` that two hexadecimal digits do not follow, with the characters
/// after it (two at most): no percent-encoding (RFC 3986 §2.1).
fn invalid_escape(uri: &str) -> Option<String> {
    uri.match_indices('%').find_map(|(at, _)| {
        let after: String = uri.get(at + 1..)?.chars().take(2).collect();
        let escape = after.len() == 2 && after.bytes().all(|b| b.is_ascii_hexdigit());
        (!escape).then(|| format!("%{after}"))
    })
}

/// The path's elements, pushed to `found`; returns the path's AIs in order.
fn read_path(
    path: &[&str],
    legacy: bool,
    found: &mut Vec<Found>,
    issues: &mut Vec<Issue>,
) -> Vec<&'static str> {
    let mut path_ais = Vec::new();
    for [segment, raw] in path.as_chunks::<2>().0 {
        let Some((entry, by_alpha)) = resolve_ai(segment, legacy) else {
            continue;
        };
        path_ais.push(entry.ai());
        if by_alpha {
            issues.push(Issue::new(
                IssueCode::DlLegacyAlpha,
                format!(
                    "path segment '{segment}' is the convenience alpha of AI ({}), read by the \
                     legacy option: the URI names AIs by their digits",
                    entry.ai()
                ),
            ));
        }
        if let Some(value) = element_value(entry, raw, Place::Path, legacy, issues) {
            found.push(Found {
                entry,
                value,
                place: Place::Path,
            });
        }
    }
    path_ais
}

/// The non-empty parameters of a query string, separated by `&` or `;`, the two delimiters of
/// the URI Syntax 1.7.0 grammar (§4.11, `queryStringDelim`). The reference engine splits on
/// `&` alone; a `;` inside a value is written `%3B`, as the canonical form writes it.
fn parameters(query: Option<&str>) -> impl Iterator<Item = &str> {
    query
        .into_iter()
        .flat_map(|query| query.split(['&', ';']))
        .filter(|param| !param.is_empty())
}

/// The query string's AIs, pushed to `found` in their order; returns the parameters that
/// are no AI, as written. A parameter whose key is all digits is an AI, its value empty
/// when it has no `=`.
fn read_query(
    query: Option<&str>,
    legacy: bool,
    found: &mut Vec<Found>,
    issues: &mut Vec<Issue>,
) -> Vec<String> {
    let mut ignored = Vec::new();
    for param in parameters(query) {
        let (key, raw) = param.split_once('=').unwrap_or((param, ""));
        if key.is_empty() || !key.bytes().all(|b| b.is_ascii_digit()) {
            ignored.push(param.to_owned());
            continue;
        }
        let Some(entry) = dict::lookup(key) else {
            issues.push(Issue::new(
                IssueCode::DlUnknownQueryAi,
                format!(
                    "query parameter '{key}' has an all-numeric key, so it names an AI, and AI \
                     ({key}) is not defined in the GS1 Barcode Syntax Dictionary {}",
                    dict::DICTIONARY_RELEASE
                ),
            ));
            continue;
        };
        if let Some(value) = element_value(entry, raw, Place::Query, legacy, issues) {
            found.push(Found {
                entry,
                value,
                place: Place::Query,
            });
        }
    }
    ignored
}

/// The association rules over every element of the URI, and the rule that no AI carries a
/// Restricted Circulation Number: the errors pushed to `issues`, the item's requisites
/// returned. A repeated AI is already an issue of the URI whatever its values, and the payment
/// reference a payment slip key lacks in the path is already the key-qualifier issue.
fn associations(path_ais: &[&str], found: &[Found], issues: &mut Vec<Issue>) -> Vec<String> {
    let elements: Vec<Element<'_>> = found
        .iter()
        .map(|f| Element {
            ai: f.entry.ai(),
            value: &f.value,
            entry: f.entry,
        })
        .collect();
    let pay_to_unqualified = path_ais.first() == Some(&"415") && !path_ais.contains(&"8020");
    let mut requisites = Vec::new();
    for issue in assoc::check_associations(&elements) {
        if issue.code == IssueCode::RepeatedAiDifferentValues {
            continue;
        }
        if issue.code.is_requisite() {
            if !(pay_to_unqualified && issue.message.starts_with("AI (415) requires (8020):")) {
                requisites.push(issue.to_wire());
            }
        } else {
            issues.push(issue);
        }
    }
    issues.extend(prefix::restricted_circulation(&elements));
    requisites
}

/// The decoded value of one element, its checks pushed to `issues`; `None` when decoding
/// gives a NUL, which no AI value holds.
fn element_value(
    entry: &AiEntry,
    raw: &str,
    place: Place,
    legacy: bool,
    issues: &mut Vec<Issue>,
) -> Option<String> {
    let decoded = percent_decode(raw, place);
    if decoded.contains('\0') {
        issues.push(decoded_nul(entry, raw));
        return None;
    }
    issues.extend(unescaped_signs(entry, raw, place));
    let (value, padded) = legacy_gtin(entry, decoded.clone(), legacy);
    if padded {
        issues.push(Issue::new(
            IssueCode::DlLegacyShortGtin,
            format!(
                "AI (01) value '{decoded}': a GTIN of {} digits, read as '{value}' by the legacy \
                 option: the URI states a GTIN in 14 digits",
                decoded.len()
            ),
        ));
    }
    issues.extend(check_value(entry.ai(), &value));
    Some(value)
}

/// The issue of a value that holds, written as they are, signs the URI must percent-encode
/// (4.2): one for the value, each sign once in the order it is met. Two signs are read as the
/// grammar writes them: `+` in the query string, a space there, and the `/` of a birth sequence
/// (7258), `1DIGIT "/" 1DIGIT` (4.10).
fn unescaped_signs(entry: &AiEntry, raw: &str, place: Place) -> Option<Issue> {
    let mut signs: Vec<char> = Vec::new();
    for sign in raw.chars().filter(|&c| ENCODED_SIGNS.contains(c)) {
        let as_the_grammar_writes_it =
            (sign == '+' && place == Place::Query) || (sign == '/' && entry.ai() == "7258");
        if !as_the_grammar_writes_it && !signs.contains(&sign) {
            signs.push(sign);
        }
    }
    let named: Vec<String> = signs
        .iter()
        .map(|sign| {
            let mut escape = String::new();
            escape_into(sign.encode_utf8(&mut [0; 4]), place, &mut escape);
            format!("'{sign}' as '{escape}'")
        })
        .collect();
    let (last, others) = named.split_last()?;
    let escapes = if others.is_empty() {
        last.clone()
    } else {
        format!("{} and {last}", others.join(", "))
    };
    Some(Issue::new(
        IssueCode::DlUnescapedSign,
        format!(
            "AI ({}) value '{raw}': the URI must percent-encode {escapes}",
            entry.ai()
        ),
    ))
}

/// The rules of the URI's structure: the key-qualifier sequence of the path, repeated AIs,
/// and the AIs of the query string.
fn structure_issues(path_ais: &[&'static str], found: &[Found], issues: &mut Vec<Issue>) {
    if !is_key_qualifier_sequence(path_ais) {
        let (key, qualifiers) = match path_ais.split_first() {
            Some((key, qualifiers)) => (*key, qualifiers),
            None => ("", path_ais),
        };
        issues.push(Issue::new(
            IssueCode::DlKeyQualifiers,
            format!(
                "AI ({key}) {}: {}",
                if qualifiers.is_empty() {
                    "lacks a key qualifier its path requires".to_owned()
                } else {
                    format!(
                        "does not take {} in the path in this order",
                        parenthesised(qualifiers)
                    )
                },
                allowed_qualifiers(key)
            ),
        ));
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for f in found {
        *counts.entry(f.entry.ai()).or_default() += 1;
    }
    let mut reported = Vec::new();
    for f in found {
        let ai = f.entry.ai();
        if counts.get(ai).copied().unwrap_or_default() > 1 && !reported.contains(&ai) {
            reported.push(ai);
            issues.push(Issue::new(
                IssueCode::DlDuplicateAi,
                format!("AI ({ai}) appears more than once in the URI"),
            ));
        }
    }
    for f in found.iter().filter(|f| f.place == Place::Query) {
        let ai = f.entry.ai();
        if !f.entry.is_dl_attribute() {
            issues.push(Issue::new(
                IssueCode::DlNotAnAttribute,
                format!("AI ({ai}) is not permitted as a data attribute in the query string"),
            ));
        } else if belongs_in_path(path_ais, ai) {
            issues.push(Issue::new(
                IssueCode::DlAttributeInPath,
                format!(
                    "AI ({ai}) qualifies the key ({}) of this path: it belongs in the path, not \
                     in the query string",
                    path_ais.first().unwrap_or(&"")
                ),
            ));
        }
    }
}

/// `(22) (10)`.
fn parenthesised(ais: &[&str]) -> String {
    ais.iter()
        .map(|ai| format!("({ai})"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What the key takes in its path, for an issue: `it takes [22] [10] [21] in this order, or
/// [235] (in brackets: optional)`.
fn allowed_qualifiers(key: &str) -> String {
    let Some(alternatives) = dict::lookup(key).and_then(AiEntry::dl_key) else {
        return "it is no primary key".to_owned();
    };
    if alternatives.is_empty() {
        return "it takes no key qualifier".to_owned();
    }
    let required = |ai: &str| {
        REQUIRED_QUALIFIERS
            .iter()
            .any(|&(k, q)| k == key && q == ai)
    };
    let described: Vec<String> = alternatives
        .iter()
        .map(|alternative| {
            let ais: Vec<String> = alternative
                .iter()
                .map(|ai| {
                    if required(ai) {
                        format!("({ai})")
                    } else {
                        format!("[{ai}]")
                    }
                })
                .collect();
            let order = if ais.len() > 1 { " in this order" } else { "" };
            format!("{}{order}", ais.join(" "))
        })
        .collect();
    let optional = alternatives
        .iter()
        .flat_map(|alternative| alternative.iter())
        .any(|ai| !required(ai));
    format!(
        "it takes {}{}",
        described.join(", or "),
        if optional {
            " (in brackets: optional)"
        } else {
            ""
        }
    )
}

/// Whether `ais` (a primary key, then its qualifiers) is a path the dictionary allows: the
/// qualifiers are an ordered selection of one of the key's sequences, and include those the
/// grammar requires.
pub(super) fn is_key_qualifier_sequence(ais: &[&str]) -> bool {
    let Some((key, qualifiers)) = ais.split_first() else {
        return false;
    };
    let Some(alternatives) = dict::lookup(key).and_then(AiEntry::dl_key) else {
        return false;
    };
    let required_met = REQUIRED_QUALIFIERS
        .iter()
        .filter(|(k, _)| k == key)
        .all(|(_, required)| qualifiers.contains(required));
    required_met
        && (qualifiers.is_empty()
            || alternatives
                .iter()
                .any(|alternative| is_ordered_selection(qualifiers, alternative)))
}

/// Whether every item of `selection` appears in `sequence`, in the same order, each once.
fn is_ordered_selection(selection: &[&str], sequence: &[&str]) -> bool {
    let mut rest = sequence.iter();
    selection
        .iter()
        .all(|item| rest.any(|candidate| candidate == item))
}

/// Whether the attribute `ai`, placed somewhere after the key, would make the path a valid
/// key-qualifier sequence: then it qualifies the key and belongs in the path. A key's
/// sequences hold each AI once, so a place exists exactly when the path's qualifiers are an
/// ordered selection of a sequence that holds `ai` and they do not, and `ai` with them
/// meets the qualifiers the grammar requires.
fn belongs_in_path(path_ais: &[&str], ai: &str) -> bool {
    let Some((key, qualifiers)) = path_ais.split_first() else {
        return false;
    };
    let Some(alternatives) = dict::lookup(key).and_then(AiEntry::dl_key) else {
        return false;
    };
    let required_met = || {
        REQUIRED_QUALIFIERS
            .iter()
            .filter(|(k, _)| k == key)
            .all(|(_, required)| *required == ai || qualifiers.contains(required))
    };
    // an ordered selection of a sequence is no longer than the sequence
    alternatives.iter().any(|alternative| {
        alternative.contains(&ai) && is_ordered_selection(qualifiers, alternative)
    }) && !qualifiers.contains(&ai)
        && required_met()
}

/// The element string of the URI's elements, as a reader transmits it
/// ([`crate::element_string_of`]).
fn element_string(found: &[Found]) -> String {
    crate::transmitted(found.iter().map(|f| (f.entry.ai(), f.value.as_str())))
}

/// The canonical URI of a URI's elements: the path as the URI orders it, the attributes in
/// lexical order of their AI (4.12).
fn canonical(found: &[Found]) -> String {
    let path: Vec<(&str, &str)> = found
        .iter()
        .filter(|f| f.place == Place::Path)
        .map(|f| (f.entry.ai(), f.value.as_str()))
        .collect();
    let query: Vec<(&str, &str)> = found
        .iter()
        .filter(|f| f.place == Place::Query)
        .map(|f| (f.entry.ai(), f.value.as_str()))
        .collect();
    render(CANONICAL_STEM, &path, query)
}

/// `stem` (one trailing slash trimmed), then `/AI/value` for each path element, then the
/// query attributes sorted by AI.
fn render(stem: &str, path: &[(&str, &str)], mut query: Vec<(&str, &str)>) -> String {
    let mut out = stem.strip_suffix('/').unwrap_or(stem).to_owned();
    for (ai, value) in path {
        out.push('/');
        out.push_str(ai);
        out.push('/');
        escape_into(value, Place::Path, &mut out);
    }
    query.sort_by(|a, b| a.0.cmp(b.0));
    for (i, (ai, value)) in query.iter().enumerate() {
        out.push(if i == 0 { '?' } else { '&' });
        out.push_str(ai);
        out.push('=');
        escape_into(value, Place::Query, &mut out);
    }
    out
}

/// The Digital Link URI of an element string's elements under `stem`, as the reference
/// engine builds it: the first AI that is a primary key, the longest sequence of its
/// qualifiers that the elements hold in the path (the first in lexical order of the sequence
/// on a tie), every other element in the query string. `None` without a primary key, when the
/// key is four digits that [`parse`] would read as a plain URL, or when a remaining AI is not
/// permitted as a data attribute. Repeats of an element are written once.
pub(crate) fn generate(elements: &[Gs1Element], stem: &str) -> Option<String> {
    let mut unique: Vec<(&'static AiEntry, &str)> = Vec::new();
    let mut seen = BTreeSet::new();
    for element in elements {
        let entry = dict::lookup(&element.ai)?;
        if seen.insert((entry.ai(), element.value.as_str())) {
            unique.push((entry, &element.value));
        }
    }
    let key_index = unique
        .iter()
        .position(|(entry, _)| entry.dl_key().is_some())?;
    let (key_entry, key_value) = *unique.get(key_index)?;
    if !is_long_enough_for_a_key(key_value) {
        return None;
    }
    let present = |ai: &str| unique.iter().position(|(entry, _)| entry.ai() == ai);
    let mut best: Vec<&str> = Vec::new();
    for sequence in sequences(key_entry) {
        if sequence.len() > best.len() && sequence.iter().all(|ai| present(ai).is_some()) {
            best = sequence;
        }
    }
    let mut path_ais = vec![key_entry.ai()];
    path_ais.extend(best.iter().copied());
    if !is_key_qualifier_sequence(&path_ais) {
        return None;
    }
    let mut used = vec![key_index];
    used.extend(best.iter().filter_map(|ai| present(ai)));
    let path: Vec<(&str, &str)> = used
        .iter()
        .filter_map(|&i| unique.get(i))
        .map(|(entry, value)| (entry.ai(), *value))
        .collect();
    let mut query = Vec::new();
    for (i, (entry, value)) in unique.iter().enumerate() {
        if used.contains(&i) {
            continue;
        }
        if !entry.is_dl_attribute() {
            return None;
        }
        query.push((entry.ai(), *value));
    }
    Some(render(stem, &path, query))
}

/// Every qualifier sequence of a primary key (each ordered selection of each alternative,
/// the empty one included), in lexical order of the key and its sequence written with
/// spaces, as the reference engine searches them.
fn sequences(key: &AiEntry) -> Vec<Vec<&'static str>> {
    let mut all: Vec<Vec<&'static str>> = vec![Vec::new()];
    for alternative in key.dl_key().unwrap_or_default() {
        let n = alternative.len().min(16);
        for mask in 1u32..(1 << n) {
            let selection: Vec<&'static str> = alternative
                .iter()
                .enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0)
                .map(|(_, ai)| *ai)
                .collect();
            if !all.contains(&selection) {
                all.push(selection);
            }
        }
    }
    all.sort_by_key(|sequence| {
        std::iter::once(key.ai())
            .chain(sequence.iter().copied())
            .collect::<Vec<_>>()
            .join(" ")
    });
    all
}

/// A compressed URI (GS1 Digital Link compression of EPC binary strings 1.0.0, §4.2): the
/// final path segment is `eh` and lower-case hexadecimal digits, or `ex` and base64url
/// characters, carrying an EPC binary string. The scanner decompresses an SGTIN-96 offline
/// (GS1 EPC Tag Data Standard 2.3) to the path `/01/{gtin}/21/{serial}`, and reads
/// that path as written there; any other segment, length, header or field value, which an
/// ordinary word gives, leaves the URL plain. Some words still decompress (nothing in 96
/// bits checks the keys): the issue says to verify them. `path` is read without the trailing
/// slash the URI may end with.
fn compressed(
    uri: &str,
    host: &str,
    path: &str,
    query: Option<&str>,
    trailing_slash: bool,
) -> Option<DigitalLink> {
    let segment = path.rsplit('/').next()?;
    let bits = if let Some(hex) = segment.strip_prefix("eh") {
        bits_of_hex(hex)?
    } else {
        bits_of_base64url(segment.strip_prefix("ex")?)?
    };
    let (gtin, serial) = sgtin96(bits)?;
    if !key_value_is_valid(dict::lookup("01")?, &gtin, false) {
        return None;
    }
    let path = ["01", gtin.as_str(), "21", serial.as_str()];
    let shape = Shape {
        trailing_slash,
        compressed: Some(segment),
    };
    Some(read(uri, host, &path, query, shape, false))
}

/// The 96 bits of 24 lower-case hexadecimal digits.
fn bits_of_hex(hex: &str) -> Option<u128> {
    if hex.len() != 24 {
        return None;
    }
    hex.bytes().try_fold(0u128, |bits, b| {
        let digit = match b {
            b'0'..=b'9' => b - b'0',
            b'a'..=b'f' => b - b'a' + 10,
            _ => return None,
        };
        Some((bits << 4) | u128::from(digit))
    })
}

/// The 96 bits of 16 base64url characters.
fn bits_of_base64url(text: &str) -> Option<u128> {
    if text.len() != 16 {
        return None;
    }
    text.bytes().try_fold(0u128, |bits, b| {
        Some((bits << 6) | u128::from(base64url_value(b)?))
    })
}

/// The field `width` bits wide that starts `offset` bits into a 96-bit EPC binary string.
fn epc_field(bits: u128, offset: u32, width: u32) -> u128 {
    (bits >> (96 - offset - width)) & ((1 << width) - 1)
}

/// The GTIN and the serial number of an SGTIN-96: header, filter (3 bits, not GS1 data),
/// partition (3 bits), GS1 Company Prefix and item reference (44 bits, split by the
/// partition table), serial number (38 bits). `None` for another header, the reserved
/// filter value, a partition value outside the table, or a prefix or item reference with
/// more digits than the partition gives it. The indicator digit leads the item reference
/// and the GTIN.
fn sgtin96(bits: u128) -> Option<(String, String)> {
    if epc_field(bits, 0, 8) != SGTIN96_HEADER || epc_field(bits, 8, 3) == SGTIN_RESERVED_FILTER {
        return None;
    }
    let partition = usize::try_from(epc_field(bits, 11, 3)).ok()?;
    let &(prefix_bits, prefix_digits, item_bits, item_digits) = SGTIN_PARTITIONS.get(partition)?;
    let prefix = padded(epc_field(bits, 14, prefix_bits), prefix_digits)?;
    let item = padded(epc_field(bits, 14 + prefix_bits, item_bits), item_digits)?;
    let (indicator, item_reference) = item.split_at_checked(1)?;
    let body = format!("{indicator}{prefix}{item_reference}");
    let check = check_digit_of(&body)?;
    Some((
        format!("{body}{check}"),
        epc_field(bits, 58, 38).to_string(),
    ))
}

/// `value` in exactly `digits` decimal digits, zero-filled; `None` when it has more.
fn padded(value: u128, digits: usize) -> Option<String> {
    let text = format!("{value:0digits$}");
    (text.len() == digits).then_some(text)
}

fn base64url_value(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'-' => Some(62),
        b'_' => Some(63),
        _ => None,
    }
}

fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Reverse the percent-encoding of a path segment or a query value: `%` and two hexadecimal
/// digits is one byte, anything else stays literal, and `+` is a space in the query string.
/// Bytes that are not UTF-8 become U+FFFD, which no AI character set holds.
fn percent_decode(raw: &str, place: Place) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        if b == b'%'
            && let (Some(high), Some(low)) = (
                bytes.get(i + 1).and_then(|&h| hex_value(h)),
                bytes.get(i + 2).and_then(|&l| hex_value(l)),
            )
        {
            out.push((high << 4) | low);
            i += 3;
            continue;
        }
        out.push(if b == b'+' && place == Place::Query {
            b' '
        } else {
            b
        });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Percent-encode a value: the unreserved characters stay, a space in the query string is
/// `+`, every other byte is `%` and two upper-case hexadecimal digits.
fn escape_into(value: &str, place: Place, out: &mut String) {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    for b in value.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(char::from(b));
        } else if b == b' ' && place == Place::Query {
            out.push('+');
        } else {
            out.push('%');
            out.push(char::from(
                HEX.get(usize::from(b >> 4)).copied().unwrap_or(b'0'),
            ));
            out.push(char::from(
                HEX.get(usize::from(b & 0x0F)).copied().unwrap_or(b'0'),
            ));
        }
    }
}

/// The characters a URI may hold, `%` included (RFC 3986).
fn is_uri_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "-._~:/?#[]@!$&'()*+,;=%".contains(c)
}

/// The URI characters that a host name does not hold.
fn is_bad_domain_char(c: char) -> bool {
    "_~?#@!$&'()*+,;=%".contains(c)
}

#[cfg(test)]
mod tests;
