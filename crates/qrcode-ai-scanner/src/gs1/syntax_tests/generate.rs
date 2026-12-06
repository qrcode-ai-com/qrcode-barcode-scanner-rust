//! Deterministic generators of GS1 test data for the robustness tests: a splitmix64 random
//! source, valid values for every dictionary AI, the transmitted form of element strings, and
//! mutations.
//!
//! Valid values are built from each component's specification; components checked by lookup
//! linters (country codes, package types, coupons…) take their data from the reference linter
//! vectors (GS1 Barcode Syntax Dictionary, `src/lint_*.c`, Apache-2.0) in
//! `fixtures/gs1/lint-vectors.tsv`.

use std::collections::BTreeMap;

use super::GS;
use super::lint_vectors::VECTORS;
use crate::gs1::dict::{AiEntry, Component, Cset, entries, lookup};
use crate::gs1::lint::Linter;

const CSET82: &[u8] =
    b"!\"%&'()*+,-./0123456789:;<=>?ABCDEFGHIJKLMNOPQRSTUVWXYZ_abcdefghijklmnopqrstuvwxyz";
const CSET39: &[u8] = b"#-/0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
/// In the order of the six-bit values the characters encode (RFC 4648 §5).
const CSET64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const CSET32: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// splitmix64.
#[derive(Clone, Debug)]
pub(super) struct Rng(u64);

impl Rng {
    pub(super) const fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub(super) const fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `0..n` (n > 0).
    pub(super) fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next_u64() % u64::try_from(n).unwrap()).unwrap()
    }

    /// Uniform in `low..=high`.
    pub(super) fn range(&mut self, low: usize, high: usize) -> usize {
        low + self.below(high - low + 1)
    }

    /// True with probability `percent` / 100.
    pub(super) fn percent(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    pub(super) fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }

    /// A random ASCII digit.
    fn digit(&mut self) -> u8 {
        b"0123456789"[self.below(10)]
    }
}

/// Passing reference vectors by linter name (ASCII data only).
pub(super) struct Samples {
    by_linter: BTreeMap<String, Vec<String>>,
}

impl Samples {
    pub(super) fn load() -> Self {
        let mut by_linter: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() == 6 && fields[1] == "PASS" && !fields[2].contains('\\') {
                by_linter
                    .entry(fields[0].to_owned())
                    .or_default()
                    .push(fields[2].to_owned());
            }
        }
        Self { by_linter }
    }

    fn get(&self, linter: Linter) -> &[String] {
        self.by_linter
            .get(linter.name())
            .map_or(&[][..], Vec::as_slice)
    }
}

fn check_digit(body: &[u8]) -> u8 {
    let mut sum = 0u32;
    let mut weight = 3;
    for &byte in body.iter().rev() {
        sum += weight * u32::from(byte - b'0');
        weight = 4 - weight;
    }
    b"0123456789"[usize::try_from((10 - sum % 10) % 10).unwrap()]
}

fn check_pair(body: &[u8]) -> [u8; 2] {
    const PRIMES: [usize; 97] = [
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
        97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181,
        191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281,
        283, 293, 307, 311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397,
        401, 409, 419, 421, 431, 433, 439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503,
        509,
    ];
    let mut sum = 0usize;
    for (index, &byte) in body.iter().rev().enumerate() {
        let value = CSET82.iter().position(|&c| c == byte).unwrap();
        sum += value * PRIMES[index];
    }
    sum %= 1021;
    [CSET32[sum >> 5], CSET32[sum & 31]]
}

const fn days_in_month(year: usize, month: usize) -> usize {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Data for the linters that are easier to build than to sample.
fn built(rng: &mut Rng, linter: Linter) -> Option<String> {
    let two = |n: usize| format!("{n:02}");
    Some(match linter {
        Linter::Yymmdd | Linter::Yymmd0 => {
            let yy = rng.below(100);
            let month = rng.range(1, 12);
            // The linters' fixed pivot: YY >= 72 is 19YY, else 20YY.
            let year = if yy >= 72 { 1900 + yy } else { 2000 + yy };
            let last = days_in_month(year, month);
            let day = if linter == Linter::Yymmd0 && rng.percent(20) {
                0
            } else {
                rng.range(1, last)
            };
            format!("{}{}{}", two(yy), two(month), two(day))
        }
        Linter::Yyyymmdd | Linter::Yyyymmd0 => {
            let year = rng.range(1900, 2199);
            let month = rng.range(1, 12);
            let last = days_in_month(year, month);
            let day = if linter == Linter::Yyyymmd0 && rng.percent(20) {
                0
            } else {
                rng.range(1, last)
            };
            format!("{year:04}{}{}", two(month), two(day))
        }
        Linter::Hh => two(rng.below(24)),
        Linter::Mi | Linter::Ss => two(rng.below(60)),
        Linter::Hhmi => format!("{}{}", two(rng.below(24)), two(rng.below(60))),
        _ => return None,
    })
}

const SAMPLED: [Linter; 18] = [
    Linter::Couponcode,
    Linter::Couponposoffer,
    Linter::Iban,
    Linter::Iso3166,
    Linter::Iso3166999,
    Linter::Iso3166alpha2,
    Linter::Iso4217,
    Linter::Iso5218,
    Linter::Mediatype,
    Linter::Packagetype,
    Linter::Latitude,
    Linter::Longitude,
    Linter::Importeridx,
    Linter::Pieceoftotal,
    Linter::Posinseqslash,
    Linter::Yesno,
    Linter::Winding,
    Linter::Hyphen,
];

const fn charset(cset: Cset) -> &'static [u8] {
    match cset {
        Cset::Numeric => b"0123456789",
        Cset::Cset82 => CSET82,
        Cset::Cset39 => CSET39,
        Cset::Cset64 => CSET64,
    }
}

