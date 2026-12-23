//! What one frame of a motion shows of the grid, and what the frames of a
//! motion keep to.

use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

use gpui::{point, px, size, Bounds, Pixels};

use crate::grid_fixture::{height_of, GridFixture};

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

/// Where the cards and the details stand in one frame.
pub(crate) struct GridMotionFrame {
    view: Bounds<Pixels>,
    /// Each card the frame draws, by its control's id.
    pub(crate) cards: BTreeMap<&'static str, Bounds<Pixels>>,
    /// How opaque each card paints.
    opacities: BTreeMap<&'static str, f32>,
    /// The open album's detail.
    pub(crate) detail: Option<Bounds<Pixels>>,
    /// The detail that is closing.
    pub(crate) closing: Option<Bounds<Pixels>>,
    /// Whether something of a card paints over a detail.
    card_over_detail: bool,
}

/// The order of two cards from the top, then from the left.
fn reading_order(a: &Bounds<Pixels>, b: &Bounds<Pixels>) -> Ordering {
    (a.top(), a.left()).partial_cmp(&(b.top(), b.left())).expect("finite bounds")
}

/// How far apart the farthest edges of `a` and `b` are.
pub(crate) fn distance(a: Bounds<Pixels>, b: Bounds<Pixels>) -> Pixels {
    let edges =
        [a.left() - b.left(), a.top() - b.top(), a.right() - b.right(), a.bottom() - b.bottom()];
    edges.into_iter().map(|edge| edge.abs()).fold(Pixels::ZERO, Pixels::max)
}

impl GridMotionFrame {
    pub(crate) fn in_view(&self, id: &str) -> bool {
        self.cards.get(id).is_some_and(|card| card.intersects(&self.view))
    }

    /// The cards whose middles are in view, one list for each row from the top,
    /// each from the left.
    pub(crate) fn rows(&self) -> Vec<Vec<&'static str>> {
        let mut cards: Vec<_> =
            self.cards.iter().filter(|(_, card)| self.view.contains(&card.center())).collect();
        cards.sort_by(|a, b| reading_order(a.1, b.1));
        cards
            .chunk_by(|a, b| a.1.top() == b.1.top())
            .map(|row| row.iter().map(|(id, _)| **id).collect())
            .collect()
    }

    /// The first card of the top row, or of the row below when more than half
    /// of the top row is scrolled past.
    pub(crate) fn top_card(&self) -> &'static str {
        self.cards
            .iter()
            .filter(|(_, card)| card.center().y > Pixels::ZERO)
            .min_by(|a, b| reading_order(a.1, b.1))
            .map(|(id, _)| *id)
            .expect("a card is in view")
    }

    /// Whether the detail shows any part in the view.
    pub(crate) fn detail_in_view(&self) -> bool {
        self.detail.is_some_and(|detail| detail.intersects(&self.view))
    }

    /// The height of the detail that is closing, or else of the open one.
    fn detail_height(&self) -> Pixels {
        height_of(self.closing.or(self.detail))
    }
}

/// No frame draws two cards over each other, or a card over a detail.
pub(crate) fn assert_stacked(frames: &[GridMotionFrame]) {
    for (index, frame) in frames.iter().enumerate() {
        assert!(!frame.card_over_detail, "frame {index} paints a card over a detail");
        let cards: Vec<_> = frame.cards.iter().collect();
        for (at, (id, card)) in cards.iter().enumerate() {
            let inner = Bounds::new(
                card.origin + point(px(1.), px(1.)),
                size(card.size.width - px(2.), card.size.height - px(2.)),
            );
            for (other, bounds) in &cards[at + 1..] {
                assert!(!inner.intersects(bounds), "frame {index}: {other} over {id}");
            }
        }
    }
}

/// The card `id` stands in view, between its top before and its top after, in
/// every frame.
pub(crate) fn assert_steady(
    frames: &[GridMotionFrame],
    id: &'static str,
    before: &GridMotionFrame,
    after: &GridMotionFrame,
) {
    let (start, end) = (before.cards[id].top(), after.cards[id].top());
    let (low, high) = (start.min(end) - px(1.), start.max(end) + px(1.));
    for (index, frame) in frames.iter().enumerate() {
        assert!(frame.in_view(id), "frame {index}: {id} is out of view");
        let top = frame.cards[id].top();
        assert!(top >= low && top <= high, "frame {index}: {id} at {top}, not {start} to {end}");
    }
}

/// Each card below `opened` that moves and stays built shows at more than one
/// place on its way.
pub(crate) fn assert_on_their_way(
    frames: &[GridMotionFrame],
    opened: &'static str,
    before: &GridMotionFrame,
    after: &GridMotionFrame,
) {
    let under = before.cards[opened].bottom();
    for (id, card) in before.cards.iter().filter(|(_, card)| card.top() > under) {
        let Some(end) = after.cards.get(id).map(|card| card.top()) else { continue };
        if (end - card.top()).abs() <= px(20.) {
            continue;
        }
        let between: BTreeSet<_> = frames
            .iter()
            .filter_map(|frame| frame.cards.get(id).map(|card| card.top()))
            .filter(|top| (*top - card.top()).abs() > px(2.) && (*top - end).abs() > px(2.))
            .map(|top| f32::from(top).round() as i32)
            .collect();
        assert!(between.len() > 1, "{id} moves from {} to {end} in one frame", card.top());
    }
}

