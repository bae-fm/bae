//! Window-owned file dialogs for the desktop apps.

use std::{
    borrow::Cow,
    cell::Cell,
    path::{Path, PathBuf},
    rc::Rc,
};

use bae_gpui_bae_kit::{strings::Strings, text};
use gpui::{App, AppContext, Window};

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[derive(Debug, PartialEq, Eq)]
pub enum FilePanelMode {
    Directory,
    Image,
    OutputDirectory,
    Save { suggested_name: String },
}

pub struct FilePanel {
    pub mode: FilePanelMode,
    pub initial_directory: Option<PathBuf>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FileSelection {
    Directory(PathBuf),
    Image(Vec<u8>),
    Save(PathBuf),
}

#[derive(Debug, PartialEq, Eq)]
pub enum FilePanelError {
    Setup(String),
    Portal(String),
    Dialog(String),
    InvalidSelection,
    ReadPicture(String),
}

impl FilePanelError {
    pub fn message(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Setup(_) | Self::Dialog(_) => {
                text!(strings, Core, "ui.gpui.file_panel.failed")
            }
            Self::Portal(_) => text!(strings, Core, "ui.gpui.file_panel.portal_unavailable"),
            Self::InvalidSelection => text!(strings, Core, "ui.gpui.file_panel.invalid_selection"),
            Self::ReadPicture(_) => text!(strings, Core, "ui.gpui.file_panel.unreadable_picture"),
        }
    }
}

pub type FilePanelResult = Result<Option<FileSelection>, FilePanelError>;
type NativeResult = Result<Option<PathBuf>, FilePanelError>;

/// One per window and open library. Drop it when that library closes or changes.
#[derive(Default)]
pub struct FilePanels {
    open: Rc<Cell<bool>>,
}

impl FilePanels {
    /// Keep the owner window open while a native picker uses its handle.
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    pub fn open(
        &self,
        panel: FilePanel,
        strings: &Strings,
        window: &mut Window,
        cx: &App,
        complete: impl FnOnce(FilePanelResult, &mut Window, &mut App) + 'static,
    ) {
        if self.open.replace(true) {
            return;
        }

        let opening = Rc::downgrade(&self.open);
        let title = match panel.mode {
            FilePanelMode::Directory => text!(strings, Core, "ui.gpui.file_panel.choose_folder"),
            FilePanelMode::Image => text!(strings, Core, "ui.gpui.file_panel.choose_image"),
            FilePanelMode::OutputDirectory | FilePanelMode::Save { .. } => {
                text!(strings, Core, "ui.gpui.file_panel.choose_output")
            }
        };
        let images = text!(strings, Localizable, "Images");
        window
            .spawn(cx, async move |cx| {
                if opening.strong_count() == 0 {
                    return;
                }
                let result = native_picker(&panel, &title, &images, cx).await;
                let result =
                    cx.background_spawn(async move { panel.mode.read_selection(result) }).await;

                // Check the library and the owner again after the filesystem work.
                if let Some(open) = opening.upgrade() {
                    open.set(false);
                    drop(cx.update(|window, cx| complete(result, window, cx)));
                }
            })
            .detach();
    }
}

impl FilePanelMode {
    /// Check the filesystem before a selection goes to a caller. Image writes
    /// get the bytes read here, so they do not reopen the path on the UI thread.
    #[expect(
        clippy::disallowed_methods,
        reason = "the picker reads user-selected files outside the library store"
    )]
    pub fn read_selection(
        self,
        result: Result<Option<PathBuf>, FilePanelError>,
    ) -> FilePanelResult {
        let Some(path) = result? else {
            return Ok(None);
        };
        if !path.is_absolute() {
            return Err(FilePanelError::InvalidSelection);
        }
        let selection = match self {
            Self::Directory | Self::OutputDirectory => {
                if !path.is_dir() {
                    return Err(FilePanelError::InvalidSelection);
                }
                FileSelection::Directory(path)
            }
            Self::Image => {
                let metadata = std::fs::metadata(&path)
                    .map_err(|error| FilePanelError::ReadPicture(error.to_string()))?;
                if !metadata.is_file() {
                    return Err(FilePanelError::InvalidSelection);
                }
                let bytes = std::fs::read(path)
                    .map_err(|error| FilePanelError::ReadPicture(error.to_string()))?;
                FileSelection::Image(bytes)
            }
            Self::Save { .. } => {
                match std::fs::metadata(&path) {
                    Ok(metadata) if metadata.is_file() => {}
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                        if !path.parent().is_some_and(Path::is_dir) {
                            return Err(FilePanelError::InvalidSelection);
                        }
                    }
                    _ => return Err(FilePanelError::InvalidSelection),
                }
                FileSelection::Save(path)
            }
        };
        Ok(Some(selection))
    }
}

#[cfg(target_os = "linux")]
use linux::pick as native_picker;
#[cfg(target_os = "windows")]
use windows::pick as native_picker;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
async fn native_picker(
    _panel: &FilePanel,
    _title: &str,
    _images: &str,
    _cx: &mut gpui::AsyncWindowContext,
) -> NativeResult {
    Err(FilePanelError::Setup("The desktop picker requires Windows or Linux".into()))
}
