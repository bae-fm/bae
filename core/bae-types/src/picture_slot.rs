//! The slot a screen draws a picture in: its size, and whether it crops the
//! picture to fill itself or shows the whole picture.

/// How a slot shows a picture that is not square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PictureFit {
    /// The picture fills the slot, which crops what passes its sides.
    Cover,
    /// The whole picture is inside the slot.
    Contain,
}

impl PictureFit {
    /// The length of the picture's side that the slot's side bounds.
    pub fn bounded_side(self, width: u32, height: u32) -> u32 {
        match self {
            Self::Cover => width.min(height),
            Self::Contain => width.max(height),
        }
    }
}

/// A slot `pixels` wide on its bounded side that shows a picture as `fit`
/// says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PictureSlot {
    pub pixels: u32,
    pub fit: PictureFit,
}

impl PictureSlot {
    /// The longer side a copy of a picture needs for its shorter side to
    /// cover this slot, when a copy of `width` by `height`, made to fit a box
    /// of `edge` pixels on its longer side, does not cover it. `None` when the
    /// slot shows the whole picture, when the copy's shorter side covers the
    /// slot, and when the copy's longer side is below `edge`, since that copy
    /// is the whole picture.
    pub fn longer_copy_edge(self, edge: u32, width: u32, height: u32) -> Option<u32> {
        if self.fit == PictureFit::Contain {
            return None;
        }
        let (short, long) = (width.min(height), width.max(height));
        if short == 0 || short >= self.pixels || long < edge {
            return None;
        }
        let longer = (u64::from(self.pixels) * u64::from(long)).div_ceil(u64::from(short));
        Some(longer.min(u32::MAX.into()) as u32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(pixels: u32) -> PictureSlot {
        PictureSlot { pixels, fit: PictureFit::Cover }
    }

    #[test]
    fn a_cropping_slot_needs_a_longer_copy_when_the_shorter_side_is_too_short() {
        assert_eq!(cover(192).longer_copy_edge(192, 192, 160), Some(231));
    }

    #[test]
    fn a_slot_that_shows_the_whole_picture_needs_no_longer_copy() {
        let slot = PictureSlot { pixels: 192, fit: PictureFit::Contain };
        assert_eq!(slot.longer_copy_edge(192, 192, 160), None);
    }

    #[test]
    fn a_copy_smaller_than_its_box_is_the_whole_picture() {
        assert_eq!(cover(260).longer_copy_edge(500, 300, 200), None);
    }
}
