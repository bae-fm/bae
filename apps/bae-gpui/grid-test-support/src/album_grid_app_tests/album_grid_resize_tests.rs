use gpui::{px, Pixels, TestAppContext};

use crate::{
    grid_fixture::{scroll_budget, shaped_cards, Albums, GridFixture, NEAR},
    grid_motion_frame::{covers_keep_their_size_and_picture, holds, shares},
    grid_window::WIDTH,
};
use bae_gpui_bae_kit::{frame_checks, BridgeAlbumGridSpring};
use bae_gpui_work_budgets::WorkBudget;

/// The card on top stays where it stands when the columns change, and a width
/// that crosses back puts it there again.
#[gpui::test]
async fn column_change_keeps_top_slot(_cx: &mut TestAppContext) {
    // Album 7 starts a row in three columns and in two.
    const TOP: &str = "album-card-album-7-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.within(scroll_budget(), |fixture| fixture.scroll(700.));
    let before = fixture.top_of(TOP);
    assert!(before < Pixels::ZERO, "the card's row is on top");
    let wide = fixture.offset();
    let change = |fixture: &mut GridFixture, width| {
        fixture.change_columns(width);
        assert_eq!(fixture.top_of(TOP), before);
        fixture.offset()
    };
    let narrow = change(&mut fixture, 560.);
    assert!(narrow > wide, "fewer columns put the card further down than {wide}, not {narrow}");
    let back = change(&mut fixture, WIDTH);
    assert_eq!(change(&mut fixture, 560.), narrow);
    assert_eq!(change(&mut fixture, WIDTH), back);
    fixture.finish();
}

/// A card that another column count resizes keeps painting its cover, at the card's new size,
/// while the library has yet to answer the picture of that size.
#[gpui::test]
async fn column_change_keeps_covers_until_their_new_size_arrives(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-1-";
    let mut fixture = GridFixture::open(Albums::covered(30)).await;
    let before = fixture.bounds(CARD).unwrap().size.width;
    fixture.resize_to_first_draw(560.);
    assert_ne!(fixture.bounds(CARD).unwrap().size.width, before);
    assert!(fixture.line.snapshot().images_owed > 0, "the new size is yet to arrive");
    let (frame, pictures) = (fixture.shown(), fixture.pictures());
    assert!(frame.shows_middle(frame.cards[CARD].rect));
    holds(covers_keep_their_size_and_picture(&frame, &pictures));
    fixture.settle();
    let (frame, pictures) = (fixture.shown(), fixture.pictures());
    holds(covers_keep_their_size_and_picture(&frame, &pictures));
    fixture.finish();
}

/// A card that another column count moves starts where it stood and springs to
/// its new place, in the draws of one crossing at 60 Hz. Its words are shaped
/// once, for the width it moves to.
#[gpui::test]
async fn column_change_moves_the_cards_on_the_spring(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-4-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.allow_motion();
    let before = fixture.bounds(CARD).unwrap().origin;
    let budget = WorkBudget::discrete("Change the grid's columns on the spring")
        .allow_draws(34, "the resize, the list's rows and a draw on each frame of the spring");
    let work = fixture.within(budget, |fixture| {
        fixture.resize_to_first_draw(560.);
        assert_eq!(fixture.bounds(CARD).unwrap().origin, before);
        fixture.settle();
    });
    let shaped = shaped_cards(&work);
    assert!(shaped <= NEAR, "the grid shaped {shaped} cards' words");
    assert_ne!(fixture.bounds(CARD).unwrap().origin, before);
    fixture.finish();
}

/// A card that widens as a change of columns puts it out of view shows until it arrives, its
/// title's box as wide as the card less the inset at each side, and its words are shaped for the
/// width it moves to.
#[gpui::test]
async fn a_leaving_cards_words_take_its_width(_cx: &mut TestAppContext) {
    /// In view in the third row of three columns, and below the view in two.
    const CARD: &str = "album-card-album-17-";
    const TITLE: &str = "Album 17";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.scroll_to_the_middle();
    // The card starts high enough that its title is still in view two frames into the motion.
    fixture.scroll(48.);
    fixture.allow_motion();
    let before = fixture.shown();
    let narrow = before.cards[CARD].rect;
    assert!(before.shows_middle(narrow));
    let narrow_title = fixture.painted_box(TITLE).size.width;
    let budget = WorkBudget::discrete("Draw the first frame of a change of columns")
        .allow_draws(3, "the resize's draws and the list's rows at the positions now in view");
    let work = fixture.within(budget, |fixture| fixture.resize_to_first_draw(560.));
    // Each card the grid draws, one that leaves included, takes words for the new width.
    assert_eq!(shaped_cards(&work), fixture.shown().cards.len());
    fixture.frame();
    fixture.frame();
    let width = fixture.shown().cards[CARD].rect.width;
    assert!(width > narrow.width + 1., "the card is {width} wide, and was {}", narrow.width);
    let title = fixture.painted_box(TITLE).size.width;
    // The inset is 6 points at each side, and each edge stands on a device pixel.
    let due = px(width as f32 - 12.);
    assert!((title - due).abs() <= px(1.), "the title is {title} wide, not {due}");
    assert!(title > narrow_title, "the title is no wider than it was");
    fixture.settle();
    let after = fixture.shown();
    let left = !after.cards.get(CARD).is_some_and(|card| after.shows(card.rect));
    assert!(left, "the card stays in view");
    fixture.finish();
}

