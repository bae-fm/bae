//! What a screen reader reads of a person's editor and its Link sheet.

use bae_gpui_app_host::screen_reader::OPENS_AND_CLOSES;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{ElementId, TestAppContext};
use serde_json::Value;

use super::{
    person_edit_stage::{editor_fixtures, open_editor, open_link},
    person_stage::PersonStage,
};

/// The role and name of each heading, picture and control a screen reader reads in the dialog
/// named `dialog`, in order.
fn controls(stage: &mut PersonStage, dialog: &str) -> Vec<(String, String)> {
    let tree = stage.window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let (dialog, _) = nodes
        .iter()
        .find(|(_, node)| node["aria"]["role"] == "Dialog" && node["aria"]["label"] == dialog)
        .unwrap_or_else(|| panic!("no dialog named {dialog}: {tree}"));
    let mut read = Vec::new();
    walk(&tree, &tree["nodes"][dialog], &mut read);
    read
}

fn walk(tree: &Value, node: &Value, read: &mut Vec<(String, String)>) {
    for child in node["children"].as_array().into_iter().flatten() {
        let child = &tree["nodes"][child.as_str().expect("a child has an id")];
        let aria = &child["aria"];
        let role = aria["role"].as_str().unwrap_or_default();
        let spoken = [
            "Heading",
            "Image",
            "Button",
            "DefaultButton",
            "ComboBox",
            "Link",
            "RadioButton",
            "TextInput",
        ];
        if spoken.contains(&role) {
            let name = aria["label"].as_str().unwrap_or_default();
            read.push((role.to_owned(), name.to_owned()));
        }
        walk(tree, child, read);
    }
}

fn named(controls: &[(&str, &str)]) -> Vec<(String, String)> {
    controls.iter().map(|&(role, name)| (role.to_owned(), name.to_owned())).collect()
}

#[gpui::test]
fn a_screen_reader_reads_the_persons_editor_in_order(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);

    stage.window.activate_accessibility();
    stage.settle(cx);

    let read = controls(&mut stage, "Edit");
    let editor = [
        ("Heading", "Pictures"),
        ("Image", "Kept in your library"),
        ("Button", "Browse sources…"),
        ("Button", "Add picture"),
        ("ComboBox", "Source"),
        ("RadioButton", "English"),
        ("RadioButton", "Svenska"),
        ("ComboBox", "Source"),
        ("ComboBox", "Source"),
        ("Heading", "Other names"),
        ("TextInput", "Other name"),
        ("Button", "Remove"),
        ("TextInput", "Another name"),
        ("Button", "+ Add"),
        ("Heading", "Linked to"),
        ("Link", "Discogs 284731"),
        ("Button", "Link MusicBrainz…"),
        ("Button", "Cancel"),
        ("DefaultButton", "Save"),
    ];
    assert_eq!(read, named(&editor), "{read:?}");
    stage.close();
}

#[gpui::test]
fn a_screen_reader_reads_the_link_sheet_from_its_name_field(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);
    open_link(&mut stage, cx);

    stage.window.activate_accessibility();
    stage.settle(cx);

    assert_eq!(stage.window.focused_aria()["label"], "Name");
    let read = controls(&mut stage, "Link MusicBrainz");
    let sheet = [
        ("TextInput", "Name"),
        ("Button", "Person Name, the test group, mb-1"),
        ("Button", "Person Name, the other one, mb-2"),
        ("Button", "Cancel"),
        ("DefaultButton", "Link"),
    ];
    assert_eq!(read, named(&sheet), "{read:?}");
    stage.close();
}

#[gpui::test]
fn a_screen_reader_opens_and_closes_a_source_menu(cx: &mut TestAppContext) {
    let mut stage = PersonStage::open(editor_fixtures(), cx);
    open_editor(&mut stage, cx);
    stage.window.activate_accessibility();
    stage.settle(cx);

    let id = ElementId::from("person-name-source");
    for (request, action, open) in OPENS_AND_CLOSES {
        stage.work.take();
        let node = stage.window.node_of_element(&id);
        stage.window.screen_reader_asks(action, &node);
        stage.settle(cx);
        WorkBudget::discrete(request).check(&stage.work.take()).unwrap();
        assert_eq!(stage.window.node_of_element(&id)["aria"]["expanded"], open, "{request}");
    }
    stage.close();
}