/// The detail shows at more than one height between nothing and `full`: its row
/// opens or closes on the spring, not in one frame.
pub(crate) fn assert_moves_its_height(frames: &[GridMotionFrame], full: Pixels) {
    let between: BTreeSet<_> = frames
        .iter()
        .map(GridMotionFrame::detail_height)
        .filter(|height| *height > px(2.) && *height < full - px(2.))
        .map(|height| f32::from(height).round() as i32)
        .collect();
    assert!(between.len() > 1, "the detail of height {full} passes {between:?}");
}

/// Each card whose middle is in view paints in every frame, as opaque as it
/// does at `rest` when `rest` draws it.
pub(crate) fn assert_cards_paint(frames: &[GridMotionFrame], rest: &GridMotionFrame) {
    for (index, frame) in frames.iter().enumerate() {
        let shown = |id: &str| frame.view.contains(&frame.cards[id].center());
        for (id, opacity) in frame.opacities.iter().filter(|(id, _)| shown(id)) {
            let at_rest = rest.opacities.get(id).copied().unwrap_or(*opacity);
            assert!(*opacity > 0. && *opacity == at_rest, "frame {index}: {id} paints {opacity}");
        }
    }
}

/// No frame paints a detail over a card that stands below its top.
pub(crate) fn assert_panel_above_the_row_below(frames: &[GridMotionFrame]) {
    for (index, frame) in frames.iter().enumerate() {
        let Some(detail) = frame.detail.or(frame.closing) else { continue };
        for (id, card) in frame.cards.iter().filter(|(_, card)| card.top() > detail.top()) {
            let foot = detail.bottom();
            assert!(
                foot <= card.top() + px(1.),
                "frame {index}: the detail reaches {foot} past {id}"
            );
        }
    }
}

/// Every frame shows the detail where `before` does.
pub(crate) fn assert_keeps_detail(frames: &[GridMotionFrame], before: &GridMotionFrame) {
    let start = before.detail.expect("a detail is open").top();
    for (index, frame) in frames.iter().enumerate() {
        let top = frame.detail.unwrap_or_else(|| panic!("frame {index} shows no detail")).top();
        assert!((top - start).abs() <= px(1.), "frame {index}: the detail at {top}, not {start}");
    }
}

/// Each card that only the change builds paints as opaque as a resting card, and
/// first shows below where it ends, as the rows move up to it.
pub(crate) fn assert_arrivals_move_up(
    frames: &[GridMotionFrame],
    before: &GridMotionFrame,
    after: &GridMotionFrame,
) {
    for (id, end) in after.cards.iter().filter(|(id, _)| !before.cards.contains_key(*id)) {
        let start = frames
            .iter()
            .find_map(|frame| frame.cards.get(id))
            .expect("`after`, the last of `frames`, draws the card");
        for frame in frames.iter().filter(|frame| frame.in_view(id)) {
            assert_eq!(frame.opacities[id], after.opacities[id], "{id} arrives faded");
        }
        assert!(start.top() - end.top() > px(2.), "{id} first shows at {}", start.top());
    }
}

impl GridFixture {
    /// What the window's last frame shows.
    pub(crate) fn shown(&mut self) -> GridMotionFrame {
        let mut cards = BTreeMap::new();
        for id in self.card_ids.clone() {
            if let Some(bounds) = self.bounds(id) {
                cards.insert(id, bounds);
            }
        }
        let detail = self.bounds("album-detail");
        let closing = self.bounds("album-detail-closing");
        let (view, quads) =
            self.window.visual.update(|window, _| (window.viewport_size(), window.painted_quads()));
        let painted: Vec<_> = quads
            .iter()
            .filter_map(|quad| {
                let color = quad.background.as_solid().filter(|color| color.a > 0.)?;
                Some((quad.bounds, color.a))
            })
            .collect();
        let opacities = cards
            .iter()
            .map(|(id, card)| {
                let card = card.scale(1.);
                let opacity = painted
                    .iter()
                    .filter(|(quad, _)| card.contains(&quad.center()))
                    .fold(0., |most: f32, (_, alpha)| most.max(*alpha));
                (*id, opacity)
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
                    && cards.values().any(|card| {
                        let card = card.scale(1.);
                        card.contains(&quad.origin) && card.contains(&quad.bottom_right())
                    })
            })
        });
        GridMotionFrame {
            view: Bounds::new(point(Pixels::ZERO, Pixels::ZERO), view),
            cards,
            opacities,
            detail,
            closing,
            card_over_detail,
        }
    }

    /// The frames of a motion, more of them than the slowest spring takes.
    pub(crate) fn motion(&mut self) -> Vec<GridMotionFrame> {
        self.each_motion_frame(Self::shown)
    }

    /// The grid has scrolled no farther than its content reaches.
    pub(crate) fn assert_scroll_inside_content(&mut self) {
        let at = self.offset();
        self.scroll(FAR);
        let end = self.offset();
        assert!(at >= Pixels::ZERO && at <= end + px(0.5), "the offset {at} is outside 0 to {end}");
        self.scroll(f32::from(at - end));
    }
}

/// No card moves as the motion comes to rest: the last frame that shows it
/// short of its place has it within two points of it, one that the spring has
/// still to go and one that rounding to pixels adds.
pub(crate) fn assert_rest_moves_nothing(frames: &[GridMotionFrame]) {
    let rest = frames.last().expect("the spring has frames");
    for (id, end) in &rest.cards {
        let places = frames.iter().rev().filter_map(|frame| frame.cards.get(id));
        let Some(last) = { places }.find(|card| *card != end) else { continue };
        let moved = distance(*last, *end);
        assert!(moved <= px(2.), "{id} moves {moved} as it comes to rest");
    }
}

/// Farther than any list of these tests scrolls.
pub(crate) const FAR: f32 = 100_000.;
