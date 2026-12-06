//! North American coupon linters: AI (8110) coupon code and AI (8112) positive offer file.
//!
//! Field layouts follow the GS1 US coupon guidelines as encoded by the reference linters
//! (`lint_couponcode.c` and `lint_couponposoffer.c` of the GS1 Barcode Syntax Dictionary).

use super::checksum::gcppos1;
use super::datetime::yymmdd;
use super::{LintCode, LintError, LintResult, first_non_digit};

/// A reading position over all-digit coupon data.
struct Cursor<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    const fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.data.get(self.at).map(|byte| byte - b'0')
    }

    /// Consumes the indicator digit of an optional field when it is next.
    fn optional_field(&mut self, indicator: u8) -> bool {
        if self.peek() == Some(indicator) {
            self.at += 1;
            true
        } else {
            false
        }
    }

    /// Consumes one digit accepted by `valid`; a missing digit is reported over the whole
    /// data, an invalid one at its position.
    fn digit(
        &mut self,
        missing: LintCode,
        invalid: LintCode,
        valid: impl Fn(u8) -> bool,
    ) -> Result<u8, LintError> {
        match self.peek() {
            None => Err(LintError::new(missing, 0, self.data.len())),
            Some(value) if !valid(value) => Err(LintError::new(invalid, self.at, 1)),
            Some(value) => {
                self.at += 1;
                Ok(value)
            }
        }
    }

    /// Consumes `count` digits; a shortfall is reported over the remaining data, or over the
    /// whole data when nothing remains.
    fn take(&mut self, count: usize, truncated: LintCode) -> Result<(usize, &'a [u8]), LintError> {
        let start = self.at;
        match self.data.get(start..start + count) {
            Some(field) => {
                self.at += count;
                Ok((start, field))
            }
            None if start >= self.data.len() => Err(LintError::new(truncated, 0, self.data.len())),
            None => Err(LintError::new(truncated, start, self.data.len() - start)),
        }
    }

    /// A GS1 Company Prefix of `count` digits, checked with `gcppos1`.
    fn gcp(&mut self, count: usize, truncated: LintCode) -> Result<(), LintError> {
        let (start, field) = self.take(count, truncated)?;
        gcppos1(field).map_err(|error| LintError::new(error.code(), start, count))
    }

    fn finish(&self) -> LintResult {
        if self.at < self.data.len() {
            return Err(LintError::new(
                LintCode::CouponExcessData,
                self.at,
                self.data.len() - self.at,
            ));
        }
        Ok(())
    }
}

fn all_digits(data: &[u8]) -> LintResult {
    match first_non_digit(data) {
        Some(position) => Err(LintError::new(LintCode::NonDigitCharacter, position, 1)),
        None => Ok(()),
    }
}

const fn vli_1_to_5(value: u8) -> bool {
    matches!(value, 1..=5)
}

const fn requirement_code(value: u8) -> bool {
    matches!(value, 0..=4 | 9)
}

const fn gcp_vli(value: u8) -> bool {
    matches!(value, 0..=6 | 9)
}

/// Length of a purchase GCP from its VLI: `9` means no GCP, others add six digits.
const fn purchase_gcp_length(vli: u8) -> usize {
    if vli == 9 { 0 } else { vli as usize + 6 }
}

