//! Showing a folder in the person's file manager.

use std::{borrow::Cow, io::ErrorKind, path::PathBuf};

use bae_gpui_bae_kit::{
    diagnostics::report_bug, path_from_bytes, strings::Strings, text, BugReporter,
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

/// Why a folder did not show in the file manager.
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
#[expect(
    clippy::disallowed_methods,
    reason = "a folder the person watches, outside the library store"
)]
pub fn show_in_file_manager(
    folder: Vec<u8>,
    bugs: &dyn BugReporter,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    let folder: PathBuf = match path_from_bytes(folder) {
        Ok(folder) => folder,
        Err(error) => {
            report_bug(bugs, "Show a folder", error, "a folder's bytes are no path");
            return Task::ready(Err(FileManagerError::Failed));
        }
    };
    if let Err(error) = std::fs::metadata(&folder) {
        tracing::warn!("Could not read the folder to show: {error}");
        return Task::ready(Err(match error.kind() {
            ErrorKind::NotFound => FileManagerError::Missing,
            _ => FileManagerError::Failed,
        }));
    }
    platform::show(folder, window, cx)
}
