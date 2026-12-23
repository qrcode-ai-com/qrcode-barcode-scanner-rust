//! What the GS1 Prefix of a GTIN says the number is for: GS1 General Specifications 26.0,
//! §1.2.3.1 (Table 1-4, the GS1 Prefix of a 13-digit form) and §1.2.3.2 (Table 1-5, the GS1-8
//! Prefix of an 8-digit GTIN), with §1.2.2.2.1 for Restricted Circulation Numbers, which only
//! an EAN/UPC symbol may carry and no AI.
//!
//! One range hangs on the symbol, not on the digits alone. §2.1.11.3 keeps some of the numbers
//! that a UPC-E can write for a company's own use, "U.P.C. Company Prefixes 000000 and 001000 to
//! 007999", and three places of the standard say what these prefixes are for:
//!
//! - §2.1.11.3 (Figure 2-1) and §7.10 (Figure 7-16) for a UPC-E: position by position, which
//!   symbols are restricted. [`upce_range`] follows them;
//! - Tables 1-4 and 1-6: GS1 Prefixes 0001 to 0009 and U.P.C. Prefixes 0001 to 1999 give company
//!   prefixes, 001000 to 007999 with them;
//! - §7.7 (Figure 7-6), an overview of ranges by symbol, marks U.P.C. 001 to 007 as restricted
//!   distribution in a "UPC-A or UPC-E".
//!
//! The same twelve digits in a UPC-A, and in every field that states no symbol, are read on the
//! tables: the number of a company, a GTIN. §2.1.11.3 names the UPC-E as the one carrier of its
//! numbers, and the tables are where the standard says what a prefix is for. A wrong "restricted"
//! would also cost a company its GTIN: no AI could carry it, and no Digital Link.

use std::collections::BTreeSet;
use std::iter;

use crate::Gs1PrefixRange;
use crate::element::Element;
use crate::issue::{Issue, IssueCode};

/// The AIs whose value starts with a GTIN-14: the GTIN of a trade item (01), of the trade items
/// a logistic unit holds (02), of a made-to-order trade item (03), and the GTIN of the trade
/// item whose pieces (8006) and (8026) identify.
const GTIN_AIS: [&str; 5] = ["01", "02", "03", "8006", "8026"];