// One block per field, in the order of the coupon data specification: splitting it would
// scatter that order.
#[allow(clippy::too_many_lines)]
pub(crate) fn couponcode(data: &[u8]) -> LintResult {
    use LintCode as C;
    all_digits(data)?;
    let mut cursor = Cursor::new(data);

    let vli = cursor.digit(C::CouponMissingGcpVli, C::CouponInvalidGcpLength, |v| {
        v <= 6
    })?;
    cursor.gcp(usize::from(vli) + 6, C::CouponTruncatedGcp)?;
    cursor.take(6, C::CouponTruncatedOfferCode)?;
    let vli = cursor.digit(
        C::CouponMissingSaveValueVli,
        C::CouponInvalidSaveValueLength,
        vli_1_to_5,
    )?;
    cursor.take(usize::from(vli), C::CouponTruncatedSaveValue)?;
    let vli = cursor.digit(
        C::CouponMissing1stPurchaseRequirementVli,
        C::CouponInvalid1stPurchaseRequirementLength,
        vli_1_to_5,
    )?;
    cursor.take(usize::from(vli), C::CouponTruncated1stPurchaseRequirement)?;
    cursor.digit(
        C::CouponMissing1stPurchaseRequirementCode,
        C::CouponInvalid1stPurchaseRequirementCode,
        requirement_code,
    )?;
    cursor.take(3, C::CouponTruncated1stPurchaseFamilyCode)?;

    // Optional field 1: additional purchase rules and second purchase.
    if cursor.optional_field(1) {
        cursor.digit(
            C::CouponMissingAdditionalPurchaseRulesCode,
            C::CouponInvalidAdditionalPurchaseRulesCode,
            |v| v <= 3,
        )?;
        let vli = cursor.digit(
            C::CouponMissing2ndPurchaseRequirementVli,
            C::CouponInvalid2ndPurchaseRequirementLength,
            vli_1_to_5,
        )?;
        cursor.take(usize::from(vli), C::CouponTruncated2ndPurchaseRequirement)?;
        cursor.digit(
            C::CouponMissing2ndPurchaseRequirementCode,
            C::CouponInvalid2ndPurchaseRequirementCode,
            requirement_code,
        )?;
        cursor.take(3, C::CouponTruncated2ndPurchaseFamilyCode)?;
        let vli = cursor.digit(
            C::CouponMissing2ndPurchaseGcpVli,
            C::CouponInvalid2ndPurchaseGcpLength,
            gcp_vli,
        )?;
        let length = purchase_gcp_length(vli);
        if length > 0 {
            cursor.gcp(length, C::CouponTruncated2ndPurchaseGcp)?;
        }
    }

    // Optional field 2: third purchase.
    if cursor.optional_field(2) {
        let vli = cursor.digit(
            C::CouponMissing3rdPurchaseRequirementVli,
            C::CouponInvalid3rdPurchaseRequirementLength,
            vli_1_to_5,
        )?;
        cursor.take(usize::from(vli), C::CouponTruncated3rdPurchaseRequirement)?;
        cursor.digit(
            C::CouponMissing3rdPurchaseRequirementCode,
            C::CouponInvalid3rdPurchaseRequirementCode,
            requirement_code,
        )?;
        cursor.take(3, C::CouponTruncated3rdPurchaseFamilyCode)?;
        let vli = cursor.digit(
            C::CouponMissing3rdPurchaseGcpVli,
            C::CouponInvalid3rdPurchaseGcpLength,
            gcp_vli,
        )?;
        let length = purchase_gcp_length(vli);
        if length > 0 {
            cursor.gcp(length, C::CouponTruncated3rdPurchaseGcp)?;
        }
    }

    // Optional field 3: expiration date.
    let mut expiry: Option<&[u8]> = None;
    if cursor.optional_field(3) {
        let (at, ymd) = cursor.take(6, C::CouponTooShortForExpirationDate)?;
        if yymmdd(ymd).is_err() {
            return Err(LintError::new(C::CouponInvalidExpirationDate, at, 6));
        }
        expiry = Some(ymd);
    }

    // Optional field 4: start date, which must not follow the expiration date.
    if cursor.optional_field(4) {
        let (at, ymd) = cursor.take(6, C::CouponTooShortForStartDate)?;
        if yymmdd(ymd).is_err() {
            return Err(LintError::new(C::CouponInvalidStartDate, at, 6));
        }
        if expiry.is_some_and(|expiry| ymd > expiry) {
            // Covers both optional fields: "3YYMMDD4YYMMDD".
            return Err(LintError::new(
                C::CouponExpirationBeforeStart,
                at.saturating_sub(8),
                14,
            ));
        }
    }

    // Optional field 5: serial number.
    if cursor.optional_field(5) {
        let vli = cursor.digit(
            C::CouponMissingSerialNumberVli,
            C::CouponMissingSerialNumberVli,
            |_| true,
        )?;
        cursor.take(usize::from(vli) + 6, C::CouponTruncatedSerialNumber)?;
    }

    // Optional field 6: retailer GCP or GLN.
    if cursor.optional_field(6) {
        let vli = cursor.digit(
            C::CouponMissingRetailerGcpOrGlnVli,
            C::CouponInvalidRetailerGcpOrGlnLength,
            |v| matches!(v, 1..=7),
        )?;
        cursor.gcp(usize::from(vli) + 6, C::CouponTruncatedRetailerGcpOrGln)?;
    }

    // Optional field 9: miscellaneous.
    if cursor.optional_field(9) {
        cursor.digit(
            C::CouponMissingSaveValueCode,
            C::CouponInvalidSaveValueCode,
            |v| matches!(v, 0..=2 | 5 | 6),
        )?;
        cursor.digit(
            C::CouponMissingSaveValueAppliesToItem,
            C::CouponInvalidSaveValueAppliesToItem,
            |v| v <= 2,
        )?;
        cursor.digit(
            C::CouponMissingStoreCouponFlag,
            C::CouponMissingStoreCouponFlag,
            |_| true,
        )?;
        cursor.digit(
            C::CouponMissingDontMultiplyFlag,
            C::CouponInvalidDontMultiplyFlag,
            |v| v <= 1,
        )?;
    }

    cursor.finish()
}

pub(crate) fn couponposoffer(data: &[u8]) -> LintResult {
    use LintCode as C;
    all_digits(data)?;
    let mut cursor = Cursor::new(data);

    cursor.digit(
        C::CouponMissingFormatCode,
        C::CouponInvalidFormatCode,
        |v| v <= 1,
    )?;
    let vli = cursor.digit(
        C::CouponMissingFunderVli,
        C::CouponInvalidFunderLength,
        |v| v <= 6,
    )?;
    cursor.take(usize::from(vli) + 6, C::CouponTruncatedFunder)?;
    cursor.take(6, C::CouponTruncatedOfferCode)?;
    let vli = cursor.digit(
        C::CouponMissingSerialNumberVli,
        C::CouponMissingSerialNumberVli,
        |_| true,
    )?;
    cursor.take(usize::from(vli) + 6, C::CouponTruncatedSerialNumber)?;
    cursor.finish()
}
