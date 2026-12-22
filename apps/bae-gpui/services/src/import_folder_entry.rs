use std::path::PathBuf;

use bae_gpui_bae_kit::{path_bytes, strings::Strings};
use gpui::{App, Window};

use crate::file_panels::{
    FilePanel, FilePanelError, FilePanelResult, FilePanelSession, FilePanels,
};

/// Pass the chosen directory to the watched-folder action as path bytes.
pub fn choose(
    panels: &mut FilePanels,
    session: &FilePanelSession,
    initial_directory: Option<PathBuf>,
    strings: &Strings,
    import: impl FnOnce(Result<Vec<u8>, FilePanelError>, &mut Window, &mut App) + 'static,
) -> Result<(), FilePanelError> {
    panels.open(
        session,
        FilePanel::directory(initial_directory),
        strings,
        move |result, window, cx| {
            if let Some(result) = selected_folder(result) {
                import(result, window, cx);
            }
        },
    )
}

pub fn selected_folder(
    result: FilePanelResult<PathBuf>,
) -> Option<Result<Vec<u8>, FilePanelError>> {
    result.map(|folder| folder.map(|folder| path_bytes(&folder))).transpose()
}
