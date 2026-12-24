use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::BridgeCurrentTrackState;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, App, Bounds, InteractiveElement, IntoElement, Modifiers, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, TestAppContext, Window,
};
use serde_json::Value;

use super::{album_row, read_in_order, track, Asked};
use crate::{
    stage::{close, stage},
    FakeApp,
};

/// Play, Pause and the speaker each give a screen reader their own box.
#[gpui::test]
async fn glyphs_have_their_own_boxes(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let waiting = track("Low Tide Hours", "4", None);
    let playing = track("Low Tide Hours", "4", Some(BridgeCurrentTrackState::Playing));
    let asked = Asked::default();
    let mut window = stage(&app, move |window, cx| {
        let rows = [
            album_row("waiting", &waiting, true, &asked, window, cx),
            album_row("playing", &playing, false, &asked, window, cx),
            album_row("playing-hovered", &playing, true, &asked, window, cx),
        ];
        div()
            .w(px(840.))
            .flex()
            .flex_col()
            .gap(px(20.))
            .children(rows.map(|row| div().h(px(40.)).child(row)))
            .into_any_element()
    })
    .await;

    window.activate_accessibility();
    app.cx.run_until_parked();
    let read = read_in_order(&mut window);
    let boxes = window.painted_elements();
    let glyphs =
        [("Play", "Button"), ("Now playing", "Image"), ("Pause", "Button")].map(|(name, role)| {
            assert!(
                read.iter().any(|node| node["role"] == role && node["label"] == name),
                "a screen reader finds the {role} {name}: {read:?}"
            );
            let (_, _, bounds) = boxes
                .iter()
                .find(|(_, label, _)| label == name)
                .unwrap_or_else(|| panic!("{name} has no box: {boxes:?}"));
            bounds.size
        });
    // A box all three share is the lead's, not a glyph's.
    assert!(glyphs.iter().any(|size| *size != glyphs[0]), "{glyphs:?}");
    close(window);
    app.finish();
}

/// Under the pointer and off it the current row keeps its size and stays within
/// the budgets, and a press of its Pause pauses.
#[gpui::test]
async fn pointer_swaps_the_current_rows_glyph(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let asked = Asked::default();
    let mut window = hovering_row(&app, BridgeCurrentTrackState::Playing, asked.clone()).await;
    let size = row_bounds(&mut window).size;

    counter.take();
    move_pointer(&app, &mut window, true);
    WorkBudget::discrete("Move the pointer over a row").check(&counter.take()).unwrap();
    assert_eq!(row_bounds(&mut window).size, size);

    window.click("track-play");
    app.cx.run_until_parked();
    WorkBudget::discrete("Press a row's Pause").check(&counter.take()).unwrap();
    assert_eq!(asked.take(), ["pause"]);

    move_pointer(&app, &mut window, false);
    WorkBudget::discrete("Move the pointer off a row").check(&counter.take()).unwrap();
    assert_eq!(row_bounds(&mut window).size, size);
    close(window);
    app.finish();
}

/// A screen reader finds one glyph on the current row, under the pointer and off
/// it.
#[gpui::test]
async fn current_row_names_one_glyph(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let playing = BridgeCurrentTrackState::Playing;
    let mut window = hovering_row(&app, playing, Asked::default()).await;
    window.activate_accessibility();
    app.cx.run_until_parked();

    move_pointer(&app, &mut window, true);
    assert_eq!(glyphs(&mut window), [("Button".into(), "Pause".into())]);
    move_pointer(&app, &mut window, false);
    assert_eq!(glyphs(&mut window), [("Image".into(), "Now playing".into())]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn play_resumes_the_paused_row(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let asked = Asked::default();
    let mut window = hovering_row(&app, BridgeCurrentTrackState::Paused, asked.clone()).await;
    move_pointer(&app, &mut window, true);

    counter.take();
    window.click("track-play");
    app.cx.run_until_parked();
    WorkBudget::discrete("Press a row's Play").check(&counter.take()).unwrap();
    assert_eq!(asked.take(), ["resume"]);
    close(window);
    app.finish();
}

/// A window of the current track's row, which the pointer hovers.
async fn hovering_row(
    app: &FakeApp,
    current: BridgeCurrentTrackState,
    asked: Asked,
) -> HarnessWindow {
    let current = track("Low Tide Hours", "4", Some(current));
    stage(app, move |window: &mut Window, cx: &mut App| {
        let hover = window.use_keyed_state("hover", cx, |_, _| false);
        let row = album_row("row", &current, *hover.read(cx), &asked, window, cx);
        div()
            .id("hovered-row")
            .debug_selector(|| "hovered-row".into())
            .w(px(840.))
            .on_hover(move |over, _, cx| {
                hover.update(cx, |hover, cx| {
                    *hover = *over;
                    cx.notify();
                });
            })
            .child(row)
            .into_any_element()
    })
    .await
}

fn row_bounds(window: &mut HarnessWindow) -> Bounds<Pixels> {
    window.visual.debug_bounds("hovered-row").unwrap()
}

/// Moves the pointer onto the row, or off it below.
fn move_pointer(app: &FakeApp, window: &mut HarnessWindow, over: bool) {
    let row = row_bounds(window);
    let to = if over { row.center() } else { point(px(5.), row.bottom() + px(100.)) };
    window.visual.simulate_mouse_move(to, None, Modifiers::none());
    app.cx.run_until_parked();
}

/// The role and name of each glyph a screen reader reads.
fn glyphs(window: &mut HarnessWindow) -> Vec<(Value, Value)> {
    read_in_order(window)
        .into_iter()
        .filter(|node| node["role"] == "Button" || node["role"] == "Image")
        .map(|node| (node["role"].clone(), node["label"].clone()))
        .collect()
}
