//! GS1 retail transmit modes (spec/01 § Retail, spec/02 § Retail transmit
//! mode): the GS1 symbols of one image grouped into one pack per GTIN-14, and
//! for each pack the data a point-of-sale scanner in the selected mode
//! transmits; an EAN/UPC symbol that carries a Restricted Circulation Number
//! is set aside, since an RCN is no GTIN. The packs read the published
//! detections only. The walk asks
//! `completes` whether a pyramid read sends it over the image at input
//! resolution, so that the packs miss no narrow symbol the downscale erased
//! (spec/07 property 2).

use std::cmp::Reverse;

#[cfg(feature = "engine-rxing")]
use crate::engine::{content, reconcile::Reconciled};
use crate::gs1::{self, Gs1Element};
#[cfg(feature = "engine-rxing")]
use crate::ladder::{self, ScanConfig};
use crate::payload::{Payload, not_a_digital_link_carrier};
use crate::report::{
    Detection, RetailMode, RetailPack, RetailReport, RetailRestricted, RetailTransmission,
    Symbology, TransmitSyntax,
};

/// What a point-of-sale host receives for each item of `detections` under
/// `mode`. `None` under [`RetailMode::Off`]: the report carries no `retail`
/// key.
pub(crate) fn report(detections: &[Detection], mode: RetailMode) -> Option<RetailReport> {
    if mode == RetailMode::Off {
        return None;
    }
    let mut packs: Vec<RetailPack> = items(detections)
        .iter()
        .filter_map(|(_, members)| pack(members, mode))
        .collect();
    let mut restricted: Vec<RetailRestricted> = detections
        .iter()
        .zip(0_u32..)
        .filter_map(|(detection, index)| set_aside(index, detection))
        .collect();
    if mode == RetailMode::Mode3 {
        // one label per item, the packs' first, then the set-aside numbers'
        let mut ranks = 1_usize..;
        for (pack, rank) in packs.iter_mut().zip(&mut ranks) {
            pack.label = Some(label(rank));
        }
        for (rcn, rank) in restricted.iter_mut().zip(&mut ranks) {
            rcn.label = Some(label(rank));
        }
    }
    Some(RetailReport {
        mode,
        gtin_conflict: packs.len() > 1,
        packs,
        restricted_circulation: restricted,
    })
}

/// The 8-digit label identification of the item at 1-based `rank`: the rank
/// zero-filled, the same for the same image.
fn label(rank: usize) -> String {
    format!("{rank:08}")
}

/// The detection at `index` set aside: an EAN/UPC symbol whose conformant
/// digits are a Restricted Circulation Number, with the digits a host
/// receives. `None` for any other detection.
fn set_aside(index: u32, detection: &Detection) -> Option<RetailRestricted> {
    let Payload::Gs1 {
        gtin: Some(gtin),
        restricted_circulation: Some(scope),
        conformant: true,
        ..
    } = &detection.payload
    else {
        return None;
    };
    Some(RetailRestricted {
        source: index,
        scope: *scope,
        data: native_digits(detection.symbology, gtin)?.to_owned(),
        label: None,
    })
}

/// A detection that joins a pack: GS1 data without an issue that carries a
/// GTIN, not a Restricted Circulation Number.
struct Member<'a> {
    /// Its index in the report's detections.
    index: u32,
    symbology: Symbology,
    /// Its GTIN-14.
    gtin: &'a str,
    /// Its elements in symbol order (URI order for a Digital Link).
    elements: &'a [Gs1Element],
    /// The element string a Digital Link URI states; `None` for element
    /// string data.
    link: Option<&'a str>,
}

/// The detection at `index` as a pack member. `None` for anything but GS1
/// data without an issue and with a GTIN: a URL, text, GS1 syntax without
/// FNC1 in first position, FNC1 data or a Digital Link in a symbology that
/// does not carry it, a compressed Digital Link URI, a `DataBar` known to
/// continue in an unread 2D component, an EAN/UPC symbol of a Restricted
/// Circulation Number ([`set_aside`]).
///
/// A Digital Link whose issues are all of the URI's form joins: its payload
/// states an `element_string` exactly then (spec/05), since its GTIN and
/// its other values are read and checked as those of a conformant link. To
/// leave it out would lose the product for a sign of the address. The one
/// form that leaves the GTIN in doubt is the compressed one, which carries
/// no check digit: it states neither a `gtin` nor an `element_string`. The
/// carrier is asked for apart, because its issue leaves the
/// `element_string` in place.
fn member(index: u32, detection: &Detection) -> Option<Member<'_>> {
    let (gtin, elements, link) = match &detection.payload {
        Payload::Gs1 {
            elements,
            gtin: Some(gtin),
            restricted_circulation: None,
            conformant: true,
            ..
        } => (gtin, elements, None),
        Payload::Gs1DigitalLink {
            elements,
            gtin: Some(gtin),
            element_string: Some(link),
            ..
        } if not_a_digital_link_carrier(detection.symbology).is_none() => {
            (gtin, elements, Some(link.as_str()))
        }
        _ => return None,
    };
    Some(Member {
        index,
        symbology: detection.symbology,
        gtin,
        elements,
        link,
    })
}

