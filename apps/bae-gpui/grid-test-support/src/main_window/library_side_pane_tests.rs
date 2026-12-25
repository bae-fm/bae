//! The side pane opens and closes beside the grid at each scroll place, with an album's
//! detail open and without. On every frame the scroll stays inside the content, each card
//! goes in a straight line from its place to its new one as far as the pane has come, each
//! card paints, and the heading's left edge stands where the cards' does. With no detail open,
//! each card also paints its album's picture as large as the card's size leaves it. The pane's
//! closing brings each card back.

use std::cmp::Ordering;

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_bae_kit::{
    frame_checks, theme::ThemeSpace, BridgeAlbumGridFrame, BridgeAlbumGridRect,
    BridgeAlbumGridSpring,
};
use gpui::{px, TestAppContext};

use super::{bounds, first_column, main_window, moving_main_window, still_main_window, toggle};
use crate::{
    grid_fixture::{Albums, GridFixture},
    grid_motion_frame::{holds, in_both_windows, shares, PaintedPicture, FAR, WIDE},
};

/// A scroll to the middle of the list's rows.
const MIDDLE: f32 = 900.;

#[derive(Clone, Copy)]
enum Place {
    Top,
    Middle,
    End,
}

/// The album whose detail is open while the pane toggles.
#[derive(Clone, Copy)]
enum Opened {
    None,
    /// The first card of the first row in view.
    First,
    /// The last card of the last row in view.
    Last,
}

/// The left edge of the heading's name.
fn heading_left(fixture: &mut GridFixture) -> f64 {
    f64::from(f32::from(bounds(fixture, "library-view-title").left()))
}

/// Each card of `frame` whose cover's middle is in view paints its album's picture among
/// `pictures`, over the whole of the cover that the card's size leaves it.
fn covers_keep_their_size_and_picture(
    frame: &BridgeAlbumGridFrame,
    pictures: &[PaintedPicture],
) -> Vec<String> {
    let inset = f64::from(f32::from(ThemeSpace::COMPACT));
    let mut problems = Vec::new();
    for (name, card) in &frame.cards {
        let side = f64::from(f32::from(GpuiAlbumTile::cover_side(px(card.rect.width as f32))));
        let cover = BridgeAlbumGridRect {
            left: card.rect.left + inset,
            top: card.rect.top + inset,
            width: side,
            height: side,
        };
        let own: Vec<_> = pictures
            .iter()
            .filter(|picture| *name == format!("album-card-album-{}-", picture.side))
            .collect();
        if frame.shows_middle(cover)
            && !own.iter().any(|picture| picture.rect.distance(cover) <= 1.)
        {
            problems.push(format!("{name} paints its picture at {own:?}, not at {cover:?}"));
        }
    }
    problems
}

/// The rows of `frame` whose cards are wholly in view, from the top.
fn whole_rows(fixture: &GridFixture, frame: &BridgeAlbumGridFrame) -> Vec<Vec<&'static str>> {
    let mut rows = fixture.rows_of(frame);
    rows.retain(|row| {
        row.iter().all(|&name| {
            let card = frame.cards[name].rect;
            card.top >= 0. && card.top + card.height <= frame.view_height
        })
    });
    rows
}

