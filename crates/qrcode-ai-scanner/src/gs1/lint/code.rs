//! Lint failure codes.
//!
//! The codes, their order and their English messages mirror `gs1_lint_err_t` and
//! `gs1_lint_err_str` of the GS1 Barcode Syntax Dictionary reference linters
//! (gs1syntaxdictionary.h and gs1syntaxdictionary.c, release 2026-01-27, Apache-2.0). The last
//! two, `InvalidCset64Length` and `InvalidCset64Encoding`, were added after that release, at
//! commit 022da73889ef5347928b376d383d8d77171a8f69 of the reference (see `Linter::Cset64`).
//! Unused, deprecated and data-source codes are left out; one reference misspelling
//! (`EXIPIRATION`) is corrected in the Rust name and `as_str`, kept in `reference_name`.

/// Why a linter rejected its input.
///
/// `as_str` is the stable identifier to match on or store; `message` is for people.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum LintCode {
    /// A non-digit character was found where a digit is expected.
    NonDigitCharacter,
    /// A non-CSET 82 character was found where a CSET 82 character is expected.
    InvalidCset82Character,
    /// A non-CSET 39 character was found where a CSET 39 character is expected.
    InvalidCset39Character,
    /// The numeric check digit is incorrect.
    IncorrectCheckDigit,
    /// The component is too short to perform a numeric check digit calculation.
    TooShortForCheckDigit,
    /// The alphanumeric check-character pair are incorrect.
    IncorrectCheckPair,
    /// The component is too short to perform an alphanumeric check character pair calculation.
    TooShortForCheckPair,
    /// The component is too long to perform an alphanumeric check character pair calculation.
    TooLongForCheckPairImplementation,
    /// The GS1 Company Prefix is invalid.
    InvalidGcpPrefix,
    /// The Importer Index must be a single character.
    ImporterIdxMustBeOneCharacter,
    /// The Importer Index is an invalid character.
    InvalidImportIdxCharacter,
    /// A non-zero value is required.
    IllegalZeroValue,
    /// A zero is required.
    NotZero,
    /// A zero prefix is not permitted.
    IllegalZeroPrefix,
    /// A "0" or "1" is required.
    NotZeroOrOne,
    /// The winding direction must be either "0", "1" or "9".
    InvalidWindingDirection,
    /// A valid ISO 3166 three-digit country code is required.
    NotIso3166,
    /// A valid ISO 3166 three-digit country code or "999" is required.
    NotIso3166Or999,
    /// A valid ISO 3166 two-character country code is required.
    NotIso3166Alpha2,
    /// A valid ISO 4217 three-digit currency code is required.
    NotIso4217,
    /// The IBAN is too short.
    IbanTooShort,
    /// The IBAN contains an invalid character.
    InvalidIbanCharacter,
    /// The IBAN must start with a valid ISO 3166 two-character country code.
    IllegalIbanCountryCode,
    /// The IBAN is invalid since the check characters are incorrect.
    IncorrectIbanChecksum,
    /// The date is too short.
    DateTooShort,
    /// The date is too long.
    DateTooLong,
    /// The hour with minute is too short for HHMI format.
    HourWithMinuteTooShort,
    /// The hour with minute is too long for HHMI format.
    HourWithMinuteTooLong,
    /// The date contains an illegal month of the year.
    IllegalMonth,
    /// The date contains an illegal day of the month.
    IllegalDay,
    /// The time contains an illegal hour.
    IllegalHour,
    /// The time contains an illegal minute.
    IllegalMinute,
    /// The time contains an illegal second.
    IllegalSecond,
    /// The piece with total must have an even length, having equal-length components.
    InvalidLengthForPieceOfTotal,
    /// The piece number must not have a value of zero.
    ZeroPieceNumber,
    /// The piece total must not have a value of zero.
    ZeroTotalPieces,
    /// The piece number must not exceed the piece total.
    PieceNumberExceedsTotal,
    /// The input contains an invalid percent hex-encoding "%hh" sequence.
    InvalidPercentSequence,
    /// The coupon's Format Code is missing.
    CouponMissingFormatCode,
    /// The coupon's Format Code must be "0" or "1".
    CouponInvalidFormatCode,
    /// The coupon's Funder VLI is missing.
    CouponMissingFunderVli,
    /// The coupon's Funder VLI must be "0" to "6".
    CouponInvalidFunderLength,
    /// The coupon's Funder is shorter than what is indicated by its VLI.
    CouponTruncatedFunder,
    /// The coupon's Offer Code is shorter than the required six digits.
    CouponTruncatedOfferCode,
    /// The coupon's Serial Number VLI is missing.
    CouponMissingSerialNumberVli,
    /// The coupon's Serial Number is shorter than what is indicated by its VLI.
    CouponTruncatedSerialNumber,
    /// The coupon's primary GS1 Company Prefix VLI is missing.
    CouponMissingGcpVli,
    /// The coupon's primary GS1 Company Prefix VLI must be "0" to "6".
    CouponInvalidGcpLength,
    /// The coupon's primary GS1 Company Prefix is shorter than what is indicated by its VLI.
    CouponTruncatedGcp,
    /// The coupon's Save Value VLI is missing.
    CouponMissingSaveValueVli,
    /// The coupon's Save Value VLI must be "1" to "5".
    CouponInvalidSaveValueLength,
    /// The coupon's Save Value is shorter than what is indicated by its VLI.
    CouponTruncatedSaveValue,
    /// The coupon's primary purchase Requirement VLI is missing.
    CouponMissing1stPurchaseRequirementVli,
    /// The coupon's primary purchase Requirement VLI must be "1" to "5".
    CouponInvalid1stPurchaseRequirementLength,
    /// The coupon's primary purchase Requirement is shorter than what is indicated by its VLI.
    CouponTruncated1stPurchaseRequirement,
    /// The coupon's primary purchase Requirement Code is missing.
    CouponMissing1stPurchaseRequirementCode,
    /// The coupon's primary purchase Requirement Code must be "0" to "4" or "9".
    CouponInvalid1stPurchaseRequirementCode,
    /// The coupon's primary purchase Family Code is shorter than the required three digits.
    CouponTruncated1stPurchaseFamilyCode,
    /// The coupon's Additional Purchase Rules Code is missing.
    CouponMissingAdditionalPurchaseRulesCode,
    /// The coupon's Additional Purchase Rules Code must be "0" to "3".
    CouponInvalidAdditionalPurchaseRulesCode,
    /// The coupon's second purchase Requirement VLI is missing.
    CouponMissing2ndPurchaseRequirementVli,
    /// The coupon's second purchase Requirement VLI must be "1" to "5".
    CouponInvalid2ndPurchaseRequirementLength,
    /// The coupon's second purchase Requirement is shorter than what is indicated by its VLI.
    CouponTruncated2ndPurchaseRequirement,
    /// The coupon's second purchase Requirement Code is missing.
    CouponMissing2ndPurchaseRequirementCode,
    /// The coupon's second purchase Requirement Code must be "0" to "4" or "9".
    CouponInvalid2ndPurchaseRequirementCode,
    /// The coupon's second purchase Family Code is shorter than the required three digits.
    CouponTruncated2ndPurchaseFamilyCode,
    /// The coupon's second purchase GS1 Company Prefix VLI is missing.
    CouponMissing2ndPurchaseGcpVli,
    /// The coupon's second purchase GS1 Company Prefix VLI must be "0" to "6" or "9".
    CouponInvalid2ndPurchaseGcpLength,
    /// The coupon's second purchase GS1 Company Prefix is shorter than what is indicated by its VLI.
    CouponTruncated2ndPurchaseGcp,
    /// The coupon's third purchase Requirement VLI is missing.
    CouponMissing3rdPurchaseRequirementVli,
    /// The coupon's third purchase Requirement VLI must be "1" to "5".
    CouponInvalid3rdPurchaseRequirementLength,
    /// The coupon's third purchase Requirement is shorter than what is indicated by its VLI.
    CouponTruncated3rdPurchaseRequirement,
    /// The coupon's third purchase Requirement Code is missing.
    CouponMissing3rdPurchaseRequirementCode,
    /// The coupon's third purchase Requirement Code must be "0" to "4" or "9".
    CouponInvalid3rdPurchaseRequirementCode,
    /// The coupon's third purchase Family Code is shorter than the required three digits.
    CouponTruncated3rdPurchaseFamilyCode,
    /// The coupon's third purchase GS1 Company Prefix VLI is missing.
    CouponMissing3rdPurchaseGcpVli,
    /// The coupon's third purchase GS1 Company Prefix VLI must be "0" to "6" or "9".
    CouponInvalid3rdPurchaseGcpLength,
    /// The coupon's third purchase GS1 Company Prefix is shorter than what is indicated by its VLI.
    CouponTruncated3rdPurchaseGcp,
    /// The coupon's expiration date is too short for YYMMDD format.
    CouponTooShortForExpirationDate,
    /// The coupon's expiration date is invalid.
    CouponInvalidExpirationDate,
    /// The coupon's start date is too short for YYMMDD format.
    CouponTooShortForStartDate,
    /// The coupon's start date is invalid.
    CouponInvalidStartDate,
    /// The coupon's expiration date precedes the start date.
    CouponExpirationBeforeStart,
    /// The coupon's Retailer GCP/GLN VLI is missing.
    CouponMissingRetailerGcpOrGlnVli,
    /// The coupon's Retailer GCP/GLN VLI must be "1" to "7".
    CouponInvalidRetailerGcpOrGlnLength,
    /// The coupon's Retailer GCP/GLN is shorter than what is indicated by its VLI.
    CouponTruncatedRetailerGcpOrGln,
    /// The coupon's Save Value Code is missing.
    CouponMissingSaveValueCode,
    /// The coupon's Save Value Code must be "0", "1", "2", "5" or "6".
    CouponInvalidSaveValueCode,
    /// The coupon's Save Value Applies to Item is missing.
    CouponMissingSaveValueAppliesToItem,
    /// The coupon's Save Value Applies to Item must be "0" to "2".
    CouponInvalidSaveValueAppliesToItem,
    /// The coupon's Store Coupon Flag is missing.
    CouponMissingStoreCouponFlag,
    /// The coupon's Don't Multiply Flag is missing.
    CouponMissingDontMultiplyFlag,
    /// The coupon's Don't Multiply Flag must be "0" or "1".
    CouponInvalidDontMultiplyFlag,
    /// The coupon contains excess data after the recognised optional fields.
    CouponExcessData,
    /// The latitude is outside of the range "0000000000" to "1800000000".
    InvalidLatitude,
    /// The longitude is outside of the range "0000000000" to "3600000000".
    InvalidLongitude,
    /// A valid AIDC media type is required.
    InvalidMediaType,
    /// The latitude must be 10 digits.
    LatitudeInvalidLength,
    /// The longitude must be 10 digits.
    LongitudeInvalidLength,
    /// A non-CSET 64 character was found where a CSET 64 character is expected.
    InvalidCset64Character,
    /// Incorrect number of CSET 64 pad characters.
    InvalidCset64Padding,
    /// Only hyphens are permitted.
    NotHyphen,
    /// A valid ISO/IEC 5218 biological sex code required.
    InvalidBiologicalSexCode,
    /// The data must have the format "<pos>/<end>".
    PositionInSequenceMalformed,
    /// The position number must not exceed the end number.
    PositionExceedsEnd,
    /// A non-digit character is required.
    RequiresNonDigitCharacter,
    /// The hour is too short for HH format.
    HourTooShort,
    /// The hour is too long for HH format.
    HourTooLong,
    /// The minute is too short for MI format.
    MinuteTooShort,
    /// The minute is too long for MI format.
    MinuteTooLong,
    /// The second is too short for SS format.
    SecondTooShort,
    /// The second is too long for SS format.
    SecondTooLong,
    /// A valid `PackageTypeCode` is required.
    InvalidPackageType,
    /// The component is shorter than the minimum length GS1 Company Prefix.
    TooShortForGcp,
    /// The IBAN is too long.
    IbanTooLong,
    /// The CSET 64 data has a length that no encoding produces.
    InvalidCset64Length,
    /// The final CSET 64 character has unused bits that are not zero.
    InvalidCset64Encoding,
}

