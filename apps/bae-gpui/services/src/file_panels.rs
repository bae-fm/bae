//! Window-owned file dialogs for the desktop apps.

use std::{
    borrow::Cow,
    cell::Cell,
    io::ErrorKind,
    path::PathBuf,
    rc::{Rc, Weak},
};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    diagnostics::{debug_file_picker, warn_file_picker},
    strings::Strings,
    text,
};
use gpui::{App, AppContext, AsyncWindowContext, Task, Window};

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "windows")]
mod windows;

/// What a panel that asks for a path answers.
pub type PathAnswer = Box<dyn FnOnce(FilePanelResult<PathBuf>, &mut Window, &mut App)>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum FilePanelMode {
    Directory,
    Image,
    OutputDirectory,
    Save { suggested_name: String },
}

#[derive(Debug)]
pub struct FilePanel<T> {
    mode: FilePanelMode,
    initial_directory: Option<PathBuf>,
    read_path: fn(PathBuf) -> Result<T, FilePanelError>,
}

impl FilePanel<PathBuf> {
    pub fn directory(initial_directory: Option<PathBuf>) -> Self {
        Self { mode: FilePanelMode::Directory, initial_directory, read_path: read_directory }
    }

    pub fn output_directory(initial_directory: Option<PathBuf>) -> Self {
        Self { mode: FilePanelMode::OutputDirectory, initial_directory, read_path: read_directory }
    }

    pub fn save(initial_directory: Option<PathBuf>, suggested_name: String) -> Self {
        Self {
            mode: FilePanelMode::Save { suggested_name },
            initial_directory,
            read_path: read_save_path,
        }
    }
}

impl FilePanel<Vec<u8>> {
    pub fn image(initial_directory: Option<PathBuf>) -> Self {
        Self { mode: FilePanelMode::Image, initial_directory, read_path: read_picture }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum FilePanelError {
    AlreadyOpen,
    Setup(String),
    Portal(String),
    Dialog(String),
    InvalidSelection,
    ReadPath(String),
    ReadPicture(String),
}

impl FilePanelError {
    pub fn message(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::AlreadyOpen | Self::Setup(_) | Self::Dialog(_) | Self::ReadPath(_) => {
                text!(strings, Core, "ui.gpui.file_panel.failed")
            }
            Self::Portal(_) => text!(strings, Core, "ui.gpui.file_panel.portal_unavailable"),
            Self::InvalidSelection => text!(strings, Core, "ui.gpui.file_panel.invalid_selection"),
            Self::ReadPicture(_) => text!(strings, Core, "ui.gpui.file_panel.unreadable_picture"),
        }
    }
}

impl LocalizedFailure for FilePanelError {
    fn localized_line(&self, strings: &Strings) -> Option<String> {
        Some(self.message(strings).into_owned())
    }
}

pub type FilePanelResult<T> = Result<Option<T>, FilePanelError>;
type NativeResult = FilePanelResult<PathBuf>;

/// After the caller drops this token, a picker asked for under it answers as a
/// cancelled one does.
#[derive(Default)]
pub struct FilePanelSession(Rc<()>);

/// What a picker asks the person for.
pub struct PickRequest {
    mode: FilePanelMode,
    initial_directory: Option<PathBuf>,
    title: String,
    images: String,
}

/// Shows the computer's file picker and answers with the path the person chose.
pub type PickPath =
    Rc<dyn Fn(PickRequest, &mut AsyncWindowContext) -> Task<FilePanelResult<PathBuf>>>;

/// The file picker of the desktop.
pub fn pick_on_desktop(
    request: PickRequest,
    cx: &mut AsyncWindowContext,
) -> Task<FilePanelResult<PathBuf>> {
    cx.spawn(async move |cx| {
        let PickRequest { mode, initial_directory, title, images } = request;
        native_picker(&mode, initial_directory.as_deref(), &title, &images, cx).await
    })
}

/// The window root keeps this service across library changes.
pub struct FilePanels {
    window: AsyncWindowContext,
    pick: PickPath,
    open: Rc<Cell<bool>>,
    task: Option<Task<()>>,
}

impl FilePanels {
    /// Panels that the desktop's picker shows, until [`Self::pick_with`] gives another.
    pub fn new(window: &Window, cx: &App) -> Self {
        Self {
            window: window.to_async(cx),
            pick: Rc::new(pick_on_desktop),
            open: Rc::new(Cell::new(false)),
            task: None,
        }
    }

    /// Show the picker of the computer the app runs on, `pick`, from now on.
    pub fn pick_with(&mut self, pick: PickPath) {
        self.pick = pick;
    }

    /// The window checks this before closing from either its title bar or a shortcut.
    pub fn can_close(&self) -> bool {
        if self.open.get() {
            debug_file_picker("Keep the picker’s owner open until the picker finishes");
            return false;
        }
        true
    }

