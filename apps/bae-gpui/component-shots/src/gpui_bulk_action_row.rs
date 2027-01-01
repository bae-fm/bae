use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeCandidateActionGroup, BridgeImportDestination, LibraryHome,
};
use bae_gpui_import_window::GpuiBulkActionRow;
use bae_gpui_release_editing::GpuiImportDestination;
use bae_gpui_services::import_candidate_action_offer::ImportCandidateActionOffer;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

/// An action and the group core lists it in.
type Action = (BridgeCandidateAction, BridgeCandidateActionGroup);

const IDENTIFY: Action = (BridgeCandidateAction::Identify, BridgeCandidateActionGroup::Metadata);
const IMPORT: Action = (BridgeCandidateAction::Import, BridgeCandidateActionGroup::Importing);

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.bulk-action-row.applies", |window, cx| {
        row(IDENTIFY, 3, false, window, cx)
    }),
    component("gpui.component.bulk-action-row.strong", |window, cx| {
        row(IMPORT, 3, false, window, cx)
    }),
    component("gpui.component.bulk-action-row.applies-to-none", |window, cx| {
        row(IDENTIFY, 0, false, window, cx)
    }),
    component("gpui.component.bulk-action-row.with-destination", |window, cx| {
        row(IMPORT, 3, true, window, cx)
    }),
];

fn row(
    (action, group): Action,
    applicable: u64,
    destination: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let strings = BaeShotLook::strings();
    let destination = destination.then(|| GpuiImportDestination {
        control: GpuiImportDestination::control("import-to", &cx.focus_handle(), &strings),
        home: LibraryHome::Cloud,
        destination: BridgeImportDestination::ThisDevice,
        stack: stack(window, cx),
        select: Rc::new(|_, _, _| {}),
    });
    let offer = ImportCandidateActionOffer {
        action,
        applicable,
        enabled: applicable > 0,
        group,
        row_key: None,
    };
    let row = GpuiBulkActionRow {
        offer,
        destination,
        focus: cx.focus_handle(),
        running: false,
        perform: Rc::new(|_, _, _| {}),
    }
    .element(BaeShotLook::theme(), &strings, cx);
    preview(div().w(px(440.)).child(row)).into_any_element()
}
