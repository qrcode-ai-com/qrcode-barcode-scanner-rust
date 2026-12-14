//! The plane corpus: every distinct plane the decode ladder hands rqrr over
//! a set of images, the grids rqrr detects on each, and the differential a
//! grid detector replacing rqrr's is held to on those planes.
//!
//! The planes come from the ladder itself: a scan records each plane an rqrr
//! pass receives ([`crate::engine::QR_PLANES`]), its scales, crops,
//! transforms and the alpha retry included, until a read stands. The scan
//! runs on the full profile with no budget, so that no wall-clock cut
//! decides which planes exist, and no score, whose schedule asks the
//! readers in the order of their measured wall time: a walk hands rqrr the
//! same planes on every run, and a table of them can be committed. A plane
//! is kept once, by its hash, with rqrr's grid list on it as the adapter
//! reads it: detected on the same bitmap ([`binarize`]) and sampled once
//! per module ([`SampledGrid`]), so its count, order, bounds, size and
//! every module.
//!
//! [`differ`] holds a detector against that list on every plane and reports
//! the first plane where the two differ, with what differs ([`Mismatch`]).
//! Two sets: a few fixtures on every run, in seconds at the test profile,
//! so that a mutant of a detector meets them; every fixture and the
//! external corpus in the ignored twins, which write their tables into
//! `QRSCAN_PLANES_OUT` when it names a directory. The external corpus is
//! found as `xtask corpus-report --external` finds it: the absolute path in
//! `QRSCAN_EXTERNAL_CORPUS`, else `corpus-external` in the repository.
//!
//! ```text
//! QRSCAN_EXTERNAL_CORPUS=<absolute corpus root> QRSCAN_PLANES_OUT=<directory> \
//!   cargo nextest run -p qrcode-barcode-scanner --run-ignored only -E 'test(/plane_corpus::/)'
//! ```
//!
//! A [`Table`] states a corpus as text, one line per distinct plane sorted by
//! its hash. Planes and modules enter it as FNV-1a 64 hashes, a function
//! fixed by its definition (std's hasher promises no stability across
//! releases), so that a table can be committed and compared once rqrr no
//! longer computes it.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{self, Write as _};
use std::ops::ControlFlow;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::time::Instant;

use super::sampled::SampledGrid;
use super::{Pass, binarize, decode, sample};
use crate::engine::QR_PLANES;
use crate::input::{ImageInput, LumaImage};
use crate::report::Point;
use crate::{ScanProfile, Scanner, ScoreDepth};

/// FNV-1a over 64 bits.
#[derive(Debug, Clone, Copy)]
struct Fnv(u64);

impl Fnv {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;

    fn new() -> Self {
        Self(Self::OFFSET)
    }

    fn write(self, bytes: &[u8]) -> Self {
        Self(bytes.iter().fold(self.0, |hash, &byte| {
            (hash ^ u64::from(byte)).wrapping_mul(Self::PRIME)
        }))
    }
}

/// A plane's identity: FNV-1a 64 of its width and height (`u32`,
/// little-endian), then its pixels, row-major.
fn plane_hash(plane: &LumaImage) -> u64 {
    Fnv::new()
        .write(&plane.width().to_le_bytes())
        .write(&plane.height().to_le_bytes())
        .write(plane.data())
        .0
}

/// A grid's modules: FNV-1a 64 of one byte per module, row-major, 1 where
/// it sampled dark.
fn modules_hash(grid: &SampledGrid) -> u64 {
    let bytes: Vec<u8> = grid.modules().iter().map(|&dark| u8::from(dark)).collect();
    Fnv::new().write(&bytes).0
}

/// What rqrr detects on one plane.
#[derive(Debug)]
pub(super) enum Grids {
    /// Its grids, in rqrr's order, each sampled once per module.
    Found(Vec<SampledGrid>),
    /// rqrr panicked detecting or sampling them (the assertions of its
    /// perspective and timing code): the adapter's pass reads nothing there.
    Panicked,
}

/// rqrr's grids on a `width`-pixel-wide plane binarized as `black`,
/// detected and sampled as [`decode`] detects and samples them.
fn rqrr_grids_of(width: usize, black: &[bool]) -> Grids {
    let height = black.len().checked_div(width).unwrap_or(0);
    catch_unwind(AssertUnwindSafe(|| {
        let mut prepared =
            rqrr::PreparedImage::prepare_from_bitmap(width, height, |x, y| black[y * width + x]);
        prepared.detect_grids().iter().map(sample).collect()
    }))
    .map_or(Grids::Panicked, Grids::Found)
}

/// rqrr's grids on `plane`, as [`decode`] detects and samples them.
pub(super) fn rqrr_grids(plane: &LumaImage) -> Grids {
    rqrr_grids_of(plane.width() as usize, &binarize(plane))
}

/// The scanner of every walk: the full profile, without its budget and
/// without the score. The score orders the readers of a stress cell by the
/// wall time of their last passes (its schedule): which planes it hands rqrr
/// then varies from run to run, where the ladder's do not.
fn scanner() -> Scanner {
    let mut config = ScanProfile::Full.config();
    config.budget_ms = None;
    config.score_depth = ScoreDepth::Off;
    Scanner::builder()
        .profile(ScanProfile::Custom(config))
        .build()
}

