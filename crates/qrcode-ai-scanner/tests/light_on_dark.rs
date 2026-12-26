//! Linear symbols of light bars on a dark ground (07-pipeline § Acceptance,
//! rule 3): what holds a read of dark bars to a second line holds one of
//! light bars in the same way, in every profile, beside a symbol of dark
//! bars too. Public API only. The bars are those of fixtures, drawn again
//! here cut short and turned, so that few rows cross a whole symbol.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use qrcode_barcode_scanner::{ImageInput, ScanProfile, Scanner, Symbology};

/// A symbol of a fixture, and how it is drawn.
struct Cut {
    png: &'static [u8],
    symbology: Symbology,
    text: &'static str,
    /// Pixels a module.
    module: f64,
    /// Pixels the bars are tall.
    tall: f64,
    degrees: f64,
}

macro_rules! cut {
    ($name:literal, $symbology:ident, $text:literal, $module:literal, $tall:literal, $degrees:literal) => {
        Cut {
            png: include_bytes!(concat!("../../../fixtures/symbology/", $name, ".png")),
            symbology: Symbology::$symbology,
            text: $text,
            module: $module,
            tall: $tall,
            degrees: $degrees,
        }
    };
}

/// The symbol of dark bars, upright, that stands beside one of light bars.
const DARK: Cut = cut!("code39", Code39, "SCANNER-39", 2.0, 100.0, 0.0);

/// What stands beside the light bars of a page.
#[derive(Clone, Copy, PartialEq)]
enum Beside {
    Nothing,
    /// [`DARK`], read with them.
    Read,
    /// [`DARK`], read with them but in the `frame` profile: a camera's scan
    /// ends on the light bars, read in a reduced image where its own are too
    /// small.
    NotInFrame,
}

/// One symbol of each symbology a second line is asked of.
const PAGES: [(Cut, Beside); 9] = [
    (
        cut!("ean13", Ean13, "9506000134352", 3.0, 40.0, 8.0),
        Beside::Read,
    ),
    (cut!("ean8", Ean8, "96385074", 3.0, 40.0, 8.0), Beside::Read),
    (
        cut!("upca", UpcA, "036000291452", 2.0, 24.0, 2.0),
        Beside::Read,
    ),
    (cut!("upce", UpcE, "01234565", 2.0, 40.0, 2.0), Beside::Read),
    (
        cut!("itf14", Itf, "15400141288763", 2.0, 40.0, 8.0),
        Beside::Nothing,
    ),
    (
        cut!("codabar", Codabar, "40156", 3.0, 40.0, 8.0),
        Beside::Read,
    ),
    (
        cut!("code128", Code128, "QRCAI-0042", 3.0, 40.0, 4.0),
        Beside::NotInFrame,
    ),
    (
        cut!("telepen", Telepen, "TELEPEN-4827", 2.0, 40.0, 0.0),
        Beside::Read,
    ),
    (
        cut!("code39-short-j", Code39, "J", 2.0, 40.0, 6.0),
        Beside::Read,
    ),
];

/// The bars of a fixture of upright bars, from the first to the last: where
/// each starts and ends, in modules, and how many modules they take.
fn bars(png: &[u8]) -> (Vec<(f64, f64)>, f64) {
    let picture = image::load_from_memory(png).unwrap().to_luma8();
    let row = picture.height() * 2 / 5;
    let dark: Vec<bool> = (0..picture.width())
        .map(|x| picture.get_pixel(x, row)[0] < 128)
        .collect();
    let edges: Vec<usize> = (1..dark.len())
        .filter(|x| dark[*x] != dark[x - 1])
        .collect();
    assert!(!dark[0] && edges.len().is_multiple_of(2));
    let narrowest = edges.windows(2).map(|run| run[1] - run[0]).min().unwrap();
    let at = |edge: usize| count(edge - edges[0]) / count(narrowest);
    let bars = edges
        .chunks(2)
        .map(|bar| (at(bar[0]), at(bar[1])))
        .collect();
    (bars, at(edges[edges.len() - 1]))
}

fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

/// A page, one light a pixel, row by row.
struct Page {
    width: usize,
    light: Vec<f64>,
}