impl LintCode {
    /// Every code, in the order of the reference `gs1_lint_err_t` enumeration.
    #[cfg(test)]
    pub(crate) const ALL: [LintCode; 117] = [
        LintCode::NonDigitCharacter,
        LintCode::InvalidCset82Character,
        LintCode::InvalidCset39Character,
        LintCode::IncorrectCheckDigit,
        LintCode::TooShortForCheckDigit,
        LintCode::IncorrectCheckPair,
        LintCode::TooShortForCheckPair,
        LintCode::TooLongForCheckPairImplementation,
        LintCode::InvalidGcpPrefix,
        LintCode::ImporterIdxMustBeOneCharacter,
        LintCode::InvalidImportIdxCharacter,
        LintCode::IllegalZeroValue,
        LintCode::NotZero,
        LintCode::IllegalZeroPrefix,
        LintCode::NotZeroOrOne,
        LintCode::InvalidWindingDirection,
        LintCode::NotIso3166,
        LintCode::NotIso3166Or999,
        LintCode::NotIso3166Alpha2,
        LintCode::NotIso4217,
        LintCode::IbanTooShort,
        LintCode::InvalidIbanCharacter,
        LintCode::IllegalIbanCountryCode,
        LintCode::IncorrectIbanChecksum,
        LintCode::DateTooShort,
        LintCode::DateTooLong,
        LintCode::HourWithMinuteTooShort,
        LintCode::HourWithMinuteTooLong,
        LintCode::IllegalMonth,
        LintCode::IllegalDay,
        LintCode::IllegalHour,
        LintCode::IllegalMinute,
        LintCode::IllegalSecond,
        LintCode::InvalidLengthForPieceOfTotal,
        LintCode::ZeroPieceNumber,
        LintCode::ZeroTotalPieces,
        LintCode::PieceNumberExceedsTotal,
        LintCode::InvalidPercentSequence,
        LintCode::CouponMissingFormatCode,
        LintCode::CouponInvalidFormatCode,
        LintCode::CouponMissingFunderVli,
        LintCode::CouponInvalidFunderLength,
        LintCode::CouponTruncatedFunder,
        LintCode::CouponTruncatedOfferCode,
        LintCode::CouponMissingSerialNumberVli,
        LintCode::CouponTruncatedSerialNumber,
        LintCode::CouponMissingGcpVli,
        LintCode::CouponInvalidGcpLength,
        LintCode::CouponTruncatedGcp,
        LintCode::CouponMissingSaveValueVli,
        LintCode::CouponInvalidSaveValueLength,
        LintCode::CouponTruncatedSaveValue,
        LintCode::CouponMissing1stPurchaseRequirementVli,
        LintCode::CouponInvalid1stPurchaseRequirementLength,
        LintCode::CouponTruncated1stPurchaseRequirement,
        LintCode::CouponMissing1stPurchaseRequirementCode,
        LintCode::CouponInvalid1stPurchaseRequirementCode,
        LintCode::CouponTruncated1stPurchaseFamilyCode,
        LintCode::CouponMissingAdditionalPurchaseRulesCode,
        LintCode::CouponInvalidAdditionalPurchaseRulesCode,
        LintCode::CouponMissing2ndPurchaseRequirementVli,
        LintCode::CouponInvalid2ndPurchaseRequirementLength,
        LintCode::CouponTruncated2ndPurchaseRequirement,
        LintCode::CouponMissing2ndPurchaseRequirementCode,
        LintCode::CouponInvalid2ndPurchaseRequirementCode,
        LintCode::CouponTruncated2ndPurchaseFamilyCode,
        LintCode::CouponMissing2ndPurchaseGcpVli,
        LintCode::CouponInvalid2ndPurchaseGcpLength,
        LintCode::CouponTruncated2ndPurchaseGcp,
        LintCode::CouponMissing3rdPurchaseRequirementVli,
        LintCode::CouponInvalid3rdPurchaseRequirementLength,
        LintCode::CouponTruncated3rdPurchaseRequirement,
        LintCode::CouponMissing3rdPurchaseRequirementCode,
        LintCode::CouponInvalid3rdPurchaseRequirementCode,
        LintCode::CouponTruncated3rdPurchaseFamilyCode,
        LintCode::CouponMissing3rdPurchaseGcpVli,
        LintCode::CouponInvalid3rdPurchaseGcpLength,
        LintCode::CouponTruncated3rdPurchaseGcp,
        LintCode::CouponTooShortForExpirationDate,
        LintCode::CouponInvalidExpirationDate,
        LintCode::CouponTooShortForStartDate,
        LintCode::CouponInvalidStartDate,
        LintCode::CouponExpirationBeforeStart,
        LintCode::CouponMissingRetailerGcpOrGlnVli,
        LintCode::CouponInvalidRetailerGcpOrGlnLength,
        LintCode::CouponTruncatedRetailerGcpOrGln,
        LintCode::CouponMissingSaveValueCode,
        LintCode::CouponInvalidSaveValueCode,
        LintCode::CouponMissingSaveValueAppliesToItem,
        LintCode::CouponInvalidSaveValueAppliesToItem,
        LintCode::CouponMissingStoreCouponFlag,
        LintCode::CouponMissingDontMultiplyFlag,
        LintCode::CouponInvalidDontMultiplyFlag,
        LintCode::CouponExcessData,
        LintCode::InvalidLatitude,
        LintCode::InvalidLongitude,
        LintCode::InvalidMediaType,
        LintCode::LatitudeInvalidLength,
        LintCode::LongitudeInvalidLength,
        LintCode::InvalidCset64Character,
        LintCode::InvalidCset64Padding,
        LintCode::NotHyphen,
        LintCode::InvalidBiologicalSexCode,
        LintCode::PositionInSequenceMalformed,
        LintCode::PositionExceedsEnd,
        LintCode::RequiresNonDigitCharacter,
        LintCode::HourTooShort,
        LintCode::HourTooLong,
        LintCode::MinuteTooShort,
        LintCode::MinuteTooLong,
        LintCode::SecondTooShort,
        LintCode::SecondTooLong,
        LintCode::InvalidPackageType,
        LintCode::TooShortForGcp,
        LintCode::IbanTooLong,
        LintCode::InvalidCset64Length,
        LintCode::InvalidCset64Encoding,
    ];