    pub fn open<T: Send + 'static>(
        &mut self,
        session: &FilePanelSession,
        panel: FilePanel<T>,
        strings: &Strings,
        complete: impl FnOnce(FilePanelResult<T>, &mut Window, &mut App) + 'static,
    ) -> Result<(), FilePanelError> {
        if self.open.replace(true) {
            warn_file_picker("A file picker is already open");
            return Err(FilePanelError::AlreadyOpen);
        }

        let session = Rc::downgrade(&session.0);
        let open = self.open.clone();
        let title = match panel.mode {
            FilePanelMode::Directory => text!(strings, Core, "ui.gpui.file_panel.choose_folder"),
            FilePanelMode::Image => text!(strings, Core, "ui.gpui.file_panel.choose_image"),
            FilePanelMode::OutputDirectory | FilePanelMode::Save { .. } => {
                text!(strings, Core, "ui.gpui.file_panel.choose_output")
            }
        };
        let images = text!(strings, Localizable, "Images");
        let (title, images) = (title.into_owned(), images.into_owned());
        let pick = self.pick.clone();
        self.task = Some(self.window.spawn(async move |cx| {
            let result = answer(panel, session, &pick, title, images, cx).await;
            open.set(false);
            if let Err(error) = cx.update(|window, cx| complete(result, window, cx)) {
                debug_file_picker(&format!(
                    "Discard the picker result because its window is unavailable: {error}"
                ));
            }
        }));
        Ok(())
    }
}

/// Show the picker and read what the person chose. A picker whose session has
/// ended answers as a cancelled one does: what the person chose belongs to a
/// library that is going, and the caller still learns that no dialog is open.
async fn answer<T: Send + 'static>(
    panel: FilePanel<T>,
    session: Weak<()>,
    pick: &PickPath,
    title: String,
    images: String,
    cx: &mut AsyncWindowContext,
) -> FilePanelResult<T> {
    if session.strong_count() == 0 {
        debug_file_picker("Skip opening the picker because the library session ended");
        return Ok(None);
    }

    let request = PickRequest {
        mode: panel.mode.clone(),
        initial_directory: panel.initial_directory.clone(),
        title,
        images,
    };
    let result = pick(request, cx).await;
    if let Err(error) = &result {
        warn_file_picker(&format!("Native file picker failed: {error:?}"));
    }
    if session.strong_count() == 0 {
        debug_file_picker("Discard the picker result because the library session ended");
        return Ok(None);
    }

    let result = match result {
        selected @ Ok(Some(_)) => {
            let result = cx.background_spawn(async move { panel.read_selection(selected) }).await;
            if let Err(error) = &result {
                warn_file_picker(&format!("File selection failed: {error:?}"));
            }
            result
        }
        Ok(None) => Ok(None),
        Err(error) => Err(error),
    };
    if session.strong_count() == 0 {
        debug_file_picker("Discard the file selection because the library session ended");
        return Ok(None);
    }
    result
}

impl<T> FilePanel<T> {
    /// Read a path supplied by a native picker.
    pub fn read_selection(&self, result: FilePanelResult<PathBuf>) -> FilePanelResult<T> {
        result?.map(self.read_path).transpose()
    }
}

#[expect(clippy::disallowed_methods, reason = "the picker checks paths outside the library store")]
fn read_directory(path: PathBuf) -> Result<PathBuf, FilePanelError> {
    if !std::fs::metadata(&path).map_err(read_path_error)?.is_dir() {
        return Err(FilePanelError::InvalidSelection);
    }
    Ok(path)
}

#[expect(
    clippy::disallowed_methods,
    reason = "the picker reads pictures outside the library store"
)]
fn read_picture(path: PathBuf) -> Result<Vec<u8>, FilePanelError> {
    let read_error = |error: std::io::Error| FilePanelError::ReadPicture(error.to_string());
    if !std::fs::metadata(&path).map_err(read_error)?.is_file() {
        return Err(FilePanelError::InvalidSelection);
    }
    std::fs::read(path).map_err(read_error)
}

#[expect(clippy::disallowed_methods, reason = "the picker checks paths outside the library store")]
fn read_save_path(path: PathBuf) -> Result<PathBuf, FilePanelError> {
    match std::fs::metadata(&path) {
        Ok(metadata) if metadata.is_file() => Ok(path),
        Ok(_) => Err(FilePanelError::InvalidSelection),
        Err(error) if error.kind() == ErrorKind::NotFound => {
            let parent = path.parent().ok_or(FilePanelError::InvalidSelection)?;
            if !std::fs::metadata(parent).map_err(read_path_error)?.is_dir() {
                return Err(FilePanelError::InvalidSelection);
            }
            Ok(path)
        }
        Err(error) => Err(read_path_error(error)),
    }
}

fn read_path_error(error: std::io::Error) -> FilePanelError {
    FilePanelError::ReadPath(error.to_string())
}

#[cfg(target_os = "linux")]
use linux::pick as native_picker;
#[cfg(target_os = "windows")]
use windows::pick as native_picker;

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
async fn native_picker(
    _mode: &FilePanelMode,
    _initial_directory: Option<&std::path::Path>,
    _title: &str,
    _images: &str,
    _cx: &mut AsyncWindowContext,
) -> NativeResult {
    Err(FilePanelError::Setup("The desktop picker requires Windows or Linux".into()))
}
