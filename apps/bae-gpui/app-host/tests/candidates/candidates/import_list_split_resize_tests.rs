//! The import list beside its pane: the person resizes the window and drags the divider.

use bae_gpui_app_host::layer_window::LayerWindow;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_import_window::ImportListSplit;
use bae_gpui_work_budgets::{import_split_drag, import_split_resize};
use gpui::{
    div, point, px, size, AppContext, Context, Entity, InteractiveElement, IntoElement, Modifiers,
    MouseButton, ParentElement, Pixels, Render, Styled, TestAppContext, Window,
};

const PANE_FLOOR: f32 = 489.;

struct ListSide;

impl Render for ListSide {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().size_full().debug_selector(|| "list-side".into())
    }
}

struct PaneSide;

impl Render for PaneSide {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().size_full().debug_selector(|| "pane-side".into())
    }
}

/// The window around the split, which counts its draws.
struct Around(Entity<ImportListSplit>);

impl Render for Around {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.0.clone()), cx)
    }
}

async fn split() -> LayerWindow<Around> {
    let mut split = LayerWindow::open("en-US", |parts, _, cx| {
        let (list, pane) = (cx.new(|_| ListSide), cx.new(|_| PaneSide));
        Around(cx.new(|cx| {
            ImportListSplit::new(
                list.into(),
                pane.into(),
                px(PANE_FLOOR),
                parts.theme,
                parts.strings,
                cx,
            )
        }))
    })
    .await;
    split.component.input.resize(size(px(1200.), px(700.)));
    split.component.app.settle().unwrap();
    split
}

fn widths(split: &mut LayerWindow<Around>) -> (Pixels, Pixels) {
    let visual = &mut split.component.input.visual;
    let list = visual.debug_bounds("list-side").expect("the list is drawn");
    let pane = visual.debug_bounds("pane-side").expect("the pane is drawn");
    (list.size.width, pane.size.width)
}

/// How often each side rendered since the count was last taken.
fn renders(split: &mut LayerWindow<Around>) -> (usize, usize) {
    let work = split.component.app.take_work();
    let of = |side: &str| {
        let views = work.values().flat_map(|window| &window.renders);
        let named = views.filter(|(name, _)| name.ends_with(side));
        named.flat_map(|(_, instances)| instances.values()).sum()
    };
    (of("ListSide"), of("PaneSide"))
}

#[gpui::test]
async fn resize_asks_for_nothing(_cx: &mut TestAppContext) {
    let mut split = split().await;
    assert_eq!(widths(&mut split), (px(420.), px(1200. - 420. - 1.)));
    renders(&mut split);

    for step in 1..=30 {
        let width = 1200. - 10. * step as f32;
        split.component.counted(import_split_resize(), |window| {
            window.resize(size(px(width), px(700.)));
        });
        // The list gives way only once the pane is at its least width.
        let list = (width - 1. - PANE_FLOOR).min(420.);
        assert_eq!(widths(&mut split), (px(list), px(width - list - 1.)));
    }

    let (list, _) = renders(&mut split);
    assert_eq!(widths(&mut split), (px(410.), px(PANE_FLOOR)));
    // The list renders for the steps that change its width alone.
    assert!(list <= 2, "the list rendered {list} times");
    split.close();
}

#[gpui::test]
async fn drag_asks_for_nothing(_cx: &mut TestAppContext) {
    let mut split = split().await;
    assert_eq!(widths(&mut split).0, px(420.));
    let calls = split.component.app.host.line.calls().len();
    let press = point(px(420.), px(100.));
    // The pointer's first move past GPUI's threshold starts the drag.
    split.component.input("take the divider", |window| {
        window.visual.simulate_mouse_down(press, MouseButton::Left, Modifiers::none());
        let at = point(px(423.), px(100.));
        window.visual.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
    });

    for (to, width) in [(435., 435.), (900., 460.), (0., 410.)] {
        split.component.counted(import_split_drag(), |window| {
            let at = point(px(to), px(100.));
            window.visual.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        });
        assert_eq!(widths(&mut split), (px(width), px(1200. - width - 1.)));
    }

    split.component.input("let the divider go", |window| {
        let at = point(px(0.), px(100.));
        window.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    });
    assert_eq!(split.component.app.host.line.calls().len(), calls);
    split.close();
}
