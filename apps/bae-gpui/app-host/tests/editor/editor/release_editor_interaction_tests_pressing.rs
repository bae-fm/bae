//! Each thing a person does to a pressing's facts sends one change and shows the form that
//! answers it.

use std::sync::atomic::{AtomicBool, Ordering};

use bae_gpui_bae_kit::{
    BridgeBarcodeRow, BridgeCandidateEditField, BridgeDiscogsDetail, BridgeLabelRow,
    BridgeListPlace, BridgeMediaCount, BridgeMedium, BridgePackaging, BridgePressingFactEdit,
    BridgeRawLabelEdit, BridgeRawPressingEdit, BridgeReleaseArea, BridgeReleaseStatus,
};
use bae_gpui_bae_kit_services::{ReleaseEditForm, ReleaseFormChange};
use bae_gpui_fake_core::{FakeReleaseEditForm, FakeReleaseEditSnapshot};
use bae_gpui_release_editing::{GpuiReleaseFields, ReleaseFieldsSetup};
use bae_gpui_work_budgets::{release_field_change, WorkBudget};
use gpui::{
    point, px, Context, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PlatformInput,
    Render, TestAppContext, Window,
};

use super::host::{answer, hold_answers, opening, EditorHost, PartSetup};
use crate::component_window::ComponentWindow;

type Fields = ComponentWindow<EditorHost<GpuiReleaseFields>>;

fn build(
    setup: PartSetup,
    window: &mut Window,
    cx: &mut Context<GpuiReleaseFields>,
) -> GpuiReleaseFields {
    let PartSetup { values, offers, writer, commands, theme, stack, strings, .. } = setup;
    let setup = ReleaseFieldsSetup { writer, commands, stack, strings, theme };
    GpuiReleaseFields::new(setup, values.pressing, offers, window, cx)
}

/// What a change to the labels or barcodes makes of the form, as core makes its rows.
fn change_rows(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    let place =
        |index, count| BridgeListPlace { labelled: index == 0, adds_row: index + 1 == count };
    match change {
        ReleaseFormChange::Labels(labels) => {
            let rows = labels.iter().enumerate().map(|(index, label)| BridgeLabelRow {
                label: label.clone(),
                place: place(index, labels.len()),
                removal_name: label.name.clone(),
            });
            form.values.pressing.labels = rows.collect();
        }
        ReleaseFormChange::Barcodes(barcodes) => {
            let rows = barcodes.iter().enumerate().map(|(index, barcode)| BridgeBarcodeRow {
                barcode: barcode.clone(),
                place: place(index, barcodes.len()),
            });
            form.values.pressing.barcodes = rows.collect();
        }
        ReleaseFormChange::Field { field: BridgeCandidateEditField::PressingYear, value } => {
            form.values.pressing.year.clone_from(value)
        }
        other => panic!("the test states no answer to {other:?}"),
    }
}

/// Opens the fields on `opening`, over a form that answers a pressing fact with `answer`.
async fn open_on(
    opening: FakeReleaseEditSnapshot,
    answer: Option<BridgeRawPressingEdit>,
) -> Fields {
    let change = move |form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange| match (
        change, &answer,
    ) {
        (ReleaseFormChange::PressingFact(_), Some(pressing)) => {
            form.values.pressing = pressing.clone()
        }
        _ => change_rows(form, change),
    };
    EditorHost::open(opening, change, build, show).await
}

fn show(
    fields: &mut GpuiReleaseFields,
    form: &FakeReleaseEditForm,
    window: &mut Window,
    cx: &mut Context<GpuiReleaseFields>,
) {
    fields.set_values(form.edit().pressing, form.pressing_offers(), window, cx)
}

async fn open() -> Fields {
    open_on(opening(), None).await
}

fn changes(fields: &Fields) -> Vec<String> {
    let calls = fields.app.host.line.calls().into_iter();
    calls.filter(|call| call.name == "release_edit.change").map(|call| call.arguments).collect()
}

pub(super) fn sent_field(field: BridgeCandidateEditField, value: &str) -> String {
    format!("{:?}", ReleaseFormChange::Field { field, value: value.into() })
}

fn sent_fact(fact: BridgePressingFactEdit) -> String {
    format!("{:?}", ReleaseFormChange::PressingFact(fact))
}

/// What the painted controls are called.
fn names(fields: &mut Fields) -> Vec<String> {
    fields.input.painted_elements().into_iter().map(|(_, name, _)| name).collect()
}

