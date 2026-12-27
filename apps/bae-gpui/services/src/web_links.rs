//! Opening a web page in the person's browser.

use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{strings::Strings, text};
use gpui::{App, Task, Window};
use url::Url;

#[cfg(target_os = "linux")]
mod linux;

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

/// What opens a web page: [`open_website`], outside tests.
pub type OpenPage = Rc<dyn Fn(Url, &mut Window, &mut App) -> Task<Result<(), WebLinkError>>>;

/// Opens a web page from a window, which shows a failure to open it.
pub type OpenWebPage = Rc<dyn Fn(Url, &mut Window, &mut App)>;

/// Open the web page at `url`. The caller shows a failure in its own window.
pub fn open_website(url: Url, window: &mut Window, cx: &mut App) -> Task<Result<(), WebLinkError>> {
    if !matches!(url.scheme(), "http" | "https") {
        return Task::ready(Err(WebLinkError::Refused));
    }
    #[cfg(target_os = "linux")]
    return linux::open(url, window, cx);
    #[cfg(not(target_os = "linux"))]
    {
        let opened = crate::system_open::system_open(url.as_str().into(), window, cx);
        cx.spawn(async move |_| {
            opened.await.map_err(|error| {
                tracing::warn!("The system could not open a web page: {error}");
                WebLinkError::Failed
            })
        })
    }
}
