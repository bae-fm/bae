use std::collections::BTreeSet;

use bae_gpui_bae_kit::BridgeRevealedTrackPlace;
use gpui::{size, EntityId, ScrollDelta, ScrollEvent};

use super::*;

/// Two columns of a hundred rows, each 40 points tall.
fn long_side() -> BridgeAlbumTrackList {
    one_side(200, BridgeTrackRating::Hidden)
}

fn revealed(column: u32, row: u32) -> BridgeAlbumTrackList {
    let mut list = long_side();
    let place = BridgeRevealedTrackPlace { item_index: 0, group: 0, column, row };
    list.revealed_place = Some(place);
    list
}

/// The row views that the window renders while `action` runs.
fn rendered_rows(
    stage: &mut Stage,
    budget: WorkBudget,
    action: impl FnOnce(&mut HarnessWindow),
) -> BTreeSet<EntityId> {
    let input = &mut stage.window.input;
    let work = stage.window.app.counted(budget, |_| action(input));
    work.into_values()
        .flat_map(|window| window.renders)
        .filter(|(view, _)| view.ends_with("TrackRowView"))
        .flat_map(|(_, instances)| instances.into_keys())
        .collect()
}

/// Scroll the page `by` points down it, with the pointer at `at`.
fn scroll(stage: &mut Stage, at: Point<Pixels>, by: f32) -> BTreeSet<EntityId> {
    rendered_rows(stage, WorkBudget::discrete("Scroll the page"), |window| {
        window.visual.simulate_event(ScrollEvent {
            position: at,
            delta: ScrollDelta::Pixels(point(px(0.), px(-by))),
            ..Default::default()
        });
    })
}

#[gpui::test]
async fn a_scroll_of_a_long_side_builds_the_rows_it_lacks_and_no_built_one(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::open(long_side(), |_| {}).await;
    let at = stage.center("page-scroll");
    let down = scroll(&mut stage, at, 1200.);
    let up = scroll(&mut stage, at, -1200.);
    // Each column draws the 30 rows of the blocks at the top, and 40 further down.
    assert_eq!((up.len(), down.len()), (60, 80));
    assert_eq!(down.difference(&up).count(), 60);
    assert_eq!(scroll(&mut stage, at, 1200.), down);
    assert_eq!(scroll(&mut stage, at, -1200.), up);
    stage.finish();
}

#[gpui::test]
async fn a_resize_builds_no_row_again(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(long_side(), |_| {}).await;
    let wide = stage.window.input.visual.debug_bounds(row(1)).expect("the row is drawn");
    let narrower = rendered_rows(&mut stage, WorkBudget::discrete("Resize"), |window| {
        window.resize(size(px(600.), px(600.)));
    });
    let narrow = stage.window.input.visual.debug_bounds(row(1)).expect("the row is drawn");
    assert!(narrow.size.width < wide.size.width);
    let wider = rendered_rows(&mut stage, WorkBudget::discrete("Resize back"), |window| {
        window.resize(size(px(800.), px(600.)));
    });
    assert_eq!(narrower, wider);
    stage.finish();
}

#[gpui::test]
async fn a_revealed_row_far_down_has_bounds_before_the_scroll_reaches_it(_cx: &mut TestAppContext) {
    // The 91st row of the second column.
    let stage = Stage::open(revealed(1, 90), |_| {}).await;
    let bounds = stage.bounds.row("track-191").expect("the revealed row is drawn");
    assert!(bounds.top() > px(600.), "{bounds:?} is in view");
    stage.finish();
}

#[gpui::test]
async fn a_revealed_place_outside_the_column_shows_a_failure(_cx: &mut TestAppContext) {
    let stage = Stage::open(revealed(1, 100), |_| {}).await;
    assert!(stage.window.shown_error(&stage.alert).is_some());
    stage.finish();
}

#[gpui::test]
async fn a_hover_fills_the_row_after_50_ms_and_not_before(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await;
    let over = stage.center(row(2));
    let off = point(over.x, px(500.));
    let none = WorkBudget::discrete("Pass over a row")
        .allow_draws(0, "a row the pointer only passes draws nothing");
    stage.window.counted(none, |window| {
        window.visual.simulate_mouse_move(over, None, Modifiers::none());
        window.visual.executor().advance_clock(Duration::from_millis(49));
        window.visual.simulate_mouse_move(off, None, Modifiers::none());
        window.visual.executor().advance_clock(Duration::from_millis(1));
    });
    assert!(!stage.window.shows("track-play"));
    stage.rest_pointer_on(2);
    assert!(stage.window.shows("track-play"));
    stage.finish();
}

#[gpui::test]
async fn a_later_answer_whose_place_names_no_row_shows_a_failure(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(revealed(1, 90), |_| {}).await;
    assert_eq!(stage.window.shown_error(&stage.alert), None);
    let mut shorter = one_side(4, BridgeTrackRating::Hidden);
    shorter.revealed_place = revealed(1, 90).revealed_place;
    stage.show(WorkBudget::discrete("Show a shorter list"), shorter);
    assert!(stage.window.shown_error(&stage.alert).is_some());
    stage.finish();
}

#[gpui::test]
async fn a_row_scrolled_away_from_under_the_pointer_comes_back_unfilled(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(long_side(), |_| {}).await;
    let over = stage.center(row(2));
    stage.rest_pointer_on(2);
    assert!(stage.row_labels(2).iter().any(|label| label == "Play"));
    scroll(&mut stage, over, 1200.);
    // Back to where the next row is under the pointer.
    scroll(&mut stage, over, -1160.);
    assert!(!stage.row_labels(2).iter().any(|label| label == "Play"));
    stage.finish();
}

/// Flash the row of the second track, within `budget`.
fn flash(stage: &mut Stage, budget: WorkBudget) {
    let ui = stage.ui.clone();
    stage.window.counted(budget, |window| {
        window.visual.update(|_, cx| {
            ui.update(cx, |ui, cx| ui.flash_track("track-2".into(), cx));
        });
    });
}

/// How many quads the window paints, and whether one has a flash's first tint.
fn painted_flash(stage: &mut Stage) -> (usize, bool) {
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let tint: Background = theme.accent().opacity(ThemeOpacity::TINT_STRONG).into();
    let quads = stage.window.input.visual.update(|window, _| window.painted_quads());
    (quads.len(), quads.iter().any(|quad| quad.background == tint))
}

#[gpui::test]
async fn a_reveals_flash_tints_the_row_and_fades_out(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await;
    stage.window.input.visual.update(|_, cx| cx.set_reduce_motion(false));
    // The window's pointer starts over the first row, which would fill in time.
    let below = point(px(400.), px(500.));
    stage.window.input.visual.simulate_mouse_move(below, None, Modifiers::none());
    stage.window.app.settle().unwrap();
    let (unflashed, _) = painted_flash(&mut stage);
    flash(&mut stage, album_page_press("Flash a row", 0));
    assert!(painted_flash(&mut stage).1);
    let fade = WorkBudget::discrete("Fade the flash")
        .allow_draws(66, "the tint steps down through 66 of the accent's 255ths");
    stage.window.counted(fade, |window| {
        window.visual.executor().advance_clock(Duration::from_secs(3));
    });
    assert_eq!(painted_flash(&mut stage), (unflashed, false));
    stage.finish();
}

#[gpui::test]
async fn a_reveals_flash_draws_nothing_with_motion_off(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await;
    let none = WorkBudget::discrete("Flash a row")
        .allow_draws(0, "with motion off a row draws the flash's end state, which it shows");
    flash(&mut stage, none);
    assert!(!painted_flash(&mut stage).1);
    stage.finish();
}
