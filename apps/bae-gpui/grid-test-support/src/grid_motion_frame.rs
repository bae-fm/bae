//! The grid's record of one frame, written from what the window draws, and what
//! the motion tests read of it. The checks of a motion's frames are the grid
//! model's, `frame_checks`.

use std::{cmp::Ordering, collections::HashMap};

use bae_gpui_bae_kit::{
    frame_checks, BridgeAlbumGridFrame, BridgeAlbumGridFrameCard, BridgeAlbumGridRect,
    BridgeAlbumGridSpring,
};
use bae_gpui_components::spring_config;
use gpui::{Bounds, Pixels, SpringState};

use crate::grid_fixture::GridFixture;

/// The sizes of the Mac tests' two windows, a wide one and a tall one.
pub(crate) const WIDE: (f32, f32) = (1400., 900.);
pub(crate) const TALL: (f32, f32) = (900., 1150.);

/// Each `case` as a test in each of the two window sizes, which `run` takes
/// before the case's own arguments.
macro_rules! in_both_windows {
    ($($case:ident: $run:ident($($argument:expr),*);)*) => {
        mod wide {
            use super::*;
            $(#[gpui::test]
            async fn $case(_cx: &mut TestAppContext) {
                $run($crate::grid_motion_frame::WIDE $(, $argument)*).await;
            })*
        }

        mod tall {
            use super::*;
            $(#[gpui::test]
            async fn $case(_cx: &mut TestAppContext) {
                $run($crate::grid_motion_frame::TALL $(, $argument)*).await;
            })*
        }
    };
}
pub(crate) use in_both_windows;

