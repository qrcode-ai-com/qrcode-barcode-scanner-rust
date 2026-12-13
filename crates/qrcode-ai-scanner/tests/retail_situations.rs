//! The retail test situations, replayed: one test per situation of
//! `fixtures/retail/situations.json`, whose inputs and their provenance are
//! listed in `fixtures/retail/RETAIL-FIXTURES.md`.
//!
//! The 35 situations mirror the 35 tests of the GS1 2D Barcodes in Retail
//! test suite (release 1.1), each cited by its test number and rendered with
//! this project's own GTINs and values: symbols that carry a GTIN alone,
//! symbols that carry no retail item, a GTIN with attributes, and linear and
//! 2D symbols on one item. It is a self-run replay, not a GS1 certification.
//!
//! Each file is scanned with no budget and no score in every profile the
//! manifest lists. Its detections, keyed by symbology and text, are the
//! expected set exactly, each with its symbology identifier, payload kind,
//! conformance and GTIN. The manifest also records what a scanner in retail
//! mode 1 or 2 transmits for each item: each file is scanned again with the
//! `retail` option in each mode, and the `retail` block it reports is that
//! record exactly, its member and source keys resolved to indexes in the
//! scan's own detections. Mode 3 is held to the mode 2 record, each pack
//! with its label and one transmission per member.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{
    Detection, ImageInput, RetailMode, ScanProfile, ScanReport, Scanner, ScoreDepth,
};
use serde_json::Value;

// ------------------------------------------------------------ manifest

/// The expected verdicts, one entry per situation.
const MANIFEST: &str = include_str!("../../../fixtures/retail/situations.json");

/// How a recorded transmission relates to the forms the mirrored test
/// accepts: equal, the same elements in another order, the same GTIN in
/// another accepted form, or no form stated for that mode.
const RELATIONS: [&str; 4] = ["exact", "order", "form", "n/a"];

/// The parsed manifest.
fn manifest() -> Value {
    serde_json::from_str(MANIFEST).expect("situations.json is valid JSON")
}

/// The field `field` of `value`, a string.
#[track_caller]
fn string<'a>(value: &'a Value, field: &str) -> &'a str {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is a string in {value}"))
}

/// The field `field` of `value`, an array.
#[track_caller]
fn array<'a>(value: &'a Value, field: &str) -> &'a [Value] {
    value[field]
        .as_array()
        .unwrap_or_else(|| panic!("{field} is an array in {value}"))
}

/// The situation `id`.
#[track_caller]
fn situation<'a>(manifest: &'a Value, id: &str) -> &'a Value {
    array(manifest, "situations")
        .iter()
        .find(|row| string(row, "id") == id)
        .unwrap_or_else(|| panic!("no situation {id} in situations.json"))
}

/// An expected detection's key: `symbology:text`.
fn expected_key(detection: &Value) -> String {
    let symbology = string(detection, "symbology");
    let text = string(detection, "text");
    format!("{symbology}:{text}")
}

/// The expected detection whose key is `name`.
fn named<'a>(detections: &'a [Value], name: &str) -> Option<&'a Value> {
    detections.iter().find(|d| expected_key(d) == name)
}

// ------------------------------------------------------------ scanning