/// The planes a scan of the encoded `image` hands rqrr, in order, repeats
/// included; `None` when the scanner refuses the image.
fn planes_of(scanner: &Scanner, image: &[u8]) -> Option<Vec<LumaImage>> {
    QR_PLANES.with(|planes| planes.replace(Some(Vec::new())));
    let report = scanner.scan(ImageInput::encoded(image));
    let planes = QR_PLANES.with(|planes| planes.replace(None));
    report.ok().and(planes)
}

/// What a walk met.
#[derive(Debug, Default)]
pub(super) struct Walked {
    /// Images scanned.
    pub(super) images: usize,
    /// The images the scanner refused.
    pub(super) refused: Vec<String>,
    /// Planes handed to rqrr, repeats included.
    pub(super) handed: usize,
    /// Distinct planes.
    pub(super) distinct: usize,
}

/// Walks `images` (a label and a path each) in order, and calls `visit` once
/// per distinct plane, when an image first hands it over: with that image's
/// label, the plane's hash and the plane. The walk ends early when `visit`
/// breaks.
pub(super) fn walk(
    images: &[(String, PathBuf)],
    mut visit: impl FnMut(&str, u64, &LumaImage) -> ControlFlow<()>,
) -> Walked {
    let scanner = scanner();
    let mut seen = BTreeSet::new();
    let mut walked = Walked::default();
    'images: for (label, path) in images {
        let started = Instant::now();
        let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        walked.images += 1;
        let Some(planes) = planes_of(&scanner, &bytes) else {
            println!("{label}: refused");
            walked.refused.push(label.clone());
            continue;
        };
        let (handed, known) = (planes.len(), seen.len());
        walked.handed += handed;
        for plane in planes {
            let hash = plane_hash(&plane);
            if seen.insert(hash) && visit(label, hash, &plane).is_break() {
                break 'images;
            }
        }
        println!(
            "{label}: {handed} planes, {} new, {} ms",
            seen.len() - known,
            started.elapsed().as_millis()
        );
    }
    walked.distinct = seen.len();
    walked
}

/// One plane as a detector under test receives it.
pub(super) struct Plane<'a> {
    /// Its identity ([`plane_hash`]).
    pub(super) hash: u64,
    /// The plane.
    pub(super) luma: &'a LumaImage,
    /// The plane as rqrr receives it ([`binarize`]): row-major, `true` where
    /// a pixel is black.
    pub(super) black: &'a [bool],
}

/// The first way a detector's grids on one plane differ from rqrr's, asked
/// in this order: their count, their order, then grid by grid its size, its
/// bounds and its modules, row-major.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Difference {
    /// The detector panicked on the plane.
    Panicked,
    /// Another number of grids.
    Count { rqrr: usize, detector: usize },
    /// The same grids in another order: the first position whose grid is
    /// another of rqrr's.
    Order { grid: usize },
    /// The grid at `grid` has another module count per side.
    Size {
        grid: usize,
        rqrr: usize,
        detector: usize,
    },
    /// The grid at `grid` has other bounds.
    Bounds {
        grid: usize,
        rqrr: [Point; 4],
        detector: [Point; 4],
    },
    /// The grid at `grid` sampled module (`row`, `column`) otherwise: dark
    /// for rqrr when `rqrr`.
    Module {
        grid: usize,
        row: usize,
        column: usize,
        rqrr: bool,
    },
}

/// Whether two sampled grids are the same: size, bounds and every module.
fn same(a: &SampledGrid, b: &SampledGrid) -> bool {
    a.size() == b.size() && a.bounds() == b.bounds() && a.modules() == b.modules()
}

/// Whether `detector` lists the grids of `rqrr`, each once, in any order.
fn permutes(rqrr: &[SampledGrid], detector: &[SampledGrid]) -> bool {
    let mut taken = vec![false; rqrr.len()];
    rqrr.len() == detector.len()
        && detector.iter().all(|grid| {
            let found = (0..rqrr.len()).find(|&i| !taken[i] && same(&rqrr[i], grid));
            found.inspect(|&i| taken[i] = true).is_some()
        })
}

/// How `detector` differs from rqrr's grids on one plane: `None` when they
/// are the same list.
pub(super) fn difference(rqrr: &[SampledGrid], detector: &[SampledGrid]) -> Option<Difference> {
    if rqrr.len() != detector.len() {
        return Some(Difference::Count {
            rqrr: rqrr.len(),
            detector: detector.len(),
        });
    }
    let grid = rqrr.iter().zip(detector).position(|(a, b)| !same(a, b))?;
    let (a, b) = (&rqrr[grid], &detector[grid]);
    Some(if permutes(rqrr, detector) {
        Difference::Order { grid }
    } else if a.size() != b.size() {
        Difference::Size {
            grid,
            rqrr: a.size(),
            detector: b.size(),
        }
    } else if a.bounds() != b.bounds() {
        Difference::Bounds {
            grid,
            rqrr: a.bounds(),
            detector: b.bounds(),
        }
    } else {
        // same size, same bounds, not the same grid: a module differs
        let module = a
            .modules()
            .iter()
            .zip(b.modules())
            .position(|(x, y)| x != y)
            .unwrap();
        Difference::Module {
            grid,
            row: module / a.size(),
            column: module % a.size(),
            rqrr: a.modules()[module],
        }
    })
}