    /// Stable `snake_case` identifier: the reference constant name without its prefix, in lower case.
    #[cfg(test)]
    #[allow(clippy::too_many_lines)] // one arm per code
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            LintCode::NonDigitCharacter => "non_digit_character",
            LintCode::InvalidCset82Character => "invalid_cset82_character",
            LintCode::InvalidCset39Character => "invalid_cset39_character",
            LintCode::IncorrectCheckDigit => "incorrect_check_digit",
            LintCode::TooShortForCheckDigit => "too_short_for_check_digit",
            LintCode::IncorrectCheckPair => "incorrect_check_pair",
            LintCode::TooShortForCheckPair => "too_short_for_check_pair",
            LintCode::TooLongForCheckPairImplementation => "too_long_for_check_pair_implementation",
            LintCode::InvalidGcpPrefix => "invalid_gcp_prefix",
            LintCode::ImporterIdxMustBeOneCharacter => "importer_idx_must_be_one_character",
            LintCode::InvalidImportIdxCharacter => "invalid_import_idx_character",
            LintCode::IllegalZeroValue => "illegal_zero_value",
            LintCode::NotZero => "not_zero",
            LintCode::IllegalZeroPrefix => "illegal_zero_prefix",
            LintCode::NotZeroOrOne => "not_zero_or_one",
            LintCode::InvalidWindingDirection => "invalid_winding_direction",
            LintCode::NotIso3166 => "not_iso3166",
            LintCode::NotIso3166Or999 => "not_iso3166_or_999",
            LintCode::NotIso3166Alpha2 => "not_iso3166_alpha2",
            LintCode::NotIso4217 => "not_iso4217",
            LintCode::IbanTooShort => "iban_too_short",
            LintCode::InvalidIbanCharacter => "invalid_iban_character",
            LintCode::IllegalIbanCountryCode => "illegal_iban_country_code",
            LintCode::IncorrectIbanChecksum => "incorrect_iban_checksum",
            LintCode::DateTooShort => "date_too_short",
            LintCode::DateTooLong => "date_too_long",
            LintCode::HourWithMinuteTooShort => "hour_with_minute_too_short",
            LintCode::HourWithMinuteTooLong => "hour_with_minute_too_long",
            LintCode::IllegalMonth => "illegal_month",
            LintCode::IllegalDay => "illegal_day",
            LintCode::IllegalHour => "illegal_hour",
            LintCode::IllegalMinute => "illegal_minute",
            LintCode::IllegalSecond => "illegal_second",
            LintCode::InvalidLengthForPieceOfTotal => "invalid_length_for_piece_of_total",
            LintCode::ZeroPieceNumber => "zero_piece_number",
            LintCode::ZeroTotalPieces => "zero_total_pieces",
            LintCode::PieceNumberExceedsTotal => "piece_number_exceeds_total",
            LintCode::InvalidPercentSequence => "invalid_percent_sequence",
            LintCode::CouponMissingFormatCode => "coupon_missing_format_code",
            LintCode::CouponInvalidFormatCode => "coupon_invalid_format_code",
            LintCode::CouponMissingFunderVli => "coupon_missing_funder_vli",
            LintCode::CouponInvalidFunderLength => "coupon_invalid_funder_length",
            LintCode::CouponTruncatedFunder => "coupon_truncated_funder",
            LintCode::CouponTruncatedOfferCode => "coupon_truncated_offer_code",
            LintCode::CouponMissingSerialNumberVli => "coupon_missing_serial_number_vli",
            LintCode::CouponTruncatedSerialNumber => "coupon_truncated_serial_number",
            LintCode::CouponMissingGcpVli => "coupon_missing_gcp_vli",
            LintCode::CouponInvalidGcpLength => "coupon_invalid_gcp_length",
            LintCode::CouponTruncatedGcp => "coupon_truncated_gcp",
            LintCode::CouponMissingSaveValueVli => "coupon_missing_save_value_vli",
            LintCode::CouponInvalidSaveValueLength => "coupon_invalid_save_value_length",
            LintCode::CouponTruncatedSaveValue => "coupon_truncated_save_value",
            LintCode::CouponMissing1stPurchaseRequirementVli => {
                "coupon_missing_1st_purchase_requirement_vli"
            }
            LintCode::CouponInvalid1stPurchaseRequirementLength => {
                "coupon_invalid_1st_purchase_requirement_length"
            }
            LintCode::CouponTruncated1stPurchaseRequirement => {
                "coupon_truncated_1st_purchase_requirement"
            }
            LintCode::CouponMissing1stPurchaseRequirementCode => {
                "coupon_missing_1st_purchase_requirement_code"
            }
            LintCode::CouponInvalid1stPurchaseRequirementCode => {
                "coupon_invalid_1st_purchase_requirement_code"
            }
            LintCode::CouponTruncated1stPurchaseFamilyCode => {
                "coupon_truncated_1st_purchase_family_code"
            }
            LintCode::CouponMissingAdditionalPurchaseRulesCode => {
                "coupon_missing_additional_purchase_rules_code"
            }
            LintCode::CouponInvalidAdditionalPurchaseRulesCode => {
                "coupon_invalid_additional_purchase_rules_code"
            }
            LintCode::CouponMissing2ndPurchaseRequirementVli => {
                "coupon_missing_2nd_purchase_requirement_vli"
            }
            LintCode::CouponInvalid2ndPurchaseRequirementLength => {
                "coupon_invalid_2nd_purchase_requirement_length"
            }
            LintCode::CouponTruncated2ndPurchaseRequirement => {
                "coupon_truncated_2nd_purchase_requirement"
            }
            LintCode::CouponMissing2ndPurchaseRequirementCode => {
                "coupon_missing_2nd_purchase_requirement_code"
            }
            LintCode::CouponInvalid2ndPurchaseRequirementCode => {
                "coupon_invalid_2nd_purchase_requirement_code"
            }
            LintCode::CouponTruncated2ndPurchaseFamilyCode => {
                "coupon_truncated_2nd_purchase_family_code"
            }
            LintCode::CouponMissing2ndPurchaseGcpVli => "coupon_missing_2nd_purchase_gcp_vli",
            LintCode::CouponInvalid2ndPurchaseGcpLength => "coupon_invalid_2nd_purchase_gcp_length",
            LintCode::CouponTruncated2ndPurchaseGcp => "coupon_truncated_2nd_purchase_gcp",
            LintCode::CouponMissing3rdPurchaseRequirementVli => {
                "coupon_missing_3rd_purchase_requirement_vli"
            }
            LintCode::CouponInvalid3rdPurchaseRequirementLength => {
                "coupon_invalid_3rd_purchase_requirement_length"
            }
            LintCode::CouponTruncated3rdPurchaseRequirement => {
                "coupon_truncated_3rd_purchase_requirement"
            }
            LintCode::CouponMissing3rdPurchaseRequirementCode => {
                "coupon_missing_3rd_purchase_requirement_code"
            }
            LintCode::CouponInvalid3rdPurchaseRequirementCode => {
                "coupon_invalid_3rd_purchase_requirement_code"
            }
            LintCode::CouponTruncated3rdPurchaseFamilyCode => {
                "coupon_truncated_3rd_purchase_family_code"
            }
            LintCode::CouponMissing3rdPurchaseGcpVli => "coupon_missing_3rd_purchase_gcp_vli",
            LintCode::CouponInvalid3rdPurchaseGcpLength => "coupon_invalid_3rd_purchase_gcp_length",
            LintCode::CouponTruncated3rdPurchaseGcp => "coupon_truncated_3rd_purchase_gcp",
            LintCode::CouponTooShortForExpirationDate => "coupon_too_short_for_expiration_date",
            LintCode::CouponInvalidExpirationDate => "coupon_invalid_expiration_date",
            LintCode::CouponTooShortForStartDate => "coupon_too_short_for_start_date",
            LintCode::CouponInvalidStartDate => "coupon_invalid_start_date",
            LintCode::CouponExpirationBeforeStart => "coupon_expiration_before_start",
            LintCode::CouponMissingRetailerGcpOrGlnVli => "coupon_missing_retailer_gcp_or_gln_vli",
            LintCode::CouponInvalidRetailerGcpOrGlnLength => {
                "coupon_invalid_retailer_gcp_or_gln_length"
            }
            LintCode::CouponTruncatedRetailerGcpOrGln => "coupon_truncated_retailer_gcp_or_gln",
            LintCode::CouponMissingSaveValueCode => "coupon_missing_save_value_code",
            LintCode::CouponInvalidSaveValueCode => "coupon_invalid_save_value_code",
            LintCode::CouponMissingSaveValueAppliesToItem => {
                "coupon_missing_save_value_applies_to_item"
            }
            LintCode::CouponInvalidSaveValueAppliesToItem => {
                "coupon_invalid_save_value_applies_to_item"
            }
            LintCode::CouponMissingStoreCouponFlag => "coupon_missing_store_coupon_flag",
            LintCode::CouponMissingDontMultiplyFlag => "coupon_missing_dont_multiply_flag",
            LintCode::CouponInvalidDontMultiplyFlag => "coupon_invalid_dont_multiply_flag",
            LintCode::CouponExcessData => "coupon_excess_data",
            LintCode::InvalidLatitude => "invalid_latitude",
            LintCode::InvalidLongitude => "invalid_longitude",
            LintCode::InvalidMediaType => "invalid_media_type",
            LintCode::LatitudeInvalidLength => "latitude_invalid_length",
            LintCode::LongitudeInvalidLength => "longitude_invalid_length",
            LintCode::InvalidCset64Character => "invalid_cset64_character",
            LintCode::InvalidCset64Padding => "invalid_cset64_padding",
            LintCode::NotHyphen => "not_hyphen",
            LintCode::InvalidBiologicalSexCode => "invalid_biological_sex_code",
            LintCode::PositionInSequenceMalformed => "position_in_sequence_malformed",
            LintCode::PositionExceedsEnd => "position_exceeds_end",
            LintCode::RequiresNonDigitCharacter => "requires_non_digit_character",
            LintCode::HourTooShort => "hour_too_short",
            LintCode::HourTooLong => "hour_too_long",
            LintCode::MinuteTooShort => "minute_too_short",
            LintCode::MinuteTooLong => "minute_too_long",
            LintCode::SecondTooShort => "second_too_short",
            LintCode::SecondTooLong => "second_too_long",
            LintCode::InvalidPackageType => "invalid_package_type",
            LintCode::TooShortForGcp => "too_short_for_gcp",
            LintCode::IbanTooLong => "iban_too_long",
            LintCode::InvalidCset64Length => "invalid_cset64_length",
            LintCode::InvalidCset64Encoding => "invalid_cset64_encoding",
        }
    }

    /// Name of the matching `gs1_lint_err_t` constant of the reference C linters.
    #[cfg(test)]
    #[allow(clippy::too_many_lines)] // one arm per code
    pub(crate) const fn reference_name(self) -> &'static str {
        match self {
            LintCode::NonDigitCharacter => "GS1_LINTER_NON_DIGIT_CHARACTER",
            LintCode::InvalidCset82Character => "GS1_LINTER_INVALID_CSET82_CHARACTER",
            LintCode::InvalidCset39Character => "GS1_LINTER_INVALID_CSET39_CHARACTER",
            LintCode::IncorrectCheckDigit => "GS1_LINTER_INCORRECT_CHECK_DIGIT",
            LintCode::TooShortForCheckDigit => "GS1_LINTER_TOO_SHORT_FOR_CHECK_DIGIT",
            LintCode::IncorrectCheckPair => "GS1_LINTER_INCORRECT_CHECK_PAIR",
            LintCode::TooShortForCheckPair => "GS1_LINTER_TOO_SHORT_FOR_CHECK_PAIR",
            LintCode::TooLongForCheckPairImplementation => {
                "GS1_LINTER_TOO_LONG_FOR_CHECK_PAIR_IMPLEMENTATION"
            }
            LintCode::InvalidGcpPrefix => "GS1_LINTER_INVALID_GCP_PREFIX",
            LintCode::ImporterIdxMustBeOneCharacter => {
                "GS1_LINTER_IMPORTER_IDX_MUST_BE_ONE_CHARACTER"
            }
            LintCode::InvalidImportIdxCharacter => "GS1_LINTER_INVALID_IMPORT_IDX_CHARACTER",
            LintCode::IllegalZeroValue => "GS1_LINTER_ILLEGAL_ZERO_VALUE",
            LintCode::NotZero => "GS1_LINTER_NOT_ZERO",
            LintCode::IllegalZeroPrefix => "GS1_LINTER_ILLEGAL_ZERO_PREFIX",
            LintCode::NotZeroOrOne => "GS1_LINTER_NOT_ZERO_OR_ONE",
            LintCode::InvalidWindingDirection => "GS1_LINTER_INVALID_WINDING_DIRECTION",
            LintCode::NotIso3166 => "GS1_LINTER_NOT_ISO3166",
            LintCode::NotIso3166Or999 => "GS1_LINTER_NOT_ISO3166_OR_999",
            LintCode::NotIso3166Alpha2 => "GS1_LINTER_NOT_ISO3166_ALPHA2",
            LintCode::NotIso4217 => "GS1_LINTER_NOT_ISO4217",
            LintCode::IbanTooShort => "GS1_LINTER_IBAN_TOO_SHORT",
            LintCode::InvalidIbanCharacter => "GS1_LINTER_INVALID_IBAN_CHARACTER",
            LintCode::IllegalIbanCountryCode => "GS1_LINTER_ILLEGAL_IBAN_COUNTRY_CODE",
            LintCode::IncorrectIbanChecksum => "GS1_LINTER_INCORRECT_IBAN_CHECKSUM",
            LintCode::DateTooShort => "GS1_LINTER_DATE_TOO_SHORT",
            LintCode::DateTooLong => "GS1_LINTER_DATE_TOO_LONG",
            LintCode::HourWithMinuteTooShort => "GS1_LINTER_HOUR_WITH_MINUTE_TOO_SHORT",
            LintCode::HourWithMinuteTooLong => "GS1_LINTER_HOUR_WITH_MINUTE_TOO_LONG",
            LintCode::IllegalMonth => "GS1_LINTER_ILLEGAL_MONTH",
            LintCode::IllegalDay => "GS1_LINTER_ILLEGAL_DAY",
            LintCode::IllegalHour => "GS1_LINTER_ILLEGAL_HOUR",
            LintCode::IllegalMinute => "GS1_LINTER_ILLEGAL_MINUTE",
            LintCode::IllegalSecond => "GS1_LINTER_ILLEGAL_SECOND",
            LintCode::InvalidLengthForPieceOfTotal => {
                "GS1_LINTER_INVALID_LENGTH_FOR_PIECE_OF_TOTAL"
            }
            LintCode::ZeroPieceNumber => "GS1_LINTER_ZERO_PIECE_NUMBER",
            LintCode::ZeroTotalPieces => "GS1_LINTER_ZERO_TOTAL_PIECES",
            LintCode::PieceNumberExceedsTotal => "GS1_LINTER_PIECE_NUMBER_EXCEEDS_TOTAL",
            LintCode::InvalidPercentSequence => "GS1_LINTER_INVALID_PERCENT_SEQUENCE",
            LintCode::CouponMissingFormatCode => "GS1_LINTER_COUPON_MISSING_FORMAT_CODE",
            LintCode::CouponInvalidFormatCode => "GS1_LINTER_COUPON_INVALID_FORMAT_CODE",
            LintCode::CouponMissingFunderVli => "GS1_LINTER_COUPON_MISSING_FUNDER_VLI",
            LintCode::CouponInvalidFunderLength => "GS1_LINTER_COUPON_INVALID_FUNDER_LENGTH",
            LintCode::CouponTruncatedFunder => "GS1_LINTER_COUPON_TRUNCATED_FUNDER",
            LintCode::CouponTruncatedOfferCode => "GS1_LINTER_COUPON_TRUNCATED_OFFER_CODE",
            LintCode::CouponMissingSerialNumberVli => "GS1_LINTER_COUPON_MISSING_SERIAL_NUMBER_VLI",
            LintCode::CouponTruncatedSerialNumber => "GS1_LINTER_COUPON_TRUNCATED_SERIAL_NUMBER",
            LintCode::CouponMissingGcpVli => "GS1_LINTER_COUPON_MISSING_GCP_VLI",
            LintCode::CouponInvalidGcpLength => "GS1_LINTER_COUPON_INVALID_GCP_LENGTH",
            LintCode::CouponTruncatedGcp => "GS1_LINTER_COUPON_TRUNCATED_GCP",
            LintCode::CouponMissingSaveValueVli => "GS1_LINTER_COUPON_MISSING_SAVE_VALUE_VLI",
            LintCode::CouponInvalidSaveValueLength => "GS1_LINTER_COUPON_INVALID_SAVE_VALUE_LENGTH",
            LintCode::CouponTruncatedSaveValue => "GS1_LINTER_COUPON_TRUNCATED_SAVE_VALUE",
            LintCode::CouponMissing1stPurchaseRequirementVli => {
                "GS1_LINTER_COUPON_MISSING_1ST_PURCHASE_REQUIREMENT_VLI"
            }
            LintCode::CouponInvalid1stPurchaseRequirementLength => {
                "GS1_LINTER_COUPON_INVALID_1ST_PURCHASE_REQUIREMENT_LENGTH"
            }
            LintCode::CouponTruncated1stPurchaseRequirement => {
                "GS1_LINTER_COUPON_TRUNCATED_1ST_PURCHASE_REQUIREMENT"
            }
            LintCode::CouponMissing1stPurchaseRequirementCode => {
                "GS1_LINTER_COUPON_MISSING_1ST_PURCHASE_REQUIREMENT_CODE"
            }
            LintCode::CouponInvalid1stPurchaseRequirementCode => {
                "GS1_LINTER_COUPON_INVALID_1ST_PURCHASE_REQUIREMENT_CODE"
            }
            LintCode::CouponTruncated1stPurchaseFamilyCode => {
                "GS1_LINTER_COUPON_TRUNCATED_1ST_PURCHASE_FAMILY_CODE"
            }
            LintCode::CouponMissingAdditionalPurchaseRulesCode => {
                "GS1_LINTER_COUPON_MISSING_ADDITIONAL_PURCHASE_RULES_CODE"
            }
            LintCode::CouponInvalidAdditionalPurchaseRulesCode => {
                "GS1_LINTER_COUPON_INVALID_ADDITIONAL_PURCHASE_RULES_CODE"
            }
            LintCode::CouponMissing2ndPurchaseRequirementVli => {
                "GS1_LINTER_COUPON_MISSING_2ND_PURCHASE_REQUIREMENT_VLI"
            }
            LintCode::CouponInvalid2ndPurchaseRequirementLength => {
                "GS1_LINTER_COUPON_INVALID_2ND_PURCHASE_REQUIREMENT_LENGTH"
            }
            LintCode::CouponTruncated2ndPurchaseRequirement => {
                "GS1_LINTER_COUPON_TRUNCATED_2ND_PURCHASE_REQUIREMENT"
            }
            LintCode::CouponMissing2ndPurchaseRequirementCode => {
                "GS1_LINTER_COUPON_MISSING_2ND_PURCHASE_REQUIREMENT_CODE"
            }
            LintCode::CouponInvalid2ndPurchaseRequirementCode => {
                "GS1_LINTER_COUPON_INVALID_2ND_PURCHASE_REQUIREMENT_CODE"
            }
            LintCode::CouponTruncated2ndPurchaseFamilyCode => {
                "GS1_LINTER_COUPON_TRUNCATED_2ND_PURCHASE_FAMILY_CODE"
            }
            LintCode::CouponMissing2ndPurchaseGcpVli => {
                "GS1_LINTER_COUPON_MISSING_2ND_PURCHASE_GCP_VLI"
            }
            LintCode::CouponInvalid2ndPurchaseGcpLength => {
                "GS1_LINTER_COUPON_INVALID_2ND_PURCHASE_GCP_LENGTH"
            }
            LintCode::CouponTruncated2ndPurchaseGcp => {
                "GS1_LINTER_COUPON_TRUNCATED_2ND_PURCHASE_GCP"
            }
            LintCode::CouponMissing3rdPurchaseRequirementVli => {
                "GS1_LINTER_COUPON_MISSING_3RD_PURCHASE_REQUIREMENT_VLI"
            }
            LintCode::CouponInvalid3rdPurchaseRequirementLength => {
                "GS1_LINTER_COUPON_INVALID_3RD_PURCHASE_REQUIREMENT_LENGTH"
            }
            LintCode::CouponTruncated3rdPurchaseRequirement => {
                "GS1_LINTER_COUPON_TRUNCATED_3RD_PURCHASE_REQUIREMENT"
            }
            LintCode::CouponMissing3rdPurchaseRequirementCode => {
                "GS1_LINTER_COUPON_MISSING_3RD_PURCHASE_REQUIREMENT_CODE"
            }
            LintCode::CouponInvalid3rdPurchaseRequirementCode => {
                "GS1_LINTER_COUPON_INVALID_3RD_PURCHASE_REQUIREMENT_CODE"
            }
            LintCode::CouponTruncated3rdPurchaseFamilyCode => {
                "GS1_LINTER_COUPON_TRUNCATED_3RD_PURCHASE_FAMILY_CODE"
            }
            LintCode::CouponMissing3rdPurchaseGcpVli => {
                "GS1_LINTER_COUPON_MISSING_3RD_PURCHASE_GCP_VLI"
            }
            LintCode::CouponInvalid3rdPurchaseGcpLength => {
                "GS1_LINTER_COUPON_INVALID_3RD_PURCHASE_GCP_LENGTH"
            }
            LintCode::CouponTruncated3rdPurchaseGcp => {
                "GS1_LINTER_COUPON_TRUNCATED_3RD_PURCHASE_GCP"
            }
            LintCode::CouponTooShortForExpirationDate => {
                "GS1_LINTER_COUPON_TOO_SHORT_FOR_EXPIRATION_DATE"
            }
            LintCode::CouponInvalidExpirationDate => "GS1_LINTER_COUPON_INVALID_EXIPIRATION_DATE",
            LintCode::CouponTooShortForStartDate => "GS1_LINTER_COUPON_TOO_SHORT_FOR_START_DATE",
            LintCode::CouponInvalidStartDate => "GS1_LINTER_COUPON_INVALID_START_DATE",
            LintCode::CouponExpirationBeforeStart => "GS1_LINTER_COUPON_EXPIRATION_BEFORE_START",
            LintCode::CouponMissingRetailerGcpOrGlnVli => {
                "GS1_LINTER_COUPON_MISSING_RETAILER_GCP_OR_GLN_VLI"
            }
            LintCode::CouponInvalidRetailerGcpOrGlnLength => {
                "GS1_LINTER_COUPON_INVALID_RETAILER_GCP_OR_GLN_LENGTH"
            }
            LintCode::CouponTruncatedRetailerGcpOrGln => {
                "GS1_LINTER_COUPON_TRUNCATED_RETAILER_GCP_OR_GLN"
            }
            LintCode::CouponMissingSaveValueCode => "GS1_LINTER_COUPON_MISSING_SAVE_VALUE_CODE",
            LintCode::CouponInvalidSaveValueCode => "GS1_LINTER_COUPON_INVALID_SAVE_VALUE_CODE",
            LintCode::CouponMissingSaveValueAppliesToItem => {
                "GS1_LINTER_COUPON_MISSING_SAVE_VALUE_APPLIES_TO_ITEM"
            }
            LintCode::CouponInvalidSaveValueAppliesToItem => {
                "GS1_LINTER_COUPON_INVALID_SAVE_VALUE_APPLIES_TO_ITEM"
            }
            LintCode::CouponMissingStoreCouponFlag => "GS1_LINTER_COUPON_MISSING_STORE_COUPON_FLAG",
            LintCode::CouponMissingDontMultiplyFlag => {
                "GS1_LINTER_COUPON_MISSING_DONT_MULTIPLY_FLAG"
            }
            LintCode::CouponInvalidDontMultiplyFlag => {
                "GS1_LINTER_COUPON_INVALID_DONT_MULTIPLY_FLAG"
            }
            LintCode::CouponExcessData => "GS1_LINTER_COUPON_EXCESS_DATA",
            LintCode::InvalidLatitude => "GS1_LINTER_INVALID_LATITUDE",
            LintCode::InvalidLongitude => "GS1_LINTER_INVALID_LONGITUDE",
            LintCode::InvalidMediaType => "GS1_LINTER_INVALID_MEDIA_TYPE",
            LintCode::LatitudeInvalidLength => "GS1_LINTER_LATITUDE_INVALID_LENGTH",
            LintCode::LongitudeInvalidLength => "GS1_LINTER_LONGITUDE_INVALID_LENGTH",
            LintCode::InvalidCset64Character => "GS1_LINTER_INVALID_CSET64_CHARACTER",
            LintCode::InvalidCset64Padding => "GS1_LINTER_INVALID_CSET64_PADDING",
            LintCode::NotHyphen => "GS1_LINTER_NOT_HYPHEN",
            LintCode::InvalidBiologicalSexCode => "GS1_LINTER_INVALID_BIOLOGICAL_SEX_CODE",
            LintCode::PositionInSequenceMalformed => "GS1_LINTER_POSITION_IN_SEQUENCE_MALFORMED",
            LintCode::PositionExceedsEnd => "GS1_LINTER_POSITION_EXCEEDS_END",
            LintCode::RequiresNonDigitCharacter => "GS1_LINTER_REQUIRES_NON_DIGIT_CHARACTER",
            LintCode::HourTooShort => "GS1_LINTER_HOUR_TOO_SHORT",
            LintCode::HourTooLong => "GS1_LINTER_HOUR_TOO_LONG",
            LintCode::MinuteTooShort => "GS1_LINTER_MINUTE_TOO_SHORT",
            LintCode::MinuteTooLong => "GS1_LINTER_MINUTE_TOO_LONG",
            LintCode::SecondTooShort => "GS1_LINTER_SECOND_TOO_SHORT",
            LintCode::SecondTooLong => "GS1_LINTER_SECOND_TOO_LONG",
            LintCode::InvalidPackageType => "GS1_LINTER_INVALID_PACKAGE_TYPE",
            LintCode::TooShortForGcp => "GS1_LINTER_TOO_SHORT_FOR_GCP",
            LintCode::IbanTooLong => "GS1_LINTER_IBAN_TOO_LONG",
            LintCode::InvalidCset64Length => "GS1_LINTER_INVALID_CSET64_LENGTH",
            LintCode::InvalidCset64Encoding => "GS1_LINTER_INVALID_CSET64_ENCODING",
        }
    }

    /// English description of the failure.
    #[allow(clippy::too_many_lines)] // one arm per code
    pub(crate) const fn message(self) -> &'static str {
        match self {
            LintCode::NonDigitCharacter => {
                "A non-digit character was found where a digit is expected."
            }
            LintCode::InvalidCset82Character => {
                "A non-CSET 82 character was found where a CSET 82 character is expected."
            }
            LintCode::InvalidCset39Character => {
                "A non-CSET 39 character was found where a CSET 39 character is expected."
            }
            LintCode::IncorrectCheckDigit => "The numeric check digit is incorrect.",
            LintCode::TooShortForCheckDigit => {
                "The component is too short to perform a numeric check digit calculation."
            }
            LintCode::IncorrectCheckPair => "The alphanumeric check-character pair are incorrect.",
            LintCode::TooShortForCheckPair => {
                "The component is too short to perform an alphanumeric check character pair calculation."
            }
            LintCode::TooLongForCheckPairImplementation => {
                "The component is too long to perform an alphanumeric check character pair calculation."
            }
            LintCode::InvalidGcpPrefix => "The GS1 Company Prefix is invalid.",
            LintCode::ImporterIdxMustBeOneCharacter => {
                "The Importer Index must be a single character."
            }
            LintCode::InvalidImportIdxCharacter => "The Importer Index is an invalid character.",
            LintCode::IllegalZeroValue => "A non-zero value is required.",
            LintCode::NotZero => "A zero is required.",
            LintCode::IllegalZeroPrefix => "A zero prefix is not permitted.",
            LintCode::NotZeroOrOne => "A \"0\" or \"1\" is required.",
            LintCode::InvalidWindingDirection => {
                "The winding direction must be either \"0\", \"1\" or \"9\"."
            }
            LintCode::NotIso3166 => "A valid ISO 3166 three-digit country code is required.",
            LintCode::NotIso3166Or999 => {
                "A valid ISO 3166 three-digit country code or \"999\" is required."
            }
            LintCode::NotIso3166Alpha2 => {
                "A valid ISO 3166 two-character country code is required."
            }
            LintCode::NotIso4217 => "A valid ISO 4217 three-digit currency code is required.",
            LintCode::IbanTooShort => "The IBAN is too short.",
            LintCode::InvalidIbanCharacter => "The IBAN contains an invalid character.",
            LintCode::IllegalIbanCountryCode => {
                "The IBAN must start with a valid ISO 3166 two-character country code."
            }
            LintCode::IncorrectIbanChecksum => {
                "The IBAN is invalid since the check characters are incorrect."
            }
            LintCode::DateTooShort => "The date is too short.",
            LintCode::DateTooLong => "The date is too long.",
            LintCode::HourWithMinuteTooShort => {
                "The hour with minute is too short for HHMI format."
            }
            LintCode::HourWithMinuteTooLong => "The hour with minute is too long for HHMI format.",
            LintCode::IllegalMonth => "The date contains an illegal month of the year.",
            LintCode::IllegalDay => "The date contains an illegal day of the month.",
            LintCode::IllegalHour => "The time contains an illegal hour.",
            LintCode::IllegalMinute => "The time contains an illegal minute.",
            LintCode::IllegalSecond => "The time contains an illegal second.",
            LintCode::InvalidLengthForPieceOfTotal => {
                "The piece with total must have an even length, having equal-length components."
            }
            LintCode::ZeroPieceNumber => "The piece number must not have a value of zero.",
            LintCode::ZeroTotalPieces => "The piece total must not have a value of zero.",
            LintCode::PieceNumberExceedsTotal => {
                "The piece number must not exceed the piece total."
            }
            LintCode::InvalidPercentSequence => {
                "The input contains an invalid percent hex-encoding \"%hh\" sequence."
            }
            LintCode::CouponMissingFormatCode => "The coupon's Format Code is missing.",
            LintCode::CouponInvalidFormatCode => "The coupon's Format Code must be \"0\" or \"1\".",
            LintCode::CouponMissingFunderVli => "The coupon's Funder VLI is missing.",
            LintCode::CouponInvalidFunderLength => {
                "The coupon's Funder VLI must be \"0\" to \"6\"."
            }
            LintCode::CouponTruncatedFunder => {
                "The coupon's Funder is shorter than what is indicated by its VLI."
            }
            LintCode::CouponTruncatedOfferCode => {
                "The coupon's Offer Code is shorter than the required six digits."
            }
            LintCode::CouponMissingSerialNumberVli => "The coupon's Serial Number VLI is missing.",
            LintCode::CouponTruncatedSerialNumber => {
                "The coupon's Serial Number is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissingGcpVli => {
                "The coupon's primary GS1 Company Prefix VLI is missing."
            }
            LintCode::CouponInvalidGcpLength => {
                "The coupon's primary GS1 Company Prefix VLI must be \"0\" to \"6\"."
            }
            LintCode::CouponTruncatedGcp => {
                "The coupon's primary GS1 Company Prefix is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissingSaveValueVli => "The coupon's Save Value VLI is missing.",
            LintCode::CouponInvalidSaveValueLength => {
                "The coupon's Save Value VLI must be \"1\" to \"5\"."
            }
            LintCode::CouponTruncatedSaveValue => {
                "The coupon's Save Value is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissing1stPurchaseRequirementVli => {
                "The coupon's primary purchase Requirement VLI is missing."
            }
            LintCode::CouponInvalid1stPurchaseRequirementLength => {
                "The coupon's primary purchase Requirement VLI must be \"1\" to \"5\"."
            }
            LintCode::CouponTruncated1stPurchaseRequirement => {
                "The coupon's primary purchase Requirement is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissing1stPurchaseRequirementCode => {
                "The coupon's primary purchase Requirement Code is missing."
            }
            LintCode::CouponInvalid1stPurchaseRequirementCode => {
                "The coupon's primary purchase Requirement Code must be \"0\" to \"4\" or \"9\"."
            }
            LintCode::CouponTruncated1stPurchaseFamilyCode => {
                "The coupon's primary purchase Family Code is shorter than the required three digits."
            }
            LintCode::CouponMissingAdditionalPurchaseRulesCode => {
                "The coupon's Additional Purchase Rules Code is missing."
            }
            LintCode::CouponInvalidAdditionalPurchaseRulesCode => {
                "The coupon's Additional Purchase Rules Code must be \"0\" to \"3\"."
            }
            LintCode::CouponMissing2ndPurchaseRequirementVli => {
                "The coupon's second purchase Requirement VLI is missing."
            }
            LintCode::CouponInvalid2ndPurchaseRequirementLength => {
                "The coupon's second purchase Requirement VLI must be \"1\" to \"5\"."
            }
            LintCode::CouponTruncated2ndPurchaseRequirement => {
                "The coupon's second purchase Requirement is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissing2ndPurchaseRequirementCode => {
                "The coupon's second purchase Requirement Code is missing."
            }
            LintCode::CouponInvalid2ndPurchaseRequirementCode => {
                "The coupon's second purchase Requirement Code must be \"0\" to \"4\" or \"9\"."
            }
            LintCode::CouponTruncated2ndPurchaseFamilyCode => {
                "The coupon's second purchase Family Code is shorter than the required three digits."
            }
            LintCode::CouponMissing2ndPurchaseGcpVli => {
                "The coupon's second purchase GS1 Company Prefix VLI is missing."
            }
            LintCode::CouponInvalid2ndPurchaseGcpLength => {
                "The coupon's second purchase GS1 Company Prefix VLI must be \"0\" to \"6\" or \"9\"."
            }
            LintCode::CouponTruncated2ndPurchaseGcp => {
                "The coupon's second purchase GS1 Company Prefix is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissing3rdPurchaseRequirementVli => {
                "The coupon's third purchase Requirement VLI is missing."
            }
            LintCode::CouponInvalid3rdPurchaseRequirementLength => {
                "The coupon's third purchase Requirement VLI must be \"1\" to \"5\"."
            }
            LintCode::CouponTruncated3rdPurchaseRequirement => {
                "The coupon's third purchase Requirement is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissing3rdPurchaseRequirementCode => {
                "The coupon's third purchase Requirement Code is missing."
            }
            LintCode::CouponInvalid3rdPurchaseRequirementCode => {
                "The coupon's third purchase Requirement Code must be \"0\" to \"4\" or \"9\"."
            }
            LintCode::CouponTruncated3rdPurchaseFamilyCode => {
                "The coupon's third purchase Family Code is shorter than the required three digits."
            }
            LintCode::CouponMissing3rdPurchaseGcpVli => {
                "The coupon's third purchase GS1 Company Prefix VLI is missing."
            }
            LintCode::CouponInvalid3rdPurchaseGcpLength => {
                "The coupon's third purchase GS1 Company Prefix VLI must be \"0\" to \"6\" or \"9\"."
            }
            LintCode::CouponTruncated3rdPurchaseGcp => {
                "The coupon's third purchase GS1 Company Prefix is shorter than what is indicated by its VLI."
            }
            LintCode::CouponTooShortForExpirationDate => {
                "The coupon's expiration date is too short for YYMMDD format."
            }
            LintCode::CouponInvalidExpirationDate => "The coupon's expiration date is invalid.",
            LintCode::CouponTooShortForStartDate => {
                "The coupon's start date is too short for YYMMDD format."
            }
            LintCode::CouponInvalidStartDate => "The coupon's start date is invalid.",
            LintCode::CouponExpirationBeforeStart => {
                "The coupon's expiration date precedes the start date."
            }
            LintCode::CouponMissingRetailerGcpOrGlnVli => {
                "The coupon's Retailer GCP/GLN VLI is missing."
            }
            LintCode::CouponInvalidRetailerGcpOrGlnLength => {
                "The coupon's Retailer GCP/GLN VLI must be \"1\" to \"7\"."
            }
            LintCode::CouponTruncatedRetailerGcpOrGln => {
                "The coupon's Retailer GCP/GLN is shorter than what is indicated by its VLI."
            }
            LintCode::CouponMissingSaveValueCode => "The coupon's Save Value Code is missing.",
            LintCode::CouponInvalidSaveValueCode => {
                "The coupon's Save Value Code must be \"0\", \"1\", \"2\", \"5\" or \"6\"."
            }
            LintCode::CouponMissingSaveValueAppliesToItem => {
                "The coupon's Save Value Applies to Item is missing."
            }
            LintCode::CouponInvalidSaveValueAppliesToItem => {
                "The coupon's Save Value Applies to Item must be \"0\" to \"2\"."
            }
            LintCode::CouponMissingStoreCouponFlag => "The coupon's Store Coupon Flag is missing.",
            LintCode::CouponMissingDontMultiplyFlag => {
                "The coupon's Don't Multiply Flag is missing."
            }
            LintCode::CouponInvalidDontMultiplyFlag => {
                "The coupon's Don't Multiply Flag must be \"0\" or \"1\"."
            }
            LintCode::CouponExcessData => {
                "The coupon contains excess data after the recognised optional fields."
            }
            LintCode::InvalidLatitude => {
                "The latitude is outside of the range \"0000000000\" to \"1800000000\"."
            }
            LintCode::InvalidLongitude => {
                "The longitude is outside of the range \"0000000000\" to \"3600000000\"."
            }
            LintCode::InvalidMediaType => "A valid AIDC media type is required.",
            LintCode::LatitudeInvalidLength => "The latitude must be 10 digits.",
            LintCode::LongitudeInvalidLength => "The longitude must be 10 digits.",
            LintCode::InvalidCset64Character => {
                "A non-CSET 64 character was found where a CSET 64 character is expected."
            }
            LintCode::InvalidCset64Padding => "Incorrect number of CSET 64 pad characters.",
            LintCode::NotHyphen => "Only hyphens are permitted.",
            LintCode::InvalidBiologicalSexCode => {
                "A valid ISO/IEC 5218 biological sex code required."
            }
            LintCode::PositionInSequenceMalformed => {
                "The data must have the format \"<pos>/<end>\"."
            }
            LintCode::PositionExceedsEnd => "The position number must not exceed the end number.",
            LintCode::RequiresNonDigitCharacter => "A non-digit character is required.",
            LintCode::HourTooShort => "The hour is too short for HH format.",
            LintCode::HourTooLong => "The hour is too long for HH format.",
            LintCode::MinuteTooShort => "The minute is too short for MI format.",
            LintCode::MinuteTooLong => "The minute is too long for MI format.",
            LintCode::SecondTooShort => "The second is too short for SS format.",
            LintCode::SecondTooLong => "The second is too long for SS format.",
            LintCode::InvalidPackageType => "A valid PackageTypeCode is required.",
            LintCode::TooShortForGcp => {
                "The component is shorter than the minimum length GS1 Company Prefix."
            }
            LintCode::IbanTooLong => "The IBAN is too long.",
            LintCode::InvalidCset64Length => {
                "The CSET 64 data has a length that no encoding produces."
            }
            LintCode::InvalidCset64Encoding => {
                "The final CSET 64 character has unused bits that are not zero."
            }
        }
    }
}
