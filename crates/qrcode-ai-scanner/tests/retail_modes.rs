//! The GS1 retail transmit modes on committed images: the `retail` block a
//! scan in mode 1, 2 and 3 reports for retail and symbology fixtures, and on
//! drawn images, an EAN-13 that carries a Restricted Circulation Number
//! (spec/01 § Retail, spec/02 § Retail transmit mode).
//!
//! Each expected pack names its members and source by symbology and text;
//! they are resolved to indexes in the scan's own detections, so the
//! expectations do not depend on the order the walk publishes them in.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{
    ImageInput, RetailMode, ScanProfile, ScanReport, Scanner, ScoreDepth,
};
use serde_json::Value;

/// A committed fixture's bytes.
fn fixture(rel: &str) -> Vec<u8> {
    let path = format!("{}/../../fixtures/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("missing fixture {path}: {e}"))
}

/// A frame-profile scan of the fixture `rel` in `mode`, with no budget and
/// no score: the verdict is about what is read and sent, and a budget cut
/// would make it flaky.
fn scan(rel: &str, mode: RetailMode) -> ScanReport {
    scan_bytes(&fixture(rel), mode)
}

/// [`scan`] of encoded image bytes.
fn scan_bytes(png: &[u8], mode: RetailMode) -> ScanReport {
    let mut config = ScanProfile::Frame.config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    config.retail = mode;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::encoded(png))
        .unwrap()
}

/// The odd-parity (L) code of each digit of an EAN-13 symbol; the R code is
/// its complement and the even-parity (G) code its reversed complement.
const L: [&str; 10] = [
    "0001101", "0011001", "0010011", "0111101", "0100011", "0110001", "0101111", "0111011",
    "0110111", "0001011",
];

/// The 95 modules of the EAN-13 symbol of the 13 digits `ean` (`true` = bar).
fn ean13_modules(ean: &str) -> Vec<bool> {
    const PARITY: [&str; 10] = [
        "LLLLLL", "LLGLGG", "LLGGLG", "LLGGGL", "LGLLGG", "LGGLLG", "LGGGLL", "LGLGLG", "LGLGGL",
        "LGGLGL",
    ];
    let right = |d: usize| -> String {
        L[d].chars()
            .map(|c| if c == '0' { '1' } else { '0' })
            .collect()
    };
    let all: Vec<usize> = ean.bytes().map(|b| usize::from(b - b'0')).collect();
    let mut bits = String::from("101");
    for (parity, &d) in PARITY[all[0]].chars().zip(&all[1..7]) {
        if parity == 'L' {
            bits.push_str(L[d]);
        } else {
            bits.extend(right(d).chars().rev());
        }
    }
    bits.push_str("01010");
    for &d in &all[7..] {
        bits.push_str(&right(d));
    }
    bits.push_str("101");
    bits.chars().map(|c| c == '1').collect()
}