/// Makes random CSET 64 data, padded or not, a canonical base64url encoding, as
/// `Linter::Cset64` requires: unpadded data with a final group of one character, which no
/// encoding produces, gains a character (or loses one at `max_length`), and the bits of the
/// last character beyond the final octet are cleared.
fn make_canonical_cset64(data: &mut Vec<u8>, max_length: usize) {
    let pads = data.iter().rev().take_while(|&&byte| byte == b'=').count();
    if pads == 0 && data.len() % 4 == 1 {
        if data.len() < max_length {
            data.push(b'A');
        } else {
            data.pop();
        }
    }
    let len = data.len() - pads;
    let unused_bits = match len % 4 {
        2 => 0x0f,
        3 => 0x03,
        _ => return,
    };
    if let Some(last) = data.get_mut(len - 1)
        && let Some(value) = CSET64.iter().position(|&byte| byte == *last)
    {
        *last = CSET64[value & !unused_bits];
    }
}

fn passes(component: &Component, data: &str) -> bool {
    let len = data.len();
    len >= component.min_length()
        && len <= component.max_length()
        && component.cset().linter().check(data).is_ok()
        && component
            .linters()
            .iter()
            .all(|linter| linter.check(data).is_ok())
}

/// A valid value for one component of `length` characters (within its range).
#[allow(clippy::too_many_lines)] // one adjustment per linter
fn component_value(
    rng: &mut Rng,
    samples: &Samples,
    component: &Component,
    length: usize,
) -> String {
    let linters = component.linters();
    for attempt in 0..400 {
        // Some linters need more room than the requested length (a GS1 Company Prefix and a
        // check pair): after a few failures, try longer data.
        let length = if attempt < 40 {
            length
        } else {
            rng.range(length, component.max_length())
        };
        if let Some(&linter) = linters.iter().find(|linter| SAMPLED.contains(linter)) {
            let pool: Vec<&String> = samples
                .get(linter)
                .iter()
                .filter(|data| passes(component, data))
                .collect();
            if let Some(data) = pool.get(rng.below(pool.len().max(1))) {
                return (*data).clone();
            }
        }
        if let Some(data) = linters.iter().find_map(|&linter| built(rng, linter))
            && passes(component, &data)
        {
            return data;
        }
        if linters.contains(&Linter::Zero) {
            return "0".repeat(length);
        }
        let set = charset(component.cset());
        let mut data: Vec<u8> = (0..length).map(|_| *rng.pick(set)).collect();
        if component.cset() == Cset::Cset64 {
            if rng.percent(30) {
                // Padded base64: a multiple of four characters ending in one or two "=".
                let pads = rng.range(1, 2);
                let total = (length / 4 * 4).max(4);
                if total <= component.max_length() && total > pads {
                    data.truncate(total - pads);
                    while data.len() < total - pads {
                        data.push(b'A');
                    }
                    data.extend(std::iter::repeat_n(b'=', pads));
                }
            }
            make_canonical_cset64(&mut data, component.max_length());
        }
        let gcp_start = if linters.contains(&Linter::Gcppos2) {
            Some(1)
        } else if linters.contains(&Linter::Gcppos1) {
            Some(0)
        } else {
            None
        };
        if let Some(start) = gcp_start {
            for byte in data.iter_mut().skip(start).take(4) {
                *byte = rng.digit();
            }
        }
        if linters.contains(&Linter::Nozeroprefix) && data.first() == Some(&b'0') {
            data[0] = b"123456789"[rng.below(9)];
        }
        if linters.contains(&Linter::Nonzero) && data.iter().all(|&byte| byte == b'0') {
            data[length - 1] = b'7';
        }
        if linters.contains(&Linter::Pcenc) {
            for byte in &mut data {
                if *byte == b'%' {
                    *byte = b'P';
                }
            }
        }
        if linters.contains(&Linter::Hasnondigit) && data.iter().all(u8::is_ascii_digit) {
            let at = (5 + rng.below(length.max(8) - 7)).min(length.saturating_sub(3));
            data[at] = b'X';
        }
        if linters.contains(&Linter::Csum) && length >= 2 {
            data[length - 1] = check_digit(&data[..length - 1]);
        }
        if linters.contains(&Linter::Csumalpha) && length >= 3 {
            let pair = check_pair(&data[..length - 2]);
            data[length - 2] = pair[0];
            data[length - 1] = pair[1];
        }
        let data = String::from_utf8(data).unwrap();
        if passes(component, &data) {
            return data;
        }
    }
    panic!("no value for {component:?}")
}