/// The members of `detections`, one item per GTIN-14 in the order of the
/// GTIN's first member, each item's members in detection order.
fn items(detections: &[Detection]) -> Vec<(&str, Vec<Member<'_>>)> {
    let mut items: Vec<(&str, Vec<Member<'_>>)> = Vec::new();
    let members = detections
        .iter()
        .zip(0_u32..)
        .filter_map(|(detection, index)| member(index, detection));
    for member in members {
        let gtin = member.gtin;
        match items.iter_mut().find(|(key, _)| *key == gtin) {
            Some((_, item)) => item.push(member),
            None => items.push((gtin, vec![member])),
        }
    }
    items
}

/// The pack of one item's `members` under `mode` (mode 1, 2 or 3), its
/// label left to [`report`]; `None` only for an item without a member, which
/// [`items`] never makes.
fn pack(members: &[Member<'_>], mode: RetailMode) -> Option<RetailPack> {
    let first = members.first()?;
    let (source, syntax, data) = if matches!(mode, RetailMode::Mode2 | RetailMode::Mode3) {
        let source = members.iter().min_by_key(|m| rank(m)).unwrap_or(first);
        let (syntax, data) = transmission(source);
        (source, syntax, data)
    } else {
        // mode 1: the GTIN alone, at the length of an EAN/UPC symbol when
        // the item has one
        let source = members
            .iter()
            .find(|m| m.symbology.is_retail_gtin())
            .unwrap_or(first);
        let data = native_gtin(source).unwrap_or(source.gtin);
        (source, TransmitSyntax::Plain, data.to_owned())
    };
    // mode 3 sends every member, each as mode 2 sends a source
    let transmissions = if mode == RetailMode::Mode3 {
        members
            .iter()
            .map(|member| {
                let (syntax, data) = transmission(member);
                RetailTransmission {
                    source: member.index,
                    syntax,
                    data,
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    Some(RetailPack {
        gtin: first.gtin.to_owned(),
        gtin_native: members.iter().find_map(native_gtin).map(str::to_owned),
        members: members.iter().map(|m| m.index).collect(),
        source: source.index,
        syntax,
        data,
        label: None,
        transmissions,
        conflicts: conflicts(members),
    })
}

/// The order in which mode 2 picks its source: a QR Code or a Data Matrix
/// first, then the most elements, then the lowest detection index.
fn rank(member: &Member<'_>) -> (bool, Reverse<usize>, u32) {
    let matrix = matches!(member.symbology, Symbology::QrCode | Symbology::DataMatrix);
    (!matrix, Reverse(member.elements.len()), member.index)
}

/// What a scanner transmits of `member` in mode 2: an EAN/UPC symbol's GTIN
/// at its length and an ITF-14's digits as they are, the element string of
/// any other member (the one a Digital Link URI states, the minimal one of
/// element string data).
fn transmission(member: &Member<'_>) -> (TransmitSyntax, String) {
    if let Some(digits) = native_gtin(member) {
        return (TransmitSyntax::Plain, digits.to_owned());
    }
    if member.symbology == Symbology::Itf {
        return (TransmitSyntax::Plain, member.gtin.to_owned());
    }
    let data = match member.link {
        Some(link) => link.to_owned(),
        None => gs1::element_string_of(member.elements),
    };
    (TransmitSyntax::ElementString, data)
}

/// The GTIN of an EAN/UPC member at the length of its symbol
/// ([`native_digits`]). `None` for any other symbology.
fn native_gtin<'a>(member: &Member<'a>) -> Option<&'a str> {
    native_digits(member.symbology, member.gtin)
}

/// The digits of an EAN/UPC symbol of `symbology` whose 14 digits are
/// `gtin14`, at the length of the symbol: without the zeros that pad them,
/// one for an EAN-13, two for a UPC-A or a UPC-E (whose digits are its UPC-A
/// expansion), six for an EAN-8. `None` for any other symbology.
fn native_digits(symbology: Symbology, gtin14: &str) -> Option<&str> {
    let padding = match symbology {
        Symbology::Ean13 => 1,
        Symbology::UpcA | Symbology::UpcE => 2,
        Symbology::Ean8 => 6,
        _ => return None,
    };
    gtin14.get(padding..)
}

/// One entry per AI other than (01) that the members state with different
/// values: each value once, in detection order, with the first detection
/// that states it (GS1 General Specifications 4.15.1). An AI that one
/// member states alone is no conflict: the 2D symbol of an item adds data.
/// Stable wording: consumers may match it.
fn conflicts(members: &[Member<'_>]) -> Vec<String> {
    // every (AI, value) once, with the first detection that states it
    let mut stated: Vec<(&str, &str, u32)> = Vec::new();
    for member in members {
        for element in member.elements {
            let (ai, value) = (element.ai.as_str(), element.value.as_str());
            if ai != "01" && !stated.iter().any(|&(a, v, _)| a == ai && v == value) {
                stated.push((ai, value, member.index));
            }
        }
    }
    let mut ais: Vec<&str> = Vec::new();
    for &(ai, _, _) in &stated {
        if !ais.contains(&ai) {
            ais.push(ai);
        }
    }
    ais.into_iter()
        .filter_map(|ai| {
            let values: Vec<String> = stated
                .iter()
                .filter(|&&(a, _, _)| a == ai)
                .map(|&(_, value, index)| format!("{value} in detection {index}"))
                .collect();
            (values.len() > 1).then(|| {
                format!(
                    "AI ({ai}) differs between the symbols of this item: {} (GenSpecs 4.15.1)",
                    values.join(", ")
                )
            })
        })
        .collect()
}

/// Whether a walk under `config` completes its input-resolution pass of the
/// symbologies outside the QR family after a pyramid that read `read`
/// (spec/07 property 2). Under a retail mode a GS1 2D symbol does: an item's
/// Data Matrix or QR Code can stand beside a narrow symbol of the same item
/// that the downscale erased, and a host that asks for packs pays that pass
/// for their completeness. The content is routed as the report routes it.
#[cfg(feature = "engine-rxing")]
pub(crate) fn completes(read: &Reconciled, config: &ScanConfig) -> bool {
    if config.retail == RetailMode::Off {
        return false;
    }
    let reading = content::read(
        &read.key.raw,
        &read.key.eci,
        &read.segments,
        read.engine_reading,
        read.symbology.is_qr_family(),
    );
    let merged = ladder::merged_detection(read, &reading, Vec::new());
    let (_, fnc1) = crate::wire_account(&read.key);
    let payload = crate::routed_payload(&merged, fnc1, config.gs1_digital_link_legacy);
    gs1_2d(read.symbology, &payload)
}

/// Whether a symbol of `symbology` whose payload is `payload` is a GS1 2D
/// symbol: a QR Code or a Data Matrix carrying `gs1` or `gs1_digital_link`
/// data, conformant or not.
#[cfg(feature = "engine-rxing")]
fn gs1_2d(symbology: Symbology, payload: &Payload) -> bool {
    matches!(symbology, Symbology::QrCode | Symbology::DataMatrix)
        && matches!(
            payload,
            Payload::Gs1 { .. } | Payload::Gs1DigitalLink { .. }
        )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::payload::{self, RestrictedCirculation};
    use crate::report::{Charset, DecodedContent, QrMeta};

    const GTIN: &str = "09506000134352";
    const OTHER_GTIN: &str = "09506000134369";
    /// The EAN-13 of `GTIN`.
    const EAN: &str = "9506000134352";
    /// The element string of `GTIN` alone.
    const GTIN_DATA: &str = "0109506000134352";
    /// The Digital Link of `GTIN` with a lot and an expiry date, its element
    /// string and the GS1 Data Matrix data of the same three elements.
    const LINK: &str = "https://id.gs1.org/01/09506000134352/10/L4827?17=271231";
    const LINK_DATA: &str = "010950600013435210L4827\u{1d}17271231";
    const MATRIX_DATA: &str = "01095060001343521727123110L4827";
    /// `GTIN` with an expiry date: a Digital Link and its element string.
    const EXPIRY_LINK: &str = "https://id.gs1.org/01/09506000134352?17=271231";
    const EXPIRY_DATA: &str = "010950600013435217271231";
    /// The Digital Link of `OTHER_GTIN` alone.
    const OTHER_LINK: &str = "https://id.gs1.org/01/09506000134369";
    /// The `DataBar` Expanded text of `GTIN` with a lot.
    const EXPANDED_LOT: &str = "(01)09506000134352(10)L4827";
    /// An ITF-14 of indicator 1.
    const ITF_14: &str = "19506000134359";
    /// A URL that is no GS1 data.
    const URL: &str = "https://qrcode-ai.com/p/4827";
    /// An EAN-13 Restricted Circulation Number for use within a geographic
    /// region (GS1 Prefix 20), and its 14 digits.
    const RCN_REGION: &str = "2012345000001";
    const RCN_REGION_14: &str = "02012345000001";
    /// An EAN-8 Restricted Circulation Number for use within a company
    /// (GS1-8 Prefix 023).
    const RCN_COMPANY: &str = "02345673";

    /// A detection of `symbology` whose payload is `payload` (its content
    /// is not read here).
    fn detection(symbology: Symbology, payload: Payload) -> Detection {
        Detection {
            symbology,
            content: DecodedContent {
                text: String::new(),
                raw: Vec::new(),
                charset: Charset::Utf8,
                eci: None,
                fnc1: None,
                symbology_identifier: None,
            },
            payload,
            corners: None,
            meta: QrMeta {
                version: None,
                ec_level: None,
                mask: None,
                modules: None,
                inverted: None,
            },
            engines: Vec::new(),
            occurrences: Vec::new(),
        }
    }

    /// An EAN/UPC symbol of `digits`, classified as a scan classifies it.
    fn retail(symbology: Symbology, digits: &str) -> Detection {
        detection(symbology, payload::classify_retail_gtin(digits, symbology))
    }

    /// A symbol of `symbology` whose FNC1 stands in first position.
    fn fnc1(symbology: Symbology, data: &str) -> Detection {
        detection(symbology, payload::classify_fnc1_symbol(data, symbology))
    }

    /// A symbol of `symbology` whose text is read without FNC1: a URL, a
    /// Digital Link, text, GS1 syntax sniffed.
    fn plain(symbology: Symbology, text: &str) -> Detection {
        let payload = payload::classify_symbol_text(text, symbology, false);
        detection(
            symbology,
            payload::check_digital_link_carrier(payload, symbology),
        )
    }

    /// A GS1 `DataBar`, `DataBar` Expanded or ITF-14 symbol of `text`.
    fn carrier(symbology: Symbology, text: &str, linked_composite: bool) -> Detection {
        let payload = payload::classify_gs1_carrier(text, symbology, linked_composite)
            .expect("a GS1 linear carrier");
        detection(symbology, payload)
    }

    /// A pack as the tests expect it, without `gtin_native` or conflicts.
    fn expected(
        gtin: &str,
        members: &[u32],
        source: u32,
        syntax: TransmitSyntax,
        data: &str,
    ) -> RetailPack {
        RetailPack {
            gtin: gtin.to_owned(),
            gtin_native: None,
            members: members.to_vec(),
            source,
            syntax,
            data: data.to_owned(),
            label: None,
            transmissions: Vec::new(),
            conflicts: Vec::new(),
        }
    }

    /// A set-aside Restricted Circulation Number, without label.
    fn rcn(source: u32, scope: RestrictedCirculation, data: &str) -> RetailRestricted {
        RetailRestricted {
            source,
            scope,
            data: data.to_owned(),
            label: None,
        }
    }

    /// What mode 3 transmits of one member.
    fn transmitted(source: u32, syntax: TransmitSyntax, data: &str) -> RetailTransmission {
        RetailTransmission {
            source,
            syntax,
            data: data.to_owned(),
        }
    }

    /// `expected` with the native GTIN `EAN`.
    fn with_ean(pack: RetailPack) -> RetailPack {
        RetailPack {
            gtin_native: Some(EAN.to_owned()),
            ..pack
        }
    }

    /// `packs` with `mode`, as a report holds them.
    fn retail_report(mode: RetailMode, packs: Vec<RetailPack>) -> RetailReport {
        RetailReport {
            mode,
            gtin_conflict: packs.len() > 1,
            packs,
            restricted_circulation: Vec::new(),
        }
    }

    #[test]
    fn off_reports_nothing() {
        let detections = [retail(Symbology::Ean13, EAN)];
        assert_eq!(report(&detections, RetailMode::Off), None);
        assert_eq!(report(&[], RetailMode::Off), None);
    }

    #[test]
    fn mode_names_round_trip_and_a_typo_is_qrs_006() {
        for (mode, name) in [
            (RetailMode::Off, "off"),
            (RetailMode::Mode1, "mode1"),
            (RetailMode::Mode2, "mode2"),
            (RetailMode::Mode3, "mode3"),
        ] {
            assert_eq!(mode.name(), name);
            assert_eq!(RetailMode::from_name(name).unwrap(), mode);
        }
        assert_eq!(RetailMode::default(), RetailMode::Off);
        for name in ["", "mode4", "mode0", "Mode1", "MODE3", "1", "mode 1"] {
            let error = RetailMode::from_name(name).unwrap_err();
            assert_eq!(error.code(), "QRS-006");
            match error {
                crate::ScanError::InvalidOption { option, reason } => {
                    assert_eq!(option, "retail");
                    assert_eq!(
                        reason,
                        format!(
                            "unknown retail mode `{name}`; expected off | mode1 | mode2 | mode3"
                        )
                    );
                }
                other => panic!("{name:?}: {other:?}"),
            }
        }
    }

    #[test]
    fn an_ean13_and_a_gs1_data_matrix_of_one_gtin_are_one_pack() {
        // the linear symbol first, as a camera may list it; mode 1 sends its
        // 13 digits, mode 2 the Data Matrix's element string
        let detections = [
            retail(Symbology::Ean13, EAN),
            fnc1(Symbology::DataMatrix, MATRIX_DATA),
        ];
        let mode1 = with_ean(expected(GTIN, &[0, 1], 0, TransmitSyntax::Plain, EAN));
        assert_eq!(
            report(&detections, RetailMode::Mode1),
            Some(retail_report(RetailMode::Mode1, vec![mode1]))
        );
        let mode2 = with_ean(expected(
            GTIN,
            &[0, 1],
            1,
            TransmitSyntax::ElementString,
            MATRIX_DATA,
        ));
        assert_eq!(
            report(&detections, RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![mode2]))
        );
    }

    #[test]
    fn both_modes_send_the_native_gtin_of_an_ean_upc_symbol() {
        // the GTIN-14 is the native GTIN padded with zeros
        for (symbology, digits, native) in [
            (Symbology::Ean8, "96385074", "96385074"),
            (Symbology::UpcA, "036000291452", "036000291452"),
            (Symbology::Ean13, EAN, EAN),
            // a UPC-E is its UPC-A expansion
            (Symbology::UpcE, "01234565", "012345000065"),
        ] {
            let detections = [retail(symbology, digits)];
            let gtin = format!("{native:0>14}");
            for mode in [RetailMode::Mode1, RetailMode::Mode2] {
                let pack = RetailPack {
                    gtin_native: Some(native.to_owned()),
                    ..expected(&gtin, &[0], 0, TransmitSyntax::Plain, native)
                };
                assert_eq!(
                    report(&detections, mode),
                    Some(retail_report(mode, vec![pack])),
                    "{symbology:?} {mode:?}"
                );
            }
        }
    }

    #[test]
    fn mode1_sends_the_gtin14_of_any_other_symbol() {
        let cases = [
            fnc1(Symbology::DataMatrix, MATRIX_DATA),
            fnc1(Symbology::QrCode, MATRIX_DATA),
            fnc1(Symbology::Code128, MATRIX_DATA),
            plain(Symbology::QrCode, LINK),
            plain(Symbology::DataMatrix, LINK),
            carrier(Symbology::DataBar, GTIN, false),
            carrier(Symbology::DataBarLimited, GTIN, false),
            carrier(Symbology::DataBarExpanded, EXPANDED_LOT, false),
        ];
        for detection in cases {
            let symbology = detection.symbology;
            let pack = expected(GTIN, &[0], 0, TransmitSyntax::Plain, GTIN);
            assert_eq!(
                report(&[detection], RetailMode::Mode1),
                Some(retail_report(RetailMode::Mode1, vec![pack])),
                "{symbology:?}"
            );
        }
        // an ITF-14 is its 14 digits in both modes
        let itf = [carrier(Symbology::Itf, ITF_14, false)];
        for mode in [RetailMode::Mode1, RetailMode::Mode2] {
            let pack = expected(ITF_14, &[0], 0, TransmitSyntax::Plain, ITF_14);
            assert_eq!(
                report(&itf, mode),
                Some(retail_report(mode, vec![pack])),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn mode1_prefers_the_ean_upc_member_of_a_pack() {
        // the QR Code comes first in a report; mode 1 still sends the EAN-13
        let detections = [
            plain(Symbology::QrCode, LINK),
            retail(Symbology::Ean13, EAN),
        ];
        let pack = with_ean(expected(GTIN, &[0, 1], 1, TransmitSyntax::Plain, EAN));
        assert_eq!(
            report(&detections, RetailMode::Mode1),
            Some(retail_report(RetailMode::Mode1, vec![pack]))
        );
    }

    #[test]
    fn mode2_sends_the_element_string_of_each_source_kind() {
        let cases = [
            // a Digital Link: the element string the URI states
            (plain(Symbology::QrCode, LINK), LINK_DATA),
            (plain(Symbology::DataMatrix, LINK), LINK_DATA),
            // FNC1 data: its elements in symbol order, minimal separators
            (fnc1(Symbology::DataMatrix, MATRIX_DATA), MATRIX_DATA),
            (
                fnc1(
                    Symbology::QrCode,
                    "0109506000134352\u{1d}17271231\u{1d}10L4827",
                ),
                MATRIX_DATA,
            ),
            (
                fnc1(Symbology::Code128, "010950600013435210L4827\u{1d}17271231"),
                LINK_DATA,
            ),
            // DataBar Expanded: the minimal form, not the bracketed text's
            // separator before every AI
            (
                carrier(
                    Symbology::DataBarExpanded,
                    "(01)09506000134352(17)271231(10)L4827",
                    false,
                ),
                MATRIX_DATA,
            ),
            // DataBar and DataBar Limited: AI (01) and the GTIN-14
            (carrier(Symbology::DataBar, GTIN, false), GTIN_DATA),
            (carrier(Symbology::DataBarLimited, GTIN, false), GTIN_DATA),
        ];
        for (detection, data) in cases {
            let symbology = detection.symbology;
            let pack = expected(GTIN, &[0], 0, TransmitSyntax::ElementString, data);
            assert_eq!(
                report(&[detection], RetailMode::Mode2),
                Some(retail_report(RetailMode::Mode2, vec![pack])),
                "{symbology:?}"
            );
        }
    }

    #[test]
    fn mode2_prefers_the_2d_symbol_then_more_elements_then_the_lowest_index() {
        let ean = || retail(Symbology::Ean13, EAN);
        let gtin_only = || fnc1(Symbology::DataMatrix, GTIN_DATA);
        // a 2D symbol wins over a linear one with as many elements, wherever
        // it stands
        let pack = with_ean(expected(
            GTIN,
            &[0, 1],
            1,
            TransmitSyntax::ElementString,
            GTIN_DATA,
        ));
        assert_eq!(
            report(&[ean(), gtin_only()], RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![pack]))
        );
        // between 2D symbols, the most elements wins
        let detections = [
            ean(),
            gtin_only(),
            plain(Symbology::QrCode, LINK),
            fnc1(Symbology::DataMatrix, "0109506000134352\u{1d}17271231"),
        ];
        let pack = with_ean(expected(
            GTIN,
            &[0, 1, 2, 3],
            2,
            TransmitSyntax::ElementString,
            LINK_DATA,
        ));
        assert_eq!(
            report(&detections, RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![pack]))
        );
        // as many elements: the lowest index
        let detections = [
            ean(),
            fnc1(Symbology::DataMatrix, EXPIRY_DATA),
            plain(Symbology::QrCode, EXPIRY_LINK),
        ];
        let pack = with_ean(expected(
            GTIN,
            &[0, 1, 2],
            1,
            TransmitSyntax::ElementString,
            EXPIRY_DATA,
        ));
        assert_eq!(
            report(&detections, RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![pack]))
        );
        // without a 2D symbol, the linear symbol with the most elements
        let detections = [
            carrier(Symbology::DataBar, GTIN, false),
            carrier(Symbology::DataBarExpanded, EXPANDED_LOT, false),
        ];
        let pack = expected(
            GTIN,
            &[0, 1],
            1,
            TransmitSyntax::ElementString,
            "010950600013435210L4827",
        );
        assert_eq!(
            report(&detections, RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![pack]))
        );
    }

    #[test]
    fn two_gtins_are_two_packs_and_a_gtin_conflict() {
        // the other GTIN's QR Code first, as a report lists it
        let detections = [
            plain(
                Symbology::QrCode,
                "https://id.gs1.org/01/09506000134369/10/L4827/21/S1001?17=271231",
            ),
            retail(Symbology::Ean13, EAN),
        ];
        let ean = with_ean(expected(GTIN, &[1], 1, TransmitSyntax::Plain, EAN));
        let mode1 = vec![
            expected(OTHER_GTIN, &[0], 0, TransmitSyntax::Plain, OTHER_GTIN),
            ean.clone(),
        ];
        let sent = report(&detections, RetailMode::Mode1).unwrap();
        assert!(sent.gtin_conflict);
        assert_eq!(sent.packs, mode1);
        let mode2 = vec![
            expected(
                OTHER_GTIN,
                &[0],
                0,
                TransmitSyntax::ElementString,
                "010950600013436910L4827\u{1d}21S1001\u{1d}17271231",
            ),
            ean,
        ];
        let sent = report(&detections, RetailMode::Mode2).unwrap();
        assert!(sent.gtin_conflict);
        assert_eq!(sent.packs, mode2);
    }

    #[test]
    fn pack_order_follows_the_lowest_member_index() {
        let detections = [
            retail(Symbology::Ean13, "9506000134369"),
            plain(Symbology::QrCode, LINK),
            plain(Symbology::DataMatrix, OTHER_LINK),
            retail(Symbology::Ean13, EAN),
        ];
        let sent = report(&detections, RetailMode::Mode1).unwrap();
        let gtins: Vec<&str> = sent.packs.iter().map(|pack| pack.gtin.as_str()).collect();
        assert_eq!(gtins, [OTHER_GTIN, GTIN]);
        assert_eq!(sent.packs[0].members, [0, 2]);
        assert_eq!(sent.packs[1].members, [1, 3]);
        assert!(sent.gtin_conflict);
    }

    #[test]
    fn symbols_that_are_no_conformant_gs1_data_never_join_a_pack() {
        let outsiders = [
            plain(Symbology::QrCode, URL),
            plain(Symbology::DataMatrix, "INT-4827-A"),
            // GS1 syntax without FNC1 in first position (sniffed)
            plain(Symbology::QrCode, GTIN_DATA),
            // FNC1 data and a Digital Link in a symbology that carries neither
            fnc1(Symbology::Aztec, GTIN_DATA),
            plain(Symbology::Aztec, LINK),
            // a wrong check digit
            retail(Symbology::Ean13, "9506000134353"),
            // a DataBar whose linked 2D component was not read
            carrier(Symbology::DataBar, GTIN, true),
            // a compressed Digital Link URI carries no checked GTIN
            plain(Symbology::QrCode, "https://example.com/exMBZFlvQMDly-mRqD"),
        ];
        for detection in &outsiders {
            assert!(
                member(0, detection).is_none(),
                "{:?} {:?}",
                detection.symbology,
                detection.payload
            );
        }
        for mode in [RetailMode::Mode1, RetailMode::Mode2] {
            assert_eq!(
                report(&outsiders, mode),
                Some(retail_report(mode, Vec::new()))
            );
        }
        // beside an item, they stay out of its pack and its conflicts
        let mut detections = vec![retail(Symbology::Ean13, EAN)];
        detections.extend(outsiders);
        let pack = with_ean(expected(GTIN, &[0], 0, TransmitSyntax::Plain, EAN));
        assert_eq!(
            report(&detections, RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![pack]))
        );
    }

    /// The payload of a Digital Link of `detection`: its issues and whether
    /// it is conformant.
    fn link_verdict(detection: &Detection) -> (usize, bool) {
        let Payload::Gs1DigitalLink {
            issues, conformant, ..
        } = &detection.payload
        else {
            panic!("no Digital Link: {:?}", detection.payload);
        };
        (issues.len(), *conformant)
    }

    #[test]
    fn a_digital_link_with_issues_of_its_form_alone_joins_its_pack() {
        // the GTIN, the lot and the date of each are read and checked as those
        // of LINK: a till that leaves the link out loses the product. The
        // payload still says what is wrong with the URI
        let written = |text: &str, legacy: bool| {
            let payload = payload::classify_symbol_text(text, Symbology::QrCode, legacy);
            detection(Symbology::QrCode, payload)
        };
        for (link, legacy, issues, data) in [
            // a sign that the URI must percent-encode, in the lot
            (
                "https://example.com/01/09506000134352/10/A+B?17=271231",
                false,
                1,
                "010950600013435210A+B\u{1d}17271231",
            ),
            // a trailing slash
            (
                "https://example.com/01/09506000134352/10/L4827/?17=271231",
                false,
                1,
                LINK_DATA,
            ),
            // a `%` that two hexadecimal digits do not follow: kept as written
            (
                "https://example.com/01/09506000134352/10/A%4g",
                false,
                1,
                "010950600013435210A%4g",
            ),
            // a character outside the URI character set
            (
                "https://example.com/01/09506000134352/10/A<B",
                false,
                1,
                "010950600013435210A<B",
            ),
            // a host that no domain name writes
            (
                "https://my_shop.example/01/09506000134352/10/L4827?17=271231",
                false,
                1,
                LINK_DATA,
            ),
            // the forms the legacy option reads: convenience alphas, and a
            // GTIN of 13 digits whose check digit is right
            (
                "https://example.com/gtin/09506000134352/lot/L4827?17=271231",
                true,
                2,
                LINK_DATA,
            ),
            (
                "https://example.com/01/9506000134352/10/L4827?17=271231",
                true,
                1,
                LINK_DATA,
            ),
        ] {
            let detections = [written(link, legacy), retail(Symbology::Ean13, EAN)];
            assert_eq!(link_verdict(&detections[0]), (issues, false), "{link}");
            let mode1 = with_ean(expected(GTIN, &[0, 1], 1, TransmitSyntax::Plain, EAN));
            assert_eq!(
                report(&detections, RetailMode::Mode1),
                Some(retail_report(RetailMode::Mode1, vec![mode1])),
                "{link}"
            );
            let mode2 = expected(GTIN, &[0, 1], 0, TransmitSyntax::ElementString, data);
            assert_eq!(
                report(&detections, RetailMode::Mode2),
                Some(retail_report(RetailMode::Mode2, vec![with_ean(mode2)])),
                "{link}"
            );
        }
    }

    #[test]
    fn a_digital_link_with_another_issue_than_its_form_joins_no_pack() {
        for (symbology, link, issues) in [
            // the sign of the lot again, beside an issue of the GS1 data: a
            // month 13, a made-to-order number and a GTIN that does not start
            // with 9, qualifiers out of their order
            (
                Symbology::QrCode,
                "https://example.com/01/09506000134352/10/A+B?17=271331",
                2,
            ),
            (
                Symbology::QrCode,
                "https://example.com/01/09506000134352/10/A+B?242=123",
                2,
            ),
            (
                Symbology::QrCode,
                "https://example.com/01/09506000134352/21/7/10/A+B",
                2,
            ),
            // the same link in a symbology that carries no Digital Link
            (
                Symbology::Aztec,
                "https://example.com/01/09506000134352/10/A+B",
                2,
            ),
            // the one form that leaves the GTIN in doubt: a compressed URI
            // carries no check digit
            (
                Symbology::QrCode,
                "https://example.com/exMBZFlvQMDly-mRqD",
                1,
            ),
        ] {
            let detections = [plain(symbology, link), retail(Symbology::Ean13, EAN)];
            assert_eq!(link_verdict(&detections[0]), (issues, false), "{link}");
            assert!(member(0, &detections[0]).is_none(), "{link}");
            let pack = with_ean(expected(GTIN, &[1], 1, TransmitSyntax::Plain, EAN));
            assert_eq!(
                report(&detections, RetailMode::Mode2),
                Some(retail_report(RetailMode::Mode2, vec![pack])),
                "{link}"
            );
        }
    }

    #[test]
    fn a_lot_and_an_expiry_that_differ_are_conflicts_of_the_pack() {
        // one GTIN, two lots and two expiry dates: one pack, two conflicts,
        // each AI in the order the members first state it
        let detections = [
            plain(
                Symbology::QrCode,
                "https://id.gs1.org/01/09506000134352/10/L4828?17=281231",
            ),
            fnc1(Symbology::DataMatrix, MATRIX_DATA),
            retail(Symbology::Ean13, EAN),
        ];
        let conflicts = vec![
            "AI (10) differs between the symbols of this item: L4828 in detection 0, L4827 in \
             detection 1 (GenSpecs 4.15.1)"
                .to_owned(),
            "AI (17) differs between the symbols of this item: 281231 in detection 0, 271231 in \
             detection 1 (GenSpecs 4.15.1)"
                .to_owned(),
        ];
        let mode1 = RetailPack {
            conflicts: conflicts.clone(),
            ..with_ean(expected(GTIN, &[0, 1, 2], 2, TransmitSyntax::Plain, EAN))
        };
        assert_eq!(
            report(&detections, RetailMode::Mode1),
            Some(retail_report(RetailMode::Mode1, vec![mode1]))
        );
        let mode2 = RetailPack {
            conflicts,
            ..with_ean(expected(
                GTIN,
                &[0, 1, 2],
                0,
                TransmitSyntax::ElementString,
                "010950600013435210L4828\u{1d}17281231",
            ))
        };
        assert_eq!(
            report(&detections, RetailMode::Mode2),
            Some(retail_report(RetailMode::Mode2, vec![mode2]))
        );
    }

    #[test]
    fn an_attribute_in_one_symbol_only_or_with_one_value_is_no_conflict() {
        // the lot in the 2D symbol alone, the expiry date equal in both
        let detections = [
            plain(Symbology::QrCode, LINK),
            fnc1(Symbology::DataMatrix, EXPIRY_DATA),
            retail(Symbology::Ean13, EAN),
        ];
        let sent = report(&detections, RetailMode::Mode2).unwrap();
        assert_eq!(sent.packs.len(), 1);
        assert_eq!(sent.packs[0].conflicts, Vec::<String>::new());
    }

    #[test]
    fn three_members_list_each_distinct_value_once_in_detection_order() {
        let detections = [
            fnc1(Symbology::DataMatrix, EXPIRY_DATA),
            plain(Symbology::QrCode, EXPIRY_LINK),
            fnc1(Symbology::DataMatrix, "010950600013435217281231"),
            plain(
                Symbology::QrCode,
                "https://id.gs1.org/01/09506000134352?17=291231",
            ),
        ];
        let sent = report(&detections, RetailMode::Mode1).unwrap();
        assert_eq!(sent.packs.len(), 1);
        assert_eq!(
            sent.packs[0].conflicts,
            [
                "AI (17) differs between the symbols of this item: 271231 in detection 0, 281231 \
                 in detection 2, 291231 in detection 3 (GenSpecs 4.15.1)"
            ]
        );
    }

    #[test]
    fn gtin_native_comes_from_the_first_ean_upc_member() {
        // a UPC-A and an EAN-13 of one GTIN (the EAN-13 with its leading
        // zero): the first of them sets the native digits
        let detections = [
            plain(Symbology::QrCode, "https://id.gs1.org/01/00036000291452"),
            retail(Symbology::UpcA, "036000291452"),
            retail(Symbology::Ean13, "0036000291452"),
        ];
        let pack = RetailPack {
            gtin_native: Some("036000291452".to_owned()),
            ..expected(
                "00036000291452",
                &[0, 1, 2],
                0,
                TransmitSyntax::ElementString,
                "0100036000291452",
            )
        };
        let sent = report(&detections, RetailMode::Mode2).unwrap();
        assert_eq!(sent.packs, [pack]);
        // no EAN/UPC member: no native digits
        let detections = [plain(Symbology::QrCode, LINK)];
        let sent = report(&detections, RetailMode::Mode1).unwrap();
        assert_eq!(sent.packs[0].gtin_native, None);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn a_restricted_circulation_number_is_set_aside_in_every_mode() {
        // an item dual-marked during the transition from RCN to GTIN: an
        // EAN-13 RCN and a QR Code Digital Link of a GTIN (2D Barcodes at
        // Retail POS 6.2.2). One pack, the 2D GTIN's, and the RCN apart
        let detections = [
            retail(Symbology::Ean13, RCN_REGION),
            plain(Symbology::QrCode, LINK),
        ];
        assert!(matches!(
            detections[0].payload,
            Payload::Gs1 {
                restricted_circulation: Some(RestrictedCirculation::Region),
                conformant: true,
                ..
            }
        ));
        let region = rcn(0, RestrictedCirculation::Region, RCN_REGION);
        let one = expected(GTIN, &[1], 1, TransmitSyntax::Plain, GTIN);
        let two = expected(GTIN, &[1], 1, TransmitSyntax::ElementString, LINK_DATA);
        for (mode, pack) in [(RetailMode::Mode1, one), (RetailMode::Mode2, two)] {
            let sent = report(&detections, mode).unwrap();
            assert_eq!(
                sent,
                RetailReport {
                    restricted_circulation: vec![region.clone()],
                    ..retail_report(mode, vec![pack])
                },
                "{mode:?}"
            );
            assert!(!sent.gtin_conflict);
        }
        // mode 3: the pack first, then the RCN, each under its own label
        let sent = report(&detections, RetailMode::Mode3).unwrap();
        let pack = RetailPack {
            label: Some("00000001".to_owned()),
            transmissions: vec![sent_member(1, LINK_DATA)],
            ..expected(GTIN, &[1], 1, TransmitSyntax::ElementString, LINK_DATA)
        };
        let region = RetailRestricted {
            label: Some("00000002".to_owned()),
            ..region
        };
        assert_eq!(
            sent,
            RetailReport {
                restricted_circulation: vec![region],
                ..retail_report(RetailMode::Mode3, vec![pack])
            }
        );
    }

    /// What mode 3 transmits of a member sent as an element string.
    fn sent_member(source: u32, data: &str) -> RetailTransmission {
        transmitted(source, TransmitSyntax::ElementString, data)
    }

    #[test]
    fn restricted_circulation_numbers_alone_give_no_pack_and_no_conflict() {
        // an EAN-13 for a region, an EAN-8, a UPC-A and a UPC-E for a company: each
        // listed apart at the length of its symbol, in detection order
        let detections = [
            retail(Symbology::Ean13, RCN_REGION),
            plain(Symbology::QrCode, URL),
            retail(Symbology::Ean8, RCN_COMPANY),
            retail(Symbology::UpcA, "412345678903"),
            // a UPC-E for a company's own use, at the length of its UPC-A expansion
            retail(Symbology::UpcE, "00100052"),
        ];
        let set_aside = vec![
            rcn(0, RestrictedCirculation::Region, RCN_REGION),
            rcn(2, RestrictedCirculation::Company, RCN_COMPANY),
            rcn(3, RestrictedCirculation::Company, "412345678903"),
            rcn(4, RestrictedCirculation::Company, "001000000052"),
        ];
        for mode in [RetailMode::Mode1, RetailMode::Mode2] {
            let sent = report(&detections, mode).unwrap();
            assert_eq!(
                sent,
                RetailReport {
                    restricted_circulation: set_aside.clone(),
                    ..retail_report(mode, Vec::new())
                },
                "{mode:?}"
            );
        }
        let sent = report(&detections, RetailMode::Mode3).unwrap();
        let labels: Vec<Option<&str>> = sent
            .restricted_circulation
            .iter()
            .map(|rcn| rcn.label.as_deref())
            .collect();
        assert_eq!(
            labels,
            [
                Some("00000001"),
                Some("00000002"),
                Some("00000003"),
                Some("00000004")
            ]
        );
        assert_eq!(sent.packs, Vec::new());
        assert!(!sent.gtin_conflict);
        // the same digits twice are two symbols: each listed
        let twice = [
            retail(Symbology::Ean13, RCN_REGION),
            retail(Symbology::Ean13, RCN_REGION),
        ];
        let sent = report(&twice, RetailMode::Mode1).unwrap();
        assert_eq!(
            sent.restricted_circulation,
            [
                rcn(0, RestrictedCirculation::Region, RCN_REGION),
                rcn(1, RestrictedCirculation::Region, RCN_REGION),
            ]
        );
    }

    #[test]
    fn a_restricted_circulation_number_under_an_ai_is_neither_packed_nor_set_aside() {
        // GS1 General Specifications 1.2.2.2.1: no AI may carry one, so a
        // DataBar, an ITF-14, a GS1 Data Matrix or a Digital Link of it is
        // not conformant and sends nothing
        let databar = carrier(Symbology::DataBar, RCN_REGION_14, false);
        assert!(matches!(
            databar.payload,
            Payload::Gs1 {
                conformant: false,
                ..
            }
        ));
        let detections = [
            databar,
            carrier(Symbology::Itf, RCN_REGION_14, false),
            fnc1(Symbology::DataMatrix, &format!("01{RCN_REGION_14}")),
            plain(
                Symbology::QrCode,
                &format!("https://id.gs1.org/01/{RCN_REGION_14}"),
            ),
        ];
        for mode in [RetailMode::Mode1, RetailMode::Mode2, RetailMode::Mode3] {
            assert_eq!(
                report(&detections, mode),
                Some(retail_report(mode, Vec::new())),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn mode3_transmits_every_member_under_the_label_of_its_pack() {
        // two items and an RCN: each pack's members in detection order, as
        // mode 2 sends a source, the pack's source and data those of mode 2
        let detections = [
            retail(Symbology::Ean13, EAN),
            plain(Symbology::DataMatrix, OTHER_LINK),
            retail(Symbology::Ean8, RCN_COMPANY),
            fnc1(Symbology::DataMatrix, MATRIX_DATA),
            carrier(Symbology::DataBarExpanded, EXPANDED_LOT, false),
            carrier(Symbology::Itf, ITF_14, false),
        ];
        let sent = report(&detections, RetailMode::Mode3).unwrap();
        let first = RetailPack {
            label: Some("00000001".to_owned()),
            transmissions: vec![
                transmitted(0, TransmitSyntax::Plain, EAN),
                sent_member(3, MATRIX_DATA),
                sent_member(4, "010950600013435210L4827"),
            ],
            ..with_ean(expected(
                GTIN,
                &[0, 3, 4],
                3,
                TransmitSyntax::ElementString,
                MATRIX_DATA,
            ))
        };
        let other = RetailPack {
            label: Some("00000002".to_owned()),
            transmissions: vec![sent_member(1, "0109506000134369")],
            ..expected(
                OTHER_GTIN,
                &[1],
                1,
                TransmitSyntax::ElementString,
                "0109506000134369",
            )
        };
        let itf = RetailPack {
            label: Some("00000003".to_owned()),
            transmissions: vec![transmitted(5, TransmitSyntax::Plain, ITF_14)],
            ..expected(ITF_14, &[5], 5, TransmitSyntax::Plain, ITF_14)
        };
        let company = RetailRestricted {
            label: Some("00000004".to_owned()),
            ..rcn(2, RestrictedCirculation::Company, RCN_COMPANY)
        };
        assert_eq!(
            sent,
            RetailReport {
                restricted_circulation: vec![company],
                ..retail_report(RetailMode::Mode3, vec![first, other, itf])
            }
        );
        // modes 1 and 2 carry neither label nor transmissions, and mode 2
        // picks the same source and data as mode 3
        let two = report(&detections, RetailMode::Mode2).unwrap();
        for (pack, three) in two.packs.iter().zip(&sent.packs) {
            assert_eq!(pack.label, None);
            assert_eq!(pack.transmissions, Vec::new());
            assert_eq!(
                (pack.source, pack.syntax, &pack.data),
                (three.source, three.syntax, &three.data)
            );
        }
        assert_eq!(two.restricted_circulation[0].label, None);
        // the same detections give the same labels
        assert_eq!(report(&detections, RetailMode::Mode3), Some(sent));
    }

    #[test]
    fn a_label_is_the_rank_zero_filled_to_eight_digits() {
        assert_eq!(label(1), "00000001");
        assert_eq!(label(12), "00000012");
        assert_eq!(label(99_999_999), "99999999");
    }

    #[test]
    fn the_retail_block_is_absent_when_off_and_written_as_the_contract_says() {
        let mut scan = crate::ScanReport::empty();
        let off = serde_json::to_value(&scan).unwrap();
        assert_eq!(off.get("retail"), None);
        let detections = [
            plain(Symbology::QrCode, LINK),
            retail(Symbology::Ean13, EAN),
        ];
        scan.retail = report(&detections, RetailMode::Mode2);
        let on = serde_json::to_value(&scan).unwrap();
        assert_eq!(
            on["retail"],
            serde_json::json!({
                "mode": "mode2",
                "gtin_conflict": false,
                "packs": [{
                    "gtin": "09506000134352",
                    "gtin_native": "9506000134352",
                    "members": [0, 1],
                    "source": 0,
                    "syntax": "element_string",
                    "data": "010950600013435210L4827\u{1d}17271231",
                }],
            })
        );
        // the report reads back to the same value
        let back: crate::ScanReport = serde_json::from_value(on.clone()).unwrap();
        assert_eq!(back.retail, scan.retail);
        // the other keys are those of the report without the option
        let mut without = on;
        assert!(without.as_object_mut().unwrap().remove("retail").is_some());
        assert_eq!(without, off);
        // conflicts, when there are some, and the plain syntax
        let pack = RetailPack {
            conflicts: vec!["AI (10) differs".to_owned()],
            ..expected(GTIN, &[0], 0, TransmitSyntax::Plain, GTIN)
        };
        assert_eq!(
            serde_json::to_value(&pack).unwrap(),
            serde_json::json!({
                "gtin": "09506000134352",
                "members": [0],
                "source": 0,
                "syntax": "plain",
                "data": "09506000134352",
                "conflicts": ["AI (10) differs"],
            })
        );
        // mode 3 with an RCN set aside: the labels, the transmissions and
        // the set-aside list, which modes 1 and 2 write too
        let detections = [
            plain(Symbology::QrCode, LINK),
            retail(Symbology::Ean13, RCN_REGION),
            retail(Symbology::Ean13, EAN),
        ];
        scan.retail = report(&detections, RetailMode::Mode3);
        let three = serde_json::to_value(&scan).unwrap();
        assert_eq!(
            three["retail"],
            serde_json::json!({
                "mode": "mode3",
                "gtin_conflict": false,
                "packs": [{
                    "gtin": "09506000134352",
                    "gtin_native": "9506000134352",
                    "members": [0, 2],
                    "source": 0,
                    "syntax": "element_string",
                    "data": "010950600013435210L4827\u{1d}17271231",
                    "label": "00000001",
                    "transmissions": [
                        {
                            "source": 0,
                            "syntax": "element_string",
                            "data": "010950600013435210L4827\u{1d}17271231",
                        },
                        { "source": 2, "syntax": "plain", "data": "9506000134352" },
                    ],
                }],
                "restricted_circulation": [{
                    "source": 1,
                    "scope": "region",
                    "data": "2012345000001",
                    "label": "00000002",
                }],
            })
        );
        let back: crate::ScanReport = serde_json::from_value(three).unwrap();
        assert_eq!(back.retail, scan.retail);
        scan.retail = report(&detections, RetailMode::Mode1);
        assert_eq!(
            serde_json::to_value(&scan).unwrap()["retail"]["restricted_circulation"],
            serde_json::json!([{ "source": 1, "scope": "region", "data": "2012345000001" }])
        );
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn gs1_data_in_a_qr_code_or_a_data_matrix_is_a_gs1_2d_symbol_and_nothing_else_is() {
        // what completes a retail walk after its pyramid (spec/07 property
        // 2): GS1 data in either 2D carrier, conformant or not
        let gs1 = [
            fnc1(Symbology::DataMatrix, MATRIX_DATA),
            fnc1(Symbology::QrCode, MATRIX_DATA),
            plain(Symbology::DataMatrix, LINK),
            plain(Symbology::QrCode, LINK),
            // GS1 syntax without FNC1 in first position (sniffed)
            plain(Symbology::DataMatrix, GTIN_DATA),
        ];
        let others = [
            retail(Symbology::Ean13, EAN),
            carrier(Symbology::DataBar, GTIN, false),
            carrier(Symbology::Itf, ITF_14, false),
            fnc1(Symbology::Code128, MATRIX_DATA),
            plain(Symbology::Aztec, LINK),
            plain(Symbology::DataMatrix, URL),
            plain(Symbology::QrCode, "INT-4827-A"),
        ];
        for (detections, gs1_2d_symbol) in [(&gs1[..], true), (&others[..], false)] {
            for detection in detections {
                let (symbology, payload) = (detection.symbology, &detection.payload);
                let context = format!("{symbology:?} {payload:?}");
                assert_eq!(gs1_2d(symbology, payload), gs1_2d_symbol, "{context}");
            }
        }
    }

    /// The one content of an engine read of `raw` by `symbology` with its
    /// FNC1 at `position`, as a walk reconciles it.
    #[cfg(feature = "engine-rxing")]
    fn reconciled(symbology: Symbology, raw: &str, position: content::Fnc1) -> Reconciled {
        use crate::engine::reconcile::{Rank, Read, reconcile};
        use crate::report::EngineKind;
        let key = content::ContentKey {
            raw: raw.as_bytes().to_vec(),
            eci: content::EciEvidence::Unobserved,
            fnc1: position,
        };
        let rank = Rank {
            attempt: 0,
            source: 0,
            index: 0,
        };
        let read = Read::new(symbology, key, Some(EngineKind::Rxing), rank);
        let mut contents = reconcile(vec![read]);
        assert_eq!(contents.len(), 1, "{symbology:?} {raw}");
        contents.pop().unwrap()
    }

    #[cfg(feature = "engine-rxing")]
    #[test]
    fn a_retail_mode_completes_the_pyramid_after_a_gs1_2d_read_only() {
        use crate::engine::content::Fnc1;
        let matrix = reconciled(Symbology::DataMatrix, MATRIX_DATA, Fnc1::First);
        let link = reconciled(Symbology::DataMatrix, LINK, Fnc1::None);
        let url = reconciled(Symbology::DataMatrix, URL, Fnc1::None);
        let ean = reconciled(Symbology::Ean13, EAN, Fnc1::None);
        let reads = [(matrix, true), (link, true), (url, false), (ean, false)];
        // off, the default, never completes: the walk is the one without
        // the option
        let mut config = ScanConfig::full();
        for (read, _) in &reads {
            let text = String::from_utf8_lossy(&read.key.raw);
            assert!(!completes(read, &config), "off {text}");
        }
        for mode in [RetailMode::Mode1, RetailMode::Mode2] {
            config.retail = mode;
            for (read, gs1) in &reads {
                let text = String::from_utf8_lossy(&read.key.raw);
                assert_eq!(completes(read, &config), *gs1, "{mode:?} {text}");
            }
        }
    }

    /// The symbols the property draws from, each with the GTIN it joins a
    /// pack with (`None`: it joins none).
    fn pool(pick: usize) -> (Detection, Option<&'static str>) {
        match pick {
            0 => (retail(Symbology::Ean13, EAN), Some(GTIN)),
            1 => (plain(Symbology::QrCode, LINK), Some(GTIN)),
            2 => (fnc1(Symbology::DataMatrix, MATRIX_DATA), Some(GTIN)),
            3 => (retail(Symbology::Ean13, "9506000134369"), Some(OTHER_GTIN)),
            4 => (plain(Symbology::DataMatrix, OTHER_LINK), Some(OTHER_GTIN)),
            5 => (plain(Symbology::QrCode, URL), None),
            6 => (plain(Symbology::DataMatrix, "INT-4827-A"), None),
            7 => (plain(Symbology::QrCode, GTIN_DATA), None),
            8 => (retail(Symbology::Ean13, RCN_REGION), None),
            _ => (retail(Symbology::Ean8, RCN_COMPANY), None),
        }
    }

    /// Whether the pool's detection `pick` is an RCN that is set aside.
    fn is_rcn(pick: usize) -> bool {
        pick >= 8
    }

    proptest::proptest! {
        #[test]
        fn packs_partition_the_members_by_gtin(
            picks in proptest::collection::vec(0..10_usize, 0..=16),
            mode in proptest::sample::select(vec![
                RetailMode::Mode1,
                RetailMode::Mode2,
                RetailMode::Mode3,
            ]),
        ) {
            let rcns: Vec<u32> = picks
                .iter()
                .zip(0_u32..)
                .filter_map(|(&pick, index)| is_rcn(pick).then_some(index))
                .collect();
            let (detections, gtins): (Vec<Detection>, Vec<Option<&str>>) =
                picks.into_iter().map(pool).unzip();
            let sent = report(&detections, mode).expect("a mode reports");
            proptest::prop_assert_eq!(sent.mode, mode);
            // every member once, nothing else
            let mut listed: Vec<u32> =
                sent.packs.iter().flat_map(|pack| pack.members.clone()).collect();
            listed.sort_unstable();
            let members: Vec<u32> = gtins
                .iter()
                .zip(0_u32..)
                .filter_map(|(gtin, index)| gtin.map(|_| index))
                .collect();
            proptest::prop_assert_eq!(listed, members);
            // one GTIN per pack, its own; packs in the order of their first
            // member, members ascending, the source one of them
            let mut firsts = Vec::new();
            for pack in &sent.packs {
                proptest::prop_assert!(pack.members.windows(2).all(|pair| pair[0] < pair[1]));
                proptest::prop_assert!(pack.members.contains(&pack.source));
                for &index in &pack.members {
                    let index = usize::try_from(index).unwrap();
                    proptest::prop_assert_eq!(gtins[index], Some(pack.gtin.as_str()));
                }
                firsts.push(pack.members[0]);
            }
            proptest::prop_assert!(firsts.windows(2).all(|pair| pair[0] < pair[1]));
            proptest::prop_assert_eq!(sent.gtin_conflict, sent.packs.len() > 1);
            // the pool's members of one GTIN agree, and its other GTIN states
            // no attribute: no pack holds a conflict, whatever the mode
            for pack in &sent.packs {
                proptest::prop_assert_eq!(&pack.conflicts, &Vec::<String>::new());
            }
            // every RCN set aside, in detection order, and nothing else
            let set_aside: Vec<u32> =
                sent.restricted_circulation.iter().map(|rcn| rcn.source).collect();
            proptest::prop_assert_eq!(set_aside, rcns);
            // mode 3 labels the packs then the RCNs 1, 2, 3...; each pack
            // transmits each of its members once, in order
            let labels: Vec<Option<String>> = sent
                .packs
                .iter()
                .map(|pack| pack.label.clone())
                .chain(sent.restricted_circulation.iter().map(|rcn| rcn.label.clone()))
                .collect();
            let three = mode == RetailMode::Mode3;
            let expected: Vec<Option<String>> = (1..=labels.len())
                .map(|rank| three.then(|| format!("{rank:08}")))
                .collect();
            proptest::prop_assert_eq!(labels, expected);
            for pack in &sent.packs {
                let sources: Vec<u32> =
                    pack.transmissions.iter().map(|sent| sent.source).collect();
                let members = if three { pack.members.clone() } else { Vec::new() };
                proptest::prop_assert_eq!(sources, members);
            }
        }
    }
}