fn words(fields: &mut Fields) -> Vec<String> {
    fields.input.painted_words()
}

/// What each field with a value holds, as a screen reader reads them.
pub(super) fn field_values<View: Render>(fields: &mut ComponentWindow<View>) -> Vec<String> {
    fields.input.activate_accessibility();
    fields.app.settle().unwrap();
    let nodes = fields.input.read_in_order();
    nodes.iter().filter_map(|node| node["aria"]["value"].as_str().map(str::to_owned)).collect()
}

/// Presses the control `id`, which sends one change.
fn press(fields: &mut Fields, interaction: &'static str, id: &'static str) {
    fields.counted(release_field_change(interaction), |window| window.click(id));
}

/// Presses the Remove button `id`, which leaves with its entry.
fn press_remove(fields: &mut Fields, interaction: &'static str, id: &'static str) {
    let budget = release_field_change(interaction).allow_draws(
        4,
        "GPUI draws the press, the release, the answer and the focused button's leaving",
    );
    fields.counted(budget, |window| window.click(id));
}

/// Picks the line that says `title` in the open menu.
fn pick(fields: &mut Fields, interaction: &'static str, title: &str) {
    let lines = fields.input.painted_elements().into_iter();
    let line = lines.filter(|(_, name, _)| name == title).map(|(.., bounds)| bounds).next_back();
    let center = line.unwrap_or_else(|| panic!("the menu has no line {title}")).center();
    let budget = release_field_change(interaction)
        .allow_draws(4, "GPUI draws the press, the release, the closed menu and the form's answer");
    fields.counted(budget, |window| window.visual.simulate_click(center, Modifiers::none()));
}

fn open_menu(fields: &mut Fields, id: &'static str) {
    let budget = WorkBudget::discrete("Open the menu")
        .allow_draws(3, "GPUI draws the press, the release and the menu");
    fields.counted(budget, |window| window.click(id));
}

/// Types `value` over what the field `id` shows and presses Return, which sends `expected`.
pub(super) async fn commits_text(id: &'static str, value: &str, expected: String) {
    let mut fields = open().await;
    types_and_commits(&mut fields, id, value, expected);
    fields.finish();
}

/// Types `value` over what the field `id` of an open window shows and presses Return, which sends
/// `expected`.
pub(super) fn types_and_commits<View: Render>(
    window: &mut ComponentWindow<View>,
    id: &'static str,
    value: &str,
    expected: String,
) {
    window.input("Focus the field", |window| window.click(id));
    window.input("Select the field's text", |window| window.shortcut("ctrl-a"));
    for character in value.chars() {
        window.input("Type a character", |window| window.type_text(&character.to_string()));
    }
    assert_eq!(window.calls("release_edit.change"), Vec::<String>::new());
    window.counted(release_field_change("Commit the field"), |window| window.shortcut("enter"));
    assert_eq!(window.calls("release_edit.change"), [expected]);
    assert!(field_values(window).iter().any(|shown| shown == value));
}

fn medium(count: u32) -> BridgePressingFactEdit {
    let media_count = BridgeMediaCount { medium: BridgeMedium::Cd, count };
    BridgePressingFactEdit::MediumCount { media_count }
}

#[gpui::test]
async fn increases_medium_count(_cx: &mut TestAppContext) {
    let mut pressing = opening().values.pressing;
    pressing.facts.media[0].count = 2;
    let mut fields = open_on(opening(), Some(pressing)).await;
    let stepper = fields.input.visual.debug_bounds("medium-count-0").expect("the CD's stepper");
    let up = stepper.center() - point(px(0.), stepper.size.height / 4.);
    fields.counted(release_field_change("Step the medium count"), |window| {
        window.visual.simulate_click(up, Modifiers::none())
    });
    assert_eq!(changes(&fields), [sent_fact(medium(2))]);
    assert!(words(&mut fields).iter().any(|word| word == "\u{00d7}2"));
    fields.finish();
}

#[gpui::test]
async fn removes_medium(_cx: &mut TestAppContext) {
    let mut pressing = opening().values.pressing;
    pressing.facts.media.clear();
    pressing.media_is_empty = true;
    let mut fields = open_on(opening(), Some(pressing)).await;
    press_remove(&mut fields, "Remove the medium", "remove-medium-0");
    assert_eq!(changes(&fields), [sent_fact(medium(0))]);
    assert!(words(&mut fields).iter().any(|word| word == "Add medium"));
    assert!(!names(&mut fields).iter().any(|name| name == "Remove CD"));
    fields.finish();
}

