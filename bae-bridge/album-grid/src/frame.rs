//! What one display frame shows of the grid. A motion test writes it from what
//! its platform draws, and `frame_checks` judges a run of them.

use std::collections::HashMap;

use crate::BridgeAlbumGridRect;

impl BridgeAlbumGridRect {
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
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridFrameCard {
    pub rect: BridgeAlbumGridRect,
    /// How opaque the card paints, from 0 to 1.
    pub opacity: f64,
}

/// What one display frame shows of the grid.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridFrame {
    /// How far the grid is scrolled.
    pub offset: f64,
    /// The height the grid scrolls over.
    pub content_height: f64,
    pub view_width: f64,
    pub view_height: f64,
    /// Each card the frame draws, by the app's name for it, which follows the
    /// card into another order of the list as a list position doesn't.
    pub cards: HashMap<String, BridgeAlbumGridFrameCard>,
    /// The open album's detail.
    pub detail: Option<BridgeAlbumGridRect>,
    /// The detail that is closing.
    pub closing: Option<BridgeAlbumGridRect>,
    /// The words and controls of the heading above the grid.
    pub heading: Option<BridgeAlbumGridRect>,
}

impl BridgeAlbumGridFrame {
    /// The cards in the order of their names, which a check's lines keep from
    /// run to run.
    pub(crate) fn cards_by_name(&self) -> Vec<(&String, &BridgeAlbumGridFrameCard)> {
        let mut cards: Vec<_> = self.cards.iter().collect();
        cards.sort_by_key(|(name, _)| *name);
        cards
    }

    /// Whether the middle of `rect` is between the view's top and its foot.
    pub fn shows_middle(&self, rect: BridgeAlbumGridRect) -> bool {
        (0. ..self.view_height).contains(&rect.middle())
    }

    /// Whether any part of `rect` is in the view.
    pub fn shows(&self, rect: BridgeAlbumGridRect) -> bool {
        rect.overlaps(BridgeAlbumGridRect {
            left: 0.,
            top: 0.,
            width: self.view_width,
            height: self.view_height,
        })
    }
}
