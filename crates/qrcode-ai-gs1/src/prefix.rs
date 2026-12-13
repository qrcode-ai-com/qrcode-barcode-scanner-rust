//! What the GS1 Prefix of a GTIN says the number is for: GS1 General Specifications 26.0,
//! §1.2.3.1 (Table 1-4, the GS1 Prefix of a 13-digit form) and §1.2.3.2 (Table 1-5, the GS1-8
//! Prefix of an 8-digit GTIN), with §1.2.2.2.1 for Restricted Circulation Numbers, which only
//! an EAN/UPC symbol may carry and no AI.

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
