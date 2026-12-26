//! The grid's record of one frame, written from what the window draws, and what
//! the motion tests read of it. The checks of a motion's frames are the grid
//! model's, `frame_checks`, and the shared ones, `motion_frame_checks`.

use std::{cmp::Ordering, collections::HashMap};

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_bae_kit::{
    frame_checks, motion_frame_checks, theme::ThemeSpace, BridgeAlbumGridFrame, BridgeFrame,
    BridgeFrameItem, BridgeRect, BridgeSpring,
};
use bae_gpui_components::spring_config;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, Bounds, Pixels, ScaledPixels, SpringState};

use crate::grid_fixture::GridFixture;

/// A picture a frame paints, in the grid's view.
#[derive(Debug)]
pub(crate) struct PaintedPicture {
    pub(crate) rect: BridgeRect,
    /// How many pixels across its image is, which for a cover of
    /// [`Albums::covered`](crate::grid_fixture::Albums::covered) is its album's number.
    pub(crate) side: i32,
}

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

/// Each frame's scroll and cards, which the shared checks judge.
pub(crate) fn views(frames: &[BridgeAlbumGridFrame]) -> Vec<BridgeFrame> {
    frames.iter().map(|frame| frame.view.clone()).collect()
}

/// Fail with each problem a check found.
#[track_caller]
pub(crate) fn holds(problems: Vec<String>) {
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Each card of `frame` whose cover's middle is in view paints its album's picture among
/// `pictures`, over the whole of the cover that the card's size leaves it.
pub(crate) fn covers_keep_their_size_and_picture(
    frame: &BridgeAlbumGridFrame,
    pictures: &[PaintedPicture],
) -> Vec<String> {
    let inset = f64::from(f32::from(ThemeSpace::COMPACT));
    let mut problems = Vec::new();
    for (name, card) in &frame.view.items {
        let side = f64::from(f32::from(GpuiAlbumTile::cover_side(px(card.rect.width as f32))));
        let cover = BridgeRect {
            left: card.rect.left + inset,
            top: card.rect.top + inset,
            width: side,
            height: side,
        };
        let own: Vec<_> = pictures
            .iter()
            .filter(|picture| *name == format!("album-card-album-{}-", picture.side))
            .collect();
        if frame.view.shows_middle(cover)
            && !own.iter().any(|picture| picture.rect.distance(cover) <= 1.)
        {
            problems.push(format!("{name} paints its picture at {own:?}, not at {cover:?}"));
        }
    }
    problems
}

/// How far along its way `spring` has gone at each of `frames` frames at 60 Hz,
/// the first being one frame after the spring began.
pub(crate) fn shares(spring: BridgeSpring, frames: usize) -> Vec<f64> {
    let start = SpringState { position: 1., velocity: 0. };
    let spring = spring_config(spring);
    (1..=frames)
        .map(|frame| 1. - f64::from(spring.step(start, 0., frame as f32 / 60.).position))
        .collect()
}

/// Whether the open detail shows any part in the view.
pub(crate) fn detail_in_view(frame: &BridgeAlbumGridFrame) -> bool {
    frame.detail.is_some_and(|detail| frame.view.shows(detail))
}

/// The order of two cards from the top, then from the left.
fn reading_order(a: BridgeRect, b: BridgeRect) -> Ordering {
    (a.top, a.left).partial_cmp(&(b.top, b.left)).expect("finite bounds")
}

fn rect(bounds: Bounds<Pixels>) -> BridgeRect {
    let points = |pixels: Pixels| f64::from(f32::from(pixels));
    BridgeRect {
        left: points(bounds.origin.x),
        top: points(bounds.origin.y),
        width: points(bounds.size.width),
        height: points(bounds.size.height),
    }
}

/// Whether `bounds` is inside one of `cards`.
fn within_a_card(cards: &[(&str, Bounds<Pixels>)], bounds: Bounds<ScaledPixels>) -> bool {
    cards.iter().any(|(_, card)| bounds.is_contained_within(&card.scale(1.)))
}

/// `bounds` of the window, in the grid's `view`.
fn in_view(view: Bounds<Pixels>, bounds: Bounds<Pixels>) -> BridgeRect {
    rect(Bounds::new(bounds.origin - view.origin, bounds.size))
}

impl GridFixture {
    /// The id of the card `frame` names `name`.
    fn card_id(&self, name: &str) -> &'static str {
        self.card_ids.iter().find(|id| **id == name).expect("a frame names the fixture's cards")
    }

    /// The cards of `frame` whose middles are in view, one list for each row
    /// from the top, each from the left.
    pub(crate) fn rows_of(&self, frame: &BridgeAlbumGridFrame) -> Vec<Vec<&'static str>> {
        let mut cards: Vec<_> = frame
            .view
            .items
            .iter()
            .filter(|(_, card)| frame.view.shows_middle(card.rect))
            .collect();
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
            .view
            .items
            .iter()
            .filter(|(_, card)| card.rect.middle() > 0.)
            .min_by(|a, b| reading_order(a.1.rect, b.1.rect))
            .map(|(name, _)| self.card_id(name))
            .expect("a card is in view")
    }

    /// The grid's view, which is the window unless the grid stands in the main
    /// window's layout.
    fn view(&mut self) -> Bounds<Pixels> {
        self.bounds("grid-view").unwrap_or_else(|| {
            let size = self.window.visual.update(|window, _| window.viewport_size());
            Bounds::new(Default::default(), size)
        })
    }

    /// The pictures the window's last frame paints.
    pub(crate) fn pictures(&mut self) -> Vec<PaintedPicture> {
        let view = self.view();
        let pictures = self.window.painted_pictures().into_iter();
        pictures
            .map(|(bounds, side)| PaintedPicture { rect: in_view(view, bounds), side })
            .collect()
    }

    /// Each card the window's last frame draws.
    fn drawn_cards(&mut self) -> Vec<(&'static str, Bounds<Pixels>)> {
        let ids = self.card_ids.clone().into_iter();
        ids.filter_map(|id| Some((id, self.bounds(id)?))).collect()
    }

    /// Each quad and picture that the window's last frame paints after the
    /// background of the panel at `panel`, which draws after what the panel
    /// covers: its bounds, and the part of them that its content mask lets
    /// show. `None` when no quad paints a background there.
    fn painted_over(
        &mut self,
        panel: Bounds<Pixels>,
    ) -> Option<Vec<(Bounds<ScaledPixels>, Bounds<ScaledPixels>)>> {
        let (quads, pictures) = self
            .window
            .visual
            .update(|window, _| (window.painted_quads(), window.painted_pictures()));
        let panel = panel.scale(1.);
        let mut quads = quads
            .into_iter()
            .filter(|quad| quad.background.as_solid().is_some_and(|color| color.a > 0.));
        let order = quads.find(|quad| quad.bounds == panel)?.order;
        let quads = quads.map(|quad| (quad.bounds, quad.content_mask.bounds));
        let pictures = pictures
            .into_iter()
            .filter(|picture| picture.order > order)
            .map(|picture| (picture.bounds, picture.content_mask.bounds));
        Some(
            quads.chain(pictures).map(|(bounds, mask)| (bounds, bounds.intersect(&mask))).collect(),
        )
    }

    /// Check that the window's last frame paints no card over the pinned strip
    /// `strip`, which a card reaches under.
    #[track_caller]
    pub(crate) fn assert_no_card_over_strip(&mut self, strip: &'static str) {
        let panel = self.bounds(strip).unwrap_or_else(|| panic!("no strip {strip}"));
        let cards = self.drawn_cards();
        assert!(
            cards.iter().any(|(_, card)| card.intersects(&panel)),
            "no card reaches under the strip at {panel:?}"
        );
        let over = self.painted_over(panel).expect("the strip paints its background");
        let panel = panel.scale(1.);
        let cards_over: Vec<_> = over
            .into_iter()
            .filter(|(bounds, shows)| {
                // The strip's own picture is inside the strip.
                shows.intersects(&panel)
                    && !bounds.is_contained_within(&panel)
                    && within_a_card(&cards, *bounds)
            })
            .collect();
        assert!(cards_over.is_empty(), "cards paint over the strip: {cards_over:?}");
    }

    /// What the window's last frame shows. No card paints over a detail in
    /// it.
    pub(crate) fn shown(&mut self) -> BridgeAlbumGridFrame {
        let cards = self.drawn_cards();
        let detail = self.bounds("album-detail");
        let closing = self.bounds("album-detail-closing");
        let (quads, pictures) = self
            .window
            .visual
            .update(|window, _| (window.painted_quads(), window.painted_pictures()));
        // The record's places are in the grid's view.
        let view = self.view();
        let painted: Vec<_> = quads
            .iter()
            .filter_map(|quad| {
                let color = quad.background.as_solid().filter(|color| color.a > 0.)?;
                Some((quad.bounds, color.a))
            })
            .collect();
        // What a detail paints over draws before its panel. A card's quad or picture
        // that draws after the panel and reaches into it paints over the detail.
        let card_over_detail = [detail, closing].into_iter().flatten().any(|panel| {
            let Some(over) = self.painted_over(panel) else {
                // A detail of no height paints nothing that a card could cover.
                assert!(
                    panel.size.height == Pixels::ZERO,
                    "the detail at {panel:?} paints no panel"
                );
                return false;
            };
            let panel = panel.scale(1.);
            over.into_iter()
                .any(|(bounds, _)| bounds.intersects(&panel) && within_a_card(&cards, bounds))
        });
        assert!(!card_over_detail, "the frame paints a card over a detail");
        let cards: HashMap<_, _> = cards
            .into_iter()
            .map(|(id, bounds)| {
                let scaled = bounds.scale(1.);
                // A card's cover is a picture once it has one, and a quad until then.
                let pictures = pictures.iter().map(|picture| (picture.bounds, picture.opacity));
                let opacity = painted
                    .iter()
                    .copied()
                    .chain(pictures)
                    .filter(|(painted, _)| scaled.contains(&painted.center()))
                    .fold(0., |most: f32, (_, alpha)| most.max(alpha));
                let card =
                    BridgeFrameItem { rect: in_view(view, bounds), opacity: f64::from(opacity) };
                (id.to_owned(), card)
            })
            .collect();
        let (offset, content_height) = self.scroll_place();
        BridgeAlbumGridFrame {
            view: BridgeFrame {
                offset,
                content_height,
                view_width: f64::from(f32::from(view.size.width)),
                view_height: f64::from(f32::from(view.size.height)),
                items: cards,
            },
            detail: detail.map(|bounds| in_view(view, bounds)),
            // A closing detail is in the record while it paints, as in the Mac tests' record. One
            // of no height paints nothing, while the cards under it still pass their places.
            closing: closing
                .filter(|panel| panel.size.height > Pixels::ZERO)
                .map(|bounds| in_view(view, bounds)),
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
        holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
        frames
    }
}

