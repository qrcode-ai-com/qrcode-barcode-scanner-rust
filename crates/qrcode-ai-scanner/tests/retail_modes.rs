//! The GS1 retail transmit modes on committed images: the `retail` block a
//! scan in mode 1 and in mode 2 reports for retail and symbology fixtures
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
    let mut config = ScanProfile::Frame.config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    config.retail = mode;
    let png = fixture(rel);
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::encoded(&png))
        .unwrap()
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

/// Scans `rel` in mode 1 and in mode 2 and holds each `retail` block to the
/// packs expected in that mode. Returns the mode 1 report.
#[track_caller]
fn assert_modes(rel: &str, mode1: &[Value], mode2: &[Value]) -> ScanReport {
    let two = scan(rel, RetailMode::Mode2);
    let sent = serde_json::to_value(&two.retail).unwrap();
    assert_eq!(sent, expected(&two, "mode2", mode2), "{rel} mode2");
    let one = scan(rel, RetailMode::Mode1);
    let sent = serde_json::to_value(&one.retail).unwrap();
    assert_eq!(sent, expected(&one, "mode1", mode1), "{rel} mode1");
    one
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
    for mode in [RetailMode::Mode1, RetailMode::Mode2] {
        let report = scan(rel, mode);
        let read = serde_json::to_value(&report.detections).unwrap();
        assert_eq!(read, detections, "{mode:?}");
        assert_eq!(report.trace.budget_exhausted, Some(false), "{mode:?}");
    }
}
