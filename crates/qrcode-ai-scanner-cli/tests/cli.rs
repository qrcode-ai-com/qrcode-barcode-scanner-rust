//! Exit-code contract tests — the CLI's headline promise (header of main.rs):
//! 0 = code found · 1 = no code found · 2 = invalid input/usage error ·
//! 3 = --score-only: decoded, not judged within the budget.
//! Zero-dep harness: cargo exposes the built binary via `CARGO_BIN_EXE`_*.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;

fn qrscan() -> Command {
    Command::new(env!("CARGO_BIN_EXE_qrscan"))
}

fn fixture(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../fixtures/{rel}"))
}

/// A white picture, written once by this process: the tests run at the same
/// time, and one that wrote it again let another read half a file.
fn white_png() -> PathBuf {
    static WHITE: OnceLock<PathBuf> = OnceLock::new();
    WHITE
        .get_or_init(|| {
            let name = format!("qrscan-cli-white-{}.png", std::process::id());
            let path = std::env::temp_dir().join(name);
            let img = image::DynamicImage::ImageLuma8(image::ImageBuffer::from_pixel(
                64,
                64,
                image::Luma([255u8]),
            ));
            img.save(&path).unwrap();
            path
        })
        .clone()
}

#[test]
fn found_is_exit_0_with_json() {
    let out = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["detections"].as_array().unwrap().len(), 1);
}

/// `--budget-ms` must actually thread into the scan: 0 (unbounded) and a
/// generous budget both decode the clean fixture; the flag parsing itself
/// is the contract (a typo'd flag would exit 2 before scanning).
#[test]
fn budget_ms_flag_threads_into_the_scan() {
    for budget in ["0", "60000"] {
        let out = qrscan()
            .arg(fixture("clean/gen_v2_l.png"))
            .args(["--budget-ms", budget])
            .output()
            .unwrap();
        assert_eq!(
            out.status.code(),
            Some(0),
            "--budget-ms {budget}: clean fixture must decode"
        );
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(report["detections"].as_array().unwrap().len(), 1);
    }
}

#[test]
fn not_found_is_exit_1_in_every_output_mode() {
    let blank = white_png();
    for extra in [&[][..], &["--pretty"][..], &["--score-only"][..]] {
        let out = qrscan().arg(&blank).args(extra).output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "mode {extra:?}: no QR must be exit 1, not an error"
        );
    }
}

/// Budget-free (`--budget-ms 0`): a score judgment the wall-clock budget
/// cannot complete is absent, and `--score-only` has no value to print —
/// under the default budget a loaded machine would flip this test.
#[test]
fn score_only_prints_bare_value_on_found() {
    let out = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .args(["--score-only", "--budget-ms", "0"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let value: u8 = String::from_utf8(out.stdout)
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(value > 0);
}

/// Budget-free (`--budget-ms 0`): under the frame profile's 80 ms budget a
/// loaded machine could cut the ladder before the decode, turning the usage
/// error into "no QR found".
#[test]
fn score_only_under_frame_profile_is_usage_error_2() {
    let out = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .args(["--score-only", "--profile", "frame", "--budget-ms", "0"])
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(2),
        "score suppressed by profile = usage error"
    );
    assert_eq!(out.stdout.len(), 0);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "✖ the frame profile computes no score (use --profile full|fast)\n"
    );
}

