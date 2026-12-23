//! Typed payload classification — the structured layer the scan tool page
//! and Nika workflows consume.
//!
//! Policy: values are split structurally but NOT percent-decoded — decoding
//! presentation is the consumer's choice — except the GS1 element values of a
//! Digital Link URI, which its grammar percent-encodes and which are checked
//! as GS1 data. Anything unparseable falls back to [`Payload::Text`];
//! classification never fails and never panics.

use crate::report::Symbology;

/// Classified payload of a decoded QR content string.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "snake_case"))]
#[non_exhaustive]
pub enum Payload {
    /// Web link (`http://` / `https://`).
    Url {
        /// The full original URL string.
        url: String,
    },
    /// Wi-Fi network join card (`WIFI:`).
    Wifi {
        /// Network SSID (unescaped).
        ssid: String,
        /// Security type as declared (`WPA`, `WEP`, `nopass`, …).
        security: String,
        /// Password when present (unescaped).
        password: Option<String>,
        /// Hidden-network flag.
        hidden: bool,
    },
    /// Email (`mailto:` or `MATMSG:`).
    Email {
        /// Recipient address.
        to: String,
        /// Subject as written (not percent-decoded).
        subject: Option<String>,
        /// Body as written (not percent-decoded).
        body: Option<String>,
    },
    /// SMS (`sms:` or `SMSTO:`).
    Sms {
        /// Phone number.
        number: String,
        /// Prefilled body when present.
        body: Option<String>,
    },
    /// Phone call (`tel:`).
    Tel {
        /// Phone number.
        number: String,
    },
    /// Geographic coordinates (`geo:lat,lon`).
    Geo {
        /// Latitude in degrees, validated to [-90, 90].
        lat: f64,
        /// Longitude in degrees, validated to [-180, 180].
        lon: f64,
    },
    /// GS1 element string: an FNC1-in-first-position symbol (QR `]Q3`/`]Q4`,
    /// Data Matrix, GS1-128, or a symbology that is no GS1 carrier) or a GS1
    /// linear carrier (EAN/UPC, `DataBar`, `DataBar` Limited, `DataBar`
    /// Expanded, ITF-14).
    /// `conformant` = no issue: every element parsed and validated against
    /// the GS1 Barcode Syntax Dictionary and the association rules that hold
    /// within one symbol; each issue names its violated criterion. The
    /// requirements of the trade item that the symbol does not meet are
    /// `requisites`, which leave `conformant` alone.
    Gs1 {
        /// Parsed `(AI, value)` element strings, in symbol order (AIs the
        /// dictionary does not define are left out, with an issue).
        elements: Vec<crate::gs1::Gs1Element>,
        /// AI 01 value when present (GTIN-14, as written — check it via
        /// `conformant`/`issues` before trusting). For an EAN/UPC symbol,
        /// its digits zero-filled to 14, also when they are a Restricted
        /// Circulation Number (`restricted_circulation`).
        gtin: Option<String>,
        /// An EAN-13, EAN-8, UPC-A or UPC-E symbol whose digits are a
        /// Restricted Circulation Number, not a GTIN (GS1 General
        /// Specifications 1.2.2.2.1, Tables 1-4 and 1-5): the scope it is
        /// valid in. These four symbols are the only ones that may carry
        /// one, so it is no issue there; under an AI (any other GS1
        /// carrier, a Digital Link URI) it is. A UPC-E also carries numbers
        /// for one company's own use that are a GTIN in a UPC-A (2.1.11.3,
        /// 7.10). Key absent otherwise.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        restricted_circulation: Option<RestrictedCirculation>,
        /// No issue: validator-clean per the GS1 Barcode Syntax Dictionary.
        conformant: bool,
        /// Human-readable violations, each citing its criterion.
        issues: Vec<String>,
        /// Requirements of the trade item that this symbol does not meet
        /// (GS1 General Specifications 4.13.2: an AI's required companions,
        /// the measure of a GTIN with indicator digit 9): another symbol on
        /// the same item may carry them, so they do not affect `conformant`.
        /// Each cites its criterion. Key absent when empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Vec::is_empty")
        )]
        requisites: Vec<String>,
        /// The GS1 Digital Link URI of this element string on the canonical
        /// resolver, `https://id.gs1.org` (GS1 Digital Link URI Syntax 1.7.0
        /// §4.12): the first primary key and the longest sequence of its
        /// qualifiers the element string holds in the path, every other AI
        /// in the query string, in the lexical order of the AIs. Key absent
        /// when the element string has an issue, no primary key, an AI that
        /// a Digital Link does not carry as a data attribute, a key
        /// without the qualifier its path requires (a payment slip, 415,
        /// without its reference, 8020), or a key of four digits and nothing
        /// after them (§6.1.1), and for a Restricted Circulation
        /// Number, which no AI, so no Digital Link, may carry.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        digital_link: Option<String>,
    },
    /// GS1 Digital Link URI (GS1 Digital Link URI Syntax 1.7.0) on any host
    /// and under any path prefix: the rightmost primary key with a valid
    /// value roots its path. Still an openable URL: `url` is the full
    /// original string.
    Gs1DigitalLink {
        /// The full original URL.
        url: String,
        /// Path + query `(AI, value)` pairs, primary key first, values
        /// percent-decoded.
        elements: Vec<crate::gs1::Gs1Element>,
        /// AI 01 path value when the primary key is a GTIN; `None` for a
        /// compressed URI, whose keys carry no check.
        gtin: Option<String>,
        /// No issue: valid per DL URI Syntax 1.7.0 and the GS1 Barcode
        /// Syntax Dictionary.
        conformant: bool,
        /// Human-readable violations, each citing its criterion.
        issues: Vec<String>,
        /// Requirements of the trade item that the URI's AIs do not meet,
        /// as for [`Payload::Gs1`]; they do not affect `conformant`. Key
        /// absent when empty, as for a compressed URI.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Vec::is_empty")
        )]
        requisites: Vec<String>,
        /// The element string the URI states, as a reader transmits it: the
        /// URI's AIs in its order, a GS (0x1D) after a variable-length value
        /// that another follows. Key absent when the URI's GS1 data has an
        /// issue (an issue of the URI's form alone leaves it), and for a
        /// compressed URI, whose keys carry no check.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        element_string: Option<String>,
        /// The canonical form of the URI (DL URI Syntax 1.7.0 §4.12):
        /// `https://id.gs1.org`, the path as the URI orders it, the data
        /// attributes in the lexical order of their AIs, no other
        /// parameter. Absent when `element_string` is.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Option::is_none")
        )]
        canonical: Option<String>,
        /// The query string parameters that are no AI (a key that is not
        /// all digits), as written; every parameter of a compressed URI.
        /// Key absent when empty.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "Vec::is_empty")
        )]
        ignored: Vec<String>,
        /// A compressed URI: its final path segment is an EPC binary string
        /// (SGTIN-96) that the scanner decompressed offline to `elements`,
        /// an issue of the URI's form, so the URI is not conformant. The
        /// compressed form carries no check digit, so the decoded keys are
        /// unverified and nothing is derived from them: `gtin` is `None`,
        /// and `requisites`, `element_string` and `canonical` are absent.
        /// Key absent when false.
        #[cfg_attr(
            feature = "serde",
            serde(default, skip_serializing_if = "std::ops::Not::not")
        )]
        compressed: bool,
    },
    /// Contact card (`MECARD:` — the flat `DoCoMo` format).
    MeCard {
        /// `N:` name as written.
        name: Option<String>,
        /// First `TEL:` value.
        tel: Option<String>,
        /// First `EMAIL:` value.
        email: Option<String>,
        /// First `URL:` value.
        url: Option<String>,
    },
    /// Cryptocurrency payment URI (`bitcoin:` BIP-21 · `ethereum:` ERC-681).
    Crypto {
        /// URI scheme, lowercased (`bitcoin` · `ethereum`).
        scheme: String,
        /// Payment address (ERC-681 `@chain_id` suffix stripped).
        address: String,
        /// BIP-21 `amount` query value when present (display units, kept as
        /// written — ERC-681 `value` is wei notation and is NOT mapped here).
        amount: Option<String>,
    },
    /// Contact card (`BEGIN:VCARD`) — raw, no deep parse.
    VCard {
        /// Full original vCard text.
        raw: String,
    },
    /// Calendar event (`BEGIN:VEVENT`) — raw, no deep parse.
    VEvent {
        /// Full original vEvent text.
        raw: String,
    },
    /// Free text — the fallback class.
    Text,
}

/// Where a Restricted Circulation Number is valid (GS1 General
/// Specifications 1.2.2.2.1): RCNs share the ranges of GTINs, but no GTIN
/// is issued under their GS1 Prefixes (Table 1-4) and GS1-8 Prefixes
/// (Table 1-5), and they hold only inside their scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[non_exhaustive]
pub enum RestrictedCirculation {
    /// Within one geographic region, under rules its GS1 Member
    /// Organisation sets (variable-measure items, for instance): GS1
    /// Prefixes 02 and 20 to 29.
    Region,
    /// Within one company, for its own use: GS1 Prefixes 04 and 0000000,
    /// GS1-8 Prefixes 000 to 099 and 200 to 299, and the numbers of a UPC-E
    /// that [`crate::gs1::upce_prefix_range`] tells.
    Company,
}

impl RestrictedCirculation {
    /// The scope of `gtin` (8, 12, 13 or 14 digits, as
    /// [`crate::gs1::gs1_prefix_range`] reads them) when it is a Restricted
    /// Circulation Number; `None` for any other number. A UPC-E's number for
    /// a company's own use is told by the symbol, not by these digits.
    #[must_use]
    pub fn of(gtin: &str) -> Option<Self> {
        Self::of_range(crate::gs1::gs1_prefix_range(gtin)?)
    }

    /// The scope of the numbers in `range`; `None` when they are not
    /// restricted.
    fn of_range(range: crate::gs1::Gs1PrefixRange) -> Option<Self> {
        match range {
            crate::gs1::Gs1PrefixRange::RestrictedWithinRegion => Some(Self::Region),
            crate::gs1::Gs1PrefixRange::RestrictedWithinCompany => Some(Self::Company),
            _ => None,
        }
    }
}

/// Case-insensitive ASCII prefix strip (UTF-8-boundary safe).
fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let head = s.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &s[prefix.len()..])
}