/// A committed fixture's bytes.
fn fixture(rel: &str) -> Vec<u8> {
    let path = format!("{}/../../fixtures/{rel}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("missing fixture {path}: {e}"))
}

/// A scan in the profile named `profile` and the retail `mode`, with no
/// budget and no score: the verdict is about what is read and sent, and a
/// budget cut would make it flaky.
fn scan(png: &[u8], profile: &str, mode: RetailMode) -> ScanReport {
    let mut config = ScanProfile::from_name(profile)
        .unwrap_or_else(|| panic!("unknown profile {profile}"))
        .config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    config.retail = mode;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
        .scan(ImageInput::encoded(png))
        .unwrap()
}

/// A detection's key: `symbology:text`, as the manifest names it.
fn key(detection: &Detection) -> String {
    let symbology = detection.symbology.name();
    format!("{symbology}:{}", detection.content.text)
}

/// What the manifest states of a detection, from its wire shape: its
/// symbology, text and identifier, and its payload's kind, conformance and
/// GTIN (null where the payload has none).
fn observed(detection: &Detection) -> Value {
    let content = serde_json::to_value(&detection.content).expect("content serializes");
    let payload = serde_json::to_value(&detection.payload).expect("payload serializes");
    serde_json::json!({
        "symbology": detection.symbology.name(),
        "text": detection.content.text,
        "identifier": content["symbology_identifier"],
        "kind": payload["kind"],
        "conformant": payload["conformant"],
        "gtin": payload["gtin"],
    })
}

/// The index in `read`, a scan's detection keys in order, of the detection
/// the manifest names `name`.
#[track_caller]
fn index(read: &[String], name: &Value) -> u64 {
    let name = name.as_str().expect("a detection is named by its key");
    let Some(position) = read.iter().position(|k| k == name) else {
        panic!("{name} is not read: {read:?}");
    };
    u64::try_from(position).unwrap()
}

/// The `retail` block a scan in the mode named `mode` must report for the
/// recorded transmission `column`: its packs with their member and source
/// keys turned into indexes in `report.detections`, members ascending and
/// packs in the order of their first member.
#[track_caller]
fn recorded(report: &ScanReport, mode: &str, column: &Value) -> Value {
    let read: Vec<String> = report.detections.iter().map(key).collect();
    let mut packs = array(column, "packs").to_vec();
    for pack in &mut packs {
        let source = index(&read, &pack["source"]);
        let mut members: Vec<u64> = array(pack, "members")
            .iter()
            .map(|name| index(&read, name))
            .collect();
        members.sort_unstable();
        pack["source"] = source.into();
        pack["members"] = members.into();
    }
    packs.sort_by_key(|pack| pack["members"][0].as_u64());
    serde_json::json!({
        "mode": mode,
        "gtin_conflict": column["gtin_conflict"],
        "packs": packs,
    })
}

/// Scans the situation `row` in `profile` in mode 1 and in mode 2: each scan
/// reads the symbols `wanted` (their keys, sorted), and its `retail` block is
/// the transmission the manifest records for that mode, exactly: each pack's
/// GTIN, native GTIN, members, source, syntax, data (its GS bytes included)
/// and conflicts, and `gtin_conflict`.
#[track_caller]
fn assert_transmissions(row: &Value, png: &[u8], profile: &str, wanted: &[String]) {
    let id = string(row, "id");
    for (mode, column) in [(RetailMode::Mode1, "mode1"), (RetailMode::Mode2, "mode2")] {
        let context = format!("{id} {profile} {column}");
        let report = scan(png, profile, mode);
        assert_eq!(
            report.trace.budget_exhausted,
            Some(false),
            "{context}: an unbounded scan is final"
        );
        let mut read: Vec<String> = report.detections.iter().map(key).collect();
        read.sort_unstable();
        assert_eq!(read, wanted, "{context}: the symbols read");
        let sent = serde_json::to_value(&report.retail).expect("retail serializes");
        let want = recorded(&report, column, &row[column]);
        assert_eq!(sent, want, "{context}: the transmission");
    }
    // mode 3: the packs mode 2 records, each with its label, its 1-based
    // rank zero-filled, and one transmission per member in member order,
    // the source's being the pack's own syntax and data
    let context = format!("{id} {profile} mode3");
    let three = scan(png, profile, RetailMode::Mode3);
    let sent = serde_json::to_value(&three.retail).expect("retail serializes");
    let mut want = recorded(&three, "mode3", &row["mode2"]);
    let packs = want["packs"].as_array_mut().expect("packs is an array");
    for (rank, pack) in packs.iter_mut().enumerate() {
        pack["label"] = format!("{:08}", rank + 1).into();
        let transmissions = sent["packs"][rank]["transmissions"].clone();
        let each = transmissions
            .as_array()
            .unwrap_or_else(|| panic!("{context}: pack {rank} has transmissions"));
        let sources: Vec<&Value> = each.iter().map(|t| &t["source"]).collect();
        let members: Vec<&Value> = array(pack, "members").iter().collect();
        assert_eq!(sources, members, "{context}: one transmission per member");
        let own = each
            .iter()
            .find(|t| t["source"] == pack["source"])
            .expect("the source is transmitted");
        assert_eq!(
            (&own["syntax"], &own["data"]),
            (&pack["syntax"], &pack["data"]),
            "{context}: the source's transmission is the pack's data"
        );
        pack["transmissions"] = transmissions;
    }
    assert_eq!(sent, want, "{context}: the transmission");
}

/// Scans the situation `id` in every profile the manifest lists. Its
/// detections are the expected set, keyed by symbology and text, and each
/// has the identifier, payload kind, conformance and GTIN the manifest
/// states; off, the report carries no `retail` block. Scanned again in mode
/// 1 and in mode 2, it sends what the manifest records
/// (`assert_transmissions`).
#[track_caller]
fn replay(id: &str) {
    let manifest = manifest();
    let row = situation(&manifest, id);
    let png = fixture(string(row, "file"));
    let expected = array(row, "detections");
    let mut wanted: Vec<String> = expected.iter().map(expected_key).collect();
    wanted.sort_unstable();
    for profile in array(&manifest, "profiles") {
        let profile = profile.as_str().expect("a profile is a string");
        let report = scan(&png, profile, RetailMode::Off);
        assert_eq!(
            report.trace.budget_exhausted,
            Some(false),
            "{id} {profile}: an unbounded scan is final"
        );
        let mut read: Vec<String> = report.detections.iter().map(key).collect();
        read.sort_unstable();
        assert_eq!(read, wanted, "{id} {profile}: the symbols read");
        for detection in expected {
            let name = expected_key(detection);
            let found = report.detections.iter().find(|d| key(d) == name);
            assert_eq!(
                found.map(observed),
                Some(detection.clone()),
                "{id} {profile}: {name}"
            );
        }
        assert_eq!(report.retail, None, "{id} {profile}: off sends nothing");
        assert_transmissions(row, &png, profile, &wanted);
    }
}

// ------------------------------------------------------------ situations

/// Declares `SITUATIONS`, the id of every situation with a test, and one
/// test per situation, named for what it replays.
macro_rules! situations {
    ($($name:ident => $id:literal;)*) => {
        const SITUATIONS: &[&str] = &[$($id),*];
        $(
            #[test]
            fn $name() {
                replay($id);
            }
        )*
    };
}

situations! {
    r01_ean8_gtin_only => "r01";
    r02_upca_gtin_only => "r02";
    r03_ean13_gtin_only => "r03";
    r04_gs1_datamatrix_gtin_12 => "r04";
    r05_qr_code_digital_link_gtin => "r05";
    r06_data_matrix_digital_link_gtin => "r06";
    r07_qr_code_digital_link_reversed => "r07";
    r08_gs1_datamatrix_reversed => "r08";
    r09_upce_gtin_only => "r09";
    r10_databar_expanded_stacked_gtin => "r10";
    r11_a_data_matrix_without_gs1_data_is_no_item => "r11";
    r12_a_qr_code_url_is_no_item => "r12";
    r13_gs1_datamatrix_expiry => "r13";
    r14_gs1_datamatrix_expiry_first => "r14";
    r15_gs1_datamatrix_expiry_and_lot => "r15";
    r16_gs1_datamatrix_lot_before_serial => "r16";
    r17_gs1_datamatrix_net_weight => "r17";
    r18_qr_code_digital_link_expiry => "r18";
    r19_qr_code_digital_link_variant => "r19";
    r20_qr_code_digital_link_lot => "r20";
    r21_qr_code_digital_link_lot_and_serial => "r21";
    r22_qr_code_digital_link_net_weight => "r22";
    r23_data_matrix_digital_link_expiry => "r23";
    r24_data_matrix_digital_link_variant => "r24";
    r25_data_matrix_digital_link_lot => "r25";
    r26_data_matrix_digital_link_lot_and_serial => "r26";
    r27_data_matrix_digital_link_net_weight => "r27";
    r28_upca_and_gs1_datamatrix_on_one_item => "r28";
    r29_ean13_and_qr_code_digital_link_on_one_item => "r29";
    r30_ean13_and_data_matrix_digital_link_on_one_item => "r30";
    r31_upca_and_gs1_datamatrix_with_attributes => "r31";
    r32_ean13_and_qr_code_digital_link_with_attributes => "r32";
    r33_a_data_matrix_without_gs1_data_beside_the_item => "r33";
    r34_a_qr_code_url_beside_the_item => "r34";
    r35_two_gtins_are_two_items => "r35";
}

#[test]
fn every_situation_of_the_manifest_has_its_test() {
    // the 35 tests of the suite, each once, in the manifest's order: a row
    // without a test, or a test without a row, fails here
    let manifest = manifest();
    let ids: Vec<&str> = array(&manifest, "situations")
        .iter()
        .map(|row| string(row, "id"))
        .collect();
    assert_eq!(ids, SITUATIONS);
    assert_eq!(SITUATIONS.len(), 35);
}

#[test]
fn every_recorded_transmission_names_the_expected_detections() {
    // The mode 1 and mode 2 columns, which each replay holds to a scan in
    // that mode, are also held to the detections they name, without a
    // scan: each item's members and source are expected detections with the
    // item's GTIN, `gtin_conflict` says whether the image holds more than
    // one item, and the suite relation has one entry per item.
    let manifest = manifest();
    for row in array(&manifest, "situations") {
        let id = string(row, "id");
        let detections = array(row, "detections");
        for mode in ["mode1", "mode2"] {
            let items = array(&row[mode], "packs");
            let conflict = row[mode]["gtin_conflict"].as_bool();
            assert_eq!(conflict, Some(items.len() > 1), "{id} {mode}");
            let relations: Vec<&str> = string(&row["suite"], mode).split('+').collect();
            assert_eq!(relations.len(), items.len().max(1), "{id} {mode}");
            assert!(
                relations.iter().all(|r| RELATIONS.contains(r)),
                "{id} {mode}: {relations:?}"
            );
            for item in items {
                let gtin = string(item, "gtin");
                let syntax = string(item, "syntax");
                assert!(
                    ["plain", "element_string"].contains(&syntax),
                    "{id} {mode} {gtin}: {syntax}"
                );
                assert!(
                    array(item, "members").contains(&item["source"]),
                    "{id} {mode} {gtin}: the source is a member"
                );
                for member in array(item, "members") {
                    let member = member.as_str().expect("a member is a key");
                    let Some(detection) = named(detections, member) else {
                        panic!("{id} {mode}: {member} is not an expected detection");
                    };
                    assert_eq!(detection["gtin"], gtin, "{id} {mode}: {member}");
                }
            }
        }
    }
}
