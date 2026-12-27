use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::{theme::ThemeOpacity, BridgeCatalog, BridgeReleaseRecord};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiRow, RowPress, RowPressKind};
use bae_gpui_components::GpuiRecordLinks;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, Background, InteractiveElement, IntoElement, ParentElement, Styled, TestAppContext,
};

use super::{close, english, focus, stage, theme, Asked};
use crate::FakeApp;

#[gpui::test]
async fn disabled_pressed_row_dims_once(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let strings = english();
    let asked = Asked::default();
    let drawn = asked.clone();
    let mut window = stage(&app, move |window, cx| {
        let mut rows = div().w(px(300.));
        for (id, enabled) in [("shown-row", true), ("off-row", false)] {
            let mut row = GpuiRow::new("Storage");
            row.value = Some("Cloud".into());
            row.selected = true;
            row.enabled = enabled;
            row.press = Some(RowPress {
                kind: RowPressKind::OpensPage,
                id: id.into(),
                focus: focus::kept_focus(id, window, cx),
                perform: Rc::new(drawn.press(id)),
            });
            rows = rows.child(row.element(theme(), &strings, cx));
        }
        rows.into_any_element()
    })
    .await;

    let fill = theme().accent_colors().selection;
    for (id, opacity) in [("shown-row", 1.), ("off-row", ThemeOpacity::OFF)] {
        let row = window.visual.debug_bounds(id).unwrap();
        let wanted: Background = fill.opacity(opacity).into();
        window.visual.update(|window, _| {
            let painted = window.painted_quads().into_iter().any(|quad| {
                quad.background == wanted && quad.bounds.origin.y.as_f32() == row.origin.y.as_f32()
            });
            assert!(painted, "{id} paints its fill at {opacity}");
        });
    }
    for (id, what) in [("off-row", "Press a disabled row"), ("shown-row", "Press a row")] {
        counter.take();
        window.click(id);
        app.cx.run_until_parked();
        WorkBudget::discrete(what).check(&counter.take()).unwrap();
    }
    assert_eq!(asked.take(), ["shown-row"]);
    close(window);
    app.finish();
}

#[gpui::test]
async fn record_links_wrap_onto_a_second_line(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    for (width, wraps) in [(112., true), (400., false)] {
        let opened = Rc::new(RefCell::new(Vec::new()));
        let seen = opened.clone();
        let mut window = stage(&app, move |_, _| {
            let records = [
                (BridgeCatalog::MusicBrainz, "https://example.com/musicbrainz"),
                (BridgeCatalog::Discogs, "https://example.com/discogs"),
            ]
            .map(|(catalog, url)| BridgeReleaseRecord {
                catalog,
                url: url.parse().expect("a valid address"),
            })
            .into();
            let seen = seen.clone();
            div()
                .debug_selector(|| "frame".into())
                .w(px(width))
                .child(GpuiRecordLinks {
                    records,
                    theme: theme(),
                    open: Rc::new(move |url, _, _| seen.borrow_mut().push(url.to_string())),
                })
                .into_any_element()
        })
        .await;

        let frame = window.visual.debug_bounds("frame").unwrap();
        let first = window.visual.debug_bounds("release-record-MusicBrainz").unwrap();
        let second = window.visual.debug_bounds("release-record-Discogs").unwrap();
        assert!(first.right() <= frame.right() && second.right() <= frame.right());
        if wraps {
            assert_eq!(second.top() - first.bottom(), px(4.));
            assert_eq!(second.left(), first.left());
        } else {
            assert_eq!(second.left() - first.right(), px(12.));
            assert_eq!(second.top(), first.top());
        }
        counter.take();
        window.click("release-record-Discogs");
        app.cx.run_until_parked();
        WorkBudget::discrete("Open a catalog link").check(&counter.take()).unwrap();
        assert_eq!(*opened.borrow(), ["https://example.com/discogs"]);
        window.activate_accessibility();
        app.cx.run_until_parked();
        let tree = window.tree();
        let links = tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .filter(|node| node["aria"]["role"] == "Link")
            .count();
        assert_eq!(links, 2);
        close(window);
    }
    app.finish();
}
