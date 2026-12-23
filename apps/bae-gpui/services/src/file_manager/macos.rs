use std::{path::PathBuf, process::Command};

use gpui::{App, AppContext as _, Task, Window};

use super::FileManagerError;

pub(super) fn show(
    folder: PathBuf,
    _window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), FileManagerError>> {
    // `open -R` selects the folder in Finder and exits once Finder has taken it or refused it.
    cx.background_spawn(async move {
        let failed = |error: &dyn std::fmt::Display| {
            tracing::warn!("macOS could not show a folder in Finder: {error}");
            FileManagerError::Failed
        };
        let output = Command::new("/usr/bin/open")
            .arg("-R")
            .arg(&folder)
            .output()
            .map_err(|error| failed(&error))?;
        if output.status.success() {
            Ok(())
        } else {
            let said = String::from_utf8_lossy(&output.stderr);
            Err(failed(&format!("{}: {}", output.status, said.trim())))
        }
    })
}