/// A white canvas holding, one under the other, the EAN-13 symbols of
/// `eans` (3 px a module, 90 px tall) and the QR Codes of `links` (6 px a
/// module), each with a wide quiet zone, as PNG bytes.
fn drawn(eans: &[&str], links: &[&str]) -> Vec<u8> {
    const MODULE: u32 = 3;
    const MARGIN: u32 = 48;
    let mut parts: Vec<image::GrayImage> = Vec::new();
    for ean in eans {
        let modules = ean13_modules(ean);
        let width = u32::try_from(modules.len()).unwrap() * MODULE;
        let bars = image::GrayImage::from_fn(width, 90, |x, _| {
            let bar = modules[usize::try_from(x / MODULE).unwrap()];
            image::Luma([if bar { 0 } else { 255 }])
        });
        parts.push(bars);
    }
    for link in links {
        let qr = qrcode::QrCode::new(link.as_bytes())
            .unwrap()
            .render::<image::Luma<u8>>()
            .module_dimensions(6, 6)
            .build();
        parts.push(qr);
    }
    let width = parts.iter().map(image::GrayImage::width).max().unwrap() + 2 * MARGIN;
    let height = parts.iter().map(|part| part.height() + MARGIN).sum::<u32>() + MARGIN;
    let mut canvas = image::GrayImage::from_pixel(width, height, image::Luma([255]));
    let mut y = MARGIN;
    for part in &parts {
        image::imageops::replace(&mut canvas, part, i64::from(MARGIN), i64::from(y));
        y += part.height() + MARGIN;
    }
    let mut bytes = Vec::new();
    canvas
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

/// The key of each detection of `report`, in order: `symbology:text`.
fn keys(report: &ScanReport) -> Vec<String> {
    report
        .detections
        .iter()
        .map(|d| format!("{}:{}", d.symbology.name(), d.content.text))
        .collect()
}

/// The index of the detection named by `key` among `read`.
#[track_caller]
fn index(read: &[String], key: &Value) -> u64 {
    let key = key.as_str().expect("a detection is named by its key");
    let Some(position) = read.iter().position(|k| k == key) else {
        panic!("{key} is not read: {read:?}");
    };
    u64::try_from(position).unwrap()
}

/// The `retail` block a scan in `mode` must report: `packs` with their
/// member and source keys replaced by indexes in `report.detections`,
/// members ascending and packs in the order of their first member.
#[track_caller]
fn expected(report: &ScanReport, mode: &str, packs: &[Value]) -> Value {
    let read = keys(report);
    let mut packs = packs.to_vec();
    for pack in &mut packs {
        let source = index(&read, &pack["source"]);
        let mut members: Vec<u64> = pack["members"]
            .as_array()
            .expect("members is an array")
            .iter()
            .map(|key| index(&read, key))
            .collect();
        members.sort_unstable();
        pack["source"] = source.into();
        pack["members"] = members.into();
    }
    packs.sort_by_key(|pack| pack["members"][0].as_u64());
    let conflict = packs.len() > 1;
    serde_json::json!({ "mode": mode, "gtin_conflict": conflict, "packs": packs })
}

/// Scans `rel` in mode 1, 2 and 3 and holds each `retail` block to the
/// packs expected in that mode, mode 3 to mode 2's packs, each with its
/// label and each member sent ([`assert_mode3`]). Returns the mode 1 report.
#[track_caller]
fn assert_modes(rel: &str, mode1: &[Value], mode2: &[Value]) -> ScanReport {
    let two = scan(rel, RetailMode::Mode2);
    let sent = serde_json::to_value(&two.retail).unwrap();
    assert_eq!(sent, expected(&two, "mode2", mode2), "{rel} mode2");
    assert_mode3(rel, mode2);
    let one = scan(rel, RetailMode::Mode1);
    let sent = serde_json::to_value(&one.retail).unwrap();
    assert_eq!(sent, expected(&one, "mode1", mode1), "{rel} mode1");
    one
}

/// Scans `rel` in mode 3: mode 2's `packs`, each with its label (its rank,
/// zero-filled) and one transmission per member, in member order, each the
/// data mode 2 would send of it, the source's being the pack's own.
#[track_caller]
fn assert_mode3(rel: &str, mode2: &[Value]) {
    let three = scan(rel, RetailMode::Mode3);
    let sent = serde_json::to_value(&three.retail).unwrap();
    let mut want = expected(&three, "mode3", mode2);
    let read = keys(&three);
    for (rank, pack) in want["packs"].as_array_mut().unwrap().iter_mut().enumerate() {
        pack["label"] = format!("{:08}", rank + 1).into();
        let transmissions: Vec<Value> = pack["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|member| {
                let at = usize::try_from(member.as_u64().unwrap()).unwrap();
                let (syntax, data) = if *member == pack["source"] {
                    (pack["syntax"].clone(), pack["data"].clone())
                } else {
                    member_sent(&read[at])
                };
                serde_json::json!({"source": member, "syntax": syntax, "data": data})
            })
            .collect();
        pack["transmissions"] = transmissions.into();
    }
    assert_eq!(sent, want, "{rel} mode3");
}

/// What mode 2 sends of the detection `key` (`symbology:text`) that is no
/// pack's source in these fixtures: an EAN/UPC symbol its digits as read
/// (a UPC-E its UPC-A expansion is not needed here), an ITF-14 its digits.
#[track_caller]
fn member_sent(key: &str) -> (Value, Value) {
    let (symbology, text) = key.split_once(':').unwrap();
    assert!(
        ["ean13", "ean8", "upc_a", "itf"].contains(&symbology),
        "{key}: a 2D or element string member here is always the source"
    );
    ("plain".into(), text.into())
}

/// A pack of one GTIN with no EAN/UPC member, its members and source named
/// by key.
fn pack(gtin: &str, members: &[&str], source: &str, sent: (&str, &str)) -> Value {
    let (syntax, data) = sent;
    serde_json::json!({
        "gtin": gtin,
        "members": members,
        "source": source,
        "syntax": syntax,
        "data": data,
    })
}