#[gpui::test]
async fn removes_discogs_detail(_cx: &mut TestAppContext) {
    let mut start = opening();
    start.values.pressing.facts.discogs_details = vec![BridgeDiscogsDetail::Remastered];
    start.values.pressing.discogs_details_are_empty = false;
    let mut pressing = opening().values.pressing;
    pressing.facts.discogs_details.clear();
    let mut fields = open_on(start, Some(pressing)).await;
    press_remove(&mut fields, "Remove the Discogs detail", "remove-detail-0");
    let detail = BridgeDiscogsDetail::Remastered;
    let removed = BridgePressingFactEdit::RemoveDiscogsDetail { detail };
    assert_eq!(changes(&fields), [sent_fact(removed)]);
    assert!(words(&mut fields).iter().any(|word| word == "Add detail"));
    assert!(!words(&mut fields).iter().any(|word| word == "Remastered"));
    fields.finish();
}

fn label(name: &str, catalog_number: &str) -> BridgeRawLabelEdit {
    BridgeRawLabelEdit { name: name.into(), catalog_number: catalog_number.into() }
}

fn sent_labels(labels: Vec<BridgeRawLabelEdit>) -> String {
    format!("{:?}", ReleaseFormChange::Labels(labels))
}

fn sent_barcodes(barcodes: &[&str]) -> String {
    let barcodes = barcodes.iter().map(|barcode| barcode.to_string()).collect();
    format!("{:?}", ReleaseFormChange::Barcodes(barcodes))
}

#[gpui::test]
async fn adds_release_label(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    press(&mut fields, "Add a label", "add-label");
    let labels = vec![label("Label A", "AB 100"), label("Label B", "CL 719"), label("", "")];
    assert_eq!(changes(&fields), [sent_labels(labels)]);
    assert!(names(&mut fields).iter().any(|name| name == "Remove Label B"));
    assert!(fields.input.visual.debug_bounds("label-name-2").is_some());
    assert!(fields.input.visual.debug_bounds("label-name-3").is_none());
    fields.finish();
}

#[gpui::test]
async fn removes_release_label(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    press_remove(&mut fields, "Remove a label", "remove-label-1");
    assert_eq!(changes(&fields), [sent_labels(vec![label("Label A", "AB 100")])]);
    let names = names(&mut fields);
    assert!(names.iter().any(|name| name == "Remove Label A"));
    assert!(!names.iter().any(|name| name == "Remove Label B"));
    assert!(fields.input.visual.debug_bounds("label-name-1").is_none());
    fields.finish();
}

#[gpui::test]
async fn a_tap_on_remove_follows_the_text_typed_into_its_row(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    fields.input("Focus the field", |window| window.click("label-name-0"));
    fields.input("Select the field's text", |window| window.shortcut("ctrl-a"));
    fields.input("Type a character", |window| window.type_text("C"));
    let remove = fields.input.visual.debug_bounds("remove-label-0").expect("Label A's Remove");
    let position = remove.center();
    // A tap sends the press and the release with no draw between them, so the field's blur
    // comes after the click.
    fields.counted(release_field_change("Tap Remove"), |window| {
        window.visual.update(|window, cx| {
            let down = MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            };
            window.dispatch_event(PlatformInput::MouseDown(down), cx);
            let up = MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count: 1,
            };
            window.dispatch_event(PlatformInput::MouseUp(up), cx);
        })
    });
    let typed = vec![label("C", "AB 100"), label("Label B", "CL 719")];
    let removed = vec![label("Label B", "CL 719")];
    assert_eq!(changes(&fields), [sent_labels(typed), sent_labels(removed)]);
    fields.finish();
}

#[gpui::test]
async fn an_edit_behind_a_remove_stays_with_its_row(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    let [removal, edit] = hold_answers(&mut fields);
    press_remove(&mut fields, "Remove a label", "remove-label-0");
    fields.input("Focus the field", |window| window.click("label-name-1"));
    fields.input("Select the field's text", |window| window.shortcut("ctrl-a"));
    fields.input("Type a character", |window| window.type_text("C"));
    fields.input("Press Return", |window| window.shortcut("enter"));
    answer(&mut fields, &removal);
    answer(&mut fields, &edit);
    let removed = vec![label("Label B", "CL 719")];
    let typed = vec![label("C", "CL 719")];
    assert_eq!(changes(&fields), [sent_labels(removed), sent_labels(typed)]);
    assert!(field_values(&mut fields).iter().any(|shown| shown == "C"));
    fields.finish();
}

