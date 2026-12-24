//! What one display frame shows of the grid. A motion test writes it from what
//! its platform draws, and `frame_checks` judges a run of them.

use std::collections::BTreeMap;

/// A rectangle from the view's top left corner, in logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeAlbumGridFrameRect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl BridgeAlbumGridFrameRect {
    pub fn bottom(self) -> f64 {
        self.top + self.height
    }

    pub fn right(self) -> f64 {
        self.left + self.width
    }

    /// How far down the view the rectangle's middle is.
    pub fn middle(self) -> f64 {
        self.top + self.height / 2.
    }

    /// How far apart the farthest edges of `self` and `other` are.
    pub fn distance(self, other: Self) -> f64 {
        [
            self.left - other.left,
            self.top - other.top,
            self.right() - other.right(),
            self.bottom() - other.bottom(),
        ]
        .into_iter()
        .map(f64::abs)
        .fold(0., f64::max)
    }

    /// Whether the two cover any area in common.
    pub fn overlaps(self, other: Self) -> bool {
        self.left < other.right()
            && other.left < self.right()
            && self.top < other.bottom()
            && other.top < self.bottom()
    }
}

/// A card that a frame draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeAlbumGridFrameCard {
    pub rect: BridgeAlbumGridFrameRect,
    /// How opaque the card paints, from 0 to 1.
    pub opacity: f64,
}

/// What one display frame shows of the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct BridgeAlbumGridFrame {
    /// How far the grid is scrolled.
    pub offset: f64,
    /// The height the grid scrolls over.
    pub content_height: f64,
    pub view_width: f64,
    pub view_height: f64,
    /// Each card the frame draws, by the app's name for it, which follows the
    /// card into another order of the list as a list position doesn't.
    pub cards: BTreeMap<String, BridgeAlbumGridFrameCard>,
    /// The open album's detail.
    pub detail: Option<BridgeAlbumGridFrameRect>,
    /// The detail that is closing.
    pub closing: Option<BridgeAlbumGridFrameRect>,
}

impl BridgeAlbumGridFrame {
    /// Whether the middle of `rect` is between the view's top and its foot.
    pub fn shows_middle(&self, rect: BridgeAlbumGridFrameRect) -> bool {
        (0. ..self.view_height).contains(&rect.middle())
    }

    /// Whether any part of `rect` is in the view.
    pub fn shows(&self, rect: BridgeAlbumGridFrameRect) -> bool {
        rect.overlaps(BridgeAlbumGridFrameRect {
            left: 0.,
            top: 0.,
            width: self.view_width,
            height: self.view_height,
        })
    }
}
