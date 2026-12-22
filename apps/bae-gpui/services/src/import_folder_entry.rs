use bae_gpui_bae_kit::{path_bytes, strings::Strings};
use gpui::{App, Window};

use crate::file_panels::{
    FilePanel, FilePanelError, FilePanelMode, FilePanelResult, FilePanels, FileSelection,
};

/// Ask for a folder and hand it to the open library's import action. The
/// action navigates to Import and starts watching when it receives the bytes.
pub fn choose(
    panels: &FilePanels,
    initial_directory: Option<std::path::PathBuf>,
    strings: &Strings,
    window: &mut Window,
    cx: &App,
    import: impl FnOnce(Result<Vec<u8>, FilePanelError>, &mut Window, &mut App) + 'static,
) {
    panels.open(
        FilePanel { mode: FilePanelMode::Directory, initial_directory },
        strings,
        window,
        cx,
        move |result, window, cx| {
            if let Some(result) = selected_folder(result) {
                import(result, window, cx);
            }
        },
    );
}

/// Convert the validated choice to the bytes the watched-folder action takes.
pub fn selected_folder(result: FilePanelResult) -> Option<Result<Vec<u8>, FilePanelError>> {
    match result {
        Ok(Some(FileSelection::Directory(folder))) => Some(Ok(path_bytes(&folder))),
        Ok(None) => None,
        Err(error) => Some(Err(error)),
        Ok(Some(_)) => Some(Err(FilePanelError::InvalidSelection)),
    }
}
