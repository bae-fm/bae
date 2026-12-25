//! Which side rows, columns and sideways scrolls start at in each language.

use bae_gpui_app_host::layer_window::LayerWindow;
use bae_gpui_bae_kit::strings::{LocalePreferences, Strings};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{
    div, point, px, Bounds, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Pixels, Render, ScrollDelta, ScrollEvent, StatefulInteractiveElement, Styled, TestAppContext,
    Window,
};

/// The views that the tests draw.
#[derive(Clone, Copy)]
enum Shape {
    Row,
    Column,
    WideTable,
}

struct Fixture {
    shape: Shape,
    strings: Entity<Strings>,
}

fn marked(name: &'static str, width: f32) -> gpui::Div {
    div().debug_selector(move || name.into()).w(px(width)).h(px(10.)).flex_none()
}

impl Render for Fixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let shape = match self.shape {
            Shape::Row => marked("box", 300.)
                .flex()
                .child(marked("first", 40.))
                .child(marked("second", 60.))
                .into_any_element(),
            Shape::Column => marked("box", 300.)
                .flex()
                .flex_col()
                .items_start()
                .child(marked("first", 40.))
                .into_any_element(),
            Shape::WideTable => div()
                .id("table")
                .debug_selector(|| "box".into())
                .w(px(200.))
                .overflow_x_scroll()
                .child(
                    div()
                        .flex()
                        .w_full()
                        .min_w(px(450.))
                        .child(marked("first", 150.))
                        .child(marked("second", 150.))
                        .child(marked("third", 150.)),
                )
                .into_any_element(),
        };
        ViewWorkCounter::root(div().child(shape), cx)
    }
}

async fn open(language: &'static str, shape: Shape) -> LayerWindow<Fixture> {
    LayerWindow::open(language, move |parts, _, _| Fixture { shape, strings: parts.strings }).await
}

fn bounds(window: &mut LayerWindow<Fixture>, name: &'static str) -> Bounds<Pixels> {
    let bounds = window.component.input.visual.debug_bounds(name);
    bounds.unwrap_or_else(|| panic!("the window draws no {name}"))
}

async fn row_starts_at_the_right(language: &'static str) {
    let mut window = open(language, Shape::Row).await;
    let [row, first, second] = ["box", "first", "second"].map(|name| bounds(&mut window, name));
    assert!(first.left() >= second.right(), "{first:?} {second:?}");
    assert_eq!(first.right(), row.right());
    window.close();
}

#[gpui::test]
async fn a_row_starts_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    row_starts_at_the_right("he").await;
}

#[gpui::test]
async fn a_row_starts_at_the_right_in_arabic(_cx: &mut TestAppContext) {
    row_starts_at_the_right("ar").await;
}

#[gpui::test]
async fn a_row_starts_at_the_left_in_english(_cx: &mut TestAppContext) {
    let mut window = open("en-US", Shape::Row).await;
    let [row, first, second] = ["box", "first", "second"].map(|name| bounds(&mut window, name));
    assert!(first.right() <= second.left(), "{first:?} {second:?}");
    assert_eq!(first.left(), row.left());
    window.close();
}

#[gpui::test]
async fn a_columns_narrow_part_stands_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut window = open("he", Shape::Column).await;
    let [column, part] = ["box", "first"].map(|name| bounds(&mut window, name));
    assert_eq!(part.right(), column.right());
    window.close();
}

#[gpui::test]
async fn a_wide_table_shows_its_right_end_first_in_hebrew(_cx: &mut TestAppContext) {
    let mut window = open("he", Shape::WideTable).await;
    let [table, first, last] = ["box", "first", "third"].map(|name| bounds(&mut window, name));
    assert_eq!(first.right(), table.right());
    assert!(last.right() <= table.left(), "{last:?} {table:?}");

    let mut scroll = |name: &'static str, x: f32, y: f32| {
        window.input(name, 2, "GPUI draws the scroll and the pointer's new place", |input| {
            input.visual.simulate_event(ScrollEvent {
                position: table.center(),
                delta: ScrollDelta::Pixels(point(px(x), px(y))),
                ..Default::default()
            });
        });
        bounds(&mut window, "third")
    };
    // A sideways scroll to the right brings the last column into view.
    assert_eq!(scroll("Scroll the table sideways", 1_000., 0.).left(), table.left());
    // A wheel turned up goes back to the first column.
    assert_eq!(scroll("Turn the wheel over the table", 0., 1_000.), last);
    window.close();
}

#[gpui::test]
async fn an_open_window_mirrors_when_the_translation_changes(_cx: &mut TestAppContext) {
    let mut window = open("en-US", Shape::Row).await;
    let english = bounds(&mut window, "first");
    assert!(english.right() <= bounds(&mut window, "second").left());

    let view = window.view.clone();
    let hebrew = LocalePreferences { languages: vec!["he".into()], ..Default::default() };
    window.component.app.cx.update(|cx| {
        let strings = view.read(cx).strings.clone();
        strings.update(cx, |strings, cx| strings.refresh(hebrew.resolve(), cx));
    });
    window.component.app.settle().expect("the window settles");

    let [row, first, second] = ["box", "first", "second"].map(|name| bounds(&mut window, name));
    assert!(first.left() >= second.right(), "{first:?} {second:?}");
    assert_eq!(first.right(), row.right());
    window.close();
}
