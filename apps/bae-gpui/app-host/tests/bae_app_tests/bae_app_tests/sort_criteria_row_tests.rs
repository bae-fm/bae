use bae_gpui_bae_kit::{
    bridge_words::DisplayName, theme::ThemeSpace, BridgeArtistSortField, BridgeComposerSortField,
    BridgeSortField,
};
use gpui::{Bounds, Pixels, TestAppContext};

use super::{sort_row, terms, SortRow};
use crate::{layer_window::LayerWindow, test_strings::strings_in};

/// The names a screen reader hears for the window's nodes of `role`.
fn names(window: &mut LayerWindow<SortRow>, role: &str) -> Vec<String> {
    window.component.input.activate_accessibility();
    let tree = window.component.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    nodes
        .values()
        .filter(|node| node["aria"]["role"] == role)
        .map(|node| node["aria"]["label"].as_str().expect("a control has a name").to_owned())
        .collect()
}

fn press(window: &mut LayerWindow<SortRow>, id: &'static str) {
    window.input(id, 3, "The press, the release and what they change", |input| input.click(id));
}

/// Presses `id` to open its menu, then takes the line `down` presses of the Down key reach.
fn choose(window: &mut LayerWindow<SortRow>, id: &'static str, down: usize) {
    press(window, id);
    for _ in 0..down {
        window.input("Move down the menu", 2, "The press and the release", |input| {
            input.shortcut("down")
        });
    }
    window.input("Choose the menu's line", 3, "The menu closes and the row changes", |input| {
        input.shortcut("enter")
    });
}

/// The name a screen reader and the menus give `field` is in the person's language.
fn assert_translated(field: &dyn DisplayName) {
    let (english, japanese) = (strings_in("en-US"), strings_in("ja"));
    let name = field.display_name(&english);
    assert_ne!(field.display_name(&japanese), name, "{name} reads the same in Japanese");
}

macro_rules! field_name_is_translated {
    ($($test:ident: $field:expr),+ $(,)?) => {$(
        #[gpui::test]
        fn $test(_cx: &mut TestAppContext) {
            assert_translated(&$field);
        }
    )+};
}

field_name_is_translated! {
    the_album_title_field_name_is_translated: BridgeSortField::Title,
    the_album_artist_field_name_is_translated: BridgeSortField::Artist,
    the_year_field_name_is_translated: BridgeSortField::Year,
    the_date_added_field_name_is_translated: BridgeSortField::DateAdded,
    the_composer_name_field_name_is_translated: BridgeComposerSortField::Name,
    the_work_count_field_name_is_translated: BridgeComposerSortField::WorkCount,
    the_linked_release_count_field_name_is_translated: BridgeComposerSortField::LinkedReleaseCount,
    the_artist_name_field_name_is_translated: BridgeArtistSortField::Name,
    the_album_count_field_name_is_translated: BridgeArtistSortField::AlbumCount,
}

#[gpui::test]
async fn the_pill_names_its_field_and_direction_descending(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    let buttons = names(&mut window, "Button");
    assert!(buttons.iter().any(|name| name == "Descending"), "{buttons:?}");
    // Each button's help tag says what a press does, which its name leaves out.
    let field = window.component.input.accessible_node("Button", "Date added");
    assert_eq!(field["aria"]["description"], "Change sort field", "{field}");
    let arrow = window.component.input.accessible_node("Button", "Descending");
    assert_eq!(arrow["aria"]["description"], "Sort ascending", "{arrow}");
    press(&mut window, "sort-field-dateAdded");
    let listed = names(&mut window, "MenuItemRadio");
    assert_eq!(listed, ["Title", "Artist", "Year", "Date added"]);
    window.close();
}

#[gpui::test]
async fn the_pill_names_its_field_and_direction_ascending(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    press(&mut window, "sort-direction-dateAdded");
    assert_eq!(terms(&window), [("dateAdded", true)]);
    let buttons = names(&mut window, "Button");
    assert!(buttons.iter().any(|name| name == "Ascending"), "{buttons:?}");
    window.close();
}

/// The boxes of the date pill's menu button and of the chevron in it.
async fn field_button_and_chevron(language: &'static str) -> [Bounds<Pixels>; 2] {
    let mut window = sort_row(language).await;
    let boxes = ["sort-field-dateAdded", "sort-chevron-dateAdded"]
        .map(|id| window.component.input.visual.debug_bounds(id).expect("the pill draws"));
    window.close();
    boxes
}

#[gpui::test]
async fn the_pills_chevron_is_inset_from_its_left_edge_in_hebrew(_cx: &mut TestAppContext) {
    let [button, chevron] = field_button_and_chevron("he").await;
    assert_eq!(chevron.left() - button.left(), ThemeSpace::LINE, "{button:?} {chevron:?}");
}

#[gpui::test]
async fn the_pills_chevron_is_inset_from_its_right_edge_in_english(_cx: &mut TestAppContext) {
    let [button, chevron] = field_button_and_chevron("en-US").await;
    assert_eq!(button.right() - chevron.right(), ThemeSpace::LINE, "{button:?} {chevron:?}");
}

fn removes_offered(window: &mut LayerWindow<SortRow>) -> bool {
    names(window, "Button").iter().any(|name| name == "Remove sort criterion")
}

/// The fields the row's pills name on their menu buttons, sorted by name.
fn pill_fields(window: &mut LayerWindow<SortRow>) -> Vec<String> {
    let mut fields: Vec<String> = names(window, "Button")
        .into_iter()
        .filter(|name| ["Title", "Artist", "Year", "Date added"].contains(&name.as_str()))
        .collect();
    fields.sort();
    fields
}

#[gpui::test]
async fn adding_a_criterion_sorts_by_the_field_chosen(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    assert!(!removes_offered(&mut window));
    // The first unused field is the title.
    choose(&mut window, "sort-add", 1);
    assert_eq!(terms(&window), [("dateAdded", false), ("title", true)]);
    assert_eq!(pill_fields(&mut window), ["Date added", "Title"]);
    assert!(removes_offered(&mut window));
    window.close();
}

#[gpui::test]
async fn choosing_a_pill_field_points_it_at_that_field(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    // The pill's menu lists every field, and the second is the artist.
    choose(&mut window, "sort-field-dateAdded", 2);
    assert_eq!(terms(&window), [("artist", false)]);
    assert_eq!(pill_fields(&mut window), ["Artist"]);
    window.close();
}

#[gpui::test]
async fn removing_a_criterion_leaves_the_other(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    window.view.update(&mut window.component.app.cx, |row, cx| {
        row.criteria.add(BridgeSortField::Title);
        cx.notify();
    });
    window.component.app.cx.run_until_parked();
    press(&mut window, "sort-remove-dateAdded");
    assert_eq!(terms(&window), [("title", true)]);
    assert_eq!(pill_fields(&mut window), ["Title"]);
    assert!(!removes_offered(&mut window));
    window.close();
}
