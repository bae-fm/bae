use std::process::Command;

use gpui::{App, AppContext as _, Task, Window};
use url::Url;

use super::WebLinkError;

pub(super) fn open(url: Url, _window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    // `open` exits once the system has taken the address or refused it.
    cx.background_spawn(async move {
        let failed = |error: &dyn std::fmt::Display| {
            tracing::warn!("macOS could not open a web page: {error}");
            WebLinkError::Failed
        };
        let output = Command::new("/usr/bin/open")
            .arg(url.as_str())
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