/// [`pack`] with the GTIN at the length of its EAN/UPC member.
fn with_native(mut pack: Value, native: &str) -> Value {
    pack["gtin_native"] = native.into();
    pack
}

#[test]
fn a_upc_a_and_a_gs1_data_matrix_on_one_item_are_one_pack() {
    // the suite's test 31: the item's GTIN in its UPC-A, and its GTIN,
    // expiry, lot and serial in its GS1 DataMatrix. Mode 1 sends the
    // UPC-A's 12 digits, mode 2 the Data Matrix's element string, a GS
    // after the lot that the serial follows
    let gtin = "00036000291452";
    let upc = "upc_a:036000291452";
    let matrix = "data_matrix:01000360002914521727123110L4827\u{1d}21S1001";
    let data = "01000360002914521727123110L4827\u{1d}21S1001";
    let members = [upc, matrix];
    let one = pack(gtin, &members, upc, ("plain", "036000291452"));
    let two = pack(gtin, &members, matrix, ("element_string", data));
    let report = assert_modes(
        "retail/r31-upca-gs1dm-full.png",
        &[with_native(one, "036000291452")],
        &[with_native(two, "036000291452")],
    );
    assert_eq!(report.detections.len(), 2);
}

#[test]
fn an_ean13_and_a_data_matrix_digital_link_on_one_item_are_one_pack() {
    // the suite's test 30: mode 2 converts the link to its element string
    let gtin = "09506000134352";
    let ean = "ean13:9506000134352";
    let matrix = "data_matrix:https://id.gs1.org/01/09506000134352";
    let members = [ean, matrix];
    let one = pack(gtin, &members, ean, ("plain", "9506000134352"));
    let data = "0109506000134352";
    let two = pack(gtin, &members, matrix, ("element_string", data));
    assert_modes(
        "retail/r30-ean13-dm-dl.png",
        &[with_native(one, "9506000134352")],
        &[with_native(two, "9506000134352")],
    );
}

#[test]
fn a_2d_symbol_alone_sends_its_gtin_14_or_its_element_string() {
    let gtin = "09506000134352";
    // a GS1 DataMatrix with a lot (FNC1 in first position, `]d2`)
    let matrix = "data_matrix:010950600013435210AB12";
    let data = "010950600013435210AB12";
    assert_modes(
        "symbology/datamatrix-gs1-fnc1.png",
        &[pack(gtin, &[matrix], matrix, ("plain", gtin))],
        &[pack(gtin, &[matrix], matrix, ("element_string", data))],
    );
    // a QR Code Digital Link of the GTIN alone (the suite's test 05)
    let link = "qr_code:https://id.gs1.org/01/09506000134352";
    let data = "0109506000134352";
    assert_modes(
        "retail/r05-qr-dl-gtin.png",
        &[pack(gtin, &[link], link, ("plain", gtin))],
        &[pack(gtin, &[link], link, ("element_string", data))],
    );
}

#[test]
fn a_linear_symbol_alone_sends_its_native_digits_or_its_element_string() {
    // GS1-128 with its variable lot first: mode 2 keeps the symbol's order
    // and puts a GS after the lot, which the GTIN follows
    let gtin = "09506000134352";
    let code = "code128:10ABC123\u{1d}010950600013435221SER42";
    let data = "10ABC123\u{1d}010950600013435221SER42";
    assert_modes(
        "symbology/gs1-128-lot-first.png",
        &[pack(gtin, &[code], code, ("plain", gtin))],
        &[pack(gtin, &[code], code, ("element_string", data))],
    );
    // an ITF-14 sends its 14 digits in both modes
    let itf = "itf:15400141288763";
    let sent = ("plain", "15400141288763");
    let packs = [pack("15400141288763", &[itf], itf, sent)];
    assert_modes("symbology/itf14.png", &packs, &packs);
    // a UPC-E sends the 12 digits of its UPC-A expansion in both modes (the
    // suite's test 09)
    let upc = "upc_e:01234565";
    let sent = ("plain", "012345000065");
    let expansion = with_native(pack("00012345000065", &[upc], upc, sent), "012345000065");
    let packs = [expansion];
    assert_modes("symbology/upce.png", &packs, &packs);
}

