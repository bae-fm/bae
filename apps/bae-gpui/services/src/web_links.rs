//! Opening a web page in the person's browser.

use std::borrow::Cow;

use bae_gpui_bae_kit::{strings::Strings, text};
use gpui::{App, Task, Window};
use url::Url;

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

/// Why a web page did not open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebLinkError {
    /// Only web addresses open: another scheme can start a program.
    Refused,
    /// The system could not start the browser.
    Failed,
}

impl WebLinkError {
    pub fn message(&self, strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.gpui.web_link.failed")
    }
}

/// Open the web page at `url`. The caller shows a failure in its own window.
pub fn open_website(url: Url, window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    if !matches!(url.scheme(), "http" | "https") {
        return Task::ready(Err(WebLinkError::Refused));
    }
    platform::open(url, window, cx)
}
