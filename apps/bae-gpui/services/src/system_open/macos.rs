use std::{ffi::OsString, process::Command};

use gpui::{App, AppContext as _, Task, Window};

/// Opens `target`, or answers why macOS refused it.
pub(crate) fn system_open(
    target: OsString,
    _window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), String>> {
    // `open` exits once the system has taken the target or refused it.
    cx.background_spawn(async move {
        let output = Command::new("/usr/bin/open")
            .arg(target)
            .output()
            .map_err(|error| error.to_string())?;
        if output.status.success() {
            Ok(())
        } else {
            let said = String::from_utf8_lossy(&output.stderr);
            Err(format!("{}: {}", output.status, said.trim()))
        }
    })
}
