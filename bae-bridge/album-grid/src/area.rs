//! The grid's view, with the library's heading over it: where the scroll and the
//! heading settle, and which rows near the view an app builds.

use crate::{BridgeAlbumGridAnchor, BridgeAlbumGridRows};

/// The grid's area as an app measured it: the heading at its top, as tall as
/// its collapse makes it, and the view of the rows under it. The heading
/// collapses as the grid scrolls through its first points, so the height the
/// rows show in depends on the scroll offset.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridArea {
    /// The area's height, the heading's included.
    pub height: f64,
    /// The heading's height at its full size.
    pub open_heading: f64,
    /// The heading's height once it has collapsed.
    pub collapsed_heading: f64,
    /// How far the grid scrolls while the heading collapses.
    pub collapse_track: f64,
    /// The screen's pixels per point, none for a grid on no screen.
    pub scale: Option<f64>,
}

/// Where the grid stands once it has settled: the scroll offset, and how far
/// the heading over it has collapsed there, 0 at its full size and 1 collapsed,
/// with the heading's height.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridStand {
    pub offset: f64,
    pub collapse: f64,
    pub heading_height: f64,
}

/// How far past the view an app builds the rows, in heights of the view. The
/// span moves in whole steps, so that it changes only once the scroll has gone
/// a step. It is measured from the last step above the offset, never from the
/// offset itself, so a grid at its top builds a step less below the view than
/// `below` says.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridReach {
    pub step: f64,
    pub above: f64,
    pub below: f64,
}

/// A span of the rows, from the top of the first row.
#[derive(Clone, Copy, Debug, PartialEq, uniffi::Record)]
pub struct BridgeAlbumGridSpan {
    pub top: f64,
    pub bottom: f64,
}

impl BridgeAlbumGridArea {
    /// The heading's height at `collapse`, in a straight line between its two
    /// heights, in whole pixels: a view of the rows that started between two
    /// pixels would move the offset the grid set.
    pub fn heading_height(&self, collapse: f64) -> f64 {
        let height = self.open_heading + (self.collapsed_heading - self.open_heading) * collapse;
        match self.scale {
            Some(scale) => (height * scale).round() / scale,
            None => height,
        }
    }

    /// The height the rows show in under the heading at `collapse`.
    pub fn visible_height(&self, collapse: f64) -> f64 {
        self.height - self.heading_height(collapse)
    }

    /// The offset nearest `target` that the content's start and end allow, and
    /// how far the heading collapses there. The heading collapses as the offset
    /// grows, and the room it gives the rows moves the content's end, which
    /// stops the offset: the two are worked out together. The offset the end
    /// allows shrinks as the heading collapses, so the collapse at the offset a
    /// collapse allows, less that collapse, falls as the collapse grows, and is
    /// 0 at one collapse, which halving the range finds.
    pub fn settle(&self, target: f64, content_height: f64) -> BridgeAlbumGridStand {
        let offset = |collapse: f64| {
            target.max(0.).min((content_height - self.visible_height(collapse)).max(0.))
        };
        let excess =
            |collapse: f64| (offset(collapse) / self.collapse_track).clamp(0., 1.) - collapse;
        let collapse = if excess(0.) <= 0. {
            0.
        } else if excess(1.) >= 0. {
            1.
        } else {
            let (mut low, mut high) = (0., 1.);
            // Each step halves the range: 30 leave it under a billionth.
            for _ in 0..30 {
                let middle = (low + high) / 2.;
                if excess(middle) > 0. {
                    low = middle;
                } else {
                    high = middle;
                }
            }
            (low + high) / 2.
        };
        BridgeAlbumGridStand {
            offset: offset(collapse),
            collapse,
            heading_height: self.heading_height(collapse),
        }
    }

    /// Where `rows` stand in this area with `anchor` back where it was on
    /// screen, as far as the content allows, or at `offset` with no anchor that
    /// has a place in them.
    pub fn stand_keeping(
        &self,
        anchor: Option<BridgeAlbumGridAnchor>,
        rows: &BridgeAlbumGridRows,
        offset: f64,
    ) -> BridgeAlbumGridStand {
        let target = anchor.and_then(|anchor| anchor.offset(rows)).unwrap_or(offset);
        self.settle(target, rows.content_height())
    }

    /// The offset at which the rows stand as high on screen as they do at
    /// `offset` under the heading as `drawn_offset` collapses it, with the
    /// heading as this offset collapses it. An offset less its heading's
    /// height, which grows with the offset, is where the rows stand on screen.
    pub(crate) fn holding(&self, offset: f64, drawn_offset: f64) -> f64 {
        let drawn_collapse = (drawn_offset / self.collapse_track).clamp(0., 1.);
        let on_screen = offset - self.heading_height(drawn_collapse);
        let collapsed = on_screen + self.heading_height(1.);
        if collapsed >= self.collapse_track {
            return collapsed;
        }
        let shrinks = (self.open_heading - self.collapsed_heading) / self.collapse_track;
        (on_screen + self.open_heading) / (1. + shrinks)
    }

    /// The span of the rows to build with the grid standing at `stand`.
    pub(crate) fn built_span(
        &self,
        stand: BridgeAlbumGridStand,
        reach: BridgeAlbumGridReach,
    ) -> BridgeAlbumGridSpan {
        let visible = self.visible_height(stand.collapse).max(1.);
        let step = visible * reach.step;
        let base = ((stand.offset / step).ceil() - 1.) * step;
        BridgeAlbumGridSpan {
            top: base - visible * reach.above,
            bottom: base + visible * reach.below,
        }
    }
}
