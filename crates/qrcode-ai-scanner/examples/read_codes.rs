//! Read every QR code and barcode of the image files named on the command line.
//!
//! ```sh
//! cargo run --release --example read_codes -- docs/assets/scenes/market.jpg
//! ```

use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Built once and used for every file. Without a time limit, the answer does not depend on how
    // busy the machine is.
    let scanner = Scanner::builder()
        .profile(ScanProfile::Full)
        .budget_ms(None)
        .build();

    for path in std::env::args().skip(1) {
        let image = std::fs::read(&path)?;
        let report = scanner.scan(ImageInput::encoded(&image))?;

        // An image without a code is a result, not an error.
        if report.detections.is_empty() {
            println!("{path}: no code");
        }
        for code in &report.detections {
            let name = code.symbology.name();
            // A stranger wrote this text: escaped, it cannot send control sequences to the terminal.
            println!("{path}: {name} {}", code.content.text.escape_debug());
            for copy in &code.occurrences {
                let points: Vec<String> = copy
                    .geometry
                    .points
                    .iter()
                    .map(|point| format!("{:.0},{:.0}", point.x, point.y))
                    .collect();
                println!("  at {}", points.join(" "));
            }
        }
    }
    Ok(())
}