/// Split `WIFI:` fields on unescaped `;`, unescaping `\;` `\:` `\\` `\"`.
fn wifi_fields(rest: &str) -> Vec<(String, String)> {
    let mut fields = Vec::new();
    let mut segment = String::new();
    let mut chars = rest.chars();
    loop {
        match chars.next() {
            Some('\\') => {
                if let Some(escaped) = chars.next() {
                    segment.push(escaped);
                }
            }
            Some(';') | None => {
                if let Some((key, value)) = segment.split_once(':') {
                    fields.push((key.to_owned(), value.to_owned()));
                }
                if segment.is_empty() {
                    break;
                }
                segment.clear();
            }
            Some(c) => segment.push(c),
        }
    }
    fields
}

fn parse_wifi(rest: &str) -> Option<Payload> {
    let mut ssid = None;
    let mut security = None;
    let mut password = None;
    let mut hidden = false;
    for (key, value) in wifi_fields(rest) {
        match key.to_ascii_uppercase().as_str() {
            "S" => ssid = Some(value),
            "T" => security = Some(value),
            "P" => password = Some(value),
            "H" => hidden = value.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }
    Some(Payload::Wifi {
        ssid: ssid?,
        security: security.unwrap_or_else(|| "nopass".to_owned()),
        password,
        hidden,
    })
}

/// Extract a query parameter value as written (no percent-decoding).
fn query_param<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        key.eq_ignore_ascii_case(name).then_some(value)
    })
}

fn parse_mailto(rest: &str) -> Option<Payload> {
    let (to, query) = match rest.split_once('?') {
        Some((to, query)) => (to, Some(query)),
        None => (rest, None),
    };
    if to.is_empty() {
        return None;
    }
    Some(Payload::Email {
        to: to.to_owned(),
        subject: query
            .and_then(|q| query_param(q, "subject"))
            .map(str::to_owned),
        body: query
            .and_then(|q| query_param(q, "body"))
            .map(str::to_owned),
    })
}

fn parse_matmsg(rest: &str) -> Option<Payload> {
    let mut to = None;
    let mut subject = None;
    let mut body = None;
    for segment in rest.split(';') {
        if let Some((key, value)) = segment.split_once(':') {
            match key.to_ascii_uppercase().as_str() {
                "TO" => to = Some(value.to_owned()),
                "SUB" => subject = Some(value.to_owned()),
                "BODY" => body = Some(value.to_owned()),
                _ => {}
            }
        }
    }
    Some(Payload::Email {
        to: to?,
        subject,
        body,
    })
}

fn parse_sms(rest: &str) -> Option<Payload> {
    let (number, body) = match rest.split_once('?') {
        Some((number, query)) => (number, query_param(query, "body").map(str::to_owned)),
        None => (rest, None),
    };
    if number.is_empty() {
        return None;
    }
    Some(Payload::Sms {
        number: number.to_owned(),
        body,
    })
}

fn parse_geo(rest: &str) -> Option<Payload> {
    let coords = rest.split(['?', ';']).next()?;
    let mut parts = coords.split(',');
    let lat: f64 = parts.next()?.parse().ok()?;
    let lon: f64 = parts.next()?.parse().ok()?;
    (lat.is_finite()
        && lon.is_finite()
        && (-90.0..=90.0).contains(&lat)
        && (-180.0..=180.0).contains(&lon))
    .then_some(Payload::Geo { lat, lon })
}

fn parse_mecard(rest: &str) -> Option<Payload> {
    let mut name = None;
    let mut tel = None;
    let mut email = None;
    let mut url = None;
    // MECARD shares the WIFI escape family (\; \: \\) and `;` field split.
    for (key, value) in wifi_fields(rest) {
        if value.is_empty() {
            continue;
        }
        let slot = match key.to_ascii_uppercase().as_str() {
            "N" => &mut name,
            "TEL" => &mut tel,
            "EMAIL" => &mut email,
            "URL" => &mut url,
            _ => continue,
        };
        slot.get_or_insert(value);
    }
    (name.is_some() || tel.is_some() || email.is_some() || url.is_some()).then_some(
        Payload::MeCard {
            name,
            tel,
            email,
            url,
        },
    )
}

fn parse_crypto(scheme: &str, rest: &str) -> Option<Payload> {
    let (addr_part, query) = match rest.split_once('?') {
        Some((a, q)) => (a, Some(q)),
        None => (rest, None),
    };
    // ERC-681 suffixes the address with `@chain_id`; the address itself
    // never contains `@`.
    let address = addr_part.split('@').next().unwrap_or(addr_part);
    if address.is_empty() {
        return None;
    }
    let amount = query.and_then(|q| {
        q.split('&').find_map(|kv| {
            let (k, v) = kv.split_once('=')?;
            (k == "amount" && !v.is_empty()).then(|| v.to_owned())
        })
    });
    Some(Payload::Crypto {
        scheme: scheme.to_owned(),
        address: address.to_owned(),
        amount,
    })
}

/// The classic generator mistake — GS1 element-string DATA in a plain QR
/// (no FNC1 mode header). Commercial verifiers flag exactly this ("FNC1
/// missing"); silently classing it `Text` would hide the one finding the
/// producer needs. Conservative guards against false positives on ordinary
/// numeric text: the WHOLE payload must parse issue-free against the GS1
/// Barcode Syntax Dictionary, with no requisite open either (a production
/// date and a batch with no GTIN do not qualify), AND carry either a
/// check-digit-valid GTIN (AI 01) or a literal GS separator (0x1D — plain
/// text virtually never contains one; review-proven that "two parseable
/// elements" alone admits promo-code/date lookalikes like `202690SUMMER`).
/// Its one issue is the symbology's ([`fnc1_missing`]).
fn sniff_gs1_without_fnc1(text: &str, symbology: Symbology) -> Option<Payload> {
    // a leading GS is a legal transmission artifact of GS1 data dumped
    // into a plain carrier — skip it before the digit gate
    let body = text.trim_start_matches('\u{1d}');
    if !body.bytes().next().is_some_and(|b| b.is_ascii_digit()) {
        return None;
    }
    let parsed = crate::gs1::parse_element_string(body);
    if !parsed.issues.is_empty() || !parsed.requisites.is_empty() || parsed.elements.is_empty() {
        return None;
    }
    // Evidence gate on the BODY, not `text`: the leading GS was already
    // stripped as a transmission artifact, so it must not be the thing that
    // satisfies "carries a GS separator". A lone non-GTIN element preceded
    // only by that leading GS is not enough signal.
    if parsed.gtin.is_none() && !body.contains('\u{1d}') {
        return None;
    }
    Some(Payload::Gs1 {
        conformant: false,
        elements: parsed.elements,
        gtin: parsed.gtin,
        restricted_circulation: None,
        issues: vec![fnc1_missing(symbology)],
        requisites: Vec::new(),
        digital_link: None,
    })
}

/// The sentence that opens the no-FNC1 sniff's issue, the same in every symbology
/// (spec/05): valid GS1 element syntax carried by a symbol that is not an
/// FNC1-in-first-position GS1 carrier. The carrier's criterion follows in
/// parentheses, so the issue is matched by its start. Stable wording:
///
/// ```
/// use qrcode_barcode_scanner::FNC1_MISSING_HEADER;
///
/// fn fnc1_missing(issues: &[String]) -> bool {
///     issues.iter().any(|issue| issue.starts_with(FNC1_MISSING_HEADER))
/// }
/// // the issue of a QR Code, as the scanner writes it
/// let qr = format!("{FNC1_MISSING_HEADER} (ISO 18004 §7.4.9; regenerate with GS1 mode enabled)");
/// assert!(fnc1_missing(&[qr]));
/// assert!(!fnc1_missing(&["AI (17) value '269931': an illegal month".to_owned()]));
/// ```
pub const FNC1_MISSING_HEADER: &str = "FNC1-in-first-position mode header missing — valid GS1 element \
     syntax in a non-GS1 carrier";

/// The issue of GS1 element syntax that a symbol of `symbology` carries
/// without FNC1 in first position (the no-FNC1 sniff, spec/05): the same
/// sentence, then the carrier's criterion. Only a QR Code is advised to be
/// regenerated in GS1 mode (ISO 18004 §7.4.9): a QR read always observes the
/// FNC1 position, and another symbology may leave it unreported, so the
/// sniff alone advises nothing there. A symbology that is no GS1 data
/// carrier says so. Stable wording: consumers may match it.
pub(crate) fn fnc1_missing(symbology: Symbology) -> String {
    match symbology {
        Symbology::QrCode => {
            format!("{FNC1_MISSING_HEADER} (ISO 18004 §7.4.9; regenerate with GS1 mode enabled)")
        }
        Symbology::DataMatrix => format!("{FNC1_MISSING_HEADER} (GenSpecs 5.6)"),
        Symbology::Code128 => format!("{FNC1_MISSING_HEADER} (GenSpecs 5.4)"),
        _ => match excluded_from_gs1_carriers(symbology) {
            Some(rule) => format!(
                "{FNC1_MISSING_HEADER} ({rule}; {} is not a GS1 data carrier)",
                carrier_name(symbology)
            ),
            None => format!("{FNC1_MISSING_HEADER} (GenSpecs 5.1.1)"),
        },
    }
}

/// The `Gs1` payload of parsed element strings: conformant exactly when no
/// issue, and then with its Digital Link URI when it has one. An EAN/UPC
/// symbol's Restricted Circulation Number (`restricted`) has none: no AI may
/// carry it.
fn gs1_payload(parsed: crate::gs1::Gs1Data, restricted: Option<RestrictedCirculation>) -> Payload {
    let digital_link = if parsed.issues.is_empty() && restricted.is_none() {
        crate::gs1::digital_link_of(&parsed.elements)
    } else {
        None
    };
    Payload::Gs1 {
        conformant: parsed.issues.is_empty(),
        elements: parsed.elements,
        gtin: parsed.gtin,
        restricted_circulation: restricted,
        issues: parsed.issues,
        requisites: parsed.requisites,
        digital_link,
    }
}