/// Fail with each problem a check found.
#[track_caller]
pub(crate) fn holds(problems: Vec<String>) {
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// How far along its way `spring` has gone at each of `frames` frames at 60 Hz,
/// the first being one frame after the spring began.
pub(crate) fn shares(spring: BridgeAlbumGridSpring, frames: usize) -> Vec<f64> {
    let start = SpringState { position: 1., velocity: 0. };
    let spring = spring_config(spring);
    (1..=frames)
        .map(|frame| 1. - f64::from(spring.step(start, 0., frame as f32 / 60.).position))
        .collect()
}

/// Whether the open detail shows any part in the view.
pub(crate) fn detail_in_view(frame: &BridgeAlbumGridFrame) -> bool {
    frame.detail.is_some_and(|detail| frame.shows(detail))
}

/// The order of two cards from the top, then from the left.
fn reading_order(a: BridgeAlbumGridRect, b: BridgeAlbumGridRect) -> Ordering {
    (a.top, a.left).partial_cmp(&(b.top, b.left)).expect("finite bounds")
}

fn rect(bounds: Bounds<Pixels>) -> BridgeAlbumGridRect {
    let points = |pixels: Pixels| f64::from(f32::from(pixels));
    BridgeAlbumGridRect {
        left: points(bounds.origin.x),
        top: points(bounds.origin.y),
        width: points(bounds.size.width),
        height: points(bounds.size.height),
    }
}

impl GridFixture {
    /// The id of the card `frame` names `name`.
    fn card_id(&self, name: &str) -> &'static str {
        self.card_ids.iter().find(|id| **id == name).expect("a frame names the fixture's cards")
    }

    /// The cards of `frame` whose middles are in view, one list for each row
    /// from the top, each from the left.
    pub(crate) fn rows_of(&self, frame: &BridgeAlbumGridFrame) -> Vec<Vec<&'static str>> {
        let mut cards: Vec<_> =
            frame.cards.iter().filter(|(_, card)| frame.shows_middle(card.rect)).collect();
        cards.sort_by(|a, b| reading_order(a.1.rect, b.1.rect));
        cards
            .chunk_by(|a, b| a.1.rect.top == b.1.rect.top)
            .map(|row| row.iter().map(|(name, _)| self.card_id(name)).collect())
            .collect()
    }

    /// The rows of cards the window's last frame shows, as `rows_of` gives
    /// them.
    pub(crate) fn rows(&mut self) -> Vec<Vec<&'static str>> {
        let frame = self.shown();
        self.rows_of(&frame)
    }

    /// The first card of the top row of `frame`, or of the row below when more
    /// than half of the top row is scrolled past.
    pub(crate) fn top_card(&self, frame: &BridgeAlbumGridFrame) -> &'static str {
        frame
            .cards
            .iter()
            .filter(|(_, card)| card.rect.middle() > 0.)
            .min_by(|a, b| reading_order(a.1.rect, b.1.rect))
            .map(|(name, _)| self.card_id(name))
            .expect("a card is in view")
    }

    /// What the window's last frame shows. No card paints over a detail in
    /// it.
    pub(crate) fn shown(&mut self) -> BridgeAlbumGridFrame {
        let mut cards = Vec::new();
        for id in self.card_ids.clone() {
            if let Some(bounds) = self.bounds(id) {
                cards.push((id, bounds));
            }
        }
        let detail = self.bounds("album-detail");
        let closing = self.bounds("album-detail-closing");
        let (viewport, quads) =
            self.window.visual.update(|window, _| (window.viewport_size(), window.painted_quads()));
        // The record's places are in the grid's view, which is the window unless the grid
        // stands in the main window's layout.
        let view =
            self.bounds("grid-view").unwrap_or_else(|| Bounds::new(Default::default(), viewport));
        let in_view =
            |bounds: Bounds<Pixels>| rect(Bounds::new(bounds.origin - view.origin, bounds.size));
        let painted: Vec<_> = quads
            .iter()
            .filter_map(|quad| {
                let color = quad.background.as_solid().filter(|color| color.a > 0.)?;
                Some((quad.bounds, color.a))
            })
            .collect();
        // What a detail paints over is under it in the list of quads. A card's
        // quad that follows the detail's and reaches into it paints over it.
        let card_over_detail = [detail, closing].into_iter().flatten().any(|panel| {
            let panel = panel.scale(1.);
            let Some(at) = painted.iter().position(|(quad, _)| *quad == panel) else {
                // A detail of no height paints nothing that a card could cover.
                assert!(panel.size.height.0 == 0., "the detail at {panel:?} paints no panel");
                return false;
            };
            painted[at + 1..].iter().any(|(quad, _)| {
                quad.intersects(&panel)
                    && cards.iter().any(|(_, card)| {
                        let card = card.scale(1.);
                        card.contains(&quad.origin) && card.contains(&quad.bottom_right())
                    })
            })
        });
        assert!(!card_over_detail, "the frame paints a card over a detail");
        let cards: HashMap<_, _> = cards
            .into_iter()
            .map(|(id, bounds)| {
                let scaled = bounds.scale(1.);
                let opacity = painted
                    .iter()
                    .filter(|(quad, _)| scaled.contains(&quad.center()))
                    .fold(0., |most: f32, (_, alpha)| most.max(*alpha));
                let card =
                    BridgeAlbumGridFrameCard { rect: in_view(bounds), opacity: f64::from(opacity) };
                (id.to_owned(), card)
            })
            .collect();
        let (offset, content_height) = self.scroll_place();
        BridgeAlbumGridFrame {
            offset,
            content_height,
            view_width: f64::from(f32::from(view.size.width)),
            view_height: f64::from(f32::from(view.size.height)),
            cards,
            detail: detail.map(in_view),
            closing: closing.map(in_view),
            // The grid's frame checks read no library heading from a GPUI frame.
            heading: None,
        }
    }

    /// Scroll the grid from its top to the middle of the way to its end.
    pub(crate) fn scroll_to_the_middle(&mut self) {
        self.scroll(FAR);
        let end = f32::from(self.offset());
        self.scroll(-end / 2.);
    }

    /// The frames of a motion, more of them than the slowest spring takes. The
    /// grid scrolls inside its content in each.
    pub(crate) fn motion(&mut self) -> Vec<BridgeAlbumGridFrame> {
        let frames = self.each_motion_frame(Self::shown);
        holds(frame_checks::scroll_inside_content(&frames));
        frames
    }
}

/// Farther than any list of these tests scrolls.
pub(crate) const FAR: f32 = 100_000.;
