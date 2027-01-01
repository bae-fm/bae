//! What the panes of a folder share: where their line takes the person, the line of a scanned
//! folder, and their column.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::{GpuiTheme, ThemeSpace},
    BridgeCandidatePanePlacement, BridgeImportCandidateHead, BridgeTriageTab,
};
use bae_gpui_bae_kit_services::PreviewAudio;
use bae_gpui_services::{file_manager::ShowInFileManager, importer::Importer};
use gpui::{
    div, AnyElement, App, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{
    FolderPaths, GpuiImportFolderLine, ImportMappingFlow, ImportMappingServices,
    ReportFileManagerError,
};

/// What the window does with the folder that has this key.
pub(crate) type FolderKeyAction = Rc<dyn Fn(Vec<u8>, &mut Window, &mut App)>;

/// Where a folder pane's line takes the person.
#[derive(Clone)]
pub struct ImportFolderPlaces {
    /// Shows the folder with this key in the import list.
    pub show_in_queue: FolderKeyAction,
    pub show_folder: ShowInFileManager,
    pub report: ReportFileManagerError,
}

/// What a candidate's line draws of its head: a pane that draws itself again only when its line
/// changes compares these.
#[derive(PartialEq)]
pub(crate) struct CandidateLineInputs {
    folder_name: String,
    /// Where the queue places the folder, which the line's tab names.
    placement: BridgeCandidatePanePlacement,
}

impl CandidateLineInputs {
    pub(crate) fn of(head: &BridgeImportCandidateHead) -> Self {
        Self {
            folder_name: head.candidate.source_folder_name.clone(),
            placement: head.placement.clone(),
        }
    }
}

/// The line of the scanned folder `head` is about, on the tab the queue places it on.
pub(crate) fn candidate_line<I: Importer, P: PreviewAudio>(
    head: &BridgeImportCandidateHead,
    places: &ImportFolderPlaces,
    mapping: &Rc<ImportMappingServices<I, P>>,
    theme: GpuiTheme,
) -> GpuiImportFolderLine {
    let candidate = &head.candidate;
    let tab = match head.placement {
        BridgeCandidatePanePlacement::Pending { .. } => BridgeTriageTab::Pending,
        BridgeCandidatePanePlacement::Skipped => BridgeTriageTab::Skipped,
        BridgeCandidatePanePlacement::Done => BridgeTriageTab::Done,
    };
    let (show_in_queue, key) = (places.show_in_queue.clone(), candidate.candidate_key.clone());
    let folder_paths: FolderPaths = {
        let (services, key) = (mapping.clone(), key.clone());
        Rc::new(move |cx| ImportMappingFlow::source_folders(key.clone(), &services, cx))
    };
    GpuiImportFolderLine {
        id: "import-folder-line".into(),
        tab: Some(tab),
        folder_name: candidate.source_folder_name.clone().into(),
        folder_paths,
        navigate: Rc::new(move |window, cx| show_in_queue(key.clone(), window, cx)),
        show_folder: places.show_folder.clone(),
        report: places.report.clone(),
        theme,
    }
}

/// A folder pane's parts, one under another, scrolling up and down.
pub(crate) fn folder_pane(
    id: &'static str,
    parts: impl IntoIterator<Item = AnyElement>,
) -> AnyElement {
    let column = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(ThemeSpace::GROUP)
        .px(ThemeSpace::SECTION)
        .pt(ThemeSpace::SECTION)
        .pb(ThemeSpace::PAGE)
        .children(parts);
    div().id(id).size_full().overflow_y_scroll().child(column).into_any_element()
}