#[gpui::test]
async fn a_failed_removal_keeps_typed_text_with_its_entry(_cx: &mut TestAppContext) {
    let entries = [label("Label A", "AB 100"), label("Label B", "CL 719"), label("Label C", "D 3")];
    let mut start = opening();
    change_rows(&mut start, &ReleaseFormChange::Labels(entries.to_vec()));
    // The form does not take the first change, as when core refuses a removal.
    let refused = AtomicBool::new(false);
    let change = move |form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange| {
        if refused.swap(true, Ordering::Relaxed) {
            change_rows(form, change);
        }
    };
    let mut fields = EditorHost::open(start, change, build, show).await;
    press_remove(&mut fields, "Remove a label", "remove-label-0");
    fields.input("Focus the field", |window| window.click("label-name-1"));
    fields.input("Select the field's text", |window| window.shortcut("ctrl-a"));
    fields.input("Type a character", |window| window.type_text("X"));

    // Something else then takes the last label out of the form.
    let view = fields.window;
    fields.app.counted(WorkBudget::discrete("The form loses a label"), |app| {
        app.cx.update(|cx| {
            view.update(cx, |host, window, cx| {
                let (mut pressing, offers) =
                    (host.form.edit().pressing, host.form.pressing_offers());
                pressing.labels.truncate(2);
                host.part.update(cx, |part, cx| part.set_values(pressing, offers, window, cx));
            })
            .unwrap()
        });
    });
    fields.input("Press Return", |window| window.shortcut("enter"));

    let removed = entries[1..].to_vec();
    let typed = vec![entries[0].clone(), label("X", "CL 719")];
    assert_eq!(changes(&fields), [sent_labels(removed), sent_labels(typed)]);
    fields.finish();
}

#[gpui::test]
async fn a_row_added_while_the_fields_are_off_is_off(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    let [added, typed] = hold_answers(&mut fields);
    press(&mut fields, "Add a label", "add-label");
    let view = fields.window;
    fields.app.counted(WorkBudget::discrete("Turn the fields off"), |app| {
        app.cx.update(|cx| {
            view.update(cx, |host, window, cx| {
                host.part.update(cx, |part, cx| part.set_enabled(false, window, cx));
            })
            .unwrap()
        });
    });
    answer(&mut fields, &added);
    fields.input("Click the new field", |window| window.click("label-name-2"));
    fields.input("Type a character", |window| window.type_text("C"));
    fields.input("Press Return", |window| window.shortcut("enter"));
    answer(&mut fields, &typed);
    assert_eq!(changes(&fields).len(), 1);
    fields.finish();
}

#[gpui::test]
async fn adds_release_barcode(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    press(&mut fields, "Add a barcode", "add-barcode");
    assert_eq!(changes(&fields), [sent_barcodes(&["000000000000", ""])]);
    assert!(names(&mut fields).iter().any(|name| name == "Remove 000000000000"));
    assert!(fields.input.visual.debug_bounds("barcode-1").is_some());
    fields.finish();
}

#[gpui::test]
async fn removes_release_barcode(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    press_remove(&mut fields, "Remove the barcode", "remove-barcode-0");
    assert_eq!(changes(&fields), [sent_barcodes(&[])]);
    assert!(words(&mut fields).iter().any(|word| word == "Add barcode"));
    assert!(!names(&mut fields).iter().any(|name| name == "Remove 000000000000"));
    assert!(fields.input.visual.debug_bounds("barcode-0").is_none());
    fields.finish();
}

#[gpui::test]
async fn changes_release_country(_cx: &mut TestAppContext) {
    let area = Some(BridgeReleaseArea::Country { code: "JP".into() });
    let mut pressing = opening().values.pressing;
    pressing.facts.area = area.clone();
    let mut fields = open_on(opening(), Some(pressing)).await;
    open_menu(&mut fields, "country");
    // Japan is below the menu's first screenful: typing its name brings its line into view.
    for character in "japan".chars() {
        fields.input("Type a country's name", |window| window.shortcut(&character.to_string()));
    }
    pick(&mut fields, "Choose a country", "Japan");
    assert_eq!(changes(&fields), [sent_fact(BridgePressingFactEdit::Area { area })]);
    assert!(words(&mut fields).iter().any(|word| word == "Japan"));
    fields.finish();
}