/// Classify a retail 1D symbol's digits (EAN-13/EAN-8/UPC-A/UPC-E): the
/// symbol IS a GTIN — AI 01 semantics with the value zero-padded to 14
/// per `GenSpecs`, checked as the element string `01` + those 14 digits
/// (the mod-10 check digit, same algorithm at every GTIN length).
/// Non-digit content (decoder add-ons aside, it should never happen) falls
/// back to the text classifier of the symbology.
///
/// These four symbols may also carry a Restricted Circulation Number (GS1
/// General Specifications 1.2.2.2.1): no issue, the same elements and
/// `gtin`, its scope in `restricted_circulation`, and no Digital Link URI.
/// `DataBar` and ITF-14, which carry AI (01), come here too: an RCN in them
/// is an issue.
///
/// UPC-E is special: the decoder yields the COMPRESSED 8-digit form, but its
/// check digit and GTIN are defined by the 12-digit UPC-A expansion — so a
/// UPC-E symbol is expanded FIRST, then check-digited and padded from the
/// expansion. Every other retail symbology is already in GTIN form. Its
/// compressed form also says whether the number is one GS1 keeps for a
/// company's own use, which the expansion alone does not.
pub(crate) fn classify_retail_gtin(text: &str, symbology: Symbology) -> Payload {
    let digits = text.trim();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) || digits.len() > 14 {
        return classify_symbol_text(text, symbology, false);
    }
    let gtin_digits = if symbology == Symbology::UpcE {
        match crate::gs1::expand_upce_to_upca(digits) {
            Some(upca) => upca,
            // not a well-formed UPC-E (should never reach here from the
            // decoder) — don't fabricate a GTIN from the compressed form
            None => return classify_symbol_text(text, symbology, false),
        }
    } else {
        digits.to_owned()
    };
    let gtin14 = format!("{gtin_digits:0>14}");
    if !symbology.is_retail_gtin() {
        return gs1_payload(crate::gs1::parse_gtin(&gtin14), None);
    }
    let restricted = if symbology == Symbology::UpcE {
        crate::gs1::upce_prefix_range(digits).and_then(RestrictedCirculation::of_range)
    } else {
        RestrictedCirculation::of(&gtin14)
    };
    gs1_payload(crate::gs1::parse_ean_upc(&gtin14), restricted)
}

/// The issue of a GS1 `DataBar` whose linkage flag (ISO/IEC 24724) says a 2D
/// composite component carries the rest of its message, when the scanner
/// read the linear component alone: its element string is incomplete. The
/// issue is this sentence and nothing else, so it is matched whole. Stable
/// wording:
///
/// ```
/// use qrcode_barcode_scanner::LINKED_COMPOSITE_NOT_READ;
///
/// fn composite_cut(issues: &[String]) -> bool {
///     issues.iter().any(|issue| issue == LINKED_COMPOSITE_NOT_READ)
/// }
/// assert!(composite_cut(&[LINKED_COMPOSITE_NOT_READ.to_owned()]));
/// assert!(!composite_cut(&[]));
/// ```
pub const LINKED_COMPOSITE_NOT_READ: &str = "linked composite component not read: \
     the element string continues in the 2D component (ISO/IEC 24723; linkage flag, ISO/IEC 24724)";

/// Classify the data of a GS1 linear carrier other than EAN/UPC (spec/05):
///
/// - `DataBar` (Omnidirectional, Truncated, Stacked, Stacked
///   Omnidirectional): the symbol always carries AI (01), transmitted as
///   `]e0` `01` + its 14 digits (GS1 General Specifications 5.5.4.1), so
///   its digits are routed like a retail GTIN. `linked_composite`: the
///   linkage flag announced a 2D component the scanner did not read, so the
///   payload carries [`LINKED_COMPOSITE_NOT_READ`] and is not conformant.
/// - `DataBar` Limited: the same, a GTIN-14 whose indicator digit is 0 or 1
///   (ISO/IEC 24724), transmitted as `]e0` `01` + its 14 digits.
/// - `DataBar` Expanded whose text is in bracketed form (`(01)…(10)…`, the
///   engine's rendering): the element string it denotes, classified as
///   FNC1 data.
/// - ITF whose text is exactly 14 ASCII digits with a valid mod-10 check
///   digit: ITF-14, AI (01) (GS1 General Specifications 5.3; zxing-cpp
///   states `]I1` exactly then).
///
/// `None`: none of these; the caller's text classifier decides, as before.
pub(crate) fn classify_gs1_carrier(
    text: &str,
    symbology: Symbology,
    linked_composite: bool,
) -> Option<Payload> {
    match symbology {
        Symbology::DataBar | Symbology::DataBarLimited => {
            let mut payload = classify_retail_gtin(text, symbology);
            if linked_composite
                && let Payload::Gs1 {
                    conformant,
                    issues,
                    digital_link,
                    ..
                } = &mut payload
            {
                *conformant = false;
                issues.push(LINKED_COMPOSITE_NOT_READ.to_owned());
                *digital_link = None;
            }
            Some(payload)
        }
        Symbology::DataBarExpanded => {
            bracketed_element_string(text).map(|data| classify_fnc1(&data))
        }
        Symbology::Itf
            if text.len() == 14
                && text.bytes().all(|b| b.is_ascii_digit())
                && crate::gs1::check_digit_ok(text) =>
        {
            Some(classify_retail_gtin(text, symbology))
        }
        _ => None,
    }
}

/// The AI of a bracket marker at the head of `s` — `(` + 2 to 4 ASCII
/// digits + `)` — and what follows the marker.
fn bracket_marker(s: &str) -> Option<(&str, &str)> {
    let rest = s.strip_prefix('(')?;
    // the closing bracket is ASCII: its index is a char boundary, whatever
    // precedes it
    let close = rest.bytes().take(5).position(|b| b == b')')?;
    let ai = rest.get(..close)?;
    ((2..=4).contains(&close) && ai.bytes().all(|b| b.is_ascii_digit()))
        .then(|| rest.get(close + 1..).map(|after| (ai, after)))
        .flatten()
}

/// The element string a bracketed GS1 text denotes: `(01)09506000134352(10)
/// ABC123` → `0109506000134352` GS `10ABC123`, each AI followed by its
/// value and a GS (0x1D) after every element but the last, which
/// [`crate::gs1::parse_element_string`] accepts after any element. `None`
/// when the text does not start with a bracket marker.
///
/// A value that itself contains a marker-shaped sequence (`(` + 2 to 4
/// digits + `)`) is ambiguous in bracketed form: it is split there, and the
/// element string parser judges each part.
fn bracketed_element_string(text: &str) -> Option<String> {
    let (mut ai, mut rest) = bracket_marker(text)?;
    let mut out = String::with_capacity(text.len());
    loop {
        let next = rest.match_indices('(').find_map(|(at, _)| {
            let tail = rest.get(at..)?;
            bracket_marker(tail).map(|marker| (at, marker))
        });
        out.push_str(ai);
        let Some((at, (next_ai, after))) = next else {
            out.push_str(rest);
            return Some(out);
        };
        out.push_str(rest.get(..at)?);
        out.push('\u{1d}');
        ai = next_ai;
        rest = after;
    }
}

/// Classify the data of an FNC1-in-first-position symbol (`]Q3`/`]Q4`):
/// per ISO 18004 §7.4.9 that flag MEANS "GS1 formatted data" — the element
/// string is the only legal reading, so problems surface as issues rather
/// than falling back to another kind.
pub(crate) fn classify_fnc1(text: &str) -> Payload {
    let parsed = crate::gs1::parse_element_string(text);
    gs1_payload(parsed, None)
}

/// The name a GS1 issue gives a symbology. Stable wording: consumers may
/// match it.
fn carrier_name(symbology: Symbology) -> &'static str {
    match symbology {
        Symbology::QrCode => "QR Code",
        Symbology::MicroQrCode => "Micro QR Code",
        Symbology::RectangularMicroQrCode => "rMQR",
        Symbology::DataMatrix => "Data Matrix",
        Symbology::Aztec => "Aztec Code",
        Symbology::Pdf417 => "PDF417",
        Symbology::MaxiCode => "MaxiCode",
        Symbology::Ean13 => "EAN-13",
        Symbology::Ean8 => "EAN-8",
        Symbology::UpcA => "UPC-A",
        Symbology::UpcE => "UPC-E",
        Symbology::Code128 => "Code 128",
        Symbology::Code39 => "Code 39",
        Symbology::Code93 => "Code 93",
        Symbology::Codabar => "Codabar",
        Symbology::Itf => "ITF",
        Symbology::DataBar => "GS1 DataBar",
        Symbology::DataBarExpanded => "GS1 DataBar Expanded",
        Symbology::Telepen => "Telepen",
        Symbology::DataBarLimited => "GS1 DataBar Limited",
    }
}

/// The criterion that leaves a symbology out of the GS1 data carriers that
/// the GS1 General Specifications (5.1.1) list, or `None` for a carrier: QR
/// Code, Data Matrix, Code 128 (GS1-128) and the GS1 linear symbologies.
/// Micro QR Code is excluded by name (5.7.1).
fn excluded_from_gs1_carriers(symbology: Symbology) -> Option<&'static str> {
    match symbology {
        Symbology::QrCode
        | Symbology::DataMatrix
        | Symbology::Code128
        | Symbology::Ean13
        | Symbology::Ean8
        | Symbology::UpcA
        | Symbology::UpcE
        | Symbology::Itf
        | Symbology::DataBar
        | Symbology::DataBarLimited
        | Symbology::DataBarExpanded => None,
        Symbology::MicroQrCode => Some("GenSpecs 5.1.1, 5.7.1"),
        Symbology::RectangularMicroQrCode
        | Symbology::Aztec
        | Symbology::Pdf417
        | Symbology::MaxiCode
        | Symbology::Code39
        | Symbology::Code93
        | Symbology::Codabar
        | Symbology::Telepen => Some("GenSpecs 5.1.1"),
    }
}

/// The issue of FNC1-in-first-position data in a symbology that the GS1
/// General Specifications (5.1.1) do not list as a GS1 data carrier, or
/// `None` for a carrier: QR Code, Data Matrix, Code 128 (GS1-128) and the
/// GS1 linear symbologies. Micro QR Code is excluded by name (5.7.1).
/// Stable wording: consumers may match it.
pub(crate) fn not_a_gs1_carrier(symbology: Symbology) -> Option<String> {
    let rule = excluded_from_gs1_carriers(symbology)?;
    let name = carrier_name(symbology);
    Some(format!(
        "{name} is not a GS1 data carrier: its FNC1 data is read as GS1 element strings, \
         but GS1 applications expect a GS1 carrier such as GS1 DataMatrix or GS1 QR Code \
         ({rule})"
    ))
}