/// §1.2.2.2.1: a Restricted Circulation Number is no GTIN, and no AI may carry one. One issue
/// for each AI whose GTIN is one (Table 1-4 or 1-5 read after the indicator digit), in the
/// order of the elements, once for a repeated AI and value. A value too short to hold a GTIN
/// or with another character than a digit in it is left to the checks of its value.
pub(crate) fn restricted_circulation(elements: &[Element<'_>]) -> Vec<Issue> {
    let mut reported = BTreeSet::new();
    let mut issues = Vec::new();
    for element in elements {
        let (ai, value) = (element.ai(), element.value());
        if !GTIN_AIS.contains(&ai) {
            continue;
        }
        let Some(gtin) = value.get(..14) else {
            continue;
        };
        let scope = match range(gtin) {
            Some(Gs1PrefixRange::RestrictedWithinRegion) => "a geographic region",
            Some(Gs1PrefixRange::RestrictedWithinCompany) => "a company",
            _ => continue,
        };
        if !reported.insert((ai, gtin)) {
            continue;
        }
        let subject = if gtin.len() == value.len() {
            format!("AI ({ai}) value '{value}'")
        } else {
            format!("AI ({ai}) value '{value}': its GTIN part '{gtin}'")
        };
        issues.push(Issue::new(
            IssueCode::RestrictedCirculationNumber,
            format!(
                "{subject} is a Restricted Circulation Number for use within {scope}, not a \
                 GTIN: no AI may carry one"
            ),
        ));
    }
    issues
}

/// The range of the GS1 Prefix of `gtin`: 8, 12, 13 or 14 ASCII digits, else `None`.
pub(crate) fn range(gtin: &str) -> Option<Gs1PrefixRange> {
    let digits = gtin.as_bytes();
    if !digits.iter().all(u8::is_ascii_digit) {
        return None;
    }
    // the 13-digit form (§1.3.1, Table 1-9): a 12-digit GTIN takes a leading zero, a
    // 14-digit one drops its indicator digit
    let form: Vec<u8> = match digits.len() {
        8 => return Some(gs1_8_prefix(leading(digits, 3))),
        12 => iter::once(b'0').chain(digits.iter().copied()).collect(),
        13 => digits.to_vec(),
        14 => digits.iter().copied().skip(1).collect(),
        _ => return None,
    };
    // five leading zeros hold an 8-digit GTIN, zero-filled (Table 1-9): Table 1-4 keeps that
    // space for GTIN-8 (0000001 to 0000099) and for company RCNs (0000000), which is what the
    // GTIN-8's own GS1-8 Prefix says under Table 1-5
    if leading(&form, 5) == 0 {
        return Some(gs1_8_prefix(leading(form.get(5..)?, 3)));
    }
    Some(gs1_prefix(leading(&form, 3)))
}

/// The range of the number a UPC-E symbol writes, from its 8 digits (number system, six data
/// digits, check digit): restricted within a company where Figure 7-16 (§7.10) says so, else
/// the range of its UPC-A expansion. `None` unless `upce` holds 8 ASCII digits.
pub(crate) fn upce_range(upce: &str) -> Option<Gs1PrefixRange> {
    let expanded = crate::expand_upce_to_upca(upce)?;
    if is_company_upce(upce.as_bytes()) {
        return Some(Gs1PrefixRange::RestrictedWithinCompany);
    }
    range(&expanded)
}

/// The "restricted" outcome of Figure 7-16, on the six data digits of a UPC-E of number system
/// 0 (positions 1 to 6 there):
///
/// - position 6 is 0, position 1 is 0 and position 2 is 0 to 5: a velocity code (`00....`) or a
///   retailer zero-suppression code;
/// - position 6 is 5 to 9, position 1 is 0 and position 2 is 1 to 7: a local assigned code.
///
/// Figure 2-1 (§2.1.11.3) lists the same numbers, except that it starts a retailer
/// zero-suppression code at `001000001004`, position 3 at 1. The test of §7.10 is the one a
/// decoder runs, so the 500 codes with a 0 there are restricted too.
fn is_company_upce(digits: &[u8]) -> bool {
    match digits {
        [b'0', b'0', second, _, _, _, b'0', _] => (b'0'..=b'5').contains(second),
        [b'0', b'0', second, _, _, _, b'5'..=b'9', _] => (b'1'..=b'7').contains(second),
        _ => false,
    }
}

/// The number the first `n` digits of `digits` write.
fn leading(digits: &[u8], n: usize) -> u32 {
    digits
        .iter()
        .take(n)
        .fold(0, |number, digit| number * 10 + u32::from(digit - b'0'))
}

/// Table 1-4, read on the first three digits of a 13-digit form that does not start with five
/// zeros: a GS1 Prefix of two digits covers ten of these, one of four or five digits lies
/// inside `000`.
fn gs1_prefix(first_three: u32) -> Gs1PrefixRange {
    match first_three {
        // 00001 to 00009, 0001 to 0009, 001 to 019; then 03, 05 and 06 to 09
        0..=19 | 30..=39 | 50..=99 => Gs1PrefixRange::UpcCompanyPrefix,
        // 02 and 20 to 29
        20..=29 | 200..=299 => Gs1PrefixRange::RestrictedWithinRegion,
        // 04
        40..=49 => Gs1PrefixRange::RestrictedWithinCompany,
        // 10 to 19, 300 to 950, 953 to 976
        100..=199 | 300..=950 | 953..=976 => Gs1PrefixRange::CompanyPrefix,
        951 => Gs1PrefixRange::FormerGidManagerNumber,
        952 => Gs1PrefixRange::Demonstration,
        977 => Gs1PrefixRange::Issn,
        978..=979 => Gs1PrefixRange::IsbnOrIsmn,
        980 => Gs1PrefixRange::RefundReceipt,
        981..=983 => Gs1PrefixRange::CommonCurrencyCoupon,
        984..=989 => Gs1PrefixRange::Reserved,
        // 99: three digits write no more than 999
        _ => Gs1PrefixRange::Coupon,
    }
}

/// Table 1-5, read on the GS1-8 Prefix, the first three digits of an 8-digit GTIN.
fn gs1_8_prefix(prefix: u32) -> Gs1PrefixRange {
    match prefix {
        0..=99 | 200..=299 => Gs1PrefixRange::RestrictedWithinCompany,
        100..=199 | 300..=951 | 953..=976 => Gs1PrefixRange::Gtin8,
        952 => Gs1PrefixRange::Demonstration,
        // 977 to 999: three digits write no more than 999
        _ => Gs1PrefixRange::Reserved,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::Gs1PrefixRange::{
        CommonCurrencyCoupon, CompanyPrefix, Coupon, Demonstration, FormerGidManagerNumber, Gtin8,
        IsbnOrIsmn, Issn, RefundReceipt, Reserved, RestrictedWithinCompany, RestrictedWithinRegion,
        UpcCompanyPrefix,
    };

    /// A 13-digit form that starts with `prefix`, filled with sevens.
    fn thirteen(prefix: &str) -> String {
        format!("{prefix:7<13}")
    }

    /// An 8-digit GTIN that starts with `prefix`, filled with sevens.
    fn eight(prefix: &str) -> String {
        format!("{prefix:7<8}")
    }

    #[test]
    fn table_1_4_at_every_edge() {
        let cases = [
            // five leading zeros: the zero-filled GTIN-8 of Table 1-5
            ("0000000", RestrictedWithinCompany),
            ("0000001", RestrictedWithinCompany),
            ("0000009", RestrictedWithinCompany),
            ("0000010", Gtin8),
            ("0000019", Gtin8),
            ("0000020", RestrictedWithinCompany),
            ("0000029", RestrictedWithinCompany),
            ("0000030", Gtin8),
            ("00000951", Gtin8),
            ("00000952", Demonstration),
            ("00000953", Gtin8),
            ("00000976", Gtin8),
            ("00000977", Reserved),
            ("0000099", Reserved),
            // the GS1 Prefixes of Table 1-4
            ("00001", UpcCompanyPrefix),
            ("00009", UpcCompanyPrefix),
            ("0001", UpcCompanyPrefix),
            ("0009", UpcCompanyPrefix),
            ("001", UpcCompanyPrefix),
            ("019", UpcCompanyPrefix),
            ("020", RestrictedWithinRegion),
            ("029", RestrictedWithinRegion),
            ("030", UpcCompanyPrefix),
            ("039", UpcCompanyPrefix),
            ("040", RestrictedWithinCompany),
            ("049", RestrictedWithinCompany),
            ("050", UpcCompanyPrefix),
            ("059", UpcCompanyPrefix),
            ("060", UpcCompanyPrefix),
            ("099", UpcCompanyPrefix),
            ("100", CompanyPrefix),
            ("199", CompanyPrefix),
            ("200", RestrictedWithinRegion),
            ("299", RestrictedWithinRegion),
            ("300", CompanyPrefix),
            ("950", CompanyPrefix),
            ("951", FormerGidManagerNumber),
            ("952", Demonstration),
            ("953", CompanyPrefix),
            ("976", CompanyPrefix),
            ("977", Issn),
            ("978", IsbnOrIsmn),
            ("979", IsbnOrIsmn),
            ("980", RefundReceipt),
            ("981", CommonCurrencyCoupon),
            ("983", CommonCurrencyCoupon),
            ("984", Reserved),
            ("989", Reserved),
            ("990", Coupon),
            ("999", Coupon),
        ];
        for (prefix, expected) in cases {
            let gtin = thirteen(prefix);
            assert_eq!(range(&gtin), Some(expected), "{gtin}");
        }
    }

    #[test]
    fn table_1_5_at_every_edge() {
        let cases = [
            ("000", RestrictedWithinCompany),
            ("099", RestrictedWithinCompany),
            ("100", Gtin8),
            ("199", Gtin8),
            ("200", RestrictedWithinCompany),
            ("299", RestrictedWithinCompany),
            ("300", Gtin8),
            ("951", Gtin8),
            ("952", Demonstration),
            ("953", Gtin8),
            ("976", Gtin8),
            ("977", Reserved),
            ("999", Reserved),
        ];
        for (prefix, expected) in cases {
            let gtin = eight(prefix);
            assert_eq!(range(&gtin), Some(expected), "{gtin}");
        }
    }

    #[test]
    fn a_gtin_12_is_read_with_its_leading_zero() {
        let cases = [
            ("012345678905", UpcCompanyPrefix),
            ("123456789012", UpcCompanyPrefix),
            ("212345678903", RestrictedWithinRegion),
            ("312345678900", UpcCompanyPrefix),
            ("412345678907", RestrictedWithinCompany),
            ("512345678904", UpcCompanyPrefix),
            ("912345678909", UpcCompanyPrefix),
            ("000001234565", RestrictedWithinCompany),
            ("000095012346", Gtin8),
        ];
        for (gtin, expected) in cases {
            assert_eq!(range(gtin), Some(expected), "{gtin}");
        }
    }

    #[test]
    fn a_gtin_14_is_read_after_its_indicator_digit() {
        let cases = [
            ("09520123456788", Demonstration),
            ("19520123456785", Demonstration),
            ("90200000012340", RestrictedWithinRegion),
            ("00012345678905", UpcCompanyPrefix),
            ("00000095012346", Gtin8),
            ("10000095012343", Gtin8),
            ("00000000123457", RestrictedWithinCompany),
            ("09780000000000", IsbnOrIsmn),
        ];
        for (gtin, expected) in cases {
            assert_eq!(range(gtin), Some(expected), "{gtin}");
        }
    }

    #[test]
    fn a_upc_e_number_for_company_use_is_told_from_a_gtin() {
        let cases = [
            // the ends of the three ranges of Figure 2-1
            ("00100052", RestrictedWithinCompany),
            ("00799997", RestrictedWithinCompany),
            ("00110004", RestrictedWithinCompany),
            ("00599902", RestrictedWithinCompany),
            ("00000000", RestrictedWithinCompany),
            ("00099907", RestrictedWithinCompany),
            // position 3 at 0, below the range of Figure 2-1, restricted in Figure 7-16
            ("00100007", RestrictedWithinCompany),
            // past their edges: position 2 at 8 and at 6, position 6 at 1 to 4, position 1 at 1
            ("00800051", UpcCompanyPrefix),
            ("00600002", UpcCompanyPrefix),
            ("00100016", UpcCompanyPrefix),
            ("00100025", UpcCompanyPrefix),
            ("00123430", UpcCompanyPrefix),
            ("00123444", UpcCompanyPrefix),
            ("01000054", UpcCompanyPrefix),
            ("01234565", UpcCompanyPrefix),
            ("04252614", UpcCompanyPrefix),
        ];
        for (upce, expected) in cases {
            assert_eq!(upce_range(upce), Some(expected), "{upce}");
        }
        // the same twelve digits, in a UPC-A or a field that states no symbol, are read on
        // Table 1-4
        for upca in ["001000000052", "007999000097", "00001000000052"] {
            assert_eq!(range(upca), Some(UpcCompanyPrefix), "{upca}");
        }
        for upce in ["", "0010005", "001000520", "0010005a", "００１０００５２"] {
            assert_eq!(upce_range(upce), None, "{upce}");
        }
    }

    #[test]
    fn the_company_upc_e_numbers_are_as_many_as_figure_2_1_counts() {
        // Figure 2-1: 35000 local assigned codes, 4500 retailer zero-suppression codes, 1000
        // velocity codes; and the 500 codes of Figure 7-16 below the second range
        let (mut lac, mut rzsc, mut below, mut velocity) = (0, 0, 0, 0);
        for data in 0..1_000_000_u32 {
            let symbol = format!("0{data:06}0");
            let number = crate::expand_upce_to_upca(&symbol).unwrap();
            if !is_company_upce(symbol.as_bytes()) {
                assert_eq!(upce_range(&symbol), range(&number), "{symbol}");
                continue;
            }
            assert_eq!(
                upce_range(&symbol),
                Some(RestrictedWithinCompany),
                "{symbol}"
            );
            // position 6, then the U.P.C. Company Prefix and the item reference of the
            // expansion. By position, because 25 numbers have two compressed forms:
            // 00100050 and 00100500 are both 00100000005
            let position_6 = data % 10;
            let prefix: u32 = number[..6].parse().unwrap();
            let rest: u32 = number[6..11].parse().unwrap();
            match (position_6, prefix, rest) {
                (5..=9, 1000..=7999, 5..=9) => lac += 1,
                (0, 1000 | 2000 | 3000 | 4000 | 5000, 100..=999) => rzsc += 1,
                (0, 1000 | 2000 | 3000 | 4000 | 5000, 0..=99) => below += 1,
                (0, 0, 0..=999) => velocity += 1,
                _ => panic!("{symbol} is {number}: outside Figure 2-1"),
            }
        }
        assert_eq!((lac, rzsc, below, velocity), (35_000, 4_500, 500, 1_000));
    }

    #[test]
    fn only_8_12_13_or_14_ascii_digits_are_classified() {
        for gtin in [
            "",
            "9520123",
            "952012345",
            "9520123456",
            "95201234567",
            "095201234567880",
            "952012345678a",
            "95201234567 8",
            "+952012345678",
            "٩٥٢٠١٢٣٤٥٦٧٨٨",
            "９５２０１２３４",
        ] {
            assert_eq!(range(gtin), None, "{gtin}");
        }
    }

    #[test]
    fn a_restricted_circulation_number_is_named_so() {
        let restricted: Vec<Gs1PrefixRange> = [
            CompanyPrefix,
            UpcCompanyPrefix,
            Gtin8,
            RestrictedWithinCompany,
            RestrictedWithinRegion,
            FormerGidManagerNumber,
            Demonstration,
            Issn,
            IsbnOrIsmn,
            RefundReceipt,
            CommonCurrencyCoupon,
            Coupon,
            Reserved,
        ]
        .into_iter()
        .filter(|prefix_range| prefix_range.is_restricted_circulation())
        .collect();
        assert_eq!(
            restricted,
            vec![RestrictedWithinCompany, RestrictedWithinRegion]
        );
    }

    proptest! {
        #[test]
        fn a_upc_e_of_any_text_never_panics(text in ".*", digits in "[0-9]{8}") {
            let read = upce_range(&text);
            prop_assert_eq!(read.is_some(), crate::expand_upce_to_upca(&text).is_some());
            prop_assert!(upce_range(&digits).is_some());
        }

        #[test]
        fn a_gtin_reads_the_same_in_every_length_that_holds_it(
            gtin8 in "[0-9]{8}",
            gtin12 in "[0-9]{12}",
            gtin13 in "[0-9]{13}",
            indicator in "[0-9]",
        ) {
            // the zero fill of Table 1-9 never changes the range
            let from8 = range(&gtin8);
            prop_assert!(from8.is_some());
            prop_assert_eq!(range(&format!("0000{gtin8}")), from8);
            prop_assert_eq!(range(&format!("00000{gtin8}")), from8);
            prop_assert_eq!(range(&format!("000000{gtin8}")), from8);
            let from12 = range(&gtin12);
            prop_assert!(from12.is_some());
            prop_assert_eq!(range(&format!("0{gtin12}")), from12);
            prop_assert_eq!(range(&format!("00{gtin12}")), from12);
            // the indicator digit of a GTIN-14 never changes it either
            let from13 = range(&gtin13);
            prop_assert!(from13.is_some());
            prop_assert_eq!(range(&format!("{indicator}{gtin13}")), from13);
        }
    }
}
