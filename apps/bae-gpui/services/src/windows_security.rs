//! Opening the page of the Windows Security app where a person allows an app through the firewall.

use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{diagnostics::BugReports, strings::Strings, text};
use gpui::{App, Task, Window};

/// Windows did not open the Windows Security app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowsSecurityNotOpened;

impl WindowsSecurityNotOpened {
    pub fn message(self, strings: &Strings) -> Cow<'static, str> {
        text!(strings, Core, "ui.gpui.settings.kept_here.windows_security_did_not_open")
    }
}

/// What opens the firewall's page of Windows Security: [`windows_security_opener`], outside tests.
pub type OpenWindowsSecurity =
    Rc<dyn Fn(&mut Window, &mut App) -> Task<Result<(), WindowsSecurityNotOpened>>>;

/// Opens the firewall's page of Windows Security. The caller shows a failure in its own window.
/// `bugs` hears of a press on a system that has no such page.
pub fn windows_security_opener(bugs: &BugReports) -> OpenWindowsSecurity {
    let bugs = bugs.clone();
    Rc::new(move |window, cx| open_windows_security(&bugs, window, cx))
}

#[cfg(target_os = "windows")]
fn open_windows_security(
    _bugs: &BugReports,
    window: &mut Window,
    cx: &mut App,
) -> Task<Result<(), WindowsSecurityNotOpened>> {
    let opened = crate::system_open::system_open("windowsdefender://network".into(), window, cx);
    cx.spawn(async move |_| {
        opened.await.map_err(|error| {
            tracing::warn!("Windows could not open Windows Security: {error}");
            WindowsSecurityNotOpened
        })
    })
}

/// Core says that a firewall blocks bae on Windows alone, so no other build offers the page.
#[cfg(not(target_os = "windows"))]
fn open_windows_security(
    bugs: &BugReports,
    _window: &mut Window,
    _cx: &mut App,
) -> Task<Result<(), WindowsSecurityNotOpened>> {
    bugs.report("Open Windows Security", "the system has no Windows Security");
    Task::ready(Err(WindowsSecurityNotOpened))
}
