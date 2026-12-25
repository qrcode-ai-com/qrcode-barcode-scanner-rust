//! A picture the scanner opened, kept by its caller: read again by a scan as
//! its file is, and by the caller for its pixels, from one opening within the
//! caller's [`Limits`](crate::Limits) (02-profiles § Anti-DoS limits).

use image::DynamicImage;

use crate::error::Result;
use crate::input::Limits;

/// An image file the scanner opened, from [`Scanner::open`](crate::Scanner::open).
///
/// Scan it with [`ImageInput::opened`](crate::ImageInput::opened), as many times as you want, and
/// read its pixels with [`to_rgba8`](Self::to_rgba8). The file is opened once, within the limits of
/// the scanner. It is `Send + Sync`: threads can share one.
///
/// Its size, its pixels and the places a [`ScanReport`](crate::ScanReport) gives are those of the
/// file as it is stored. [`orientation`](Self::orientation) says how the file asks to be shown. Of
/// an animation it is the first picture.
///
/// It holds the pixels as the file has them, 1 to 8 bytes each, until you drop it.
pub struct OpenedImage {
    pixels: DynamicImage,
    orientation: u8,
}

impl OpenedImage {
    /// The picture `bytes` hold, opened as a scan of them opens it.
    ///
    /// # Errors
    /// Those of [`encoded::decoded`](crate::encoded::decoded).
    pub(crate) fn new(bytes: &[u8], limits: &Limits) -> Result<Self> {
        Ok(Self {
            pixels: crate::encoded::decoded(bytes, limits)?,
            orientation: crate::encoded::orientation(bytes),
        })
    }

    /// The pixels as the decoder gave them, which a scan reads.
    pub(crate) fn pixels(&self) -> &DynamicImage {
        &self.pixels
    }

    /// Width in pixels, as the file stores the picture.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.pixels.width()
    }

    /// Height in pixels, as the file stores the picture.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.pixels.height()
    }

    /// The orientation the file asks for, 1 to 8 as EXIF numbers it: 1 is upright, 6 asks for a
    /// quarter turn clockwise. A file that asks for none is 1.
    ///
    /// Nothing here applies it. To show the picture upright, turn the pixels and the places of the
    /// report alike.
    #[must_use]
    pub fn orientation(&self) -> u8 {
        self.orientation
    }

    /// A copy of the pixels in 8-bit RGBA, row-major, `width * height * 4` bytes: the shape
    /// [`ImageInput::rgba8`](crate::ImageInput::rgba8) takes.
    ///
    /// To scan the picture as it is, give [`ImageInput::opened`](crate::ImageInput::opened): the
    /// gray of RGBA pixels is made with other weights, and their report can differ.
    #[must_use]
    pub fn to_rgba8(&self) -> Vec<u8> {
        self.pixels.to_rgba8().into_raw()
    }
}

/// Its size and its orientation, never its pixels.
impl std::fmt::Debug for OpenedImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenedImage")
            .field("width", &self.width())
            .field("height", &self.height())
            .field("orientation", &self.orientation)
            .finish_non_exhaustive()
    }
}