#[test]
fn two_gtins_in_one_image_are_two_packs_and_a_gtin_conflict() {
    // the suite's test 35: an EAN-13 beside a Digital Link of another GTIN
    let ean = "ean13:9506000134352";
    let link = "qr_code:https://id.gs1.org/01/09506000134369/10/L4827/21/S1001?17=271231";
    let item = "09506000134369";
    let data = "010950600013436910L4827\u{1d}21S1001\u{1d}17271231";
    let sent = ("plain", "9506000134352");
    let linear = with_native(pack("09506000134352", &[ean], ean, sent), "9506000134352");
    assert_modes(
        "retail/r35-ean13-qr-dl-other-gtin.png",
        &[pack(item, &[link], link, ("plain", item)), linear.clone()],
        &[pack(item, &[link], link, ("element_string", data)), linear],
    );
}

#[test]
fn a_symbol_beside_the_item_that_carries_no_gs1_data_is_never_a_member() {
    // the suite's test 33: a Data Matrix of a plain text beside an EAN-13
    // and a QR Code Digital Link of one item
    let gtin = "09506000134352";
    let ean = "ean13:9506000134352";
    let link = "qr_code:https://id.gs1.org/01/09506000134352/10/L4827/21/S1001?17=271231";
    let data = "010950600013435210L4827\u{1d}21S1001\u{1d}17271231";
    let members = [ean, link];
    let one = pack(gtin, &members, ean, ("plain", "9506000134352"));
    let two = pack(gtin, &members, link, ("element_string", data));
    let report = assert_modes(
        "retail/r33-ean13-qr-dl-dm-not-gs1.png",
        &[with_native(one, "9506000134352")],
        &[with_native(two, "9506000134352")],
    );
    // every detection stays published, the Data Matrix included
    let read = keys(&report);
    assert_eq!(read.len(), 3, "{read:?}");
    let text = "data_matrix:INT-4827-A".to_owned();
    assert!(read.contains(&text), "{read:?}");
}

#[test]
fn symbols_that_are_no_conformant_gs1_data_send_nothing() {
    for rel in [
        // GS1 element syntax without FNC1 in first position
        "symbology/datamatrix-gs1.png",
        // GS1 data whose expiry has a month 13
        "symbology/d6-date-month-13.png",
        // FNC1 data in Aztec Code, which is no GS1 carrier
        "symbology/d7-aztec-fnc1.png",
        // a Digital Link in Code 128, which is no Digital Link carrier
        "symbology/d8-code128-digital-link.png",
        // a plain text and a URL (the suite's tests 11 and 12)
        "retail/r11-dm-not-gs1.png",
        "retail/r12-qr-url.png",
    ] {
        let report = assert_modes(rel, &[], &[]);
        assert_eq!(report.detections.len(), 1, "{rel}: the symbol is read");
    }
}

#[test]
fn a_digital_link_with_a_sign_to_percent_encode_is_sent_and_one_with_a_wrong_date_is_not() {
    // the lot `A+B` written as it is, where the URI must write `A%2BB`: an
    // issue of the URI's form, and the item is sent
    let link = "https://example.com/01/09506000134352/10/A+B?17=271231";
    let report = scan_bytes(&drawn(&[], &[link]), RetailMode::Mode2);
    assert_eq!(keys(&report), [format!("qr_code:{link}")]);
    let payload = serde_json::to_value(&report.detections[0].payload).unwrap();
    assert_eq!(payload["conformant"], false);
    assert_eq!(
        payload["issues"],
        serde_json::json!([
            "AI (10) value 'A+B': the URI must percent-encode '+' as '%2B' (DL URI Syntax 1.7.0 §4.2)"
        ])
    );
    assert_eq!(
        serde_json::to_value(&report.retail).unwrap(),
        serde_json::json!({
            "mode": "mode2",
            "gtin_conflict": false,
            "packs": [{
                "gtin": "09506000134352",
                "members": [0],
                "source": 0,
                "syntax": "element_string",
                "data": "010950600013435210A+B\u{1d}17271231",
            }],
        })
    );
    // the same link with a month 13: an issue of the GS1 data, and nothing is sent
    let link = "https://example.com/01/09506000134352/10/A+B?17=271331";
    let report = scan_bytes(&drawn(&[], &[link]), RetailMode::Mode2);
    assert_eq!(keys(&report), [format!("qr_code:{link}")]);
    assert_eq!(
        serde_json::to_value(&report.retail).unwrap(),
        serde_json::json!({"mode": "mode2", "gtin_conflict": false, "packs": []})
    );
}

