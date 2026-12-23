use bae_gpui_bae_kit::{
    bridge_words::DisplayName, BridgeArtistSortField, BridgeComposerSortField, BridgeSortField,
};
use bae_gpui_services::sort_criterion_representable::SortCriterionField;
use gpui::TestAppContext;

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

#[gpui::test]
fn every_sort_field_name_is_translated(_cx: &mut TestAppContext) {
    let (english, japanese) = (strings_in("en-US"), strings_in("ja"));
    fn names<F: SortCriterionField + DisplayName + 'static>() -> Vec<Box<dyn DisplayName>> {
        F::FIELDS.iter().map(|&(field, _)| Box::new(field) as Box<dyn DisplayName>).collect()
    }
    let fields = names::<BridgeSortField>()
        .into_iter()
        .chain(names::<BridgeComposerSortField>())
        .chain(names::<BridgeArtistSortField>());
    for field in fields {
        let name = field.display_name(&english);
        assert_ne!(field.display_name(&japanese), name, "{name} reads the same in Japanese");
    }
}

#[gpui::test]
async fn the_pill_names_its_field_and_descending_direction(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    let buttons = names(&mut window, "Button");
    assert!(buttons.iter().any(|name| name == "Descending"), "{buttons:?}");
    press(&mut window, "sort-field-dateAdded");
    let listed = names(&mut window, "MenuItemRadio");
    assert_eq!(listed, ["Title", "Artist", "Year", "Date added"]);
    window.close();
}

#[gpui::test]
async fn the_pill_names_its_ascending_direction_once_pressed(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    press(&mut window, "sort-direction-dateAdded");
    assert_eq!(terms(&window), [("dateAdded", true)]);
    let buttons = names(&mut window, "Button");
    assert!(buttons.iter().any(|name| name == "Ascending"), "{buttons:?}");
    window.close();
}

#[gpui::test]
async fn the_row_adds_points_again_and_removes_fields(_cx: &mut TestAppContext) {
    let mut window = sort_row("en-US").await;
    assert!(!names(&mut window, "Button").iter().any(|name| name == "Remove sort criterion"));
    // The first unused field is the title.
    choose(&mut window, "sort-add", 1);
    assert_eq!(terms(&window), [("dateAdded", false), ("title", true)]);
    // The title's menu lists every field, and the second is the artist.
    choose(&mut window, "sort-field-title", 2);
    assert_eq!(terms(&window), [("dateAdded", false), ("artist", true)]);
    press(&mut window, "sort-remove-dateAdded");
    assert_eq!(terms(&window), [("artist", true)]);
    assert!(!names(&mut window, "Button").iter().any(|name| name == "Remove sort criterion"));
    window.close();
}