/// A valid value for an AI: optional trailing components are sometimes left out; a
/// variable-length component that is not last takes its maximum length; the amount of an AI
/// with implied decimals (39nn) has at least one digit more than its decimals (GS1 General
/// Specifications 7.8.7).
pub(super) fn ai_value(rng: &mut Rng, samples: &Samples, entry: &AiEntry) -> String {
    let components = entry.components();
    let decimals = match entry.ai().as_bytes() {
        [b'3', b'9', b'0'..=b'5', n] => usize::from(n - b'0'),
        _ => 0,
    };
    let mut value = String::new();
    for (index, component) in components.iter().enumerate() {
        if component.is_optional() && rng.percent(30) {
            break;
        }
        let last = index + 1 == components.len()
            || components[index + 1..].iter().all(Component::is_optional);
        let length = if !last || component.is_fixed_length() || rng.percent(25) {
            component.max_length()
        } else {
            rng.range(component.min_length(), component.max_length())
                .max((decimals + 1).min(component.max_length()))
        };
        value.push_str(&component_value(rng, samples, component, length));
    }
    value
}

/// Renders `(ai, value)` pairs as a reader transmits them: a GS after every value but the
/// last, unless the AI has a predefined length.
pub(super) fn render(elements: &[(String, String)]) -> String {
    let mut out = String::new();
    for (index, (ai, value)) in elements.iter().enumerate() {
        out.push_str(ai);
        out.push_str(value);
        let fixed = lookup(ai).is_some_and(AiEntry::has_predefined_length);
        if index + 1 < elements.len() && !fixed {
            out.push(GS);
        }
    }
    out
}

/// Characters that mutations insert: GS1 syntax characters, digits, letters, outsiders.
const MUTATION_CHARS: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '0', '1', '9', 'A', 'Z', 'a', 'z', '-', '/',
    '%', '=', '(', ')', '\\', '^', '|', ']', ' ', '~', '#', GS, '\u{0}', 'é', '🦋',
];

/// Applies one random mutation.
pub(super) fn mutate(rng: &mut Rng, data: &str) -> String {
    let chars: Vec<char> = data.chars().collect();
    let n = chars.len();
    let mut out = chars.clone();
    match rng.below(8) {
        0 if n > 0 => out[rng.below(n)] = *rng.pick(MUTATION_CHARS),
        1 if n > 0 => {
            out.remove(rng.below(n));
        }
        2 => out.insert(rng.below(n + 1), *rng.pick(MUTATION_CHARS)),
        3 if n > 1 => {
            let at = rng.below(n - 1);
            out.swap(at, at + 1);
        }
        4 if n > 0 => out.truncate(rng.below(n)),
        5 if n > 0 => {
            let start = rng.below(n);
            let end = rng.range(start, n.min(start + 6));
            let piece: Vec<char> = chars[start..end].to_vec();
            let at = rng.below(n + 1);
            out.splice(at..at, piece);
        }
        6 => {
            // Remove or add a separator.
            let seps: Vec<usize> = (0..n).filter(|&i| chars[i] == GS).collect();
            if !seps.is_empty() && rng.percent(50) {
                out.remove(*rng.pick(&seps));
            } else {
                out.insert(rng.below(n + 1), GS);
            }
        }
        _ if n > 0 => {
            // Change a digit by one or more (check digits, dates, lengths).
            let digits: Vec<usize> = (0..n).filter(|&i| chars[i].is_ascii_digit()).collect();
            if let Some(&at) = digits.get(rng.below(digits.len().max(1))) {
                let d = usize::try_from(chars[at].to_digit(10).unwrap()).unwrap();
                let changed = (d + 1 + rng.below(9)) % 10;
                out[at] = char::from(b"0123456789"[changed]);
            }
        }
        _ => out.push(*rng.pick(MUTATION_CHARS)),
    }
    out.into_iter().collect()
}

/// A list of 1 to `max` valid elements of random AIs (without regard to association rules).
pub(super) fn random_elements(
    rng: &mut Rng,
    samples: &Samples,
    max: usize,
) -> Vec<(String, String)> {
    let entries = entries();
    let count = rng.range(1, max);
    (0..count)
        .map(|_| {
            let entry = rng.pick(entries);
            (entry.ai().to_owned(), ai_value(rng, samples, entry))
        })
        .collect()
}