/// The first plane of a walk where a detector differs from rqrr.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Mismatch {
    /// The image that first handed the plane over.
    pub(super) image: String,
    /// The plane ([`plane_hash`]).
    pub(super) plane: u64,
    /// What differs there.
    pub(super) difference: Difference,
}

impl fmt::Display for Mismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}, plane {:016x}: {:?}",
            self.image, self.plane, self.difference
        )
    }
}

/// What a detector agreed with rqrr on.
#[derive(Debug, Default, PartialEq)]
pub(super) struct Agreed {
    /// Distinct planes the detector was held against, those where rqrr
    /// panicked included.
    pub(super) planes: usize,
    /// rqrr's grids on them, every one the detector's too.
    pub(super) grids: usize,
    /// The planes where rqrr panicked, with the number of grids the detector
    /// found there: nothing to hold it against, the caller judges them.
    pub(super) unjudged: Vec<(u64, usize)>,
}

/// Holds `detector` against rqrr on every distinct plane the ladder hands
/// rqrr over `images`, in walk order: what they agreed on, or the first
/// plane where they differ and how. The detector receives each plane with
/// its binarization; a panic of the detector is a difference.
pub(super) fn differ(
    images: &[(String, PathBuf)],
    mut detector: impl FnMut(&Plane<'_>) -> Vec<SampledGrid>,
) -> Result<Agreed, Mismatch> {
    let mut agreed = Agreed::default();
    let mut mismatch = None;
    walk(images, |image, hash, luma| {
        mismatch = hold(&mut detector, &mut agreed, image, hash, luma);
        if mismatch.is_some() {
            ControlFlow::Break(())
        } else {
            ControlFlow::Continue(())
        }
    });
    mismatch.map_or(Ok(agreed), Err)
}

/// [`differ`] over planes a walk kept ([`kept`]): each with the image that
/// first handed it over and its hash, in walk order.
pub(super) fn differ_on(
    planes: &[(String, u64, LumaImage)],
    mut detector: impl FnMut(&Plane<'_>) -> Vec<SampledGrid>,
) -> Result<Agreed, Mismatch> {
    let mut agreed = Agreed::default();
    for (image, hash, luma) in planes {
        if let Some(mismatch) = hold(&mut detector, &mut agreed, image, *hash, luma) {
            return Err(mismatch);
        }
    }
    Ok(agreed)
}

/// Holds `detector` against rqrr on one plane, counting into `agreed` what
/// they agree on: the difference, if any.
fn hold(
    detector: &mut impl FnMut(&Plane<'_>) -> Vec<SampledGrid>,
    agreed: &mut Agreed,
    image: &str,
    hash: u64,
    luma: &LumaImage,
) -> Option<Mismatch> {
    let black = binarize(luma);
    let plane = Plane {
        hash,
        luma,
        black: &black,
    };
    let listed = catch_unwind(AssertUnwindSafe(|| detector(&plane)));
    agreed.planes += 1;
    let differs = match (rqrr_grids_of(luma.width() as usize, &black), listed) {
        (_, Err(_)) => Some(Difference::Panicked),
        (Grids::Panicked, Ok(listed)) => {
            agreed.unjudged.push((hash, listed.len()));
            None
        }
        (Grids::Found(rqrr), Ok(listed)) => {
            let differs = difference(&rqrr, &listed);
            if differs.is_none() {
                agreed.grids += rqrr.len();
            }
            differs
        }
    };
    differs.map(|difference| Mismatch {
        image: image.to_owned(),
        plane: hash,
        difference,
    })
}

/// The distinct planes a walk of `images` meets, in walk order, each with
/// the image that first handed it over and its hash.
pub(super) fn kept(images: &[(String, PathBuf)]) -> (Vec<(String, u64, LumaImage)>, Walked) {
    let mut planes = Vec::new();
    let walked = walk(images, |image, hash, luma| {
        planes.push((image.to_owned(), hash, luma.clone()));
        ControlFlow::Continue(())
    });
    (planes, walked)
}

/// One distinct plane of a table.
#[derive(Debug)]
struct Row {
    width: u32,
    height: u32,
    grids: Grids,
    /// The image that first handed it over.
    source: String,
}

/// A plane corpus: its distinct planes by hash, with rqrr's grids on each.
#[derive(Debug, Default)]
pub(super) struct Table {
    rows: BTreeMap<u64, Row>,
}

/// What a table holds.
#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    /// Distinct planes.
    planes: usize,
    /// Planes where rqrr found at least one grid.
    with_grids: usize,
    /// Grids over every plane.
    grids: usize,
    /// Planes where rqrr panicked.
    panics: usize,
}

impl Table {
    /// Adds a plane; a plane already there keeps its first line.
    fn add(&mut self, source: &str, hash: u64, plane: &LumaImage, grids: Grids) {
        self.rows.entry(hash).or_insert_with(|| Row {
            width: plane.width(),
            height: plane.height(),
            grids,
            source: source.to_owned(),
        });
    }

    /// What the table holds.
    fn counts(&self) -> Counts {
        self.rows
            .values()
            .fold(Counts::default(), |counts, row| match &row.grids {
                Grids::Found(found) => Counts {
                    planes: counts.planes + 1,
                    with_grids: counts.with_grids + usize::from(!found.is_empty()),
                    grids: counts.grids + found.len(),
                    ..counts
                },
                Grids::Panicked => Counts {
                    planes: counts.planes + 1,
                    panics: counts.panics + 1,
                    ..counts
                },
            })
    }

    /// The module counts of the grids on the planes `source` first handed
    /// over, each once, and the most grids on one of those planes.
    fn sizes_from(&self, source: &str) -> (BTreeSet<usize>, usize) {
        let found = self.rows.values().filter(|row| row.source == source);
        found.fold((BTreeSet::new(), 0), |(mut sizes, most), row| {
            let Grids::Found(grids) = &row.grids else {
                return (sizes, most);
            };
            sizes.extend(grids.iter().map(SampledGrid::size));
            (sizes, most.max(grids.len()))
        })
    }

    /// The table as text: a header, then one line per plane in hash order.
    pub(super) fn tsv(&self) -> String {
        let mut text = String::from(
            "# Every distinct plane the decode ladder hands rqrr (full profile, no budget,\n\
             # no score), sorted by plane, with the grids rqrr 0.11.0 detects on it.\n\
             # plane: FNV-1a 64 of the width and height (u32, little-endian), then the pixels.\n\
             # grids: in rqrr's order, `;` between them, each `size@x,y x,y x,y x,y#modules`:\n\
             # the frame of size + 1 cells (top-left, top-right, bottom-right, bottom-left)\n\
             # and FNV-1a 64 of the modules, row-major, one byte each (1 dark); `-` none.\n\
             # count `panic`: rqrr panicked on the plane.\n\
             # plane\twidth\theight\tcount\tgrids\tfirst image\n",
        );
        for (hash, row) in &self.rows {
            let (count, grids) = match &row.grids {
                Grids::Panicked => ("panic".to_owned(), "-".to_owned()),
                Grids::Found(found) if found.is_empty() => ("0".to_owned(), "-".to_owned()),
                Grids::Found(found) => (
                    found.len().to_string(),
                    found
                        .iter()
                        .map(|grid| {
                            let [a, b, c, d] = grid.bounds();
                            format!(
                                "{}@{},{} {},{} {},{} {},{}#{:016x}",
                                grid.size(),
                                a.x,
                                a.y,
                                b.x,
                                b.y,
                                c.x,
                                c.y,
                                d.x,
                                d.y,
                                modules_hash(grid)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(";"),
                ),
            };
            writeln!(
                text,
                "{hash:016x}\t{}\t{}\t{count}\t{grids}\t{}",
                row.width, row.height, row.source
            )
            .unwrap();
        }
        text
    }
}

/// Whether each of `items` is one of `grids` (as `is` says), in their order.
fn in_order<T>(
    items: impl IntoIterator<Item = T>,
    grids: &[SampledGrid],
    is: impl Fn(&T, &SampledGrid) -> bool,
) -> bool {
    let mut rest = grids.iter();
    items
        .into_iter()
        .all(|item| rest.any(|grid| is(&item, grid)))
}

/// rqrr's grids on `plane`, held against the adapter's own pass over it:
/// every read it publishes, every decode it refuses and every rescue input
/// it keeps is one of those grids, in their order, at its bounds, a rescue
/// input with the grid's own stream. The corpus is the adapter's view of the
/// plane, not another one.
fn adapter_grids(label: &str, hash: u64, plane: &LumaImage) -> Grids {
    let grids = rqrr_grids(plane);
    let pass = catch_unwind(AssertUnwindSafe(|| decode(plane, false)));
    let what = format!("{label}, plane {hash:016x}");
    match (&grids, pass) {
        (
            Grids::Found(found),
            Ok(Pass {
                found: reads,
                rescue,
                refused,
            }),
        ) => {
            assert!(reads.len() + refused.len() <= found.len(), "{what}");
            assert!(
                in_order(&reads, found, |read, grid| {
                    read.corners == Some(grid.bounds())
                        && read
                            .version
                            .is_none_or(|v| usize::from(v) * 4 + 17 == grid.size())
                }),
                "{what}: reads"
            );
            assert!(
                in_order(&refused, found, |refusal, grid| refusal.place
                    == Some(grid.bounds())),
                "{what}: refusals"
            );
            assert!(
                in_order(&rescue, found, |candidate, grid| {
                    candidate.corners == grid.bounds()
                        && grid.read(false).is_some_and(|oriented| {
                            oriented.stream.bits == candidate.stream.bits
                                && oriented.stream.bit_len == candidate.stream.bit_len
                        })
                }),
                "{what}: rescue inputs"
            );
        }
        // the adapter's pass panics wherever detection does
        (Grids::Panicked, pass) => assert!(pass.is_err(), "{what}"),
        // decoding a grid may panic where detecting it did not: nothing to
        // hold the grids against
        (Grids::Found(_), Err(_)) => {}
    }
    grids
}

/// The table of planes a walk kept ([`kept`]), every plane checked against
/// the adapter.
fn table_of(planes: &[(String, u64, LumaImage)]) -> Table {
    let mut table = Table::default();
    for (image, hash, plane) in planes {
        table.add(image, *hash, plane, adapter_grids(image, *hash, plane));
    }
    table
}

/// The corpus of `images`, every plane checked against the adapter, walked
/// without keeping its planes.
fn table(images: &[(String, PathBuf)]) -> (Table, Walked) {
    let mut table = Table::default();
    let walked = walk(images, |label, hash, plane| {
        table.add(label, hash, plane, adapter_grids(label, hash, plane));
        ControlFlow::Continue(())
    });
    (table, walked)
}

/// The repository root.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The image extensions `xtask corpus-report` walks.
const IMAGE_EXTENSIONS: [&str; 6] = ["png", "jpg", "jpeg", "webp", "gif", "bmp"];

/// The images under `dir`, recursively.
fn images_under(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            images_under(&path, found);
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                IMAGE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
            })
        {
            found.push(path);
        }
    }
}

/// Each fixture image named relative to the repository, labelled by name.
fn fixtures(names: &[&str]) -> Vec<(String, PathBuf)> {
    let root = repository();
    names
        .iter()
        .map(|name| ((*name).to_owned(), root.join(name)))
        .collect()
}

/// Writes `table` as `name` into `QRSCAN_PLANES_OUT`, when it is set.
fn write_out(name: &str, table: &Table) {
    if let Some(dir) = std::env::var_os("QRSCAN_PLANES_OUT") {
        let path = Path::new(&dir).join(name);
        std::fs::write(&path, table.tsv()).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    }
}

/// Prints what a walk met and how long it took.
fn summary(name: &str, table: &Table, walked: &Walked, started: Instant) {
    let counts = table.counts();
    println!(
        "{name}: {} images ({} refused), {} planes handed, {} distinct, {} with a grid, \
         {} grids, {} planes where rqrr panicked, {:.1} s",
        walked.images,
        walked.refused.len(),
        walked.handed,
        walked.distinct,
        counts.with_grids,
        counts.grids,
        counts.panics,
        started.elapsed().as_secs_f64()
    );
}

#[test]
fn planes_and_modules_hash_with_fnv_1a_64() {
    // the function's published vectors: a committed table keeps its meaning
    assert_eq!(Fnv::new().write(b"").0, 0xcbf2_9ce4_8422_2325);
    assert_eq!(Fnv::new().write(b"a").0, 0xaf63_dc4c_8601_ec8c);
    assert_eq!(Fnv::new().write(b"foobar").0, 0x8594_4171_f739_67e8);
    assert_eq!(
        Fnv::new().write(b"foo").write(b"bar").0,
        0x8594_4171_f739_67e8
    );
    // a plane is its width, height and pixels, in one stream
    let pixels = vec![7, 8, 9, 10, 11, 12];
    let plane = LumaImage::new(pixels.clone(), 3, 2);
    let stream = [3, 0, 0, 0, 2, 0, 0, 0, 7, 8, 9, 10, 11, 12];
    assert_eq!(plane_hash(&plane), Fnv::new().write(&stream).0);
    // the same pixels in another shape are another plane
    assert_ne!(
        plane_hash(&plane),
        plane_hash(&LumaImage::new(pixels, 2, 3))
    );
    // a grid's modules are one byte each, row-major
    let grid = SampledGrid::new(2, [Point { x: 0.0, y: 0.0 }; 4], |row, column| {
        (row, column) == (0, 1)
    });
    assert_eq!(modules_hash(&grid), Fnv::new().write(&[0, 1, 0, 0]).0);
}

/// A QR Code of `content` at EC M, `scale` px a module, a quiet zone of four
/// modules: the plane, its modules per side and the dark modules, row-major.
fn render(content: &[u8], scale: u32) -> (LumaImage, usize, Vec<bool>) {
    let code = qrcode::QrCode::with_error_correction_level(content, qrcode::EcLevel::M).unwrap();
    let dark = code
        .to_colors()
        .iter()
        .map(|&color| color == qrcode::Color::Dark)
        .collect();
    let image = code
        .render::<image::Luma<u8>>()
        .module_dimensions(scale, scale)
        .build();
    let (width, height) = image.dimensions();
    (
        LumaImage::new(image.into_raw(), width, height),
        code.width(),
        dark,
    )
}

/// rqrr's grids on `plane`, which must not panic.
fn grids_on(plane: &LumaImage) -> Vec<SampledGrid> {
    match rqrr_grids(plane) {
        Grids::Found(found) => found,
        Grids::Panicked => panic!("rqrr panicked"),
    }
}

#[test]
fn a_rendered_symbol_is_one_grid_at_its_frame_with_every_module() {
    let (plane, size, dark) = render(b"https://qrcode-ai.com/plane-corpus", 6);
    let [grid] = grids_on(&plane).try_into().unwrap();
    assert_eq!(grid.size(), size);
    assert_eq!(grid.modules(), dark);
    // the frame of size + 1 cells from the symbol's corner, past its quiet
    // zone, at most a pixel off
    let (near, far) = (24.0, 24.0 + 6.0 * (size as f32 + 1.0));
    let frame = [(near, near), (far, near), (far, far), (near, far)];
    for (corner, (x, y)) in grid.bounds().into_iter().zip(frame) {
        assert!(
            (corner.x - x).abs() <= 1.0 && (corner.y - y).abs() <= 1.0,
            "{:?} for ({x}, {y})",
            grid.bounds()
        );
    }
    // its line: the plane, one grid, its frame and the modules' hash
    let mut table = Table::default();
    table.add("render", plane_hash(&plane), &plane, rqrr_grids(&plane));
    let modules = dark.iter().map(|&dark| u8::from(dark)).collect::<Vec<_>>();
    let [a, b, c, d] = grid.bounds();
    assert_eq!(
        table.tsv().lines().last(),
        Some(
            format!(
                "{:016x}\t{}\t{}\t1\t{size}@{},{} {},{} {},{} {},{}#{:016x}\trender",
                plane_hash(&plane),
                plane.width(),
                plane.height(),
                a.x,
                a.y,
                b.x,
                b.y,
                c.x,
                c.y,
                d.x,
                d.y,
                Fnv::new().write(&modules).0
            )
            .as_str()
        )
    );
}

#[test]
fn a_table_lists_every_plane_once_in_hash_order() {
    let (symbol, size, _) = render(b"https://qrcode-ai.com/two-planes", 4);
    let blank = LumaImage::new(vec![255; 64 * 48], 64, 48);
    assert!(matches!(rqrr_grids(&blank), Grids::Found(found) if found.is_empty()));
    let mut table = Table::default();
    table.add("blank", 0xffff_0000_0000_0001, &blank, rqrr_grids(&blank));
    table.add(
        "symbol",
        0x00ff_0000_0000_0002,
        &symbol,
        rqrr_grids(&symbol),
    );
    table.add("panicked", 0x0000_0000_0000_0003, &blank, Grids::Panicked);
    // a plane added again keeps its first line
    table.add(
        "blank again",
        0xffff_0000_0000_0001,
        &blank,
        Grids::Panicked,
    );
    let text = table.tsv();
    let lines: Vec<_> = text.lines().filter(|line| !line.starts_with('#')).collect();
    let fields = |line: &str| line.split('\t').map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(lines.len(), 3, "{text}");
    assert_eq!(
        fields(lines[0]),
        ["0000000000000003", "64", "48", "panic", "-", "panicked"]
    );
    let symbol_line = fields(lines[1]);
    let edge = ((size + 8) * 4).to_string();
    assert_eq!(
        symbol_line[..4],
        ["00ff000000000002", edge.as_str(), edge.as_str(), "1"]
    );
    assert!(
        symbol_line[4].starts_with(&format!("{size}@")),
        "{}",
        symbol_line[4]
    );
    assert_eq!(symbol_line[5], "symbol");
    assert_eq!(
        fields(lines[2]),
        ["ffff000000000001", "64", "48", "0", "-", "blank"]
    );
    let counts = Counts {
        planes: 3,
        with_grids: 1,
        grids: 1,
        panics: 1,
    };
    assert_eq!(table.counts(), counts);
    assert_eq!(table.sizes_from("symbol"), (BTreeSet::from([size]), 1));
    assert_eq!(table.sizes_from("blank"), (BTreeSet::new(), 0));
}

/// `grid` at `bounds`, with module (`row`, `column`) flipped when `flip`
/// names one.
fn rebuilt(grid: &SampledGrid, bounds: [Point; 4], flip: Option<(usize, usize)>) -> SampledGrid {
    let size = grid.size();
    SampledGrid::new(size, bounds, |row, column| {
        grid.modules()[row * size + column] != (flip == Some((row, column)))
    })
}

/// `grid` with module (`row`, `column`) flipped.
fn flipped(grid: &SampledGrid, row: usize, column: usize) -> SampledGrid {
    rebuilt(grid, grid.bounds(), Some((row, column)))
}

/// A copy of `grid`.
fn copied(grid: &SampledGrid) -> SampledGrid {
    rebuilt(grid, grid.bounds(), None)
}

#[test]
fn a_difference_names_the_first_thing_that_differs() {
    let [small] = grids_on(&render(b"small", 4).0).try_into().unwrap();
    let [large] = grids_on(&render(&[b'L'; 100], 4).0).try_into().unwrap();
    let rqrr = [copied(&small), copied(&large)];
    assert_eq!(difference(&rqrr, &[copied(&small), copied(&large)]), None);
    assert_eq!(difference(&[], &[]), None);
    // a grid dropped, or one found more
    assert_eq!(
        difference(&rqrr, &[copied(&small)]),
        Some(Difference::Count {
            rqrr: 2,
            detector: 1
        })
    );
    assert_eq!(
        difference(&[], &[copied(&small)]),
        Some(Difference::Count {
            rqrr: 0,
            detector: 1
        })
    );
    // the same grids in another order
    assert_eq!(
        difference(&rqrr, &[copied(&large), copied(&small)]),
        Some(Difference::Order { grid: 0 })
    );
    // one module flipped, the first differing grid named
    let (row, column) = (small.size() / 2, small.size() - 1);
    assert_eq!(
        difference(&rqrr, &[copied(&small), flipped(&large, 3, 5)]),
        Some(Difference::Module {
            grid: 1,
            row: 3,
            column: 5,
            rqrr: large.modules()[3 * large.size() + 5]
        })
    );
    assert_eq!(
        difference(&rqrr, &[flipped(&small, row, column), copied(&small)]),
        Some(Difference::Module {
            grid: 0,
            row,
            column,
            rqrr: small.modules()[row * small.size() + column]
        })
    );
    // a flipped grid is no longer the same: no reorder either
    assert_eq!(
        difference(&rqrr, &[copied(&large), flipped(&small, 0, 0)]),
        Some(Difference::Size {
            grid: 0,
            rqrr: small.size(),
            detector: large.size()
        })
    );
    // other bounds
    let mut bounds = small.bounds();
    bounds[2].x += 1.0;
    assert_eq!(
        difference(&rqrr, &[rebuilt(&small, bounds, None), copied(&large)]),
        Some(Difference::Bounds {
            grid: 0,
            rqrr: small.bounds(),
            detector: bounds
        })
    );
}

/// The fixtures walked on every run, seconds at the test profile: a clean
/// symbol at two versions, an FNC1 symbol rqrr detects and refuses to
/// decode, a symbol no reader decodes whole (its grid is a rescue input), a
/// photographed one, two symbols in one image, a symbol light on dark, and
/// images without a QR Code.
const EVERY_RUN: [&str; 9] = [
    "fixtures/clean/gen_v2_m.png",
    "fixtures/clean/gen_v10_h.png",
    "fixtures/clean/gs1-fnc1.png",
    "fixtures/degraded/logo-occluded-rescue.png",
    "fixtures/degraded/exif6-rotated-qr.jpg",
    TWO_SYMBOLS,
    "fixtures/symbology/qr-digital-link-reversed.png",
    "fixtures/symbology/code128.png",
    "fixtures/symbology/datamatrix.png",
];

#[test]
fn the_planes_of_a_few_fixtures_hold_the_grids_the_adapter_reads() {
    let started = Instant::now();
    let images = fixtures(&EVERY_RUN);
    let (planes, walked) = kept(&images);
    let table = table_of(&planes);
    summary("every run", &table, &walked, started);
    assert!(walked.refused.is_empty(), "{:?}", walked.refused);
    assert_eq!(walked.images, EVERY_RUN.len());
    assert_eq!(table.rows.len(), walked.distinct);
    assert!(walked.handed >= walked.distinct);
    assert_eq!(table.counts().panics, 0);
    // rqrr found on the planes of each image the symbols it holds, at their
    // module counts and never two at once where there is one: version 2,
    // version 10, the FNC1 symbol (version 3), the occluded one (version
    // 5); two symbols on one plane; none in a Code 128 or a Data Matrix
    // symbol
    let sizes = |image: &str| table.sizes_from(image);
    assert_eq!(sizes(EVERY_RUN[0]), (BTreeSet::from([25]), 1));
    assert_eq!(sizes(EVERY_RUN[1]), (BTreeSet::from([57]), 1));
    assert_eq!(sizes(EVERY_RUN[2]), (BTreeSet::from([29]), 1));
    assert_eq!(sizes(EVERY_RUN[3]), (BTreeSet::from([37]), 1));
    assert_eq!(sizes(TWO_SYMBOLS), (BTreeSet::from([29]), 2));
    assert_eq!(sizes(EVERY_RUN[7]), (BTreeSet::new(), 0));
    assert_eq!(sizes(EVERY_RUN[8]), (BTreeSet::new(), 0));
    for image in EVERY_RUN {
        assert!(
            table.rows.values().any(|row| row.source == image),
            "{image}"
        );
    }
    // a second walk hands rqrr the same planes in the same order: a table
    // of them can be committed, and a first difference is the same plane
    let hashes = |planes: &[(String, u64, LumaImage)]| {
        planes.iter().map(|(_, hash, _)| *hash).collect::<Vec<_>>()
    };
    assert_eq!(hashes(&kept(&images).0), hashes(&planes));
}

/// rqrr's grids on a plane through its own greyscale path: a detector apart
/// from the bitmap the adapter hands rqrr, which finds the same grids.
fn rqrr_from_greyscale(plane: &Plane<'_>) -> Vec<SampledGrid> {
    let (width, data) = (plane.luma.width() as usize, plane.luma.data());
    let height = plane.luma.height() as usize;
    let mut prepared =
        rqrr::PreparedImage::prepare_from_greyscale(width, height, |x, y| data[y * width + x]);
    prepared.detect_grids().iter().map(sample).collect()
}

/// A detector that differs from rqrr: rqrr's grids, changed by `change` on
/// every plane whose grids `applies` to.
fn perturbed(
    applies: impl Fn(&[SampledGrid]) -> bool,
    change: impl Fn(&mut Vec<SampledGrid>),
) -> impl FnMut(&Plane<'_>) -> Vec<SampledGrid> {
    move |plane| {
        let width = plane.luma.width() as usize;
        let Grids::Found(mut grids) = rqrr_grids_of(width, plane.black) else {
            return Vec::new();
        };
        if applies(&grids) {
            change(&mut grids);
        }
        grids
    }
}

/// A fixture whose ladder hands rqrr a plane with two symbols on it.
const TWO_SYMBOLS: &str = "fixtures/eci/eci4-eci26-equal-text.png";

#[test]
fn the_harness_reports_the_first_plane_a_detector_differs_on() {
    // a plane without a grid, one with a grid, one with two
    let images = fixtures(&[EVERY_RUN[7], EVERY_RUN[0], TWO_SYMBOLS]);
    let (planes, _) = kept(&images);
    let grids: Vec<_> = planes.iter().map(|(_, _, luma)| grids_on(luma)).collect();
    // rqrr through another path agrees with rqrr on every plane of a walk,
    // each handed to it once, in walk order, with its hash
    let mut handed = Vec::new();
    let agreed = differ(&images, |plane| {
        assert_eq!(plane.hash, plane_hash(plane.luma));
        handed.push(plane.hash);
        rqrr_from_greyscale(plane)
    })
    .unwrap();
    let order: Vec<_> = planes.iter().map(|(_, hash, _)| *hash).collect();
    assert_eq!(handed, order);
    let total = grids.iter().map(Vec::len).sum();
    let all = Agreed {
        planes: planes.len(),
        grids: total,
        unjudged: Vec::new(),
    };
    assert_eq!(agreed, all);
    assert_eq!(differ_on(&planes, rqrr_from_greyscale), Ok(all));
    assert_eq!(grids.iter().map(Vec::len).collect::<Vec<_>>(), [0, 1, 2]);
    // a dropped grid, two grids swapped, one module flipped: each is named
    // on the first plane, in walk order, where it happens, with the image
    // that handed that plane over; the planes before it agree
    let differs = |applies: fn(&[SampledGrid]) -> bool, change: fn(&mut Vec<SampledGrid>)| {
        let mismatch = differ_on(&planes, perturbed(applies, change)).unwrap_err();
        let at = planes
            .iter()
            .position(|(_, hash, _)| *hash == mismatch.plane);
        let at = at.unwrap();
        assert_eq!(mismatch.image, planes[at].0);
        (mismatch.difference, at)
    };
    let (dropped, at) = differs(
        |grids| !grids.is_empty(),
        |grids| {
            grids.pop();
        },
    );
    let fewer = Difference::Count {
        rqrr: 1,
        detector: 0,
    };
    assert_eq!((dropped, at), (fewer, 1));
    let (swapped, at) = differs(|grids| grids.len() >= 2, |grids| grids.swap(0, 1));
    assert_eq!((swapped, at), (Difference::Order { grid: 0 }, 2));
    let (one, at) = differs(
        |grids| !grids.is_empty(),
        |grids| grids[0] = flipped(&grids[0], 8, 8),
    );
    let flip = Difference::Module {
        grid: 0,
        row: 8,
        column: 8,
        rqrr: grids[1][0].modules()[8 * grids[1][0].size() + 8],
    };
    assert_eq!((one, at), (flip, 1));
    // a detector that panics is a difference too, on the first plane
    let mismatch = differ_on(&planes, |_| panic!("a detector bug")).unwrap_err();
    assert_eq!(mismatch.plane, planes[0].1);
    assert_eq!(mismatch.difference, Difference::Panicked);
}

#[test]
#[ignore = "every fixture: minutes at the test profile"]
fn every_fixture_plane_holds_the_grids_the_adapter_reads() {
    let started = Instant::now();
    let root = repository();
    let mut paths = Vec::new();
    images_under(&root.join("fixtures"), &mut paths);
    paths.sort();
    let images: Vec<_> = paths
        .into_iter()
        .map(|path| {
            let label = path.strip_prefix(&root).unwrap().display().to_string();
            (label, path)
        })
        .collect();
    let (table, walked) = table(&images);
    summary("fixtures", &table, &walked, started);
    write_out("fixtures.tsv", &table);
    assert!(walked.refused.is_empty(), "{:?}", walked.refused);
    assert_eq!(walked.images, images.len());
    // a walk hands rqrr the same planes again: every plane of the every-run
    // set is one of them
    walk(&fixtures(&EVERY_RUN), |label, hash, _| {
        assert!(table.rows.contains_key(&hash), "{label}: {hash:016x}");
        ControlFlow::Continue(())
    });
}

#[test]
#[ignore = "the external corpus: outside the repository, minutes at the test profile"]
fn every_external_plane_holds_the_grids_the_adapter_reads() {
    let started = Instant::now();
    // the corpus root as `xtask corpus-report --external` takes it: an
    // absolute `QRSCAN_EXTERNAL_CORPUS`, or `corpus-external` in the
    // repository; a run asked for never passes without its corpus
    let root = std::env::var_os("QRSCAN_EXTERNAL_CORPUS")
        .map_or_else(|| repository().join("corpus-external"), PathBuf::from);
    assert!(
        root.is_absolute() && root.is_dir(),
        "no external corpus at {} (QRSCAN_EXTERNAL_CORPUS takes an absolute path)",
        root.display()
    );
    // every image the committed manifest pins, `aux` files left out
    let manifest = std::fs::read_to_string(repository().join("corpus-external.tsv")).unwrap();
    let mut images: Vec<_> = manifest
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .filter_map(|line| {
            let mut fields = line.split('\t');
            let (status, path) = (fields.next()?, fields.nth(1)?);
            (status != "aux").then(|| (format!("external/{path}"), root.join(path)))
        })
        .collect();
    images.sort();
    let (table, walked) = table(&images);
    summary("external", &table, &walked, started);
    write_out("external.tsv", &table);
    assert!(walked.refused.is_empty(), "{:?}", walked.refused);
    assert_eq!(walked.images, images.len());
}