/// The issue of a GS1 Digital Link URI read from a symbology that is no GS1
/// Digital Link carrier, or `None` for a carrier: QR Code and Data Matrix,
/// the two that the GS1 General Specifications name for GS1 Digital Link URI
/// syntax (5.1.1, 5.9, 5.10). Stable wording: consumers may match it.
pub(crate) fn not_a_digital_link_carrier(symbology: Symbology) -> Option<String> {
    if matches!(symbology, Symbology::QrCode | Symbology::DataMatrix) {
        return None;
    }
    let name = carrier_name(symbology);
    Some(format!(
        "{name} is not a GS1 Digital Link carrier: a GS1 Digital Link URI is read from it, \
         but GS1 applications expect one in a QR Code or a Data Matrix \
         (GenSpecs 5.1.1, 5.9, 5.10)"
    ))
}

/// The Digital Link of a symbol that is no GS1 Digital Link carrier
/// ([`not_a_digital_link_carrier`]): not conformant, with the carrier issue
/// first. Every other field stays, `element_string` and `canonical`
/// included: the data is sound, and `canonical` is the URI to print in a QR
/// Code or a Data Matrix. Any other payload is returned as it is.
pub(crate) fn check_digital_link_carrier(mut payload: Payload, symbology: Symbology) -> Payload {
    if let Some(issue) = not_a_digital_link_carrier(symbology)
        && let Payload::Gs1DigitalLink {
            conformant, issues, ..
        } = &mut payload
    {
        *conformant = false;
        issues.insert(0, issue);
    }
    payload
}

/// Classify the data of a symbol whose FNC1 stands in first position: the
/// element string ([`classify_fnc1`]), not conformant and with one carrier
/// issue first when the symbology is no GS1 data carrier
/// ([`not_a_gs1_carrier`]).
pub(crate) fn classify_fnc1_symbol(text: &str, symbology: Symbology) -> Payload {
    let mut payload = classify_fnc1(text);
    if let Some(issue) = not_a_gs1_carrier(symbology)
        && let Payload::Gs1 {
            conformant,
            issues,
            digital_link,
            ..
        } = &mut payload
    {
        *conformant = false;
        issues.insert(0, issue);
        *digital_link = None;
    }
    payload
}

/// Classify decoded QR text into a typed payload, reading GS1 Digital Link
/// URIs in their legacy forms too when `dl_legacy`
/// ([`crate::ScanConfig::gs1_digital_link_legacy`]). Total: never fails.
pub(crate) fn classify_with(text: &str, dl_legacy: bool) -> Payload {
    classify_symbol_text(text, Symbology::QrCode, dl_legacy)
}

