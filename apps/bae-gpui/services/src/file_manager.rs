//! Showing and opening a folder in the person's file manager.

use std::{
    borrow::Cow,
    io::ErrorKind,
    path::{Path, PathBuf},
    rc::Rc,
};

use bae_gpui_bae_kit::{
    diagnostics::{AppBug, BugReports},
    path_from_bytes,
    strings::Strings,
    text,
};
use gpui::{App, Task, Window};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "macos")]
use macos as platform;
#[cfg(target_os = "windows")]
use windows as platform;

/// What opens a folder: [`open_in_file_manager`], outside tests.
pub type OpenFolder =
    Rc<dyn Fn(PathBuf, &mut Window, &mut App) -> Task<Result<(), FileManagerError>>>;

/// What shows a file or a folder, by coven's bytes for its path, selected in the folder that contains
/// it: [`show_in_file_manager`] with the app's bug reporter, outside tests.
pub type ShowInFileManager =
    Rc<dyn Fn(Vec<u8>, &mut Window, &mut App) -> Task<Result<(), FileManagerError>>>;

/// Why a folder did not show or open in the file manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileManagerError {
    /// Nothing is at the folder's path.
    Missing,
    /// The system could not show the folder.
    Failed,
    /// The folder that contains it opened, without the folder selected.
    NotSelected,
}

impl FileManagerError {
    pub fn message(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Missing => text!(strings, Core, "ui.gpui.file_manager.missing"),
            Self::Failed => text!(strings, Core, "ui.gpui.file_manager.failed"),
            Self::NotSelected => text!(strings, Core, "ui.gpui.file_manager.not_selected"),
        }
    }
}

/// Open the file manager with `folder`, coven's bytes for a path, selected in the folder that
/// contains it. The caller shows a failure in its own window. Bytes that are no path are a bug,
/// which `bugs` hears.
pub fn show_in_file_manager(
    folder: Vec<u8>,
    bugs: &BugReports,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    let folder: PathBuf = match path_from_bytes(folder) {
        Ok(folder) => folder,
        Err(error) => {
            let bug = AppBug::with_local_detail("a folder's bytes are no path", error);
            bugs.report("Show a folder", bug);
            return Task::ready(Err(FileManagerError::Failed));
        }
    };
    if let Err(error) = readable(&folder) {
        return Task::ready(Err(error));
    }
    platform::show(folder, window, cx)
}

/// [`show_in_file_manager`], whose bugs `bugs` hears.
pub fn file_manager_shower(bugs: &BugReports) -> ShowInFileManager {
    let bugs = bugs.clone();
    Rc::new(move |path, window, cx| show_in_file_manager(path, &bugs, window, cx))
}

/// Open the file manager on what `folder` contains. The caller shows a failure in its own window.
pub fn open_in_file_manager(
    folder: PathBuf,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    if let Err(error) = readable(&folder) {
        return Task::ready(Err(error));
    }
    #[cfg(target_os = "linux")]
    return platform::open(folder, window, cx);
    #[cfg(not(target_os = "linux"))]
    {
        let opened = crate::system_open::system_open(folder.into_os_string(), window, cx);
        cx.spawn(async move |_| {
            opened.await.map_err(|error| {
                tracing::warn!("The system could not open a folder: {error}");
                FileManagerError::Failed
            })
        })
    }
}

/// A file manager can answer success for a folder that is not there, so the folder is read first.
#[expect(
    clippy::disallowed_methods,
    reason = "reads only that the folder is there, and no library file"
)]
fn readable(folder: &Path) -> Result<(), FileManagerError> {
    std::fs::metadata(folder).map(drop).map_err(|error| {
        tracing::warn!("Could not read the folder for the file manager: {error}");
        match error.kind() {
            ErrorKind::NotFound => FileManagerError::Missing,
            _ => FileManagerError::Failed,
        }
    })
}
