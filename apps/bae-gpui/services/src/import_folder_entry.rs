//! The one way a folder someone chose becomes something to import.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics, path_bytes,
    strings::Strings,
    text, BridgeError,
};
use bae_gpui_bae_kit_services::ImportAnswer;
use gpui::{App, Entity, Window, WindowId};

use crate::{
    file_panels::{FilePanel, FilePanelError, FilePanelResult, FilePanelSession, FilePanels},
    importer::Importer,
    ui_store::{MainSection, UiStore},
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

/// What one argument of an open request names.
#[derive(Debug, PartialEq, Eq)]
pub enum OpenTarget {
    Path(PathBuf),
    /// An address that names nothing on this computer.
    Address(String),
}

/// Read an open request's arguments: a local file address decodes to its path, any other
/// address names nothing here, and everything else is a path, relative ones from `directory`.
pub fn open_targets(directory: &Path, arguments: &[OsString]) -> Vec<OpenTarget> {
    arguments.iter().map(|argument| open_target(directory, argument)).collect()
}

fn open_target(directory: &Path, argument: &OsString) -> OpenTarget {
    let address = argument.to_str().filter(|argument| {
        argument.get(..5).is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
            || argument.contains("://")
    });
    let Some(address) = address else { return OpenTarget::Path(directory.join(argument)) };
    let path = url::Url::parse(address)
        .ok()
        .filter(|url| url.scheme() == "file")
        .filter(|url| url.host_str().is_none_or(|host| host == "localhost"))
        .and_then(|url| url.to_file_path().ok());
    match path {
        Some(path) => OpenTarget::Path(path),
        None => OpenTarget::Address(address.to_owned()),
    }
}

type AddFolder = dyn Fn(Vec<u8>) -> ImportAnswer<()>;

/// What a chosen folder, a dropped folder and a folder bae is asked to open all go through, so
/// each checks, reports and navigates alike: the folder goes to core and the window to Import,
/// where the folder's releases appear as the scan finds them.
pub struct ImportFolderEntry {
    add: Rc<AddFolder>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
}

impl ImportFolderEntry {
    pub fn new<I: Importer>(
        importer: Arc<I>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
    ) -> Self {
        let add =
            move |path| -> ImportAnswer<()> { Box::pin(importer.clone().add_watched_folder(path)) };
        Self { add: Rc::new(add), ui, strings }
    }

    /// Take in what an open request names, showing each failure in `window`.
    pub fn open(&self, window: WindowId, targets: Vec<OpenTarget>, cx: &mut App) {
        for target in targets {
            match target {
                OpenTarget::Path(path) => self.take(window, &path, cx),
                OpenTarget::Address(address) => {
                    let line = text!(
                        self.strings.read(cx),
                        Core,
                        "ui.gpui.folder_open.unsupported_address",
                        address.as_str()
                    )
                    .into_owned();
                    self.show(window, DisplayError::new(line), cx);
                }
            }
        }
    }

    /// Take in the folder at `path`. Only a folder can be imported; anything else is said so, as
    /// is why a path can't be read.
    #[expect(
        clippy::disallowed_methods,
        reason = "the chosen path is a folder outside the library, checked before core takes it"
    )]
    pub fn take(&self, window: WindowId, path: &Path, cx: &mut App) {
        match std::fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => {}
            Ok(_) => {
                let strings = self.strings.read(cx);
                let line = text!(strings, Localizable, "Choose a folder to import, not a file");
                self.show(window, DisplayError::new(line.into_owned()), cx);
                return;
            }
            Err(error) => {
                diagnostics::error_folder_read(path, &error);
                let strings = self.strings.read(cx);
                let line = match error.kind() {
                    std::io::ErrorKind::NotFound => {
                        text!(strings, Core, "ui.gpui.file_manager.missing")
                    }
                    _ => text!(strings, Core, "core.error.category.folder_scan"),
                };
                let shown = DisplayError {
                    detail: Some(error.to_string()),
                    ..DisplayError::new(line.into_owned())
                };
                let context = text!(strings, Localizable, "Could not add folder");
                let shown = shown.adding_context(&context, strings);
                self.show(window, shown, cx);
                return;
            }
        }
        self.ui.update(cx, |ui, cx| ui.switch_section(MainSection::Importing, cx));
        let add = (self.add)(path_bytes(path));
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        // Detached, so that closing the window or ending the drop that named the folder doesn't
        // stop an add the person asked for. The way to take an add back is to remove the folder.
        cx.spawn(async move |cx| match add.await {
            Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
            Err(error) => cx.update(|cx| {
                let strings = strings.read(cx);
                let context = text!(strings, Localizable, "Could not add folder");
                let shown = error
                    .display_error(strings)
                    .map(|error| error.adding_context(&context, strings));
                if let Some(shown) = shown {
                    ui.update(cx, |ui, cx| ui.show_error(window, shown, None, cx));
                }
            }),
        })
        .detach();
    }

    fn show(&self, window: WindowId, error: DisplayError, cx: &mut App) {
        self.ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
    }
}