#[test]
fn off_is_every_profile_default_and_adds_no_key() {
    for profile in [ScanProfile::Full, ScanProfile::Fast, ScanProfile::Frame] {
        assert_eq!(profile.config().retail, RetailMode::Off);
    }
    let rel = "retail/r33-ean13-qr-dl-dm-not-gs1.png";
    let off = scan(rel, RetailMode::Off);
    assert_eq!(off.retail, None);
    let wire = serde_json::to_value(&off).unwrap();
    assert!(wire.get("retail").is_none(), "{wire}");
    // its QR Code already completes the walk: a mode changes no detection
    let detections = serde_json::to_value(&off.detections).unwrap();
    for mode in [RetailMode::Mode1, RetailMode::Mode2, RetailMode::Mode3] {
        let report = scan(rel, mode);
        let read = serde_json::to_value(&report.detections).unwrap();
        assert_eq!(read, detections, "{mode:?}");
        assert_eq!(report.trace.budget_exhausted, Some(false), "{mode:?}");
    }
}

/// An EAN-13 Restricted Circulation Number for use within a geographic
/// region (GS1 Prefix 20), and a second one (GS1 Prefix 22).
const RCN: &str = "2012345000001";
const OTHER_RCN: &str = "2246800001238";

#[test]
fn an_rcn_linear_and_a_gtin_2d_symbol_are_one_pack_and_one_number_set_aside() {
    // an item dual-marked while its retailer moves from RCNs to GTINs: its
    // RCN in an EAN-13, its GTIN and net weight in a QR Code Digital Link.
    // The RCN joins no pack and sets no gtin_conflict, in every mode
    let link = "https://id.gs1.org/01/09506000134352?3103=000500";
    let png = drawn(&[RCN], &[link]);
    let data = "01095060001343523103000500";
    for (mode, name) in [
        (RetailMode::Mode1, "mode1"),
        (RetailMode::Mode2, "mode2"),
        (RetailMode::Mode3, "mode3"),
    ] {
        let report = scan_bytes(&png, mode);
        let read = keys(&report);
        let ean = index(&read, &format!("ean13:{RCN}").into());
        let qr = index(&read, &format!("qr_code:{link}").into());
        assert_eq!(read.len(), 2, "{name}: {read:?}");
        let sent = match mode {
            RetailMode::Mode1 => ("plain", "09506000134352"),
            _ => ("element_string", data),
        };
        let mut pack = serde_json::json!({
            "gtin": "09506000134352",
            "members": [qr],
            "source": qr,
            "syntax": sent.0,
            "data": sent.1,
        });
        let mut rcn = serde_json::json!({"source": ean, "scope": "region", "data": RCN});
        if mode == RetailMode::Mode3 {
            pack["label"] = "00000001".into();
            pack["transmissions"] =
                serde_json::json!([{"source": qr, "syntax": "element_string", "data": data}]);
            rcn["label"] = "00000002".into();
        }
        assert_eq!(
            serde_json::to_value(&report.retail).unwrap(),
            serde_json::json!({
                "mode": name,
                "gtin_conflict": false,
                "packs": [pack],
                "restricted_circulation": [rcn],
            }),
            "{name}"
        );
        // the EAN-13's payload names the scope and stays conformant
        let payload =
            serde_json::to_value(&report.detections[usize::try_from(ean).unwrap()].payload)
                .unwrap();
        assert_eq!(payload["restricted_circulation"], "region", "{name}");
        assert_eq!(payload["conformant"], true, "{name}");
        assert!(payload.get("digital_link").is_none(), "{name}: {payload}");
    }
}

#[test]
fn two_rcns_alone_give_no_pack_and_no_conflict() {
    let png = drawn(&[RCN, OTHER_RCN], &[]);
    for (mode, name) in [(RetailMode::Mode1, "mode1"), (RetailMode::Mode3, "mode3")] {
        let report = scan_bytes(&png, mode);
        let read = keys(&report);
        assert_eq!(read.len(), 2, "{name}: {read:?}");
        let mut set_aside: Vec<Value> = [RCN, OTHER_RCN]
            .iter()
            .map(|rcn| {
                let at = index(&read, &format!("ean13:{rcn}").into());
                serde_json::json!({"source": at, "scope": "region", "data": rcn})
            })
            .collect();
        set_aside.sort_by_key(|rcn| rcn["source"].as_u64());
        if mode == RetailMode::Mode3 {
            for (rank, rcn) in set_aside.iter_mut().enumerate() {
                rcn["label"] = format!("{:08}", rank + 1).into();
            }
        }
        assert_eq!(
            serde_json::to_value(&report.retail).unwrap(),
            serde_json::json!({
                "mode": name,
                "gtin_conflict": false,
                "packs": [],
                "restricted_circulation": set_aside,
            }),
            "{name}"
        );
    }
}