#[gpui::test]
async fn changes_release_packaging(_cx: &mut TestAppContext) {
    let packaging = Some(BridgePackaging::Digipak);
    let mut pressing = opening().values.pressing;
    pressing.facts.packaging = packaging;
    let mut fields = open_on(opening(), Some(pressing)).await;
    open_menu(&mut fields, "packaging");
    pick(&mut fields, "Choose the packaging", "Digipak");
    assert_eq!(changes(&fields), [sent_fact(BridgePressingFactEdit::Packaging { packaging })]);
    assert!(words(&mut fields).iter().any(|word| word == "Digipak"));
    fields.finish();
}

#[gpui::test]
async fn chooses_release_status(_cx: &mut TestAppContext) {
    let status = Some(BridgeReleaseStatus::Official);
    let mut pressing = opening().values.pressing;
    pressing.facts.status = status;
    let mut fields = open_on(opening(), Some(pressing)).await;
    open_menu(&mut fields, "status");
    pick(&mut fields, "Choose the status", "Official");
    assert_eq!(changes(&fields), [sent_fact(BridgePressingFactEdit::Status { status })]);
    assert!(words(&mut fields).iter().any(|word| word == "Official"));
    fields.finish();
}

#[gpui::test]
async fn adds_medium(_cx: &mut TestAppContext) {
    let added = BridgeMediaCount { medium: BridgeMedium::Cassette, count: 1 };
    let mut pressing = opening().values.pressing;
    pressing.facts.media.push(added);
    let mut fields = open_on(opening(), Some(pressing)).await;
    open_menu(&mut fields, "add-medium");
    pick(&mut fields, "Add a medium", "Cassette");
    let fact = BridgePressingFactEdit::MediumCount { media_count: added };
    assert_eq!(changes(&fields), [sent_fact(fact)]);
    assert!(names(&mut fields).iter().any(|name| name == "Remove Cassette"));
    fields.finish();
}

#[gpui::test]
async fn adds_discogs_detail(_cx: &mut TestAppContext) {
    let detail = BridgeDiscogsDetail::Remastered;
    let mut pressing = opening().values.pressing;
    pressing.facts.discogs_details.push(detail);
    pressing.discogs_details_are_empty = false;
    let mut fields = open_on(opening(), Some(pressing)).await;
    open_menu(&mut fields, "add-detail");
    pick(&mut fields, "Add a Discogs detail", "Remastered");
    let fact = BridgePressingFactEdit::AddDiscogsDetail { detail };
    assert_eq!(changes(&fields), [sent_fact(fact)]);
    assert!(names(&mut fields).iter().any(|name| name == "Remove Remastered"));
    fields.finish();
}

#[gpui::test]
async fn commits_release_label(_cx: &mut TestAppContext) {
    let labels = vec![label("New Imprint", "AB 100"), label("Label B", "CL 719")];
    commits_text("label-name-0", "New Imprint", sent_labels(labels)).await;
}

#[gpui::test]
async fn commits_release_barcode(_cx: &mut TestAppContext) {
    commits_text("barcode-0", "001234567890", sent_barcodes(&["001234567890"])).await;
}

#[gpui::test]
async fn the_controls_are_one_group_in_the_boards_order(_cx: &mut TestAppContext) {
    let mut fields = open().await;
    fields.input.activate_accessibility();
    fields.app.settle().unwrap();
    let group =
        fields.input.read_in_order().into_iter().skip_while(|node| node["aria"]["role"] != "Group");
    let named: Vec<String> =
        group.filter_map(|node| node["aria"]["label"].as_str().map(str::to_owned)).collect();
    assert_eq!(
        named,
        [
            "Year",
            "Number of CD",
            "Remove CD",
            "Add medium",
            "Label",
            "Catalog number",
            "Remove Label A",
            "Label",
            "Catalog number",
            "Remove Label B",
            "Add label",
            "Country",
            "Barcode",
            "Remove 000000000000",
            "Add barcode",
            "Status",
            "Packaging",
            "Add detail",
        ]
    );
    fields.finish();
}
