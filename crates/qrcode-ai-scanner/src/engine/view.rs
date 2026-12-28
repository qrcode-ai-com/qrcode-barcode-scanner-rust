//! One image as the readers of a pass see it: upright, turned a quarter, and
//! each of the two in its own colours or the opposite ones.
//!
//! The rows of an image are read upright then turned, on the plain view then
//! on the inverted one, and again by the `DataBar` Expanded reader's own
//! pass. rxing's row loops turn the image anew each time, and a turned image
//! is a new one to it: its pixels are copied and the threshold of every row
//! is looked for again. A [`View`] turns it once and keeps it.

use rxing::{Binarizer, BinaryBitmap};

/// An image, and the same turned a quarter once a reader has asked for it.
pub(super) struct View<'i, B: Binarizer> {
    image: &'i mut BinaryBitmap<B>,
    /// The turned image, and what `inverted` was when it was last asked for.
    turned: Option<(BinaryBitmap<B>, bool)>,
    /// The image shows the opposite of the colours the view was made with.
    inverted: bool,
}

impl<'i, B: Binarizer> View<'i, B> {
    pub(super) fn of(image: &'i mut BinaryBitmap<B>) -> Self {
        Self {
            image,
            turned: None,
            inverted: false,
        }
    }

    pub(super) fn image(&mut self) -> &mut BinaryBitmap<B> {
        self.image
    }

    /// Show the opposite colours; a second time, those it was made with.
    pub(super) fn invert(&mut self) {
        self.image.invert();
        self.inverted = !self.inverted;
    }

    /// Show the colours the view was made with, whatever a reader left.
    pub(super) fn restore(&mut self) {
        if self.inverted {
            self.invert();
        }
    }

    /// Let the turned image go: nothing reads it any more.
    pub(super) fn forget(&mut self) {
        self.turned = None;
    }

    /// The image turned a quarter counterclockwise, in the colours it shows.
    pub(super) fn turned(&mut self) -> &mut BinaryBitmap<B> {
        let (image, inverted) = (&mut *self.image, self.inverted);
        let (turned, shown) = self
            .turned
            .get_or_insert_with(|| (image.rotate_counter_clockwise(), inverted));
        if *shown != inverted {
            turned.invert();
            *shown = inverted;
        }
        turned
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use rxing::Luma8LuminanceSource;
    use rxing::common::HybridBinarizer;

    type Image = BinaryBitmap<HybridBinarizer<Luma8LuminanceSource>>;

    /// An image of no symmetry, 61 × 47.
    fn image() -> Image {
        let pixels = (0..61 * 47u32)
            .map(|i| (i.wrapping_mul(2_654_435_761) >> 24) as u8)
            .collect();
        BinaryBitmap::new(HybridBinarizer::new(
            Luma8LuminanceSource::new(pixels, 61, 47).unwrap(),
        ))
    }

    /// Its rows, and its black matrix.
    fn shown(image: &Image) -> (Vec<String>, String) {
        let rows = (0..image.get_height())
            .map(|y| image.get_black_row(y).map(|row| row.to_string()))
            .map(Result::unwrap_or_default)
            .collect();
        (rows, image.get_black_matrix().to_string())
    }

    #[test]
    fn the_turned_image_is_the_one_a_reader_would_make_in_every_state() {
        let mut own = image();
        let mut view = View::of(&mut own);
        for inverted in [false, true, true, false, true] {
            if view.inverted != inverted {
                view.invert();
            }
            let mut other = image();
            if inverted {
                other.invert();
            }
            assert_eq!(shown(view.image()), shown(&other));
            let fresh = other.rotate_counter_clockwise();
            assert_eq!(shown(view.turned()), shown(&fresh), "inverted: {inverted}");
        }
        // made while the image shows its opposite, then shown as it is
        view.forget();
        assert!(view.turned.is_none());
        assert!(view.inverted);
        view.turned();
        view.restore();
        let fresh = image().rotate_counter_clockwise();
        assert_eq!(shown(view.turned()), shown(&fresh));
        assert_eq!(shown(view.image()), shown(&image()));
    }
}
