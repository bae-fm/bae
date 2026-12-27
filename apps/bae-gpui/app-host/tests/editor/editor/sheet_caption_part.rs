//! The caption of one CUE sheet in the release editor's window: its sheet is the Files read's
//! sheet row, and its controls send their changes to the fake form.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::Strings, theme::GpuiTheme, BridgeMappingContainer,
    BridgeMappingFileRow, BridgeMediumSide, BridgeSheetBindingOffer, BridgeSheetBindingOption,
    BridgeSheetBound, BridgeSheetGroup, BridgeSheetLine, BridgeSheetLineChoices, BridgeSheetLines,
    BridgeSheetSideChoice, BridgeTrackSide, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use bae_gpui_release_editing::{
    GpuiImportSheetCaption, ReleaseFieldWriter, SheetCaptionActions, SheetLineSource,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Context, Entity, IntoElement, Render, Window};
use serde_json::Value;

use super::host::{opening, EditorHost, PartSetup};
use crate::component_window::ComponentWindow;

pub(super) struct Caption {
    sheet: BridgeSheetGroup,
    actions: SheetCaptionActions,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
}

impl Caption {
    fn new(setup: PartSetup, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let PartSetup { writer, theme, form, stack, strings, .. } = setup;
        let theme = theme.read(cx).theme();
        Self { sheet: sheet_of(form.snapshot()), actions: actions(writer), stack, strings, theme }
    }
}

impl Render for Caption {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiImportSheetCaption {
            sheet: self.sheet.clone(),
            actions: self.actions.clone(),
            stack: self.stack.clone(),
            strings: self.strings.clone(),
            theme: self.theme,
            enabled: true,
        }
    }
}

/// The caption's controls as a library release's editor runs them.
fn actions(writer: ReleaseFieldWriter) -> SheetCaptionActions {
    let place = writer.clone();
    SheetCaptionActions {
        open: Rc::new(|name, file, _, _| panic!("no test opens {name} ({file})")),
        place: Rc::new(move |sheet_file_id, to, window, cx| {
            let change = ReleaseFormChange::SheetPlace { sheet_file_id, place: to };
            drop(place.send(move |_| change, window, cx));
        }),
        bind: Rc::new(move |sheet_file_id, file_reference, audio_file_id, window, cx| {
            let change =
                ReleaseFormChange::SheetFile { sheet_file_id, file_reference, audio_file_id };
            drop(writer.send(move |_| change, window, cx));
        }),
        choices: SheetLineSource::Listed(BugReports::new(
            Arc::new(RecordingBugReporter::default()),
        )),
    }
}

/// The sheet the form's Files read answers with.
pub(super) fn sheet_of(form: &FakeReleaseEditSnapshot) -> BridgeSheetGroup {
    let rows = form.files.as_ref().expect("the form has a Files read");
    rows.iter()
        .find_map(|row| match row {
            BridgeMappingFileRow::Sheet { sheet } => Some(sheet.clone()),
            BridgeMappingFileRow::File { .. } => None,
        })
        .expect("the Files read has a sheet")
}

/// Puts `sheet` in the form's Files read in place of the sheet there.
pub(super) fn set_sheet(form: &mut FakeReleaseEditSnapshot, sheet: BridgeSheetGroup) {
    form.files = Some(vec![BridgeMappingFileRow::Sheet { sheet }]);
}

/// Opens the caption of `sheet` over a form that makes `change` of each change.
pub(super) async fn open(
    sheet: BridgeSheetGroup,
    change: fn(&mut FakeReleaseEditSnapshot, &ReleaseFormChange),
) -> ComponentWindow<EditorHost<Caption>> {
    let mut snapshot = opening();
    set_sheet(&mut snapshot, sheet);
    EditorHost::open(snapshot, change, Caption::new, |caption, form, _, cx| {
        caption.sheet = sheet_of(form.snapshot());
        cx.notify();
    })
    .await
}

/// The disc `number` of a release on discs, named as core names it.
pub(super) fn disc(number: u32) -> BridgeSheetSideChoice {
    BridgeSheetSideChoice {
        side: BridgeMediumSide { medium: number, side: 1 },
        heading: BridgeTrackSide::Disc { disc: number },
    }
}

pub(super) fn container(file_id: &str, name: &str) -> BridgeMappingContainer {
    BridgeMappingContainer { file_id: file_id.into(), name: name.into() }
}

pub(super) fn offer(
    file_id: &str,
    name: &str,
    offer: BridgeSheetBindingOffer,
) -> BridgeSheetBindingOption {
    BridgeSheetBindingOption { file_id: file_id.into(), name: name.into(), offer }
}

/// A sheet of one FILE line that plays `bound`, offering `options`.
pub(super) fn one_line_sheet(
    bound: BridgeMappingContainer,
    options: Vec<BridgeSheetBindingOption>,
) -> BridgeSheetGroup {
    let line = BridgeSheetLine {
        file_reference: "Disc audio.wav".into(),
        bound: Some(bound.clone()),
        choices: BridgeSheetLineChoices::Listed { options },
    };
    BridgeSheetGroup {
        sheet_id: "disc.cue".into(),
        name: "Disc audio.cue".into(),
        bound: BridgeSheetBound::Describes { container: bound },
        bound_audio: BridgeSheetLines::One { line },
        unbound_references: BridgeSheetLines::None,
        assigned: Some(disc(1)),
        side_choices: vec![disc(1), disc(2)],
    }
}

/// The names of the window's pop-ups, in the order a screen reader reads them.
pub(super) fn combo_boxes(fixture: &mut ComponentWindow<EditorHost<Caption>>) -> Vec<String> {
    let nodes = fixture.input.read_in_order().into_iter();
    nodes.filter(|node| node["aria"]["role"] == "ComboBox").map(|node| label(&node)).collect()
}

/// Each line that can be chosen or is listed dimmed in the open menus, with whether it is
/// checked, in the order a screen reader reads them.
pub(super) fn menu_lines(
    fixture: &mut ComponentWindow<EditorHost<Caption>>,
) -> Vec<(String, bool)> {
    let nodes = fixture.input.read_in_order().into_iter();
    let lines = nodes.filter(|node| node["aria"]["role"] == "MenuItemRadio");
    lines.map(|node| (label(&node), node["aria"]["toggled"] == "True")).collect()
}

/// The names of the lines of the open menus that open more lines.
pub(super) fn submenus(fixture: &mut ComponentWindow<EditorHost<Caption>>) -> Vec<String> {
    let nodes = fixture.input.read_in_order().into_iter();
    nodes.filter(|node| node["aria"]["role"] == "MenuItem").map(|node| label(&node)).collect()
}

fn label(node: &Value) -> String {
    node["aria"]["label"].as_str().expect("a control has a name").to_owned()
}

/// The changes the fake form has taken, in order.
pub(super) fn changes(fixture: &ComponentWindow<EditorHost<Caption>>) -> Vec<String> {
    fixture.app.host.line.arguments("release_edit.change")
}

/// A budget for an input that opens a menu or picks from one.
pub(super) fn menu_budget(name: &'static str) -> WorkBudget {
    WorkBudget::discrete(name).allow_draws(3, "the press, the release, and a menu that changes")
}
