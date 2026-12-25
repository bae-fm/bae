//! The import list beside its pane: the person resizes the window and drags the divider.

use bae_gpui_app_host::layer_window::LayerWindow;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_import_window::ImportListSplit;
use bae_gpui_work_budgets::{import_split_drag, import_split_resize};
use gpui::{
    div, point, px, size, AppContext, Bounds, Context, Entity, InteractiveElement, IntoElement,
    Modifiers, MouseButton, ParentElement, Pixels, Render, Styled, TestAppContext, Window,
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

async fn split(language: &'static str) -> LayerWindow<Around> {
    let mut split = LayerWindow::open(language, |parts, _, cx| {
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

/// Where the window draws the list and the pane.
fn sides(split: &mut LayerWindow<Around>) -> (Bounds<Pixels>, Bounds<Pixels>) {
    let visual = &mut split.component.input.visual;
    let list = visual.debug_bounds("list-side").expect("the list is drawn");
    let pane = visual.debug_bounds("pane-side").expect("the pane is drawn");
    (list, pane)
}

fn widths(split: &mut LayerWindow<Around>) -> (Pixels, Pixels) {
    let (list, pane) = sides(split);
    (list.size.width, pane.size.width)
}

/// Press the divider at `press`, move the pointer to `first_move`, which starts the drag, and
/// then to each of `stops`: where the pointer goes and how wide the list is there, which `check`
/// reads. Let the divider go, and expect that the whole drag asked core for nothing.
fn drag_divider(
    split: &mut LayerWindow<Around>,
    press: f32,
    first_move: f32,
    stops: [(f32, f32); 3],
    check: impl Fn(&mut LayerWindow<Around>, Pixels),
) {
    let calls = split.component.app.host.line.calls().len();
    // The pointer's first move past GPUI's threshold starts the drag.
    split.component.input("take the divider", |window| {
        let at = point(px(press), px(100.));
        window.visual.simulate_mouse_down(at, MouseButton::Left, Modifiers::none());
        let at = point(px(first_move), px(100.));
        window.visual.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
    });

    for (to, width) in stops {
        split.component.counted(import_split_drag(), |window| {
            let at = point(px(to), px(100.));
            window.visual.simulate_mouse_move(at, Some(MouseButton::Left), Modifiers::none());
        });
        check(split, px(width));
    }

    split.component.input("let the divider go", |window| {
        let at = point(px(stops[2].0), px(100.));
        window.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    });
    assert_eq!(split.component.app.host.line.calls().len(), calls);
}

#[gpui::test]
async fn resize_asks_for_nothing(_cx: &mut TestAppContext) {
    let mut split = split("en-US").await;
    assert_eq!(widths(&mut split), (px(420.), px(1200. - 420. - 1.)));

    for step in 1..=30 {
        let width = 1200. - 10. * step as f32;
        split.component.counted(import_split_resize(), |window| {
            window.resize(size(px(width), px(700.)));
        });
        // The list gives way only once the pane is at its least width.
        let list = (width - 1. - PANE_FLOOR).min(420.);
        assert_eq!(widths(&mut split), (px(list), px(width - list - 1.)));
    }

    assert_eq!(widths(&mut split), (px(410.), px(PANE_FLOOR)));
    split.close();
}

#[gpui::test]
async fn drag_asks_for_nothing(_cx: &mut TestAppContext) {
    let mut split = split("en-US").await;
    assert_eq!(widths(&mut split).0, px(420.));

    let stops = [(435., 435.), (900., 460.), (0., 410.)];
    drag_divider(&mut split, 420., 423., stops, |split, width| {
        assert_eq!(widths(split), (width, px(1200.) - width - px(1.)));
    });
    split.close();
}

#[gpui::test]
async fn the_list_is_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut split = split("he").await;

    let (list, pane) = sides(&mut split);

    assert_eq!((list.size.width, list.right()), (px(420.), px(1200.)));
    assert_eq!((pane.left(), pane.right()), (px(0.), list.left() - px(1.)));
    split.close();
}

#[gpui::test]
async fn dragging_the_divider_left_widens_the_list_in_hebrew(_cx: &mut TestAppContext) {
    let mut split = split("he").await;

    let stops = [(765., 435.), (0., 460.), (1200., 410.)];
    drag_divider(&mut split, 780., 777., stops, |split, width| {
        let (list, _) = sides(split);
        assert_eq!((list.size.width, list.right()), (width, px(1200.)));
    });
    split.close();
}