/// Rows of a [`Page`].
const HEIGHT: usize = 160;

impl Page {
    /// `cut`, light on a dark ground, and on its right what stands beside it,
    /// dark on a light ground.
    fn of(cut: &Cut, beside: Beside) -> Self {
        let wide = |cut: &Cut| {
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "some hundreds of pixels"
            )]
            let long = (bars(cut.png).1 * cut.module).ceil() as usize;
            long + 60
        };
        let left = wide(cut);
        let right = if beside == Beside::Nothing {
            0
        } else {
            wide(&DARK)
        };
        let width = left + right;
        let light = (0..width * HEIGHT)
            .map(|at| if at % width < left { 0.0 } else { 255.0 })
            .collect();
        let mut page = Self { width, light };
        page.draw(cut, count(left) / 2.0, 255.0);
        if beside != Beside::Nothing {
            page.draw(&DARK, count(left) + count(right) / 2.0, -255.0);
        }
        page
    }

    /// The bars of `cut` about the column `middle`, `ink` added to the light
    /// they cover, each pixel the mean of sixteen samples.
    fn draw(&mut self, cut: &Cut, middle: f64, ink: f64) {
        let (bars, long) = bars(cut.png);
        let (sin, cos) = cut.degrees.to_radians().sin_cos();
        for (at, light) in self.light.iter_mut().enumerate() {
            let (x, y) = (count(at % self.width), count(at / self.width));
            let covered = (0..16u32)
                .filter(|sample| {
                    let dx = x + (f64::from(sample % 4) + 0.5) / 4.0 - middle;
                    let dy = y + (f64::from(sample / 4) + 0.5) / 4.0 - count(HEIGHT) / 2.0;
                    let along = (dx * cos + dy * sin) / cut.module + long / 2.0;
                    (dy * cos - dx * sin).abs() <= cut.tall / 2.0
                        && bars.iter().any(|(from, to)| (*from..*to).contains(&along))
                })
                .count();
            *light += ink * count(covered) / 16.0;
        }
    }

    /// What `profile` publishes of it, with no wall clock, the symbol of dark
    /// bars last.
    fn read(&self, profile: &ScanProfile) -> Vec<(Symbology, String)> {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "rounded and clamped to the luma range"
        )]
        let luma: Vec<u8> = self
            .light
            .iter()
            .map(|light| light.round().clamp(0.0, 255.0) as u8)
            .collect();
        let mut config = profile.clone().config();
        config.budget_ms = None;
        let (width, height) = (self.width.try_into().unwrap(), HEIGHT.try_into().unwrap());
        let report = Scanner::builder()
            .profile(ScanProfile::Custom(config))
            .build()
            .scan(ImageInput::luma8(&luma, width, height))
            .unwrap();
        assert_eq!(report.trace.engine_panics, 0);
        let mut found: Vec<_> = report
            .detections
            .into_iter()
            .map(|d| (d.symbology, d.content.text))
            .collect();
        found.sort_by_key(|(_, text)| text == DARK.text);
        found
    }
}

/// Every page of [`PAGES`] gives in `profile` what its [`Beside`] says, and
/// nothing else.
fn light_bars_are_read(profile: &ScanProfile) {
    let says = |cut: &Cut| (cut.symbology, cut.text.to_owned());
    let read: Vec<_> = PAGES
        .iter()
        .map(|(cut, beside)| Page::of(cut, *beside).read(profile))
        .collect();
    let drawn: Vec<_> = PAGES
        .iter()
        .map(|(cut, beside)| match beside {
            Beside::NotInFrame if *profile == ScanProfile::Frame => vec![says(cut)],
            Beside::Read | Beside::NotInFrame => vec![says(cut), says(&DARK)],
            Beside::Nothing => vec![says(cut)],
        })
        .collect();
    assert_eq!(read, drawn);
}

#[test]
fn light_bars_are_read_in_the_frame_profile() {
    light_bars_are_read(&ScanProfile::Frame);
}

#[test]
fn light_bars_are_read_in_the_fast_profile() {
    light_bars_are_read(&ScanProfile::Fast);
}

#[test]
fn light_bars_are_read_in_the_full_profile() {
    light_bars_are_read(&ScanProfile::Full);
}