/// No QR, nothing cut: the 0.9 notice, exit 1.
#[test]
fn score_only_without_a_detection_is_exit_1_and_says_so() {
    let out = qrscan()
        .arg(white_png())
        .args(["--score-only", "--budget-ms", "0"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(out.stdout.len(), 0);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "no code found — no score\n"
    );
}

/// A configuration that computes no score is a usage error that names its
/// cause: every stress axis skipped is not the frame profile.
#[test]
fn score_only_with_every_axis_skipped_is_usage_error_2() {
    let out = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .args([
            "--score-only",
            "--budget-ms",
            "0",
            "--score-skip-axes",
            "resolution,blur,contrast,perspective,rotation,lighting",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(out.stdout.len(), 0);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "✖ every stress axis is skipped — no score to print (drop an axis from --score-skip-axes)\n"
    );
}

/// The value of a pristine EC-Q symbol, unbounded: the reference for the
/// budgeted run below.
fn unbounded_score_only(rel: &str) -> String {
    let out = qrscan()
        .arg(fixture(rel))
        .args(["--score-only", "--budget-ms", "0"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(
        out.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// Under a 1 ms budget the outcome depends on the machine, never the value:
/// the unbounded value (exit 0), a decode the budget left unjudged (exit 3,
/// nothing on stdout), or a search the budget cut (exit 1). 0.9 printed a
/// deflated `0` and exited 0.
#[test]
fn score_only_under_a_cut_budget_prints_the_whole_value_or_nothing() {
    let whole = unbounded_score_only("clean/gen_v5_q.png");
    assert!(whole.trim().parse::<u8>().unwrap() > 0, "{whole}");
    let out = qrscan()
        .arg(fixture("clean/gen_v5_q.png"))
        .args(["--score-only", "--budget-ms", "1"])
        .output()
        .unwrap();
    let (stdout, stderr) = (
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    );
    match out.status.code() {
        Some(0) => {
            assert_eq!(stdout, whole, "a printed value is the whole judgment");
            assert!(stderr.is_empty(), "{stderr}");
        }
        Some(3) => {
            assert!(stdout.is_empty(), "{stdout}");
            assert_eq!(
                stderr,
                "✖ not judged: the 1 ms budget ran out before the score was complete — \
                 raise --budget-ms (0 = unbounded)\n"
            );
        }
        Some(1) => {
            assert!(stdout.is_empty(), "{stdout}");
            assert_eq!(
                stderr,
                "no code found within the 1 ms budget — no score (the search was cut: \
                 raise --budget-ms, 0 = unbounded)\n"
            );
        }
        other => panic!("exit {other:?}: {stdout} {stderr}"),
    }
}

/// `--pretty` says why a score is missing; an unbounded scan has no budget
/// line.
#[test]
fn pretty_says_why_a_score_is_missing() {
    let frame = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .args(["--pretty", "--profile", "frame", "--budget-ms", "0"])
        .output()
        .unwrap();
    assert_eq!(frame.status.code(), Some(0));
    let lines: Vec<String> = String::from_utf8(frame.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_line(&lines, "score     not computed (frame profile)");
    let skipped = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .args([
            "--pretty",
            "--budget-ms",
            "0",
            "--score-skip-axes",
            "resolution,blur,contrast,perspective,rotation,lighting",
        ])
        .output()
        .unwrap();
    let lines: Vec<String> = String::from_utf8(skipped.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_line(&lines, "score     not computed (every stress axis skipped)");
    let full = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .args(["--pretty", "--budget-ms", "0"])
        .output()
        .unwrap();
    assert_eq!(full.status.code(), Some(0));
    let text = String::from_utf8(full.stdout).unwrap();
    assert!(text.lines().any(|l| l.starts_with("score     ")), "{text}");
    assert!(!text.lines().any(|l| l.starts_with("budget")), "{text}");
}

/// A transparent v3-M symbol — dark modules opaque black, every other pixel
/// fully transparent — rendered to a temp PNG: the `auto` flatten reads it
/// over white, and the full profile measures its placement envelope.
fn transparent_png(name: &str) -> PathBuf {
    let code = qrcode::QrCode::with_version(
        b"https://qrc-ai.com/cut",
        qrcode::Version::Normal(3),
        qrcode::EcLevel::M,
    )
    .unwrap();
    let width = code.width();
    let side = u32::try_from((width + 8) * 6).unwrap();
    let mut img = image::RgbaImage::from_pixel(side, side, image::Rgba([0, 0, 0, 0]));
    for (i, color) in code.to_colors().iter().enumerate() {
        if *color == qrcode::Color::Dark {
            let mx = u32::try_from(i % width + 4).unwrap();
            let my = u32::try_from(i / width + 4).unwrap();
            for dy in 0..6 {
                for dx in 0..6 {
                    img.put_pixel(mx * 6 + dx, my * 6 + dy, image::Rgba([0, 0, 0, 255]));
                }
            }
        }
    }
    let path = std::env::temp_dir().join(format!("qrscan-cli-transparent-{name}.png"));
    img.save(&path).unwrap();
    path
}

/// `--pretty` says a cut report is not final whatever else it prints — here
/// no score is computed (every axis skipped), and a 1 ms budget cuts the
/// placement envelope that runs after the decode. A machine that takes that
/// millisecond to reach the first read finds no code: exit 1, and that report
/// says it is not final too. Unbounded, the envelope is measured and no budget
/// line is printed.
#[test]
fn pretty_says_a_cut_report_is_not_final_when_no_score_is_computed() {
    let path = transparent_png("envelope");
    let pretty = |budget: &str| -> (Option<i32>, Vec<String>) {
        let out = qrscan()
            .arg(&path)
            .args([
                "--pretty",
                "--budget-ms",
                budget,
                "--score-skip-axes",
                "resolution,blur,contrast,perspective,rotation,lighting",
            ])
            .output()
            .unwrap();
        assert!(
            out.stderr.is_empty(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let text = String::from_utf8(out.stdout).unwrap();
        (out.status.code(), text.lines().map(str::to_owned).collect())
    };
    let (code, whole) = pretty("0");
    assert_eq!(code, Some(0), "{whole:#?}");
    assert_line(&whole, "score     not computed (every stress axis skipped)");
    assert!(
        whole.iter().any(|l| l.starts_with("  placement")),
        "{whole:#?}"
    );
    assert!(!whole.iter().any(|l| l.starts_with("budget")), "{whole:#?}");
    let (code, cut) = pretty("1");
    if code == Some(1) {
        assert_line(
            &cut,
            "no code found within the 1 ms budget — not final (--budget-ms 0 = unbounded)",
        );
        return;
    }
    assert_eq!(code, Some(0), "{cut:#?}");
    assert_line(&cut, "score     not computed (every stress axis skipped)");
    // the envelope runs after the decode: 1 ms cuts it, unless the whole
    // scan fit the budget (its probes are then listed)
    if !cut.iter().any(|l| l.starts_with("  placement")) {
        assert_line(
            &cut,
            "budget    1 ms exhausted — not final (--budget-ms 0 = unbounded)",
        );
    }
}

/// Every JSON report carries the flag; an unbounded scan is final, found or
/// not.
#[test]
fn json_reports_say_an_unbounded_scan_is_final() {
    for (path, code) in [(fixture("clean/gen_v2_l.png"), 0), (white_png(), 1)] {
        let out = qrscan()
            .args(["--budget-ms", "0"])
            .arg(&path)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{path:?}");
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            report["trace"]["budget_exhausted"],
            serde_json::Value::Bool(false),
            "{path:?}"
        );
    }
}

/// The help names exit 3 where it can happen.
#[test]
fn help_names_the_not_judged_exit() {
    let out = qrscan().arg("--help").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    // help text may wrap anywhere: compare word runs
    let help = String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        help.contains("3 = a decoded code the budget left unjudged"),
        "{help}"
    );
    assert!(help.contains("exits 3"), "{help}");
}

#[test]
fn unreadable_input_is_exit_2() {
    let out = qrscan().arg("/nonexistent/nope.png").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}

// ---- end-to-end wire contract -----------------------------------------------
// The type-parity gate holds the TYPE surfaces identical (rust ↔ ts ↔ schema ↔
// dart); nothing until here validated a real binary's real OUTPUT against the
// schema — the layer where serde attributes live (a wrong skip_serializing,
// a rename drift, absent-vs-null) and where the Dart int/double truncation
// class actually bit. These run the shipped binary end-to-end: encoded image
// in → JSON out → `spec/scan-report.schema.json` verdict. Budget-free
// (`--budget-ms 0`) so a loaded machine can never starve the ladder mid-run.

fn wire_schema() -> jsonschema::Validator {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/scan-report.schema.json");
    let raw = std::fs::read_to_string(&path).unwrap();
    let schema: serde_json::Value = serde_json::from_str(&raw).unwrap();
    jsonschema::validator_for(&schema).unwrap()
}

fn scan_json(rel: &str) -> serde_json::Value {
    let out = qrscan()
        .args(["--budget-ms", "0"])
        .arg(fixture(rel))
        .output()
        .unwrap();
    serde_json::from_slice(&out.stdout).unwrap_or_else(|e| {
        panic!(
            "{rel}: stdout is not JSON ({e}): {}",
            String::from_utf8_lossy(&out.stdout)
        )
    })
}

/// One fixture per corpus category — decode shapes (1D GTIN meta, FNC1
/// element strings, artistic deep-rung decodes) exercise DIFFERENT report
/// branches; a schema violation names its exact JSON pointer.
#[test]
fn every_category_report_validates_against_the_wire_schema() {
    let validator = wire_schema();
    for rel in [
        "clean/gen_v2_l.png",                   // direct decode + score
        "degraded/gen_v5_q_tiny.png",           // upscale path
        "degraded/exif6-rotated-qr.jpg",        // EXIF orientation branch
        "artistic/OK_1069ms_85_8b6a54b3.png",   // boost-rung decode class
        "artistic/blob-style-monkey-logo.webp", // morph-rung + webp input
        "symbology/ean13.png",                  // retail GTIN payload branch
        "symbology/datamatrix-gs1.png",         // FNC1 element-string branch
        "symbology/microqr.png",                // micro-QR meta branch
    ] {
        let report = scan_json(rel);
        let errors: Vec<String> = validator
            .iter_errors(&report)
            .map(|e| format!("{} @ {}", e, e.instance_path()))
            .collect();
        assert!(
            errors.is_empty(),
            "{rel}: report violates the wire schema:\n{}",
            errors.join("\n")
        );
        assert_eq!(
            report["versions"],
            serde_json::json!({"scanner": env!("CARGO_PKG_VERSION"), "pipeline": 8, "score_contract": 6}),
            "{rel}: versions block is the wire's compatibility anchor"
        );
    }
}

/// The NOT-FOUND report is a wire shape too (empty detections · no score) —
/// exactly where absent-vs-null serde drift hides, and never validated
/// before because every schema-shaped test scanned a decodable image.
#[test]
fn not_found_report_also_validates_against_the_wire_schema() {
    let blank = white_png();
    let out = qrscan()
        .args(["--budget-ms", "0"])
        .arg(&blank)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let validator = wire_schema();
    let errors: Vec<String> = validator
        .iter_errors(&report)
        .map(|e| format!("{} @ {}", e, e.instance_path()))
        .collect();
    assert!(
        errors.is_empty(),
        "not-found report violates the wire schema:\n{}",
        errors.join("\n")
    );
    assert_eq!(report["detections"].as_array().unwrap().len(), 0);
}

/// Null every wall-clock field (`ms` · `total_ms`) — the ONE documented
/// nondeterminism (lib contract §Deterministic) — recursively, then the
/// remaining tree must be byte-identical across runs THROUGH THE BINARY.
/// The lib pins this in-process; this pins it across process boundaries,
/// where env, locale, allocator and buffering could all have leaked in.
fn null_wall_clock(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(map) => {
            for (k, val) in map.iter_mut() {
                if k == "ms" || k == "total_ms" {
                    *val = serde_json::Value::Null;
                } else {
                    null_wall_clock(val);
                }
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(null_wall_clock),
        _ => {}
    }
}

#[test]
fn cli_reports_are_deterministic_across_processes_modulo_wall_clock() {
    for rel in ["clean/gen_v2_l.png", "artistic/blob-style-monkey-logo.webp"] {
        let mut a = scan_json(rel);
        let mut b = scan_json(rel);
        null_wall_clock(&mut a);
        null_wall_clock(&mut b);
        assert_eq!(a, b, "{rel}: two binary runs diverged beyond wall-clock");
    }
}

/// --gs1-digital-link-legacy reads a URI with a 13-digit GTIN as a Digital
/// Link, zero-filled and reported non-conformant; without the flag the same
/// symbol is a plain URL.
#[test]
fn gs1_digital_link_legacy_flag_reads_a_short_gtin() {
    let path = symbol_png("dl-legacy-gtin13", |bits| {
        bits.push_byte_data(b"https://example.com/01/9520123456788")
    });
    let scan = |legacy: bool| {
        let mut command = qrscan();
        command.args(["--profile", "frame", "--budget-ms", "0"]);
        if legacy {
            command.arg("--gs1-digital-link-legacy");
        }
        let out = command.arg(&path).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "legacy {legacy}");
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        report["detections"][0]["payload"].clone()
    };
    let plain = scan(false);
    assert_eq!(plain["kind"], "url", "{plain}");
    let legacy = scan(true);
    assert_eq!(legacy["kind"], "gs1_digital_link", "{legacy}");
    assert_eq!(legacy["conformant"], false);
    assert_eq!(legacy["gtin"], "09520123456788");
    assert_eq!(legacy["canonical"], "https://id.gs1.org/01/09520123456788");
    assert_eq!(legacy["element_string"], "0109520123456788");
    assert_eq!(
        legacy["issues"],
        serde_json::json!([
            "AI (01) value '9520123456788': a GTIN of 13 digits, read as '09520123456788' by \
             the legacy option: the URI states a GTIN in 14 digits (DL URI Syntax 1.7.0 §4.1, \
             §4.5)"
        ]),
        "{legacy}"
    );
    assert_eq!(
        legacy["elements"],
        serde_json::json!([{"ai": "01", "value": "09520123456788"}])
    );
}

// ---- the content lines of --pretty (spec/01 § Content) -----------------

/// A v3-M symbol from an explicit segment stream, rendered to a temp PNG
/// (6 px modules, 4-module quiet zone) named after the row.
fn symbol_png(
    name: &str,
    push: impl FnOnce(&mut qrcode::bits::Bits) -> qrcode::types::QrResult<()>,
) -> PathBuf {
    let (version, ec) = (qrcode::Version::Normal(3), qrcode::EcLevel::M);
    let mut bits = qrcode::bits::Bits::new(version);
    push(&mut bits).unwrap();
    bits.push_terminator(ec).unwrap();
    let code = qrcode::QrCode::with_bits(bits, ec).unwrap();
    let width = code.width();
    let side = u32::try_from((width + 8) * 6).unwrap();
    let mut img = image::GrayImage::from_pixel(side, side, image::Luma([255]));
    for (i, color) in code.to_colors().iter().enumerate() {
        if *color == qrcode::Color::Dark {
            let mx = u32::try_from(i % width + 4).unwrap();
            let my = u32::try_from(i / width + 4).unwrap();
            for dy in 0..6 {
                for dx in 0..6 {
                    img.put_pixel(mx * 6 + dx, my * 6 + dy, image::Luma([0]));
                }
            }
        }
    }
    let path = std::env::temp_dir().join(format!("qrscan-cli-content-{name}.png"));
    img.save(&path).unwrap();
    path
}

/// The `--pretty` lines of a frame-profile scan (piped stdout: no colour).
fn pretty_lines(path: &PathBuf) -> Vec<String> {
    let out = qrscan()
        .args(["--pretty", "--profile", "frame", "--budget-ms", "0"])
        .arg(path)
        .output()
        .unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[track_caller]
fn assert_line(lines: &[String], expected: &str) {
    assert!(
        lines.iter().any(|l| l == expected),
        "want {expected:?} in {lines:#?}"
    );
}

/// Every code of an image is printed, the first with what the score judges,
/// each other one in a block of its own after it.
#[test]
fn pretty_prints_every_code_of_a_mixed_image() {
    let lines = pretty_lines(&fixture("symbology/mixed-code128-qr.png"));
    let first = [
        "content   https://qrc-ai.com/76xMa",
        "symbology qr_code",
        "payload   url",
        "symbol    v2 · 25x25 modules",
    ];
    assert_eq!(lines[..first.len()], first, "{lines:#?}");
    let blank = lines.iter().position(String::is_empty).unwrap();
    assert!(
        lines[..blank].iter().any(|l| l.starts_with("score ")),
        "{lines:#?}"
    );
    let second = [
        "content   STOCK-4827",
        "symbology code128",
        "payload   text",
        "engines   rxing",
        "",
    ];
    assert_eq!(lines[blank + 1..lines.len() - 1], second, "{lines:#?}");
    // one code: no block to separate
    let alone = pretty_lines(&fixture("symbology/code128-stock-4827.png"));
    assert!(!alone.iter().any(String::is_empty), "{alone:#?}");
}

#[test]
fn pretty_names_the_charset_and_the_declarations() {
    // ECI 3 [35 80] — the C1 control escaped, the declared reading named
    // with the designator and where it takes effect
    let lines = pretty_lines(&symbol_png("eci3", |b| {
        b.push_eci_designator(3)?;
        b.push_byte_data(&[0x35, 0x80])
    }));
    assert_line(&lines, "content   5\\u{80}");
    assert_line(&lines, "charset   eci · ECI 3@0");
    // ECI 999 [A1] — no reading: the replacement glyph stays a glyph, and
    // the line says the text is not verified
    let lines = pretty_lines(&symbol_png("eci999", |b| {
        b.push_eci_designator(999)?;
        b.push_byte_data(&[0xA1])
    }));
    assert_line(&lines, "content   \u{FFFD}");
    assert_line(
        &lines,
        "charset   unknown · ECI 999@0 · no verified text (raw: in the JSON report, run without --pretty)",
    );
    // FNC1 in second position
    let lines = pretty_lines(&symbol_png("fnc1-second", |b| {
        b.push_fnc1_second_position(37)?;
        b.push_byte_data(b"abc")
    }));
    assert_line(&lines, "content   37abc");
    assert_line(&lines, "fnc1      second");
}

#[test]
fn pretty_escapes_what_the_data_encodes() {
    // a U+FFFD the data encodes is a character — escaped, so it never reads
    // as an unreadable byte; utf8 without a declaration has no charset line
    let lines = pretty_lines(&symbol_png("encoded-fffd", |b| {
        b.push_byte_data(&[0x41, 0xEF, 0xBF, 0xBD, 0x42])
    }));
    assert_line(&lines, "content   A\\u{fffd}B");
    assert!(
        !lines.iter().any(|l| l.starts_with("charset")),
        "{lines:#?}"
    );
    let lines = pretty_lines(&symbol_png("gb18030-fffd", |b| {
        b.push_eci_designator(32)?;
        b.push_byte_data(&[0x41, 0x84, 0x31, 0xA4, 0x37, 0x42])
    }));
    assert_line(&lines, "content   A\\u{fffd}B");
    assert_line(&lines, "charset   gb18030 · ECI 32@0");
    // a backslash doubles; a bidi override is escaped, never applied
    let lines = pretty_lines(&symbol_png("backslash", |b| b.push_byte_data(b"a\\b")));
    assert_line(&lines, "content   a\\\\b");
    let lines = pretty_lines(&symbol_png("rlo", |b| {
        b.push_byte_data("\u{202E}abc".as_bytes())
    }));
    assert_line(&lines, "content   \\u{202e}abc");
}

/// The report on a terminal obeys nothing the code holds, and a program that
/// reads it finds the exact text.
#[test]
fn json_escapes_what_would_command_a_terminal() {
    let text = "a\u{1b}[2J\u{7f}\u{9b}2J\u{202e}b\u{feff}\u{e0041}é\u{1f98b}";
    let png = symbol_png("json-hostile", |b| {
        b.push_eci_designator(26)?;
        b.push_byte_data(text.as_bytes())
    });
    let out = qrscan()
        .args(["--budget-ms", "0"])
        .arg(png)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let json = String::from_utf8(out.stdout).unwrap();
    assert!(
        json.contains(r#""text": "a\u001b[2J\u007f\u009b2J\u202eb\ufeff\udb40\udc41é🦋""#),
        "{json}"
    );
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["detections"][0]["content"]["text"], text);
}

/// --score-skip-axes threads to the engine (axes absent from the wire) and a
/// typo'd axis is a loud exit-2, never a silent six-axis score.
#[test]
fn score_skip_axes_flag_threads_and_rejects_typos() {
    let out = qrscan()
        .args([
            "--budget-ms",
            "0",
            "--score-skip-axes",
            "perspective,rotation",
        ])
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let axes = report["score"]["axes"].as_array().unwrap();
    assert_eq!(axes.len(), 4, "six axes minus the two skipped: {axes:?}");
    assert!(axes.iter().all(|a| {
        let name = a["axis"].as_str().unwrap();
        name != "perspective" && name != "rotation"
    }));

    let out = qrscan()
        .args(["--score-skip-axes", "perspektive"])
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "typo'd axis = usage error");
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown stress axis"));
}

/// --score-skip-checks nulls the skipped sections on the wire (composite
/// untouched) and a typo'd check is a loud exit-2.
#[test]
fn score_skip_checks_flag_threads_and_rejects_typos() {
    let out = qrscan()
        .args(["--budget-ms", "0", "--score-skip-checks", "uec,iso15415"])
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(report["score"]["uec"].is_null(), "skipped uec must be null");
    assert!(
        report["score"]["iso15415"].is_null(),
        "skipped iso15415 must be null"
    );
    assert!(
        report["score"]["value"].is_number(),
        "composite still scores"
    );

    let out = qrscan()
        .args(["--score-skip-checks", "margin"])
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "typo'd check = usage error");
    assert!(String::from_utf8_lossy(&out.stderr).contains("unknown score check"));
}

/// --formats restricts the scan to the listed symbologies and the report
/// names the list; without it the list is absent; a typo'd name is a loud
/// exit-2 carrying its code, never a scan widened back to every symbology.
#[test]
fn formats_flag_restricts_the_scan_and_rejects_typos() {
    let scan = |formats: Option<&str>| {
        let mut command = qrscan();
        command.args(["--profile", "fast", "--budget-ms", "0"]);
        if let Some(formats) = formats {
            command.args(["--formats", formats]);
        }
        let out = command
            .arg(fixture("symbology/mixed-code128-qr.png"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "formats {formats:?}");
        let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
        let mut found: Vec<String> = report["detections"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["symbology"].as_str().unwrap().to_owned())
            .collect();
        found.sort();
        (found, report["trace"]["formats"].clone())
    };
    assert_eq!(
        scan(None),
        (
            vec!["code128".to_owned(), "qr_code".to_owned()],
            serde_json::Value::Null
        ),
        "an unrestricted scan reads both and names no list"
    );
    assert_eq!(
        scan(Some("qr_code")),
        (vec!["qr_code".to_owned()], serde_json::json!(["qr_code"]))
    );
    // The list is published in the engine's order, whatever the order given.
    assert_eq!(
        scan(Some("code128,qr_code")),
        (
            vec!["code128".to_owned(), "qr_code".to_owned()],
            serde_json::json!(["qr_code", "code128"])
        )
    );

    let out = qrscan()
        .args(["--formats", "qr_code,ean_13"])
        .arg(fixture("symbology/mixed-code128-qr.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "typo'd symbology = usage error");
    assert!(out.stdout.is_empty(), "a refused option prints no report");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("unknown symbology `ean_13`") && stderr.contains("[QRS-006]"),
        "{stderr}"
    );
}

/// `--capabilities` prints the build's readers as JSON and exits 0: the
/// default binary carries both engines and every symbology in the schema's
/// order, with the markers its reports carry.
#[test]
fn capabilities_print_the_default_build_readers() {
    let out = qrscan().arg("--capabilities").output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let caps: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let schema: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../spec/scan-report.schema.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        caps["engines"],
        serde_json::json!(["rxing", "qr_grid", "rescue"])
    );
    assert_eq!(
        schema["$defs"]["EngineKind"]["enum"],
        serde_json::json!(["rxing", "qr_grid", "rescue", "rqrr"]),
        "the last one names qr_grid in older reports: no build lists it"
    );
    assert_eq!(caps["symbologies"], schema["$defs"]["Symbology"]["enum"]);
    let scanned = qrscan()
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    let report: serde_json::Value = serde_json::from_slice(&scanned.stdout).unwrap();
    assert_eq!(caps["versions"], report["versions"]);
    let mut keys: Vec<&str> = caps
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["engines", "symbologies", "versions"]);
}

/// `--capabilities` takes no image or scan option, and the image stays
/// required without it: each is a usage error (exit 2) before any scan.
#[test]
fn capabilities_is_exclusive_and_the_image_stays_required() {
    let with_image = qrscan()
        .arg("--capabilities")
        .arg(fixture("clean/gen_v2_l.png"))
        .output()
        .unwrap();
    assert_eq!(with_image.status.code(), Some(2));
    assert_eq!(with_image.stdout, b"", "a usage error prints no report");
    let with_option = qrscan()
        .args(["--capabilities", "--pretty"])
        .output()
        .unwrap();
    assert_eq!(with_option.status.code(), Some(2));
    let nothing = qrscan().output().unwrap();
    assert_eq!(nothing.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&nothing.stderr).contains("<IMAGE>"));
}

/// --retail adds what a point-of-sale scanner in that mode transmits and,
/// on this QR Code, changes no detection; off and no flag add no key; a
/// typo'd mode is a loud exit-2 carrying its code, never a scan with the
/// block left out.
#[test]
fn retail_flag_adds_the_transmission_and_rejects_typos() {
    let scan = |retail: Option<&str>| -> serde_json::Value {
        let mut command = qrscan();
        command.args(["--profile", "frame", "--budget-ms", "0"]);
        if let Some(retail) = retail {
            command.args(["--retail", retail]);
        }
        let out = command
            .arg(fixture("payloads/gs1-digital-link.png"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "retail {retail:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    };
    let gtin = "09506000134352";
    let block = |mode: &str, syntax: &str, data: &str| {
        serde_json::json!({
            "mode": mode,
            "gtin_conflict": false,
            "packs": [
                {"gtin": gtin, "members": [0], "source": 0, "syntax": syntax, "data": data}
            ],
        })
    };
    let plain = scan(None);
    assert!(plain.get("retail").is_none(), "no flag adds no key");
    assert!(scan(Some("off")).get("retail").is_none(), "off adds no key");
    let one = scan(Some("mode1"));
    assert_eq!(one["detections"], plain["detections"]);
    assert_eq!(one["retail"], block("mode1", "plain", gtin));
    let two = scan(Some("mode2"));
    assert_eq!(two["detections"], plain["detections"]);
    let sent = "010950600013435210LOT1\u{1d}17271231";
    assert_eq!(two["retail"], block("mode2", "element_string", sent));
    // mode 3: the pack's label, and its one symbol sent under it
    let three = scan(Some("mode3"));
    assert_eq!(three["detections"], plain["detections"]);
    let mut expected = block("mode3", "element_string", sent);
    expected["packs"][0]["label"] = "00000001".into();
    expected["packs"][0]["transmissions"] =
        serde_json::json!([{"source": 0, "syntax": "element_string", "data": sent}]);
    assert_eq!(three["retail"], expected);

    // the pretty view: one line per item, the GS escaped
    let out = qrscan()
        .args(["--pretty", "--retail", "mode2"])
        .args(["--profile", "frame", "--budget-ms", "0"])
        .arg(fixture("payloads/gs1-digital-link.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let lines: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let shown = "010950600013435210LOT1\\u{1d}17271231";
    let pack = format!("gtin {gtin} · source 0 · members 0");
    let line = format!("retail    mode2 · element_string {shown} · {pack}");
    assert_line(&lines, &line);
    let out = qrscan()
        .args(["--pretty", "--retail", "mode3"])
        .args(["--profile", "frame", "--budget-ms", "0"])
        .arg(fixture("payloads/gs1-digital-link.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0));
    let lines: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    let line = format!("retail    mode3 · label 00000001 · element_string {shown} · {pack}");
    assert_line(&lines, &line);
    let line = format!("  sent     label 00000001 · element_string {shown} · source 0");
    assert_line(&lines, &line);

    let out = qrscan()
        .args(["--retail", "mode9"])
        .arg(fixture("payloads/gs1-digital-link.png"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2), "typo'd mode = usage error");
    assert!(out.stdout.is_empty(), "a refused option prints no report");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("invalid option `retail`: unknown retail mode `mode9`")
            && stderr.contains("[QRS-006]"),
        "{stderr}"
    );
}

// ---- --plain: one line per code, for a terminal, grep, cut and a loop --------

/// What `qrscan` prints on stdout and stderr, and its exit code.
fn told(command: &mut Command) -> (Option<i32>, String, String) {
    let out = command.output().unwrap();
    (
        out.status.code(),
        String::from_utf8(out.stdout).unwrap(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

/// `--plain`, unbounded, with colour asked for: a line carries none.
fn plain(path: &PathBuf) -> (Option<i32>, String, String) {
    told(
        qrscan()
            .args(["--plain", "--budget-ms", "0"])
            .arg(path)
            .env("CLICOLOR_FORCE", "1"),
    )
}

#[test]
fn plain_prints_the_format_and_the_text_of_each_code() {
    assert_eq!(
        plain(&fixture("symbology/mixed-code128-qr.png")),
        (
            Some(0),
            "qr_code\thttps://qrc-ai.com/76xMa\ncode128\tSTOCK-4827\n".to_owned(),
            String::new()
        )
    );
}

/// The formats and the texts are those of the JSON report, whatever the
/// profile: `--plain` leaves the score out, never a code.
#[test]
fn plain_reads_the_codes_of_the_json_report() {
    for (rel, profile) in [
        ("symbology/mixed-code128-qr.png", "full"),
        ("symbology/mixed-code128-qr.png", "fast"),
        ("symbology/mixed-code128-qr.png", "frame"),
        ("symbology/databar-gtin.png", "fast"),
        ("clean/gen_v5_q.png", "full"),
        ("degraded/logo-occluded-rescue.png", "full"),
    ] {
        let args = ["--budget-ms", "0", "--profile", profile];
        let (_, json, _) = told(qrscan().args(args).arg(fixture(rel)));
        let report: serde_json::Value = serde_json::from_str(&json).unwrap();
        let codes: Vec<String> = report["detections"]
            .as_array()
            .unwrap()
            .iter()
            .map(|code| {
                let (format, text) = (&code["symbology"], &code["content"]["text"]);
                format!("{}\t{}", format.as_str().unwrap(), text.as_str().unwrap())
            })
            .collect();
        assert!(!codes.is_empty(), "{rel}");
        let (code, lines, notice) = told(qrscan().args(args).arg("--plain").arg(fixture(rel)));
        assert_eq!((code, notice), (Some(0), String::new()), "{rel} {profile}");
        assert_eq!(lines.lines().collect::<Vec<_>>(), codes, "{rel} {profile}");
    }
}

/// A stranger wrote the text of a code. It stays on its line, in its field,
/// and reaches a terminal as characters, never as a command.
#[test]
fn plain_keeps_a_hostile_text_on_its_line() {
    let hostile = symbol_png("plain-hostile", |b| {
        b.push_byte_data("a\tb\nc\r\u{1b}]0;x\u{7}\\\u{85}\u{2028}\u{202e}\u{e0041}".as_bytes())
    });
    assert_eq!(
        plain(&hostile),
        (
            Some(0),
            "qr_code\ta\\tb\\nc\\r\\u{1b}]0;x\\u{7}\\\\\\u{85}\\u{2028}\\u{202e}\\u{e0041}\n"
                .to_owned(),
            String::new()
        )
    );
    // bytes no reading is known for: the mark of the scanner, as elsewhere
    let unread = symbol_png("plain-unread", |b| {
        b.push_eci_designator(999)?;
        b.push_byte_data(&[0x41, 0xA1])
    });
    assert_eq!(plain(&unread).1, "qr_code\t\u{FFFD}\u{FFFD}\n");
}

/// No code: nothing for the next program, a notice for the reader, exit 1.
#[test]
fn plain_without_a_code_is_exit_1_and_an_empty_stdout() {
    assert_eq!(
        plain(&white_png()),
        (Some(1), String::new(), "no code found\n".to_owned())
    );
}

#[test]
fn plain_is_one_of_the_output_modes() {
    for other in ["--pretty", "--score-only"] {
        let (code, stdout, stderr) = told(
            qrscan()
                .args(["--plain", other])
                .arg(fixture("clean/gen_v2_l.png")),
        );
        assert_eq!((code, stdout), (Some(2), String::new()), "{other}");
        assert!(stderr.contains("cannot be used with"), "{other}: {stderr}");
    }
}

// ---- an answer nobody can take -------------------------------------------------

/// Every way to ask for an answer, and the exit code of the scan.
fn every_answer() -> Vec<(Vec<&'static str>, Option<PathBuf>, i32)> {
    let code = || Some(fixture("clean/gen_v2_l.png"));
    let mut asked = vec![(vec!["--capabilities"], None, 0)];
    for mode in ["--budget-ms=0", "--pretty", "--plain", "--score-only"] {
        asked.push((vec!["--budget-ms=0", mode], code(), 0));
        asked.push((vec!["--budget-ms=0", mode], Some(white_png()), 1));
    }
    for (args, _, _) in &mut asked {
        args.dedup();
    }
    asked
}

/// The program that reads the answer may stop before it: `qrscan … | head -1`.
/// That is no fault: no panic, no message, the exit code of the scan.
#[test]
fn a_reader_that_stops_leaves_the_exit_code_of_the_scan() {
    for (args, image, expected) in every_answer() {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let out = qrscan()
            .args(&args)
            .args(&image)
            .stdout(writer)
            .output()
            .unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(!stderr.contains("panicked"), "{args:?} {image:?}: {stderr}");
        assert_eq!(out.status.code(), Some(expected), "{args:?} {image:?}");
        if expected == 0 {
            assert_eq!(stderr, "", "{args:?} {image:?}");
        }
    }
}

/// An error keeps its exit code when nobody reads the message either.
#[test]
fn an_error_nobody_reads_keeps_its_exit_code() {
    for args in [
        vec!["absent.png"],
        vec!["--score-preset", "nope", "absent.png"],
    ] {
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let status = qrscan().args(&args).stderr(writer).status().unwrap();
        assert_eq!(status.code(), Some(2), "{args:?}");
    }
}

/// Any other failure to write is said, and is exit 2: a script that saved
/// half a report on a full disk must not read a success.
#[cfg(target_os = "linux")]
#[test]
fn an_answer_that_cannot_be_written_is_exit_2() {
    for (args, image, scan) in every_answer() {
        let full = std::fs::File::options()
            .write(true)
            .open("/dev/full")
            .unwrap();
        let out = qrscan()
            .args(&args)
            .args(&image)
            .stdout(full)
            .output()
            .unwrap();
        let stderr = String::from_utf8(out.stderr).unwrap();
        // nothing found and nothing for stdout: nothing failed
        if scan == 1 && args.iter().any(|a| ["--plain", "--score-only"].contains(a)) {
            assert_eq!(out.status.code(), Some(1), "{args:?}: {stderr}");
            continue;
        }
        assert_eq!(out.status.code(), Some(2), "{args:?} {image:?}: {stderr}");
        assert_eq!(
            stderr, "✖ cannot write the answer: No space left on device (os error 28)\n",
            "{args:?} {image:?}"
        );
    }
}

// ---- a file that holds no picture ------------------------------------------------

/// `bytes` in a file of their own, and what `qrscan` says of it.
fn said_of(name: &str, bytes: &[u8]) -> String {
    let path = std::env::temp_dir().join(format!("qrscan-cli-refused-{name}"));
    std::fs::write(&path, bytes).unwrap();
    let (code, stdout, stderr) = told(qrscan().arg(&path));
    assert_eq!((code, stdout), (Some(2), String::new()), "{name}");
    stderr
}

/// One sentence says what the file is and what to do with it, and ends with
/// the code scripts match.
#[test]
fn a_file_that_is_no_picture_is_named() {
    for (name, bytes, what) in [
        (
            "empty.png",
            &b""[..],
            "the file is empty. Copy it or download it again",
        ),
        (
            "label.pdf",
            b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n1 0 obj\n",
            "the file is a PDF document. Save its page as PNG or JPEG and scan that picture",
        ),
        (
            "photo.heic",
            b"\0\0\0\x24ftypheic\0\0\0\0mif1MiHEmiafheic",
            "the file is in the HEIC format, which the scanner does not read. Save it as PNG or \
             JPEG first",
        ),
        (
            "logo.svg",
            b"<?xml version=\"1.0\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
            "the file is in the SVG format, which the scanner does not read. Save it as PNG or \
             JPEG first",
        ),
        (
            "page.tiff",
            b"II*\0\x08\0\0\0",
            "the file is in the TIFF format, which the scanner does not read. Save it as PNG or \
             JPEG first",
        ),
        (
            "photo.jpg",
            b"<!DOCTYPE html><html><body>Not found</body></html>",
            "the file is a web page, not a picture. Download the picture itself",
        ),
        // unknown bytes: the sentence other surfaces know
        (
            "notes.png",
            b"not an image",
            "The image format could not be determined",
        ),
    ] {
        assert_eq!(
            said_of(name, bytes),
            format!("✖ unsupported or corrupt image: {what} [QRS-001]\n")
        );
    }
}

/// A path that opens no file says what it is and what to do.
#[test]
fn a_path_that_opens_no_file_is_named() {
    for (path, why) in [
        (
            "https://example.com/label.png",
            "qrscan reads files, not addresses. Download the picture first",
        ),
        ("src", "it is a folder. Name one picture in it"),
        (
            "absent.png",
            "No such file or directory. Check the name and the folder",
        ),
    ] {
        let (code, stdout, stderr) = told(qrscan().arg(path));
        assert_eq!((code, stdout), (Some(2), String::new()), "{path}");
        assert_eq!(stderr, format!("✖ cannot read {path}: {why}\n"));
    }
}

/// A file name is a stranger's text too: it stays on the line of the error
/// and gives the terminal no command.
#[cfg(unix)]
#[test]
fn a_file_name_never_commands_the_terminal() {
    assert_eq!(
        told(qrscan().arg("a\u{1b}[2Jb\nc\\d.png")),
        (
            Some(2),
            String::new(),
            "✖ cannot read a\\u{1b}[2Jb\\nc\\d.png: No such file or directory. Check the name \
             and the folder\n"
                .to_owned()
        )
    );
}

// ---- --pretty speaks to a person ---------------------------------------------------

#[test]
fn pretty_says_no_code_when_there_is_none() {
    let (code, stdout, _) = told(
        qrscan()
            .args(["--pretty", "--budget-ms", "0"])
            .arg(white_png()),
    );
    assert_eq!(code, Some(1));
    assert_eq!(stdout.lines().next(), Some("no code found"));
}

/// The block of the first code of a symbol whose text is `text`.
fn pretty_block(name: &str, text: &str) -> Vec<String> {
    let path = symbol_png(name, |b| b.push_byte_data(text.as_bytes()));
    let mut lines = pretty_lines(&path);
    lines.truncate(lines.iter().position(|l| l.starts_with("symbol ")).unwrap());
    lines
}

/// The meaning of a text is a word and its fields, one per line, in the
/// words of the JSON report, never in those of the source code.
#[test]
fn pretty_gives_each_field_of_a_payload_its_line() {
    assert_eq!(
        pretty_block("pretty-wifi", "WIFI:T:WPA;S:Caf\u{1b};P:flat-26;;"),
        [
            "content   WIFI:T:WPA;S:Caf\\u{1b};P:flat-26;;",
            "symbology qr_code",
            "payload   wifi",
            "  hidden       false",
            "  password     flat-26",
            "  security     WPA",
            "  ssid         Caf\\u{1b}",
        ]
    );
    // a field that repeats the content is not printed twice, nor one the
    // code does not hold
    assert_eq!(
        pretty_block("pretty-url", "https://qrcode-ai.com"),
        [
            "content   https://qrcode-ai.com",
            "symbology qr_code",
            "payload   url"
        ]
    );
    assert_eq!(
        pretty_block("pretty-sms", "sms:+15550100"),
        [
            "content   sms:+15550100",
            "symbology qr_code",
            "payload   sms",
            "  number       +15550100"
        ]
    );
    let gs1 = pretty_lines(&symbol_png("pretty-gs1", |b| {
        b.push_fnc1_first_position()?;
        b.push_byte_data(b"010950600013435210LOT1")
    }));
    assert_line(&gs1, "payload   gs1");
    assert_line(&gs1, "  elements     (01)09506000134352 · (10)LOT1");
    assert_line(&gs1, "  gtin         09506000134352");
    // a field the scan left empty has nothing to say
    assert!(!gs1.iter().any(|l| l.starts_with("  issues")), "{gs1:#?}");
}

/// No line of a summary holds a value as the source code writes it.
#[test]
fn pretty_holds_no_word_of_the_source_code() {
    // a design whose paper is transparent: its report holds the alpha block
    let transparent = std::env::temp_dir().join("qrscan-cli-transparent.png");
    let mut design = image::open(fixture("clean/gen_v2_l.png"))
        .unwrap()
        .to_rgba8();
    for pixel in design.pixels_mut() {
        pixel.0[3] = 255 - pixel.0[0];
    }
    design.save(&transparent).unwrap();
    for path in [
        fixture("symbology/mixed-code128-qr.png"),
        fixture("degraded/logo-occluded-rescue.png"),
        transparent,
    ] {
        let (_, stdout, _) = told(qrscan().args(["--pretty", "--budget-ms", "0"]).arg(&path));
        for mark in [
            " { ",
            "Some(",
            "\"",
            "QrCode",
            "LowCorrection",
            "Dependent",
            "LightOnly",
        ] {
            assert!(!stdout.contains(mark), "{path:?}: {mark:?} in\n{stdout}");
        }
    }
}

// ---- --help starts a person off ------------------------------------------------------

/// The example of `--help` works in an empty folder: it downloads a picture
/// this repository holds, scans it, and the lines it shows are those the
/// program prints.
#[test]
fn help_shows_an_example_that_works_in_an_empty_folder() {
    let (code, help, _) = told(qrscan().arg("--help"));
    assert_eq!(code, Some(0));
    let example: Vec<&str> = help
        .lines()
        .skip_while(|line| !line.starts_with("Example"))
        .map(str::trim)
        .collect();
    let address = example
        .iter()
        .find_map(|line| line.strip_prefix("curl -fsSLO "))
        .unwrap_or_else(|| panic!("no download in\n{help}"));
    let repository = concat!(
        "https://raw.githubusercontent.com/qrcode-ai-com/qrcode-barcode-scanner-rust/v",
        env!("CARGO_PKG_VERSION"),
        "/"
    );
    let picture = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(address.strip_prefix(repository).unwrap());
    let (at, scan) = example
        .iter()
        .enumerate()
        .find_map(|(at, line)| Some((at, line.strip_prefix("qrscan ")?)))
        .unwrap();
    let shown: Vec<&str> = example[at + 1..]
        .iter()
        .copied()
        .filter(|line| !line.is_empty())
        .collect();
    // The source archive of a release leaves the pictures of the pages out
    // (SOURCE_PATHS in scripts/cli-release.py): this folder then holds none. A
    // tree that holds the others and lacks this one still fails.
    let folder = picture.parent().unwrap();
    let pictures = std::fs::read_dir(folder)
        .unwrap()
        .filter(|entry| entry.as_ref().unwrap().path().extension() == picture.extension())
        .count();
    if pictures == 0 {
        return;
    }
    let (code, stdout, _) = told(
        qrscan()
            .args(scan.split_whitespace())
            .args(["--budget-ms", "0"])
            .current_dir(folder),
    );
    assert_eq!(code, Some(0));
    assert_eq!(stdout.lines().collect::<Vec<_>>(), shown);
}
