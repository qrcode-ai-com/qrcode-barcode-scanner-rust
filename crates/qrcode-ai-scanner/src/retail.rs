//! GS1 retail transmit modes (spec/01 § Retail, spec/02 § Retail transmit
//! mode): the GS1 symbols of one image grouped into one pack per GTIN-14, and
//! for each pack the data a point-of-sale scanner in the selected mode
//! transmits. The packs read the published detections only. The walk asks
//! `completes` whether a pyramid read sends it over the image at input
//! resolution, so that the packs miss no narrow symbol the downscale erased
//! (spec/07 property 2).

use std::cmp::Reverse;

#[cfg(feature = "engine-rxing")]
use crate::engine::{content, reconcile::Reconciled};
use crate::gs1::{self, Gs1Element};
#[cfg(feature = "engine-rxing")]
use crate::ladder::{self, ScanConfig};
use crate::payload::Payload;
use crate::report::{Detection, RetailMode, RetailPack, RetailReport, Symbology, TransmitSyntax};

/// What a point-of-sale host receives for each item of `detections` under
/// `mode`. `None` under [`RetailMode::Off`]: the report carries no `retail`
/// key.
pub(crate) fn report(detections: &[Detection], mode: RetailMode) -> Option<RetailReport> {
    if mode == RetailMode::Off {
        return None;
    }
    let packs: Vec<RetailPack> = items(detections)
        .iter()
        .filter_map(|(_, members)| pack(members, mode))
        .collect();
    Some(RetailReport {
        mode,
        gtin_conflict: packs.len() > 1,
        packs,
    })
}

/// A detection that joins a pack: conformant GS1 data that carries a GTIN.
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

/// The detection at `index` as a pack member. `None` for anything but
/// conformant GS1 data with a GTIN: a URL, text, GS1 syntax without FNC1 in
/// first position, FNC1 data or a Digital Link in a symbology that does not
/// carry it, a compressed Digital Link URI, a `DataBar` known to continue in
/// an unread 2D component.
fn member(index: u32, detection: &Detection) -> Option<Member<'_>> {
    let (gtin, elements, link) = match &detection.payload {
        Payload::Gs1 {
            elements,
            gtin: Some(gtin),
            conformant: true,
            ..
        } => (gtin, elements, None),
        Payload::Gs1DigitalLink {
            elements,
            gtin: Some(gtin),
            conformant: true,
            element_string: Some(link),
            ..
        } => (gtin, elements, Some(link.as_str())),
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

/// The pack of one item's `members` under `mode` (mode 1 or mode 2); `None`
/// only for an item without a member, which [`items`] never makes.
fn pack(members: &[Member<'_>], mode: RetailMode) -> Option<RetailPack> {
    let first = members.first()?;
    let (source, syntax, data) = if mode == RetailMode::Mode2 {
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
    Some(RetailPack {
        gtin: first.gtin.to_owned(),
        gtin_native: members.iter().find_map(native_gtin).map(str::to_owned),
        members: members.iter().map(|m| m.index).collect(),
        source: source.index,
        syntax,
        data,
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

/// The GTIN of an EAN/UPC member at the length of its symbol: its GTIN-14
/// without the zeros that pad it, one for an EAN-13, two for a UPC-A or a
/// UPC-E (whose GTIN is its UPC-A expansion), six for an EAN-8. `None` for
/// any other symbology.
fn native_gtin<'a>(member: &Member<'a>) -> Option<&'a str> {
    let padding = match member.symbology {
        Symbology::Ean13 => 1,
        Symbology::UpcA | Symbology::UpcE => 2,
        Symbology::Ean8 => 6,
        _ => return None,
    };
    member.gtin.get(padding..)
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
    use crate::payload;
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
            conflicts: Vec::new(),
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
        ] {
            assert_eq!(mode.name(), name);
            assert_eq!(RetailMode::from_name(name).unwrap(), mode);
        }
        assert_eq!(RetailMode::default(), RetailMode::Off);
        for name in ["", "mode3", "Mode1", "MODE2", "1", "mode 1"] {
            let error = RetailMode::from_name(name).unwrap_err();
            assert_eq!(error.code(), "QRS-006");
            match error {
                crate::ScanError::InvalidOption { option, reason } => {
                    assert_eq!(option, "retail");
                    assert_eq!(
                        reason,
                        format!("unknown retail mode `{name}`; expected off | mode1 | mode2")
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
            _ => (plain(Symbology::QrCode, GTIN_DATA), None),
        }
    }

    proptest::proptest! {
        #[test]
        fn packs_partition_the_members_by_gtin(
            picks in proptest::collection::vec(0..8_usize, 0..=16),
            mode2 in proptest::bool::ANY,
        ) {
            let (detections, gtins): (Vec<Detection>, Vec<Option<&str>>) =
                picks.into_iter().map(pool).unzip();
            let mode = if mode2 { RetailMode::Mode2 } else { RetailMode::Mode1 };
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
        }
    }
}