/// A card that a scroll brings into view while the cards move stands as far
/// from the others as it did before the change.
#[gpui::test]
async fn scroll_during_a_motion_keeps_the_cards_together(_cx: &mut TestAppContext) {
    /// The first card of the fourth row of three, which only the scroll brings
    /// near the view.
    const LATE: &str = "album-card-album-10-";
    const SCROLL: f32 = 1200.;
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.allow_motion();
    let first = fixture.top_of("album-card-album-1-");
    let row = fixture.top_of("album-card-album-4-") - first;
    assert!(fixture.bounds(LATE).is_none());
    fixture.resize_to_first_draw(560.);
    let budget = WorkBudget::discrete("Turn the wheel while the cards move").allow_draws(
        34,
        "the wheel's draw, the list's rows at the new window and a draw on each frame of the spring",
    );
    let work = fixture.within(budget, |fixture| {
        fixture.scroll_before_answers(SCROLL);
        fixture.answer_before_any_frame();
        let late = fixture.top_of(LATE);
        let expected = first + row * 3. - px(SCROLL);
        assert!((late - expected).abs() <= px(1.), "the card stands at {late}, not {expected}");
        fixture.settle();
    });
    let shaped = shaped_cards(&work);
    assert!(shaped <= NEAR, "the grid shaped {shaped} cards' words");
    fixture.finish();
}

/// A card first drawn after a resize that keeps the column count starts where
/// the old rows had it: the offset the grid moves to hold the card on top is no
/// scroll.
#[gpui::test]
async fn a_held_card_during_a_motion_is_no_scroll(_cx: &mut TestAppContext) {
    /// The first card of the eighth row of three, which only the scroll brings
    /// near the view.
    const LATE: &str = "album-card-album-22-";
    /// The offset with the fourth row of three on top.
    const TOP: f32 = 969.;
    const SCROLL: f32 = 1500.;
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.allow_motion();
    let first = fixture.top_of("album-card-album-1-");
    let row = fixture.top_of("album-card-album-4-") - first;
    fixture.scroll(TOP);
    // Two columns, then narrower cards in the same two.
    fixture.resize_to_first_draw(560.);
    fixture.resize_to_first_draw(500.);
    assert!(fixture.bounds(LATE).is_none());
    fixture.scroll_before_answers(SCROLL);
    fixture.answer_before_any_frame();
    let late = fixture.top_of(LATE);
    // Seven rows add up the rounding of one row's pitch to a whole point.
    let expected = first + row * 7. - px(TOP) - px(SCROLL);
    assert!((late - expected).abs() <= px(3.), "the card stands at {late}, not {expected}");
    fixture.settle();
    fixture.finish();
}

/// A width the side pane takes without another column count moves the cards on
/// the spring, and the same width from the window moves them at once.
#[gpui::test]
async fn side_pane_moves_the_cards_on_the_spring(_cx: &mut TestAppContext) {
    const CARD: &str = "album-card-album-2-";
    let mut fixture = GridFixture::open(Albums::flat(30)).await;
    fixture.allow_motion();
    let wide = fixture.bounds(CARD).unwrap();
    fixture.resize_to_first_draw(WIDTH - 40.);
    let narrow = fixture.bounds(CARD).unwrap();
    assert!(narrow.origin.x < wide.origin.x, "a window resize draws at once");
    fixture.settle();
    let budget = WorkBudget::discrete("Move the grid with the side pane")
        .allow_draws(28, "the resize and a draw on each frame of the spring");
    fixture.within(budget, |fixture| {
        fixture.set_side_pane_open(true);
        fixture.resize_to_first_draw(WIDTH);
        assert_eq!(fixture.bounds(CARD).unwrap(), narrow);
        let before = fixture.shown();
        let frames = fixture.motion();
        let after = frames.last().expect("the spring has frames");
        let shares = shares(BridgeAlbumGridSpring::Pane, frames.len());
        holds(frame_checks::cards_follow_path(&frames, &before, after, &shares));
        fixture.settle();
    });
    assert_eq!(fixture.bounds(CARD).unwrap(), wide);
    // A pane that closes and opens again before a layout moves nothing, so the
    // next resize is the window's.
    fixture.set_side_pane_open(false);
    fixture.set_side_pane_open(true);
    fixture.resize_to_first_draw(WIDTH - 40.);
    assert_eq!(fixture.bounds(CARD).unwrap(), narrow);
    fixture.settle();
    fixture.finish();
}
