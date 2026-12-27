//! The modules of a grid: each sampled once and kept as a bit, then read one
//! way round or the other.

use super::MaskedStream;
use super::locate::{decode_format, format_words, masked_stream, version_word};
use super::qr_grids::Hidden;
use crate::report::EcLevel;
use crate::rescue::{Acceptance, Rederived, rederive};

/// Which way round a grid is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Orientation {
    /// As sampled.
    Sampled,
    /// Rows for columns: a symbol mirrored left to right samples as its
    /// transpose.
    Transposed,
}

/// The modules of a square grid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Modules {
    size: usize,
    /// One bit each, set where it is dark, row after row, the first of a byte
    /// in its highest bit.
    bits: Vec<u8>,
}

impl Modules {
    /// The modules of a grid of `size` a side; `dark` is asked once of each,
    /// by its row and its column.
    pub(super) fn sampled(size: usize, mut dark: impl FnMut(usize, usize) -> bool) -> Self {
        let mut bits = vec![0_u8; (size * size).div_ceil(8)];
        for row in 0..size {
            for column in 0..size {
                let at = row * size + column;
                if dark(row, column) {
                    bits[at / 8] |= 0x80 >> (at % 8);
                }
            }
        }
        Self { size, bits }
    }

    /// Modules a side.
    pub(super) fn size(&self) -> usize {
        self.size
    }

    /// Whether a module is dark. Its row and its column are both under
    /// [`Self::size`].
    pub(super) fn dark(&self, row: usize, column: usize) -> bool {
        let at = row * self.size + column;
        self.bits
            .get(at / 8)
            .is_some_and(|byte| byte & (0x80 >> (at % 8)) != 0)
    }

    /// What the grid holds read one way round: `None` when its size is that
    /// of no version, or when neither copy of its format information is
    /// within three wrong bits of a format. The second copy is looked at only
    /// when the first is not.
    pub(super) fn read(&self, orientation: Orientation) -> Option<Reading> {
        self.read_past(None, orientation)
    }

    /// The same of a grid with a finder pattern out of sight: by the copy of
    /// the format information that this pattern leaves whole, and by it alone,
    /// for a copy half covered is within three bits of a format as often as
    /// not. From version 7 on, the grid must state its version as well.
    pub(super) fn read_past(
        &self,
        hidden: Option<Hidden>,
        orientation: Orientation,
    ) -> Option<Reading> {
        let dark = |row, column| match orientation {
            Orientation::Sampled => self.dark(row, column),
            Orientation::Transposed => self.dark(column, row),
        };
        let version = u8::try_from(self.size.checked_sub(17)? / 4).ok()?;
        if !(1..=40).contains(&version) || self.size % 4 != 1 {
            return None;
        }
        let formats = format_words(self.size, &dark);
        let (ec, mask) = match hidden {
            None => formats.into_iter().find_map(decode_format)?,
            Some(hidden) => {
                if version >= 7 && version_word(self.size, &dark) != Some(version) {
                    return None;
                }
                decode_format(formats[hidden.format_copy()])?
            }
        };
        Some(Reading {
            version,
            ec,
            mask,
            stream: masked_stream(self.size, &dark),
        })
    }
}

/// One orientation of a grid as read: its version by its size, its format and
/// its stream, still masked.
#[derive(Debug, Clone)]
pub(super) struct Reading {
    pub(super) version: u8,
    pub(super) ec: EcLevel,
    pub(super) mask: u8,
    pub(super) stream: MaskedStream,
}

impl Reading {
    /// The stream through the scanner's codeword path, as every reading
    /// outside S5 accepts it ([`Acceptance::Engine`]).
    pub(super) fn rederived(&self) -> Rederived {
        rederive(
            &self.stream,
            self.version,
            self.ec,
            self.mask,
            Acceptance::Engine,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{EcLevel, Modules, Orientation};

    /// The same format stands in a grid of every size: only that of a version
    /// reads.
    #[test]
    fn a_grid_of_no_version_does_not_read() {
        // the first copy of M/0
        let dark = |row, column| matches!((row, column), (1 | 4, 8) | (8, 0 | 2 | 4));
        let read = |size| {
            Modules::sampled(size, dark)
                .read(Orientation::Sampled)
                .map(|read| (read.version, read.ec, read.mask, read.stream.bit_len))
        };
        for none in [13, 17, 20, 22, 23, 24, 176, 178, 179, 180, 181] {
            assert_eq!(read(none), None, "{none} modules a side");
        }
        assert_eq!(read(21), Some((1, EcLevel::M, 0, 208)));
        assert_eq!(read(177), Some((40, EcLevel::M, 0, 29_648)));
    }
}
