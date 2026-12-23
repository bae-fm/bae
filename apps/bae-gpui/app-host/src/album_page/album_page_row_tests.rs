use std::collections::BTreeSet;

use bae_gpui_bae_kit::{theme::ThemeOpacity, BridgeRevealedTrackPlace};
use gpui::{size, Background, EntityId, ScrollDelta, ScrollEvent};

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

/// Scroll the page `by` points down it.
fn scroll(stage: &mut Stage, by: f32) -> BTreeSet<EntityId> {
    let at = stage.center("page-scroll");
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
    let down = scroll(&mut stage, 1200.);
    let up = scroll(&mut stage, -1200.);
    // Each column draws the 30 rows of the blocks at the top, and 40 further down.
    assert_eq!((up.len(), down.len()), (60, 80));
    assert_eq!(down.difference(&up).count(), 60);
    assert_eq!(scroll(&mut stage, 1200.), down);
    assert_eq!(scroll(&mut stage, -1200.), up);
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
    let mut stage = Stage::open(revealed(1, 100), |_| {}).await;
    assert!(stage.shown_error().is_some());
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
    assert!(!stage.shows("track-play"));
    stage.rest_pointer_on(2);
    assert!(stage.shows("track-play"));
    stage.finish();
}

#[gpui::test]
async fn a_reveals_flash_tints_the_row_and_fades_out(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(one_side(4, BridgeTrackRating::Hidden), |_| {}).await;
    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let tint: Background = theme.accent().opacity(ThemeOpacity::TINT_STRONG).into();
    let ui = stage.ui.clone();
    let flash = album_track("Flash a row", 0);
    stage.window.counted(flash, |window| {
        window.visual.update(|_, cx| {
            ui.update(cx, |ui, cx| ui.flash_track("track-2".into(), cx));
        });
    });
    let tinted =
        |window: &mut Window| window.painted_quads().iter().any(|quad| quad.background == tint);
    assert!(stage.window.input.visual.update(|window, _| tinted(window)));
    stage.window.input.visual.executor().advance_clock(Duration::from_secs(3));
    let after = stage.window.input.visual.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
        tinted(window)
    });
    assert!(!after);
    stage.finish();
}
