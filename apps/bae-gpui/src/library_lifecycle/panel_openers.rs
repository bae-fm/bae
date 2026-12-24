//! The file panels that the parts of an open library's windows ask the app's window for.

use std::rc::Rc;

use bae_gpui_album_tracks::ChooseSaveFile;
use bae_gpui_bae_kit_services::LibraryBootstrapHost;
use bae_gpui_import_window::ImportFilePanels;
use bae_gpui_picture_gallery::PictureDialog;
use bae_gpui_services::{
    desktop_services::DesktopServices,
    file_panels::{FilePanel, FilePanelError, FilePanelResult, FilePanelSession, FilePanels},
};
use bae_gpui_settings_window::ChoosePicture;
use bae_gpui_storage_manager::ChooseFolder;
use gpui::{App, WeakEntity, Window};

use crate::RootView;

impl<H: LibraryBootstrapHost<Handle: DesktopServices>> RootView<H> {
    /// Start a picker for the open library. An action delivered after the library closes has no session.
    pub fn open_library_file_panel<T: Send + 'static>(
        &mut self,
        panel: FilePanel<T>,
        complete: impl FnOnce(FilePanelResult<T>, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Option<Result<(), FilePanelError>> {
        let service = self.lifecycle.service.as_ref()?;
        Some(service.open_file_panel(&mut self.file_panels, panel, self.strings.read(cx), complete))
    }

    /// Hands the window's file panels and the open library's session to `open`, and does
    /// nothing once the library has closed.
    fn with_library_file_panels(
        &mut self,
        open: &mut dyn FnMut(&mut FilePanels, &FilePanelSession, &App),
        cx: &App,
    ) {
        match &self.lifecycle.service {
            Some(service) => open(&mut self.file_panels, service.file_panel_session(), cx),
            None => tracing::debug!("A file panel was asked for after the library closed"),
        }
    }
}

/// Opens `panel` over the app's window, and answers `None` once the library or the app's view
/// has closed. `asked` names in the log what was asked for.
fn open_panel<H: LibraryBootstrapHost<Handle: DesktopServices>, T: Send + 'static>(
    root: &WeakEntity<RootView<H>>,
    asked: &'static str,
    panel: FilePanel<T>,
    answer: impl FnOnce(FilePanelResult<T>, &mut Window, &mut App) + 'static,
    cx: &mut App,
) -> Option<Result<(), FilePanelError>> {
    match root.update(cx, |root, cx| root.open_library_file_panel(panel, answer, cx)) {
        Ok(Some(opened)) => Some(opened),
        Ok(None) => {
            tracing::debug!("{asked} was asked for after the library closed");
            None
        }
        Err(error) => {
            tracing::debug!(%error, "{asked} was asked for after the app's view closed");
            None
        }
    }
}

pub(super) fn save_panel<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    root: WeakEntity<RootView<H>>,
) -> ChooseSaveFile {
    Rc::new(move |folder, name, answer, _, cx| {
        open_panel(&root, "A file to save to", FilePanel::save(folder, name), answer, cx)
    })
}

pub(super) fn folder_panel<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    root: WeakEntity<RootView<H>>,
) -> ChooseFolder {
    Rc::new(move |panel, answer, _, cx| open_panel(&root, "A folder", panel, answer, cx))
}

/// The picture dialog of the Settings window.
pub(super) fn settings_picture_panel<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    root: WeakEntity<RootView<H>>,
) -> ChoosePicture {
    Rc::new(move |answer, cx| open_panel(&root, "A picture", FilePanel::image(None), answer, cx))
}

/// The picture dialog of the main window.
pub(super) fn picture_dialog<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    root: WeakEntity<RootView<H>>,
) -> PictureDialog {
    Rc::new(move |chosen, _, cx| {
        // A library that has closed, as the log then says, asks for no picture.
        open_panel(&root, "A picture", FilePanel::image(None), chosen, cx).unwrap_or(Ok(()))
    })
}

/// The file panels of the Import section, which a closed library asks for none.
pub(super) fn import_file_panels<H: LibraryBootstrapHost<Handle: DesktopServices>>(
    root: WeakEntity<RootView<H>>,
) -> ImportFilePanels {
    Rc::new(move |open, cx| {
        let asked = root.update(cx, |root, cx| root.with_library_file_panels(open, cx));
        if let Err(error) = asked {
            tracing::debug!(%error, "A file panel was asked for after the app's view closed");
        }
    })
}
