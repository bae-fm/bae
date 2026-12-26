//! What one display frame shows of a scrolled view. A motion test writes it
//! from what its platform draws, and `frame_checks` judges a run of them.

use std::collections::HashMap;

use crate::BridgeRect;

impl BridgeRect {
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

/// An item that a frame draws, such as a card of a grid.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeFrameItem {
    pub rect: BridgeRect,
    /// How opaque the item paints, from 0 to 1.
    pub opacity: f64,
}

/// What one display frame shows of a scrolled view.
#[derive(Clone, Debug, PartialEq, uniffi::Record)]
pub struct BridgeFrame {
    /// How far the view is scrolled.
    pub offset: f64,
    /// The height the view scrolls over.
    pub content_height: f64,
    pub view_width: f64,
    pub view_height: f64,
    /// Each item the frame draws, by the app's name for it, which follows the
    /// item into another order of the list as a list position doesn't.
    pub items: HashMap<String, BridgeFrameItem>,
}

impl BridgeFrame {
    /// The items in the order of their names, which a check's lines keep from
    /// run to run.
    pub fn items_by_name(&self) -> Vec<(&String, &BridgeFrameItem)> {
        let mut items: Vec<_> = self.items.iter().collect();
        items.sort_by_key(|(name, _)| *name);
        items
    }

    /// Whether the middle of `rect` is between the view's top and its foot.
    pub fn shows_middle(&self, rect: BridgeRect) -> bool {
        (0. ..self.view_height).contains(&rect.middle())
    }

    /// Whether any part of `rect` is in the view.
    pub fn shows(&self, rect: BridgeRect) -> bool {
        rect.overlaps(BridgeRect {
            left: 0.,
            top: 0.,
            width: self.view_width,
            height: self.view_height,
        })
    }
}
