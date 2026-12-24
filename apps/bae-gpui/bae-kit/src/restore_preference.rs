//! Whether this computer restores the last session as bae opens a library.

use std::{
    io,
    path::{Path, PathBuf},
    sync::Arc,
};

use gpui::Context;
use serde::{Deserialize, Serialize};

use crate::{
    bridge_words::DisplayError,
    device_preferences::{read_json_file, replace_json_file},
    diagnostics::error_preference_read,
    strings::Strings,
};

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StoredRestore {
    restore_on_launch: bool,
}

const FILE: &str = "restore.json";

/// The Restore on launch choice of this computer, off to start, which bae keeps outside its
/// libraries.
#[derive(Clone)]
pub struct GpuiRestorePreference {
    path: PathBuf,
    /// The saved choice, or why bae can't read it.
    saved: Result<bool, Arc<io::Error>>,
}

impl GpuiRestorePreference {
    /// The choice saved in `edition_config`. A file that can't be read is logged, and bae says so
    /// where [`Self::read_failure`] is shown.
    pub fn open(edition_config: &Path) -> Self {
        let path = edition_config.join(FILE);
        let saved = read_json_file::<StoredRestore>("the restore preference", &path)
            .map(|stored| stored.is_some_and(|stored| stored.restore_on_launch))
            .map_err(Arc::new);
        if let Err(error) = &saved {
            error_preference_read(&path, error);
        }
        Self { path, saved }
    }

    /// Whether the next library bae opens restores the last session, which it doesn't while the
    /// saved choice can't be read.
    pub fn on(&self) -> bool {
        matches!(self.saved, Ok(true))
    }

    /// Why the saved choice can't be read, in words for a notice.
    pub fn read_failure(&self, strings: &Strings) -> Option<DisplayError> {
        let error = self.saved.as_ref().err()?;
        let line = text!(strings, Core, "ui.gpui.settings.playback.restore_unread");
        Some(DisplayError {
            detail: Some(error.to_string()),
            ..DisplayError::new(line.into_owned())
        })
    }

    /// Keeps the choice the person made. A failed write keeps the earlier one and answers with
    /// the file and the failure.
    pub fn choose(&mut self, on: bool, cx: &mut Context<Self>) -> Result<(), (PathBuf, io::Error)> {
        self.set(on).map_err(|error| (self.path.clone(), error))?;
        cx.notify();
        Ok(())
    }

    /// Keeps `on`, which replaces a file bae can't read. A failed write keeps the choice as it
    /// was.
    pub fn set(&mut self, on: bool) -> io::Result<()> {
        replace_json_file(&self.path, &StoredRestore { restore_on_launch: on })?;
        self.saved = Ok(on);
        Ok(())
    }
}
