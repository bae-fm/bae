use std::{cell::RefCell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::BridgeCurrentTrackState;
use bae_gpui_bae_kit_views::{
    shot_elements::{Paint, ShotPaint},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, App, Bounds, InteractiveElement, IntoElement, Modifiers, ParentElement, Pixels,
    StatefulInteractiveElement, Styled, TestAppContext, Window,
};

use super::{album_row, read_in_order, track, Asked};
use crate::{
    notices_rows_steps::{close, stage},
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
    let read = read_in_order(&window.tree());
    let boxes = painted_boxes(&mut window);
    let glyphs =
        [("Play", "Button"), ("Now playing", "Image"), ("Pause", "Button")].map(|(name, role)| {
            assert!(
                read.iter().any(|node| node["role"] == role && node["label"] == name),
                "a screen reader finds the {role} {name}: {read:?}"
            );
            let (_, bounds) = boxes
                .iter()
                .find(|(label, _)| label == name)
                .unwrap_or_else(|| panic!("{name} has no box: {boxes:?}"));
            bounds.size
        });
    // A box all three share is the lead's, not a glyph's.
    assert!(glyphs.iter().any(|size| *size != glyphs[0]), "{glyphs:?}");
    close(window);
    app.finish();
}

#[gpui::test]
async fn pointer_swaps_the_current_rows_glyph(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let asked = Asked::default();
    for reads in [false, true] {
        let mut window = hovering_row(&app, asked.clone()).await;
        if reads {
            window.activate_accessibility();
            app.cx.run_until_parked();
        }
        let size = window.visual.debug_bounds("hovered-row").unwrap().size;
        for (over, glyph, role) in [(true, "Pause", "Button"), (false, "Now playing", "Image")] {
            counter.take();
            let row = window.visual.debug_bounds("hovered-row").unwrap();
            let to = if over { row.center() } else { point(px(5.), row.bottom() + px(100.)) };
            window.visual.simulate_mouse_move(to, None, Modifiers::none());
            app.cx.run_until_parked();
            let work = counter.take();
            if reads {
                let read = read_in_order(&window.tree());
                let glyphs = read
                    .iter()
                    .filter(|node| node["role"] == "Button" || node["role"] == "Image")
                    .collect::<Vec<_>>();
                assert_eq!(glyphs.len(), 1, "{glyphs:?}");
                assert_eq!(
                    (&glyphs[0]["role"], &glyphs[0]["label"]),
                    (&role.into(), &glyph.into())
                );
            } else {
                WorkBudget::discrete("Move the pointer over or off a row").check(&work).unwrap();
            }
            assert_eq!(window.visual.debug_bounds("hovered-row").unwrap().size, size);
            if over {
                counter.take();
                window.click("track-play");
                app.cx.run_until_parked();
                if !reads {
                    WorkBudget::discrete("Press a row's Pause").check(&counter.take()).unwrap();
                }
                assert_eq!(asked.take(), ["play or pause"]);
            }
        }
        close(window);
    }
    app.finish();
}

/// A window of the current track's row, which the pointer hovers.
async fn hovering_row(app: &FakeApp, asked: Asked) -> HarnessWindow {
    let playing = track("Low Tide Hours", "4", Some(BridgeCurrentTrackState::Playing));
    stage(app, move |window: &mut Window, cx: &mut App| {
        let hover = window.use_keyed_state("hover", cx, |_, _| false);
        let row = album_row("row", &playing, *hover.read(cx), &asked, window, cx);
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

/// Each named element the window paints and its box, as a shot records them.
fn painted_boxes(window: &mut HarnessWindow) -> Vec<(String, Bounds<Pixels>)> {
    let painted = Rc::new(RefCell::new(Vec::new()));
    let found = painted.clone();
    window.visual.update(|window, cx| {
        cx.set_global(ShotPaint::new(move |paint| {
            if let Paint::Element(element) = paint {
                let bounds = element.bounds;
                found.borrow_mut().extend(element.semantics.label.map(|label| (label, bounds)));
            }
            None
        }));
        window.refresh();
        window.draw(cx).clear(cx);
        cx.remove_global::<ShotPaint>();
    });
    painted.take()
}