async fn run(size: (f32, f32), place: Place, open: Opened) {
    let mut fixture = moving_main_window(Albums::covered(40), size, 60).await;
    match place {
        Place::Top => {}
        Place::Middle => fixture.scroll(MIDDLE),
        Place::End => fixture.scroll(FAR),
    }
    let card = match open {
        Opened::None => None,
        Opened::First => Some(fixture.rows()[0][0]),
        Opened::Last => fixture.rows().last().and_then(|row| row.last()).copied(),
    };
    if let Some(card) = card {
        fixture.click_to_first_draw(card);
        fixture.motion();
    }
    let start = fixture.shown();
    for opening in [true, false] {
        let before = fixture.shown();
        // How far the heading's name stands right of the first column's cards at rest.
        let offset = heading_left(&mut fixture) - first_column(&before);
        toggle(&mut fixture, opening);
        let (drawn, headings): (Vec<_>, Vec<_>) = fixture
            .each_motion_frame(|fixture| {
                ((fixture.shown(), fixture.pictures()), heading_left(fixture))
            })
            .into_iter()
            .unzip();
        let (frames, pictures): (Vec<_>, Vec<_>) = drawn.into_iter().unzip();
        let after = frames.last().expect("the spring has frames");
        let shares = shares(BridgeAlbumGridSpring::Pane, frames.len());
        holds(frame_checks::scroll_inside_content(&frames));
        holds(frame_checks::cards_follow_path(&frames, &before, after, &shares));
        // A card whose place at rest is out of the view paints nothing there.
        let mut rest = after.clone();
        rest.cards.retain(|_, card| after.shows_middle(card.rect));
        holds(frame_checks::cards_paint(&frames, &rest));
        if matches!(open, Opened::None) {
            for (frame, pictures) in frames.iter().zip(&pictures) {
                holds(covers_keep_their_size_and_picture(frame, pictures));
            }
        }
        // The pane takes columns from the grid and gives them back, and an album from the
        // top of the view stays in the first row.
        if let (Place::Middle, Opened::None) = (place, open) {
            let (was, now) = (whole_rows(&fixture, &before), whole_rows(&fixture, after));
            let columns = now[0].len().cmp(&was[0].len());
            let due = if opening { Ordering::Less } else { Ordering::Greater };
            assert_eq!(columns, due, "{was:?} then {now:?}");
            let top = &was[..if opening { 2 } else { 1 }];
            assert!(
                top.iter().flatten().any(|album| now[0].contains(album)),
                "{was:?} then {now:?}"
            );
        }
        // The first column's left edge goes from its place to its new one as the pane does.
        let (from, to) = (first_column(&before), first_column(after));
        for (frame, (left, share)) in headings.into_iter().zip(&shares).enumerate() {
            let due = from + (to - from) * share + offset;
            assert!(
                (left - due).abs() <= 1.5,
                "frame {frame}: the heading stands at {left}, not {due}"
            );
        }
    }
    let back = fixture.shown();
    for (name, card) in start.cards.iter().filter(|(_, card)| card.opacity > 0.) {
        let now = back.cards.get(name).unwrap_or_else(|| panic!("{name} is not drawn"));
        let off = now.rect.distance(card.rect);
        assert!(off <= 1., "{name} came back {off} points from its place");
    }
    fixture.finish();
}

mod the_side_pane_opens_and_closes {
    use super::*;

    in_both_windows! {
        at_the_top: run(Place::Top, Opened::None);
        in_the_middle: run(Place::Middle, Opened::None);
        at_the_end: run(Place::End, Opened::None);
        in_the_middle_with_a_detail_open: run(Place::Middle, Opened::First);
        at_the_end_with_the_last_album_open: run(Place::End, Opened::Last);
    }
}

/// Cards built after the detail cross its row as the pane closes, under its panel, which
/// each frame's record checks.
#[gpui::test]
async fn cards_built_after_the_detail(_cx: &mut TestAppContext) {
    let mut fixture = main_window(WIDE, 60).await;
    fixture.scroll(MIDDLE);
    let card = fixture.rows()[0][0];
    fixture.click_to_first_draw(card);
    fixture.motion();
    toggle(&mut fixture, true);
    fixture.motion();
    // The scroll away drops the detail and the cards around it, and the scroll back builds
    // them again, the cards below the detail after it.
    let offset = fixture.shown().offset as f32;
    fixture.scroll(-offset);
    fixture.scroll(offset);
    toggle(&mut fixture, false);
    let crossed = fixture.motion().iter().any(|frame| {
        frame.detail.is_some_and(|detail| {
            frame.cards.values().any(|card| {
                card.rect.top < detail.top + detail.height
                    && card.rect.top + card.rect.height > detail.top
            })
        })
    });
    assert!(crossed, "no card crosses under the panel");
    fixture.finish();
}

/// A scroll far from where the cards of a toggle stood asks for the rows near the view, not
/// for every row between.
#[gpui::test]
async fn a_far_scroll_during_the_motion_asks_for_rows_near_the_view(_cx: &mut TestAppContext) {
    let mut fixture = still_main_window(Albums::flat(400), WIDE).await;
    fixture.allow_motion();
    toggle(&mut fixture, true);
    fixture.frame();
    let before = fixture.line.calls().len();
    fixture.scroll_before_answers(FAR);
    fixture.frame();
    let asked: Vec<_> = fixture
        .line
        .calls()
        .split_off(before)
        .into_iter()
        .filter(|call| call.name == "albums_list_view.set_visible")
        .collect();
    assert!(!asked.is_empty(), "the grid asked for no rows");
    for call in asked {
        let (first, last) = call.arguments.split_once(", ").expect("a first and a last row");
        let rows: usize = last.parse::<usize>().unwrap() - first.parse::<usize>().unwrap() + 1;
        assert!(rows <= 100, "the grid asked for rows {}", call.arguments);
    }
    fixture.finish();
}