/// Farther than any list of these tests scrolls.
pub(crate) const FAR: f32 = 100_000.;

/// Make the change that `ask` asks for within `budget`, with the grid's motions running. Gives
/// the frame before it and each frame of it: those drawn as core's answers arrive, and those of
/// any motion after them. Each frame of it shows the old grid or the new one, scrolls inside its
/// content and draws no card over another.
pub(crate) fn change_list(
    fixture: &mut GridFixture,
    budget: WorkBudget,
    ask: impl FnOnce(&mut GridFixture),
) -> (BridgeAlbumGridFrame, Vec<BridgeAlbumGridFrame>) {
    fixture.allow_motion();
    let before = fixture.shown();
    let mut frames = Vec::new();
    fixture.within(budget, |fixture| {
        ask(fixture);
        frames = fixture.answer_reading_each(GridFixture::shown);
        frames.extend(fixture.motion());
    });
    holds(motion_frame_checks::scroll_inside_content(&views(&frames)));
    holds(frame_checks::cards_in_own_rows(&frames));
    let landed = frames.last().expect("a change has frames");
    holds(frame_checks::regroup_shows_one_grid(&frames, &before, landed));
    (before, frames)
}

/// Turn grouping by artist on or off, as [`change_list`] does.
pub(crate) fn regroup(
    fixture: &mut GridFixture,
    grouped: bool,
    budget: WorkBudget,
) -> (BridgeAlbumGridFrame, Vec<BridgeAlbumGridFrame>) {
    change_list(fixture, budget, |fixture| fixture.ask_to_group(grouped))
}

/// Each of `frames` draws the album of the card `before` draws as `card` at the height it has
/// there. Grouping changes the card's name.
#[track_caller]
pub(crate) fn album_stays(
    frames: &[BridgeAlbumGridFrame],
    before: &BridgeAlbumGridFrame,
    card: &str,
) {
    let album = card.split_once("artist-").map_or(card, |(album, _)| album);
    let top = before.view.items[card].rect.top;
    let moved = frames.iter().enumerate().filter_map(|(index, frame)| {
        let drawn = frame.view.items.iter().find(|(name, _)| name.starts_with(album));
        let drawn = drawn.map(|(_, card)| card.rect.top);
        (drawn != Some(top)).then(|| format!("frame {index}: {album} at {drawn:?}, not {top}"))
    });
    holds(moved.collect());
}
