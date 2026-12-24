use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, Modifiers, MouseButton, Pixels, Point, TestAppContext};

use super::window_stage::WindowStage;

/// Where the heading `title` starts.
fn left(stage: &mut WindowStage, title: &str) -> Pixels {
    stage.bounds_of(title).left()
}

/// The middle of the strip that resizes the column before the one headed `next`.
fn edge_before(stage: &mut WindowStage, next: &str) -> Point<Pixels> {
    let heading = stage.bounds_of(next);
    // The heading's words start a compact space past its column's leading edge.
    point(heading.left() - px(11.), heading.center().y)
}

/// How wide the column headed `title`, which `next` follows, shows.
fn width(stage: &mut WindowStage, title: &str, next: &str) -> Pixels {
    left(stage, next) - left(stage, title)
}

/// Drag from `from` to `to` with the left button.
fn drag(stage: &mut WindowStage, label: &'static str, from: Point<Pixels>, to: Point<Pixels>) {
    let budget = WorkBudget::discrete(label)
        .allow_draws(6, "GPUI draws the press, each move and the release");
    stage.window.counted(budget, |input| {
        input.visual.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        input.visual.simulate_mouse_move(
            from + point(px(8.), px(0.)),
            MouseButton::Left,
            Modifiers::none(),
        );
        input.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        input.visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    });
}

#[gpui::test]
async fn dragging_a_heading_moves_its_column(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let (from, to) = (stage.point_of("Size"), stage.point_of("Artist"));

    drag(&mut stage, "Drag a heading", from, to);

    assert!(left(&mut stage, "Size") < left(&mut stage, "Artist"));
    stage.finish();
}

#[gpui::test]
async fn dragging_an_edge_resizes_its_column(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let before = width(&mut stage, "Artist", "Media");
    let edge = edge_before(&mut stage, "Media");
    let to = edge + point(px(40.), px(0.));
    let media = left(&mut stage, "Media");

    let budget = WorkBudget::discrete("Drag a column's edge")
        .allow_draws(4, "GPUI draws the press and each move");
    stage.window.counted(budget, |input| {
        input.visual.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
        for by in [8., 40.] {
            let at = edge + point(px(by), px(0.));
            input.visual.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
        }
    });
    assert_eq!(left(&mut stage, "Media"), media + px(40.), "the edge follows the pointer");
    stage.window.counted(WorkBudget::discrete("Let go of a column's edge"), |input| {
        input.visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    });

    assert_eq!(width(&mut stage, "Artist", "Media"), before + px(40.));
    stage.finish();
}

#[gpui::test]
async fn double_clicking_an_edge_fits_its_column(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let before = width(&mut stage, "Artist", "Media");
    let edge = edge_before(&mut stage, "Media");

    stage.window.counted(WorkBudget::discrete("Double-click a column's edge"), |input| {
        WindowStage::press(input, edge, Modifiers::none(), 2);
    });

    let fitted = width(&mut stage, "Artist", "Media");
    assert!(fitted < before, "the artists are narrower than their column");
    stage.finish();
}

#[gpui::test]
async fn the_headings_menu_hides_a_column(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let at = stage.point_of("Artist");
    stage.window.counted(WorkBudget::discrete("Open the columns' menu"), |input| {
        input.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        input.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    });
    let words = stage.window.input.painted_words();
    assert_eq!(words.iter().filter(|words| *words == "Media").count(), 2, "{words:?}");
    let line = stage.window.input.painted_texts();
    let item = line.iter().rev().find(|(text, _)| text == "Media").expect("the menu lists it");

    let item = item.1.center();
    stage.window.counted(WorkBudget::discrete("Hide a column"), |input| {
        input.visual.simulate_click(item, Modifiers::none());
    });

    let words = stage.window.input.painted_words();
    assert!(!words.iter().any(|words| words == "Media"), "{words:?}");
    stage.finish();
}

#[gpui::test]
async fn the_table_names_its_headings_and_selected_row(_cx: &mut TestAppContext) {
    let mut stage = WindowStage::open().await;
    let at = stage.point_of("Album 02");
    WindowStage::press(&mut stage.window.input, at, Modifiers::none(), 1);
    stage.window.input.visual.run_until_parked();

    stage.window.input.activate_accessibility();
    let tree = stage.window.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let named = |role: &str| {
        let mut names: Vec<_> = nodes
            .values()
            .filter(|node| node["aria"]["role"] == role)
            .filter_map(|node| node["aria"]["label"].as_str())
            .collect();
        names.sort_unstable();
        names
    };
    assert_eq!(
        named("ColumnHeader"),
        ["Artist", "Date added", "Files", "Media", "Release", "Size", "Storage"],
        "{tree}"
    );
    let selected = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Row" && node["aria"]["selected"] == true)
        .count();
    assert_eq!(selected, 1, "{tree}");
    stage.finish();
}