/// [`classify_with`] for the text of a symbol of `symbology` read without
/// FNC1 in first position: a sniffed GS1 element string carries that
/// symbology's issue ([`fnc1_missing`]). A Digital Link is read as in any
/// symbology; [`check_digital_link_carrier`] judges its carrier.
pub(crate) fn classify_symbol_text(text: &str, symbology: Symbology, dl_legacy: bool) -> Payload {
    if strip_prefix_ci(text, "http://").is_some() || strip_prefix_ci(text, "https://").is_some() {
        if let Some(parsed) = crate::gs1::parse_digital_link(text, dl_legacy) {
            return Payload::Gs1DigitalLink {
                url: text.to_owned(),
                conformant: parsed.issues.is_empty(),
                elements: parsed.elements,
                gtin: parsed.gtin,
                issues: parsed.issues,
                requisites: parsed.requisites,
                element_string: parsed.element_string,
                canonical: parsed.canonical,
                ignored: parsed.ignored,
                compressed: parsed.compressed,
            };
        }
        return Payload::Url {
            url: text.to_owned(),
        };
    }
    let parsed = if let Some(rest) = strip_prefix_ci(text, "WIFI:") {
        parse_wifi(rest)
    } else if let Some(rest) = strip_prefix_ci(text, "mailto:") {
        parse_mailto(rest)
    } else if let Some(rest) = strip_prefix_ci(text, "MATMSG:") {
        parse_matmsg(rest)
    } else if let Some(rest) = strip_prefix_ci(text, "SMSTO:") {
        let (number, body) = match rest.split_once(':') {
            Some((number, body)) => (number, Some(body.to_owned())),
            None => (rest, None),
        };
        (!number.is_empty()).then(|| Payload::Sms {
            number: number.to_owned(),
            body,
        })
    } else if let Some(rest) = strip_prefix_ci(text, "sms:") {
        parse_sms(rest)
    } else if let Some(rest) = strip_prefix_ci(text, "tel:") {
        (!rest.is_empty()).then(|| Payload::Tel {
            number: rest.to_owned(),
        })
    } else if let Some(rest) = strip_prefix_ci(text, "geo:") {
        parse_geo(rest)
    } else if let Some(rest) = strip_prefix_ci(text, "MECARD:") {
        parse_mecard(rest)
    } else if let Some(rest) = strip_prefix_ci(text, "bitcoin:") {
        parse_crypto("bitcoin", rest)
    } else if let Some(rest) = strip_prefix_ci(text, "ethereum:") {
        parse_crypto("ethereum", rest)
    } else if strip_prefix_ci(text, "BEGIN:VCARD").is_some() {
        Some(Payload::VCard {
            raw: text.to_owned(),
        })
    } else if strip_prefix_ci(text, "BEGIN:VEVENT").is_some() {
        Some(Payload::VEvent {
            raw: text.to_owned(),
        })
    } else {
        sniff_gs1_without_fnc1(text, symbology)
    };
    parsed.unwrap_or(Payload::Text)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    /// The text classifier of a QR Code, Digital Link legacy forms off.
    fn classify(text: &str) -> Payload {
        classify_with(text, false)
    }

    #[test]
    fn url_http_and_https_case_insensitive() {
        assert_eq!(
            classify("https://qrcode-ai.com/x?y=1"),
            Payload::Url {
                url: "https://qrcode-ai.com/x?y=1".into()
            }
        );
        assert_eq!(
            classify("HTTP://EXAMPLE.com"),
            Payload::Url {
                url: "HTTP://EXAMPLE.com".into()
            }
        );
    }

    #[test]
    fn wifi_with_escaped_semicolon_in_password() {
        let p = classify(r"WIFI:T:WPA;S:my ssid;P:p\;ss;H:true;;");
        assert_eq!(
            p,
            Payload::Wifi {
                ssid: "my ssid".into(),
                security: "WPA".into(),
                password: Some("p;ss".into()),
                hidden: true,
            }
        );
    }

    #[test]
    fn wifi_nopass_minimal() {
        let p = classify("WIFI:S:Cafe Guest;T:nopass;;");
        assert_eq!(
            p,
            Payload::Wifi {
                ssid: "Cafe Guest".into(),
                security: "nopass".into(),
                password: None,
                hidden: false,
            }
        );
    }

    #[test]
    fn wifi_without_ssid_falls_back_to_text() {
        assert_eq!(classify("WIFI:T:WPA;;"), Payload::Text);
    }

    #[test]
    fn mailto_with_subject_and_body() {
        let p = classify("mailto:hello@qrcode-ai.com?subject=Hi%20there&body=Yo");
        assert_eq!(
            p,
            Payload::Email {
                to: "hello@qrcode-ai.com".into(),
                subject: Some("Hi%20there".into()),
                body: Some("Yo".into()),
            }
        );
    }

    #[test]
    fn matmsg_email_form() {
        let p = classify("MATMSG:TO:a@b.com;SUB:Hello;BODY:World;;");
        assert_eq!(
            p,
            Payload::Email {
                to: "a@b.com".into(),
                subject: Some("Hello".into()),
                body: Some("World".into()),
            }
        );
    }

    #[test]
    fn sms_smsto_and_sms_with_body() {
        assert_eq!(
            classify("SMSTO:+33612345678:see you"),
            Payload::Sms {
                number: "+33612345678".into(),
                body: Some("see you".into()),
            }
        );
        assert_eq!(
            classify("sms:+33612345678?body=hello"),
            Payload::Sms {
                number: "+33612345678".into(),
                body: Some("hello".into()),
            }
        );
        assert_eq!(
            classify("sms:+33612345678"),
            Payload::Sms {
                number: "+33612345678".into(),
                body: None,
            }
        );
    }

    #[test]
    fn tel_number() {
        assert_eq!(
            classify("tel:+14155551212"),
            Payload::Tel {
                number: "+14155551212".into()
            }
        );
    }

    #[test]
    fn geo_coordinates_validated() {
        assert_eq!(
            classify("geo:48.8584,2.2945"),
            Payload::Geo {
                lat: 48.8584,
                lon: 2.2945
            }
        );
        // altitude component is ignored
        assert_eq!(
            classify("geo:48.8584,2.2945,35"),
            Payload::Geo {
                lat: 48.8584,
                lon: 2.2945
            }
        );
    }

    #[test]
    fn geo_out_of_range_or_garbage_is_text() {
        assert_eq!(classify("geo:120.0,2.0"), Payload::Text);
        assert_eq!(classify("geo:abc"), Payload::Text);
    }

    #[test]
    fn vcard_and_vevent_kept_raw() {
        let vcard = "BEGIN:VCARD\nVERSION:3.0\nFN:Ada\nEND:VCARD";
        assert_eq!(classify(vcard), Payload::VCard { raw: vcard.into() });
        let vevent = "BEGIN:VEVENT\nSUMMARY:Launch\nEND:VEVENT";
        assert_eq!(classify(vevent), Payload::VEvent { raw: vevent.into() });
    }

    #[test]
    fn plain_text_is_the_fallback() {
        assert_eq!(classify("just some words"), Payload::Text);
        assert_eq!(classify(""), Payload::Text);
    }

    #[test]
    fn mecard_parses_the_flat_fields() {
        let p = classify(
            "MECARD:N:Doe,John;TEL:+13035551212;EMAIL:john@qrcode-ai.com;URL:https://qrcode-ai.com;;",
        );
        assert_eq!(
            p,
            Payload::MeCard {
                name: Some("Doe,John".into()),
                tel: Some("+13035551212".into()),
                email: Some("john@qrcode-ai.com".into()),
                url: Some("https://qrcode-ai.com".into()),
            }
        );
    }

    #[test]
    fn mecard_with_escaped_semicolon_and_partial_fields() {
        // the MECARD escape family is the WIFI one: \; \: \\
        let p = classify(r"MECARD:N:Acme\; Inc;TEL:555;;");
        assert_eq!(
            p,
            Payload::MeCard {
                name: Some("Acme; Inc".into()),
                tel: Some("555".into()),
                email: None,
                url: None,
            }
        );
    }

    #[test]
    fn mecard_without_any_known_field_is_text() {
        assert_eq!(classify("MECARD:;;"), Payload::Text);
        assert_eq!(classify("MECARD:X:y;;"), Payload::Text);
    }

    #[test]
    fn mecard_any_single_field_alone_still_classifies() {
        // parse_mecard 272 — the presence gate is
        // `name.is_some() || tel.is_some() || email.is_some() || url.is_some()`.
        // 272:38 (`||` before email→`&&`) and 272:57 (`||` before url→`&&`).
        // Existing tests always had `name` present, short-circuiting the chain.
        // A MECARD with EXACTLY ONE non-name field present must still classify:
        //   tel-only     kills 272:38   (name || (tel && email) || url = false)
        //   email-only   kills 272:38 AND 272:57
        //   url-only     kills 272:57   (name || tel || (email && url) = false)
        match classify("MECARD:TEL:555;;") {
            Payload::MeCard { tel, .. } => assert_eq!(tel.as_deref(), Some("555")),
            other => panic!("tel-only MECARD must classify, got {other:?}"),
        }
        match classify("MECARD:EMAIL:a@b.com;;") {
            Payload::MeCard { email, .. } => assert_eq!(email.as_deref(), Some("a@b.com")),
            other => panic!("email-only MECARD must classify, got {other:?}"),
        }
        match classify("MECARD:URL:https://x.io;;") {
            Payload::MeCard { url, .. } => assert_eq!(url.as_deref(), Some("https://x.io")),
            other => panic!("url-only MECARD must classify, got {other:?}"),
        }
    }

    #[test]
    fn retail_gtin_guard_boundaries_are_exact() {
        // classify_retail_gtin 357 — the fall-back guard is
        // `is_empty() || !all_ascii_digit || len > 14`.
        // 357:26 (`||`→`&&`) and 357:73 (`||`→`&&`): a SHORT non-digit string
        // must fall back to Text; under either `&&` mutation the guard goes
        // false and the string is force-classified as a GTIN.
        assert_eq!(
            classify_retail_gtin("12x45", Symbology::Ean13),
            Payload::Text,
            "non-digit content must fall back to text"
        );
        // 357:89 (`>`→`==` and `>`→`>=`): a 14-digit valid GTIN is IN range
        // (14 is not > 14) → classified as a conformant retail GTIN. Both
        // mutants make `len == 14`/`len >= 14` true → wrongly fall back to Text.
        match classify_retail_gtin("09506000134352", Symbology::Ean13) {
            Payload::Gs1 {
                gtin, conformant, ..
            } => {
                assert_eq!(gtin.as_deref(), Some("09506000134352"));
                assert!(conformant, "14-digit GTIN-14 is a valid check-digit GTIN");
            }
            other => panic!("14-digit GTIN must classify as retail GTIN, got {other:?}"),
        }
    }

    #[test]
    fn bitcoin_bip21_with_amount_and_bare() {
        let p =
            classify("bitcoin:bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq?amount=0.01&label=Tip");
        assert_eq!(
            p,
            Payload::Crypto {
                scheme: "bitcoin".into(),
                address: "bc1qar0srrr7xfkvy5l643lydnw9re59gtzzwf5mdq".into(),
                amount: Some("0.01".into()),
            }
        );
        assert_eq!(
            classify("BITCOIN:1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa"),
            Payload::Crypto {
                scheme: "bitcoin".into(),
                address: "1A1zP1eP5QGefi2DMPTfTL5SLmv7DivfNa".into(),
                amount: None,
            }
        );
    }

    #[test]
    fn ethereum_erc681_strips_chain_id_keeps_address() {
        let p = classify("ethereum:0x32Be343B94f860124dC4fEe278FDCBD38C102D88@1?value=2.014e18");
        assert_eq!(
            p,
            Payload::Crypto {
                scheme: "ethereum".into(),
                address: "0x32Be343B94f860124dC4fEe278FDCBD38C102D88".into(),
                amount: None, // ERC-681 `value` is wei-exponent notation, NOT a display amount
            }
        );
    }

    #[test]
    fn crypto_empty_address_is_text() {
        assert_eq!(classify("bitcoin:"), Payload::Text);
        assert_eq!(classify("bitcoin:?amount=1"), Payload::Text);
    }

    #[test]
    fn mecard_and_crypto_wire_names_are_snake_case() {
        let mecard = classify("MECARD:N:Ada;;");
        let json = serde_json::to_string(&mecard).unwrap();
        assert!(json.contains(r#""kind":"me_card""#), "{json}");
        let crypto = classify("bitcoin:addr1");
        let json = serde_json::to_string(&crypto).unwrap();
        assert!(json.contains(r#""kind":"crypto""#), "{json}");
        let gs1 = classify_fnc1("0109506000134352");
        let json = serde_json::to_string(&gs1).unwrap();
        assert!(json.contains(r#""kind":"gs1""#), "{json}");
        assert!(json.contains(r#""conformant":true"#), "{json}");
        let dl = classify("https://id.gs1.org/01/09506000134352");
        let json = serde_json::to_string(&dl).unwrap();
        assert!(json.contains(r#""kind":"gs1_digital_link""#), "{json}");
        assert!(
            json.contains(r#""canonical":"https://id.gs1.org/01/09506000134352""#),
            "{json}"
        );
        // the keys that are empty or false are absent
        for absent in ["requisites", "ignored", "compressed"] {
            assert!(!json.contains(absent), "{absent}: {json}");
        }
        let compressed = classify("https://example.com/exMBZFlvQMDly-mRqD");
        let json = serde_json::to_string(&compressed).unwrap();
        for present in [
            r#""elements":[{"ai":"01","value":"09528765123457"},{"ai":"21","value":"123456789123"}]"#,
            r#""gtin":null"#,
            r#""conformant":false"#,
            r#""compressed":true"#,
        ] {
            assert!(json.contains(present), "{present}: {json}");
        }
        // decoded keys carry no check: nothing is derived from them
        for absent in ["requisites", "element_string", "canonical"] {
            assert!(!json.contains(absent), "{absent}: {json}");
        }
    }

    #[test]
    fn gs1_without_fnc1_is_sniffed_as_non_conformant() {
        // valid GTIN element, plain text carrier → the verifier finding
        let p = classify("0109506000134352");
        match p {
            Payload::Gs1 {
                conformant,
                gtin,
                issues,
                ..
            } => {
                assert!(!conformant);
                assert_eq!(gtin.as_deref(), Some("09506000134352"));
                // a QR Code: the one symbology advised to regenerate
                let issue = "FNC1-in-first-position mode header missing — valid GS1 element \
                             syntax in a non-GS1 carrier (ISO 18004 §7.4.9; regenerate with \
                             GS1 mode enabled)";
                assert_eq!(issues, [issue]);
            }
            other => panic!("expected sniffed Gs1, got {other:?}"),
        }
        // multi-element without GTIN also qualifies when it is conformant and
        // carries a GS: an order number, then an SSCC
        assert!(matches!(
            classify("400PO123\u{1d}00106141411234567897"),
            Payload::Gs1 { .. }
        ));
        // a production date and a batch are well formed but require a GTIN
        // the data does not carry (GenSpecs 4.13.2): not conformant, so not
        // sniffed
        assert_eq!(classify("11261201\u{1d}10LOT9"), Payload::Text);
    }

    #[test]
    fn gs1_sniff_rejects_reviewer_lookalikes() {
        // promo-code shape: AI 20 (any 2 digits) + AI 90 CSET82 — no GS, no GTIN
        assert_eq!(classify("202690SUMMER"), Payload::Text);
        // two coincidental YYMMDD dates back to back
        assert_eq!(classify("1126010111260102"), Payload::Text);
        // date + AI 99 digits (phone-adjacent 16-digit strings)
        assert_eq!(classify("1126120199887766"), Payload::Text);
        // the same dates WITH the GS separator: still two production dates
        // for one item and no GTIN — not conformant, so not sniffed
        assert_eq!(classify("11260101\u{1d}11260102"), Payload::Text);
        // conformant data with the GS separator is sniffed
        assert!(matches!(
            classify("400PO123\u{1d}00106141411234567897"),
            Payload::Gs1 { .. }
        ));
    }

    #[test]
    fn gs1_sniff_rejects_lookalike_numeric_text() {
        // unknown leading AI (06) → ordinary text
        assert_eq!(classify("0612345678"), Payload::Text);
        // bad check digit → parse issue → NOT sniffed (conservative)
        assert_eq!(classify("0109506000134353"), Payload::Text);
        // single non-GTIN element → not enough evidence
        assert_eq!(classify("10ABC123"), Payload::Text);
        // empty / non-digit starts skip the sniff entirely
        assert_eq!(classify(""), Payload::Text);
        assert_eq!(classify("hello 01"), Payload::Text);
    }

    #[test]
    fn an_ean_upc_restricted_circulation_number_is_named_not_an_issue() {
        // EAN-13 under GS1 Prefix 20, UPC-A under number system 4 (GS1
        // Prefix 04), EAN-8 under GS1-8 Prefix 023, UPC-E 04252614 expanded
        // to UPC-A 042100005264 (GS1 Prefix 004: a U.P.C. Company Prefix)
        let cases = [
            (
                "2012345000001",
                Symbology::Ean13,
                "02012345000001",
                Some(RestrictedCirculation::Region),
            ),
            (
                "412345678903",
                Symbology::UpcA,
                "00412345678903",
                Some(RestrictedCirculation::Company),
            ),
            (
                "02345673",
                Symbology::Ean8,
                "00000002345673",
                Some(RestrictedCirculation::Company),
            ),
            ("04252614", Symbology::UpcE, "00042100005264", None),
            ("9506000134352", Symbology::Ean13, "09506000134352", None),
        ];
        for (digits, symbology, gtin14, scope) in cases {
            let payload = classify_retail_gtin(digits, symbology);
            let Payload::Gs1 {
                elements,
                gtin,
                restricted_circulation,
                conformant,
                issues,
                digital_link,
                ..
            } = payload
            else {
                panic!("{digits}: {payload:?}");
            };
            assert!(conformant, "{digits}: {issues:?}");
            assert_eq!(issues, Vec::<String>::new(), "{digits}");
            assert_eq!(gtin.as_deref(), Some(gtin14), "{digits}");
            assert_eq!(
                elements,
                [crate::gs1::Gs1Element {
                    ai: "01".to_owned(),
                    value: gtin14.to_owned(),
                }],
                "{digits}"
            );
            assert_eq!(restricted_circulation, scope, "{digits}");
            // no AI, so no Digital Link, may carry an RCN; a GTIN has one
            let expected_link = scope
                .is_none()
                .then(|| format!("https://id.gs1.org/01/{gtin14}"));
            assert_eq!(digital_link, expected_link, "{digits}");
        }
    }

    #[test]
    fn a_upc_e_number_for_company_use_is_restricted_and_its_upc_a_is_a_gtin() {
        // GS1 General Specifications 2.1.11.3 (Figure 2-1) and 7.10 (Figure 7-16): the lowest
        // and the highest local assigned code, a retailer zero-suppression code and a velocity
        // code, for a company's own use in a UPC-E; then the first code of each kind that is a
        // GTIN, and an ordinary one. The last column is the scope of the same twelve digits in a
        // UPC-A: Tables 1-4 and 1-6 give U.P.C. Prefixes 001 to 007 to companies.
        let company = Some(RestrictedCirculation::Company);
        for (symbol, number, scope, scope_in_upc_a) in [
            ("00100052", "001000000052", company, None),
            ("00799997", "007999000097", company, None),
            ("00110004", "001000001004", company, None),
            ("00599902", "005000009992", company, None),
            ("00099907", "000000009997", company, company),
            ("00800051", "008000000051", None, None),
            ("00600002", "006000000002", None, None),
            ("00100016", "001100000006", None, None),
            ("01234565", "012345000065", None, None),
            ("04252614", "042100005264", None, None),
        ] {
            for (digits, symbology, scope) in [
                (symbol, Symbology::UpcE, scope),
                (number, Symbology::UpcA, scope_in_upc_a),
            ] {
                let payload = classify_retail_gtin(digits, symbology);
                let Payload::Gs1 {
                    gtin,
                    restricted_circulation,
                    conformant,
                    issues,
                    digital_link,
                    ..
                } = payload
                else {
                    panic!("{digits}: {payload:?}");
                };
                assert!(conformant, "{digits}: {issues:?}");
                assert_eq!(gtin, Some(format!("00{number}")), "{digits}");
                assert_eq!(restricted_circulation, scope, "{digits} in {symbology:?}");
                let expected_link = scope
                    .is_none()
                    .then(|| format!("https://id.gs1.org/01/00{number}"));
                assert_eq!(digital_link, expected_link, "{digits} in {symbology:?}");
            }
        }
    }

    #[test]
    fn a_restricted_circulation_number_under_ai_01_is_an_issue() {
        // GS1 DataBar and ITF-14 carry AI (01): the RCN is an issue there
        for symbology in [
            Symbology::DataBar,
            Symbology::DataBarLimited,
            Symbology::Itf,
        ] {
            let payload = classify_gs1_carrier("02012345000001", symbology, false)
                .expect("a GS1 linear carrier");
            let Payload::Gs1 {
                gtin,
                restricted_circulation,
                conformant,
                issues,
                digital_link,
                ..
            } = payload
            else {
                panic!("{symbology:?}: {payload:?}");
            };
            assert!(!conformant, "{symbology:?}");
            assert_eq!(
                issues,
                [
                    "AI (01) value '02012345000001' is a Restricted Circulation Number for use \
                  within a geographic region, not a GTIN: no AI may carry one (GenSpecs 1.2.2.2.1)"
                ],
                "{symbology:?}"
            );
            assert_eq!(gtin.as_deref(), Some("02012345000001"));
            assert_eq!(restricted_circulation, None, "{symbology:?}");
            assert_eq!(digital_link, None, "{symbology:?}");
        }
        // and in an FNC1 element string
        let Payload::Gs1 {
            conformant, issues, ..
        } = classify_fnc1("0100412345678903")
        else {
            panic!("an element string");
        };
        assert!(!conformant);
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].contains("for use within a company"), "{issues:?}");
    }

    #[cfg(feature = "serde")]
    #[test]
    fn the_restricted_circulation_key_is_present_only_for_an_rcn() {
        let rcn = serde_json::to_string(&classify_retail_gtin("2012345000001", Symbology::Ean13))
            .expect("serializes");
        assert_eq!(
            rcn,
            r#"{"kind":"gs1","elements":[{"ai":"01","value":"02012345000001"}],"gtin":"02012345000001","restricted_circulation":"region","conformant":true,"issues":[]}"#
        );
        let gtin = serde_json::to_string(&classify_retail_gtin("9506000134352", Symbology::Ean13))
            .expect("serializes");
        assert_eq!(
            gtin,
            r#"{"kind":"gs1","elements":[{"ai":"01","value":"09506000134352"}],"gtin":"09506000134352","conformant":true,"issues":[],"digital_link":"https://id.gs1.org/01/09506000134352"}"#
        );
        let back: Payload = serde_json::from_str(&rcn).expect("reads back");
        assert_eq!(
            back,
            classify_retail_gtin("2012345000001", Symbology::Ean13)
        );
    }

    #[test]
    fn upce_retail_gtin_expands_before_check_and_gtin14() {
        // UPC-E 04252614 → UPC-A 042100005264 → GTIN-14 00042100005264, and
        // the check digit (defined by the EXPANSION, not the compressed 8) is
        // valid → conformant. Pre-fix this ran mod-10 over "04252614" and
        // padded THAT to 14 — both wrong.
        match classify_retail_gtin("04252614", Symbology::UpcE) {
            Payload::Gs1 {
                gtin,
                conformant,
                elements,
                issues,
                requisites,
                ..
            } => {
                assert_eq!(gtin.as_deref(), Some("00042100005264"));
                assert_eq!(elements[0].value, "00042100005264");
                assert!(conformant, "{issues:?}");
                assert_eq!(requisites, Vec::<String>::new());
            }
            other => panic!("UPC-E must classify as retail GTIN, got {other:?}"),
        }
        // a UPC-E whose 8th digit is not the expansion's check digit → the
        // GTIN is still surfaced (as written) but flagged non-conformant
        match classify_retail_gtin("04252615", Symbology::UpcE) {
            Payload::Gs1 {
                gtin,
                conformant,
                issues,
                ..
            } => {
                assert_eq!(gtin.as_deref(), Some("00042100005265"));
                assert!(!conformant);
                assert_eq!(
                    issues,
                    [
                        "AI (01) value '00042100005265': the numeric check digit is incorrect \
                      (GenSpecs 7.9.1; GS1 Barcode Syntax Tests: csum)"
                    ]
                );
            }
            other => panic!("got {other:?}"),
        }
    }

    #[test]
    fn ean8_is_not_upce_expanded_even_though_both_are_8_digits() {
        // regression guard for the symbology-aware path: ONLY UPC-E expands.
        // EAN-8 96385074 IS the GTIN-8 — zero-pad to 14, mod-10 over the 8
        // digits (a valid EAN-8 check). Expanding it would corrupt the GTIN.
        match classify_retail_gtin("96385074", Symbology::Ean8) {
            Payload::Gs1 {
                gtin, conformant, ..
            } => {
                assert_eq!(gtin.as_deref(), Some("00000096385074"));
                assert!(conformant, "96385074 is a valid EAN-8");
            }
            other => panic!("EAN-8 must classify as retail GTIN, got {other:?}"),
        }
    }

    #[test]
    fn gs1_sniff_ignores_the_stripped_leading_gs_as_evidence() {
        // A leading GS is a legal transmission artifact of GS1 data dumped
        // into a plain carrier; it is stripped before the parse and must NOT
        // itself satisfy the "interior GS separator" evidence gate. A single
        // non-GTIN element whose ONLY GS is that leading one lacks evidence →
        // stays Text (the gate must look at the post-strip BODY, not the raw
        // pre-strip text).
        assert_eq!(classify("\u{1d}400PO123"), Payload::Text);
        // an INTERIOR GS separator IS real evidence — still classifies as Gs1.
        assert!(matches!(
            classify("\u{1d}400PO123\u{1d}00106141411234567897"),
            Payload::Gs1 { .. }
        ));
    }

    /// A `gs1` payload of `(ai, value)` elements, as the parser verdicts.
    fn gs1(elements: &[(&str, &str)], gtin: Option<&str>, issues: &[&str]) -> Payload {
        gs1_requiring(elements, gtin, issues, &[])
    }

    /// [`gs1`] with the requisites the symbol leaves open.
    fn gs1_requiring(
        elements: &[(&str, &str)],
        gtin: Option<&str>,
        issues: &[&str],
        requisites: &[&str],
    ) -> Payload {
        Payload::Gs1 {
            elements: elements
                .iter()
                .map(|(ai, value)| crate::gs1::Gs1Element {
                    ai: (*ai).to_owned(),
                    value: (*value).to_owned(),
                })
                .collect(),
            gtin: gtin.map(str::to_owned),
            restricted_circulation: None,
            conformant: issues.is_empty(),
            issues: issues.iter().map(|issue| (*issue).to_owned()).collect(),
            requisites: requisites
                .iter()
                .map(|requisite| (*requisite).to_owned())
                .collect(),
            digital_link: None,
        }
    }

    /// `payload` with its Digital Link URI.
    fn linked(mut payload: Payload, uri: &str) -> Payload {
        if let Payload::Gs1 { digital_link, .. } = &mut payload {
            *digital_link = Some(uri.to_owned());
        }
        payload
    }

    /// The requisite of an AI whose required companions are absent.
    const REQUIRES_00: &str = "AI (37) requires (00): none is in this symbol; another symbol on \
         the same item may carry it (GenSpecs 4.13.2, Table 4-5)";

    #[test]
    fn each_symbol_of_a_split_logistic_label_is_conformant_with_its_requisites() {
        // a GS1 logistic label: the SSCC in one GS1-128, the content, its
        // count and the lot in another (GenSpecs 4.13.2 states the
        // requirement of (37) per trade item, not per symbol)
        assert_eq!(
            classify_fnc1_symbol("00106141411234567897", Symbology::Code128),
            linked(
                gs1(&[("00", "106141411234567897")], None, &[]),
                "https://id.gs1.org/00/106141411234567897"
            )
        );
        let content = "020950600013435237024\u{1d}10LOT9";
        assert_eq!(
            classify_fnc1_symbol(content, Symbology::Code128),
            gs1_requiring(
                &[("02", "09506000134352"), ("37", "024"), ("10", "LOT9")],
                None,
                &[],
                &[REQUIRES_00]
            )
        );
        // both in one symbol: nothing left open
        assert_eq!(
            classify_fnc1(&format!("00106141411234567897{content}")),
            linked(
                gs1(
                    &[
                        ("00", "106141411234567897"),
                        ("02", "09506000134352"),
                        ("37", "024"),
                        ("10", "LOT9")
                    ],
                    None,
                    &[]
                ),
                "https://id.gs1.org/00/106141411234567897?02=09506000134352&10=LOT9&37=024"
            )
        );
        // a requisite is no issue, so a carrier issue still decides alone
        match classify_fnc1_symbol(content, Symbology::Aztec) {
            Payload::Gs1 {
                conformant,
                issues,
                requisites,
                ..
            } => {
                assert!(!conformant);
                assert_eq!(issues.len(), 1, "{issues:?}");
                assert_eq!(requisites, vec![REQUIRES_00.to_owned()]);
            }
            other => panic!("got {other:?}"),
        }
    }

    #[test]
    fn a_gtin_with_indicator_digit_9_is_conformant_with_its_measure_requisite() {
        let measure = "AI (01) with indicator digit 9 identifies a variable measure trade item \
             and requires (30), a trade measure (31nn, 32nn, 35nn, 36nn) or (8001), or (242) for \
             a made-to-order variation: none is in this symbol; another symbol on the same item \
             may carry it (GenSpecs 4.13.2, Table 4-5)";
        let gtin = "99506000134355";
        for symbology in [Symbology::Itf, Symbology::DataBar] {
            assert_eq!(
                classify_gs1_carrier(gtin, symbology, false),
                Some(linked(
                    gs1_requiring(&[("01", gtin)], Some(gtin), &[], &[measure]),
                    "https://id.gs1.org/01/99506000134355"
                )),
                "{symbology:?}"
            );
        }
        // its measure in the same symbol meets it
        assert_eq!(
            classify_fnc1(&format!("01{gtin}3103000750")),
            linked(
                gs1(&[("01", gtin), ("3103", "000750")], Some(gtin), &[]),
                "https://id.gs1.org/01/99506000134355?3103=000750"
            )
        );
    }

    #[test]
    fn an_exclusion_stays_an_issue_beside_the_requisites() {
        // (02) excludes (01) within one symbol whatever the item; its own
        // requirement of (37) is a requisite
        assert_eq!(
            classify_fnc1("01095060001343520209506000134352"),
            gs1_requiring(
                &[("01", "09506000134352"), ("02", "09506000134352")],
                Some("09506000134352"),
                &["AI (01) must not appear with AI (02) (GenSpecs 4.13.1, Table 4-4)"],
                &[
                    "AI (02) requires (37): none is in this symbol; another symbol on the same \
                   item may carry it (GenSpecs 4.13.2, Table 4-5)"
                ]
            )
        );
    }

    #[test]
    fn the_gs1_sniff_admits_no_open_requisite() {
        // with FNC1 these are conformant: their requirements are requisites
        for (text, open) in [("11261201\u{1d}10LOT9", 2), ("400PO123\u{1d}10LOT9", 1)] {
            match classify_fnc1(text) {
                Payload::Gs1 {
                    conformant,
                    requisites,
                    ..
                } => {
                    assert!(conformant, "{text:?}");
                    assert_eq!(requisites.len(), open, "{text:?}: {requisites:?}");
                }
                other => panic!("{text:?}: got {other:?}"),
            }
            // without FNC1 they stay text: the sniff wants nothing open
            assert_eq!(classify(text), Payload::Text, "{text:?}");
        }
    }

    #[test]
    fn requisites_are_absent_from_the_wire_when_empty() {
        let none = gs1(&[("01", "09506000134352")], Some("09506000134352"), &[]);
        let json = serde_json::to_string(&none).unwrap();
        assert!(!json.contains("requisites"), "{json}");
        assert_eq!(serde_json::from_str::<Payload>(&json).unwrap(), none);
        let open = gs1_requiring(&[("37", "024")], None, &[], &[REQUIRES_00]);
        let json = serde_json::to_string(&open).unwrap();
        assert!(
            json.ends_with(&format!(r#""issues":[],"requisites":["{REQUIRES_00}"]}}"#)),
            "{json}"
        );
        assert_eq!(serde_json::from_str::<Payload>(&json).unwrap(), open);
    }

    #[test]
    fn a_databar_is_its_gtin_14() {
        // GS1 General Specifications 5.5.4.1: AI (01) + the 14 digits
        let gtin = Some("09506000134352");
        assert_eq!(
            classify_gs1_carrier("09506000134352", Symbology::DataBar, false),
            Some(linked(
                gs1(&[("01", "09506000134352")], gtin, &[]),
                "https://id.gs1.org/01/09506000134352"
            ))
        );
        // linked to a composite component the scanner did not read: the
        // same GTIN, an incomplete message
        assert_eq!(
            classify_gs1_carrier("09506000134352", Symbology::DataBar, true),
            Some(gs1(
                &[("01", "09506000134352")],
                gtin,
                &[LINKED_COMPOSITE_NOT_READ]
            ))
        );
        assert_eq!(
            LINKED_COMPOSITE_NOT_READ,
            "linked composite component not read: the element string continues in the 2D \
             component (ISO/IEC 24723; linkage flag, ISO/IEC 24724)"
        );
        // the flag is a DataBar fact: no other carrier takes it
        assert_eq!(
            classify_gs1_carrier("15400141288763", Symbology::Itf, true),
            Some(linked(
                gs1(&[("01", "15400141288763")], Some("15400141288763"), &[]),
                "https://id.gs1.org/01/15400141288763"
            ))
        );
    }

    /// `DataBar` Limited (ISO/IEC 24724) carries AI (01) like `DataBar`: its
    /// GTIN-14, whose indicator digit is 0 or 1, read as `01` + the 14
    /// digits; a check digit that fails is an issue, as for `DataBar`.
    #[test]
    fn a_databar_limited_is_its_gtin_14() {
        for gtin in ["09506000134352", "15400141288763"] {
            assert_eq!(
                classify_gs1_carrier(gtin, Symbology::DataBarLimited, false),
                Some(linked(
                    gs1(&[("01", gtin)], Some(gtin), &[]),
                    &format!("https://id.gs1.org/01/{gtin}")
                )),
                "{gtin}"
            );
            assert_eq!(
                classify_gs1_carrier(gtin, Symbology::DataBarLimited, false),
                classify_gs1_carrier(gtin, Symbology::DataBar, false),
                "{gtin}: routed as DataBar"
            );
        }
        match classify_gs1_carrier("09506000134353", Symbology::DataBarLimited, false) {
            Some(Payload::Gs1 {
                conformant, issues, ..
            }) => {
                assert!(!conformant);
                assert!(
                    issues.iter().any(|i| i.contains("check digit")),
                    "{issues:?}"
                );
            }
            other => panic!("got {other:?}"),
        }
    }

    #[test]
    fn databar_expanded_brackets_denote_an_element_string() {
        let read = |text: &str| classify_gs1_carrier(text, Symbology::DataBarExpanded, false);
        assert_eq!(
            read("(01)09506000134352(10)ABC123(21)SER42"),
            Some(linked(
                gs1(
                    &[("01", "09506000134352"), ("10", "ABC123"), ("21", "SER42")],
                    Some("09506000134352"),
                    &[]
                ),
                "https://id.gs1.org/01/09506000134352/10/ABC123/21/SER42"
            ))
        );
        // a four-digit AI and a fixed-length element after it
        assert_eq!(
            read("(01)09506000134352(3103)000750(17)271231"),
            Some(linked(
                gs1(
                    &[
                        ("01", "09506000134352"),
                        ("3103", "000750"),
                        ("17", "271231")
                    ],
                    Some("09506000134352"),
                    &[]
                ),
                "https://id.gs1.org/01/09506000134352?17=271231&3103=000750"
            ))
        );
        // the element string it stands for is the FNC1 data's
        assert_eq!(
            bracketed_element_string("(10)ABC123(01)09506000134352(21)SER42").as_deref(),
            Some("10ABC123\u{1d}0109506000134352\u{1d}21SER42")
        );
        // bracketed but invalid: a gs1 verdict with its issues, never text
        assert!(matches!(
            read("(01)09506000134353"),
            Some(Payload::Gs1 {
                conformant: false,
                ..
            })
        ));
        // a value holding a marker-shaped sequence is split there (the
        // ambiguity of the bracketed form)
        assert_eq!(
            bracketed_element_string("(10)AB(99)CD").as_deref(),
            Some("10AB\u{1d}99CD")
        );
        // brackets that are no marker stay inside the value
        assert_eq!(
            bracketed_element_string("(10)A(1)B(12345)C(9A)").as_deref(),
            Some("10A(1)B(12345)C(9A)")
        );
        // not bracketed: the caller's text classifier decides
        for text in [
            "0109506000134352",
            "",
            "(1)x",
            "(12345)x",
            "(0a)x",
            "x(01)09506000134352",
            "(01",
        ] {
            assert_eq!(read(text), None, "{text:?}");
        }
    }

    #[test]
    fn an_itf_of_14_digits_is_a_gtin_only_with_its_check_digit() {
        let read = |text: &str| classify_gs1_carrier(text, Symbology::Itf, false);
        assert_eq!(
            read("15400141288763"),
            Some(linked(
                gs1(&[("01", "15400141288763")], Some("15400141288763"), &[]),
                "https://id.gs1.org/01/15400141288763"
            ))
        );
        assert_eq!(
            read("09506000134352"),
            Some(linked(
                gs1(&[("01", "09506000134352")], Some("09506000134352"), &[]),
                "https://id.gs1.org/01/09506000134352"
            ))
        );
        for text in [
            "09506000134351",
            "0950600013435",
            "109506000134352",
            "0109506000134352",
            "0950600013435a",
            "",
        ] {
            assert_eq!(read(text), None, "{text:?}");
        }
    }

    #[test]
    fn fnc1_data_in_a_symbology_that_is_no_gs1_carrier_is_not_conformant() {
        // the elements are read; one carrier issue comes first
        let data = "010950600013435210ABC123\u{1d}21SER42";
        assert_eq!(
            classify_fnc1_symbol(data, Symbology::Aztec),
            gs1(
                &[("01", "09506000134352"), ("10", "ABC123"), ("21", "SER42")],
                Some("09506000134352"),
                &[
                    "Aztec Code is not a GS1 data carrier: its FNC1 data is read as GS1 element \
                   strings, but GS1 applications expect a GS1 carrier such as GS1 DataMatrix \
                   or GS1 QR Code (GenSpecs 5.1.1)"
                ]
            )
        );
        // the parser's own issues follow it
        match classify_fnc1_symbol("0109506000134353", Symbology::MicroQrCode) {
            Payload::Gs1 {
                conformant, issues, ..
            } => {
                assert!(!conformant);
                assert_eq!(issues.len(), 2, "{issues:?}");
                assert!(
                    issues[0].starts_with("Micro QR Code is not a GS1 data carrier")
                        && issues[0].ends_with("(GenSpecs 5.1.1, 5.7.1)"),
                    "{issues:?}"
                );
                assert!(issues[1].contains("check digit"), "{issues:?}");
            }
            other => panic!("got {other:?}"),
        }
        // GS1 carriers read exactly as classify_fnc1
        for symbology in [
            Symbology::QrCode,
            Symbology::DataMatrix,
            Symbology::Code128,
            Symbology::DataBarLimited,
        ] {
            assert_eq!(not_a_gs1_carrier(symbology), None);
            assert_eq!(
                classify_fnc1_symbol(data, symbology),
                classify_fnc1(data),
                "{symbology:?}"
            );
        }
        for symbology in [
            Symbology::RectangularMicroQrCode,
            Symbology::Pdf417,
            Symbology::MaxiCode,
        ] {
            assert!(not_a_gs1_carrier(symbology).is_some(), "{symbology:?}");
        }
    }

    #[test]
    fn other_symbologies_are_no_gs1_carrier_here() {
        for symbology in [
            Symbology::Code128,
            Symbology::Code39,
            Symbology::QrCode,
            Symbology::DataMatrix,
            Symbology::Ean13,
        ] {
            assert_eq!(
                classify_gs1_carrier("(01)09506000134352", symbology, false),
                None
            );
            assert_eq!(
                classify_gs1_carrier("09506000134352", symbology, true),
                None
            );
        }
    }

    /// The carrier issue of a GS1 Digital Link URI read from Aztec Code.
    const AZTEC_DL: &str = "Aztec Code is not a GS1 Digital Link carrier: a GS1 Digital Link URI \
         is read from it, but GS1 applications expect one in a QR Code or a Data Matrix \
         (GenSpecs 5.1.1, 5.9, 5.10)";

    /// Every symbology but the two GS1 Digital Link carriers, with its name.
    const NOT_DL_CARRIERS: [(Symbology, &str); 18] = [
        (Symbology::MicroQrCode, "Micro QR Code"),
        (Symbology::RectangularMicroQrCode, "rMQR"),
        (Symbology::Aztec, "Aztec Code"),
        (Symbology::Pdf417, "PDF417"),
        (Symbology::MaxiCode, "MaxiCode"),
        (Symbology::Ean13, "EAN-13"),
        (Symbology::Ean8, "EAN-8"),
        (Symbology::UpcA, "UPC-A"),
        (Symbology::UpcE, "UPC-E"),
        (Symbology::Code128, "Code 128"),
        (Symbology::Code39, "Code 39"),
        (Symbology::Code93, "Code 93"),
        (Symbology::Codabar, "Codabar"),
        (Symbology::Itf, "ITF"),
        (Symbology::DataBar, "GS1 DataBar"),
        (Symbology::DataBarExpanded, "GS1 DataBar Expanded"),
        (Symbology::Telepen, "Telepen"),
        (Symbology::DataBarLimited, "GS1 DataBar Limited"),
    ];

    #[test]
    fn digital_link_carriers_are_qr_code_and_data_matrix_only() {
        // GS1 General Specifications 5.1.1, 5.9, 5.10
        for carrier in [Symbology::QrCode, Symbology::DataMatrix] {
            assert_eq!(
                not_a_digital_link_carrier(carrier),
                None,
                "{carrier:?} carries one"
            );
        }
        assert_eq!(
            not_a_digital_link_carrier(Symbology::Aztec).as_deref(),
            Some(AZTEC_DL)
        );
        for (symbology, name) in NOT_DL_CARRIERS {
            assert_eq!(
                not_a_digital_link_carrier(symbology),
                Some(format!(
                    "{name} is not a GS1 Digital Link carrier: a GS1 Digital Link URI is read \
                     from it, but GS1 applications expect one in a QR Code or a Data Matrix \
                     (GenSpecs 5.1.1, 5.9, 5.10)"
                )),
                "{symbology:?}"
            );
        }
        // with the two carriers, the table names every symbology
        assert_eq!(NOT_DL_CARRIERS.len() + 2, Symbology::ALL.len());
    }

    #[test]
    fn a_digital_link_outside_its_carriers_is_not_conformant_and_keeps_its_data() {
        // the URI of the spec's Digital Link golden, as a QR Code reads it
        let url = "https://id.gs1.org/01/09506000134352/10/LOT1?17=271231";
        let in_qr = serde_json::to_value(classify_with(url, false)).unwrap();
        assert_eq!(in_qr["conformant"].as_bool(), Some(true), "{in_qr}");
        assert_eq!(
            in_qr["element_string"],
            "010950600013435210LOT1\u{1d}17271231"
        );
        assert_eq!(in_qr["canonical"], url);
        // in Aztec Code: not conformant, the carrier issue first, and every
        // other field as read, the element string and the canonical URI kept
        let mut expected = in_qr.clone();
        expected["conformant"] = false.into();
        expected["issues"] = serde_json::json!([AZTEC_DL]);
        let checked = check_digital_link_carrier(classify_with(url, false), Symbology::Aztec);
        assert_eq!(serde_json::to_value(checked).unwrap(), expected);
    }

    #[test]
    fn the_carrier_check_leaves_other_kinds_and_the_two_carriers_alone() {
        let url = "https://id.gs1.org/01/09506000134352";
        let fnc1 = classify_fnc1_symbol("0109506000134352", Symbology::Aztec);
        for (symbology, payload) in [
            (Symbology::Aztec, classify("https://qrcode-ai.com/x")),
            (Symbology::Aztec, classify("0109506000134352")),
            (Symbology::Aztec, fnc1),
            (Symbology::Code128, Payload::Text),
            (Symbology::QrCode, classify(url)),
            (Symbology::DataMatrix, classify(url)),
        ] {
            assert_eq!(
                check_digital_link_carrier(payload.clone(), symbology),
                payload,
                "{symbology:?}"
            );
        }
    }

    #[test]
    fn the_fnc1_missing_issue_advises_regenerating_a_qr_code_only() {
        assert_eq!(
            FNC1_MISSING_HEADER,
            "FNC1-in-first-position mode header missing — valid GS1 element syntax in a \
             non-GS1 carrier"
        );
        for (symbology, rule) in [
            (
                Symbology::QrCode,
                "ISO 18004 §7.4.9; regenerate with GS1 mode enabled",
            ),
            (Symbology::DataMatrix, "GenSpecs 5.6"),
            (Symbology::Code128, "GenSpecs 5.4"),
            (Symbology::Itf, "GenSpecs 5.1.1"),
            (
                Symbology::Aztec,
                "GenSpecs 5.1.1; Aztec Code is not a GS1 data carrier",
            ),
            (
                Symbology::MicroQrCode,
                "GenSpecs 5.1.1, 5.7.1; Micro QR Code is not a GS1 data carrier",
            ),
            (
                Symbology::RectangularMicroQrCode,
                "GenSpecs 5.1.1; rMQR is not a GS1 data carrier",
            ),
        ] {
            assert_eq!(
                fnc1_missing(symbology),
                format!("{FNC1_MISSING_HEADER} ({rule})"),
                "{symbology:?}"
            );
        }
        for symbology in Symbology::ALL {
            let issue = fnc1_missing(symbology);
            assert!(issue.starts_with(FNC1_MISSING_HEADER), "{issue}");
            // spec/05: another symbology may leave the FNC1 position
            // unreported, so the sniff alone advises regenerating a QR Code only
            assert_eq!(
                issue.contains("ISO 18004") || issue.contains("regenerate"),
                symbology == Symbology::QrCode,
                "{issue}"
            );
            assert_eq!(
                issue.contains("is not a GS1 data carrier"),
                not_a_gs1_carrier(symbology).is_some(),
                "{issue}"
            );
            // the sniff carries it, and only it
            match classify_symbol_text("0109506000134352", symbology, false) {
                Payload::Gs1 { issues, .. } => assert_eq!(issues, [issue]),
                other => panic!("{symbology:?}: {other:?}"),
            }
        }
    }

    proptest::proptest! {
        #[test]
        fn classify_never_panics(s in ".*") {
            let _ = classify(&s);
        }

        #[test]
        fn classify_fnc1_never_panics(s in ".*") {
            let _ = classify_fnc1(&s);
        }

        #[test]
        fn classify_gs1_carrier_never_panics(
            s in ".*",
            bracketed in "[()0-9A-Z\u{1d}é]{0,40}",
            linked in proptest::bool::ANY,
        ) {
            for symbology in [
                Symbology::DataBar,
                Symbology::DataBarLimited,
                Symbology::DataBarExpanded,
                Symbology::Itf,
            ] {
                let _ = classify_gs1_carrier(&s, symbology, linked);
                let _ = classify_gs1_carrier(&bracketed, symbology, linked);
            }
        }

        #[test]
        fn the_carrier_check_changes_a_digital_link_outside_its_carriers_only(
            tail in r"(/[0-9A-Za-z%]{0,6}){0,4}(\?[0-9A-Za-z=&]{0,16})?",
        ) {
            // a Digital Link, a plain URL or a nonconformant Digital Link
            let text = format!("https://id.gs1.org/01/09506000134352{tail}");
            let read = classify_with(&text, false);
            for carrier in [Symbology::QrCode, Symbology::DataMatrix] {
                assert_eq!(check_digital_link_carrier(read.clone(), carrier), read);
            }
            // in Aztec Code: the same kind and fields, not conformant, the
            // carrier issue before the URI's own
            let mut expected = serde_json::to_value(&read).unwrap();
            if expected["kind"] == "gs1_digital_link" {
                let mut issues = vec![serde_json::Value::from(AZTEC_DL)];
                issues.extend(expected["issues"].as_array().unwrap().iter().cloned());
                expected["issues"] = issues.into();
                expected["conformant"] = false.into();
            }
            let checked = check_digital_link_carrier(read, Symbology::Aztec);
            assert_eq!(serde_json::to_value(checked).unwrap(), expected);
        }
    }
}
