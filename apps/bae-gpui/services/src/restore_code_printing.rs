//! Printing the restore code's page through the system's print dialog: Win32's on Windows and
//! the desktop's print portal on Linux. The page is laid out in memory, and bae writes no file of
//! it.

use std::{borrow::Cow, future::Future, rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::StorageAccountWords,
    diagnostics::{warn_restore_code_print, AppBug, BugReports},
    strings::{DesktopTimeZone, Strings},
    text, BridgeStorageLocation,
};
use bae_gpui_bae_kit_views::{PageWords, RestoreCodePage};
use gpui::{App, AsyncWindowContext, Task, Window};

#[cfg(target_os = "linux")]
pub mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
use linux as platform;
#[cfg(target_os = "windows")]
use windows as platform;

/// How a request to print ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreCodePrintAnswer {
    Printed,
    Cancelled,
}

/// Why the page did not print, with the system's reason.
#[derive(Debug, PartialEq, Eq)]
pub enum RestoreCodePrintError {
    /// The desktop has no print service to ask.
    NoPrintService(String),
    Failed(String),
}

impl RestoreCodePrintError {
    pub fn message(&self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::NoPrintService(_) => text!(strings, Core, "ui.gpui.print.unavailable"),
            Self::Failed(_) => text!(strings, Core, "ui.gpui.print.failed"),
        }
    }
}

/// A system's print dialog and the printing of what the person chose in it.
pub trait PrintSystem: 'static {
    /// What the person chose in the dialog, ready to take one job.
    type Job;

    /// Opens the print dialog over the window. `None` when the person cancels it.
    fn choose(
        &self,
        job_name: &str,
        cx: &mut AsyncWindowContext,
    ) -> impl Future<Output = Result<Option<Self::Job>, RestoreCodePrintError>>;

    /// Sends the page to what the person chose, as one job.
    fn print(
        &self,
        job: Self::Job,
        job_name: &str,
        page: &RestoreCodePage,
    ) -> impl Future<Output = Result<RestoreCodePrintAnswer, RestoreCodePrintError>>;
}

/// The print dialog of Windows or of the Linux desktop.
pub struct SystemPrinting;

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl PrintSystem for SystemPrinting {
    type Job = platform::Job;

    async fn choose(
        &self,
        job_name: &str,
        cx: &mut AsyncWindowContext,
    ) -> Result<Option<Self::Job>, RestoreCodePrintError> {
        platform::choose(job_name, cx).await
    }

    async fn print(
        &self,
        job: Self::Job,
        job_name: &str,
        page: &RestoreCodePage,
    ) -> Result<RestoreCodePrintAnswer, RestoreCodePrintError> {
        platform::print(job, job_name, page).await
    }
}

// The app also builds on a Mac, for hand testing, where it has no print dialog.
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
impl PrintSystem for SystemPrinting {
    type Job = std::convert::Infallible;

    async fn choose(
        &self,
        _job_name: &str,
        _cx: &mut AsyncWindowContext,
    ) -> Result<Option<Self::Job>, RestoreCodePrintError> {
        Err(RestoreCodePrintError::NoPrintService("Printing needs Windows or Linux".into()))
    }

    async fn print(
        &self,
        job: Self::Job,
        _job_name: &str,
        _page: &RestoreCodePage,
    ) -> Result<RestoreCodePrintAnswer, RestoreCodePrintError> {
        match job {}
    }
}

/// Prints the restore code's page.
pub struct RestoreCodePrinting<P = SystemPrinting> {
    system: Rc<P>,
    bugs: BugReports,
}

impl RestoreCodePrinting {
    pub fn system(bugs: BugReports) -> Self {
        Self::new(SystemPrinting, bugs)
    }
}

impl<P: PrintSystem> RestoreCodePrinting<P> {
    pub fn new(system: P, bugs: BugReports) -> Self {
        Self { system: Rc::new(system), bugs }
    }

    /// Opens the print dialog over `window` and prints the page of `code`, given in groups of
    /// four, of a library stored at `location`, dated in `zone`, the device's time zone.
    /// Dropping the task drops a request that the dialog has not answered, and the page with it:
    /// the caller keeps the task in a view of `window`, so that closing the window drops it. A
    /// dialog that answers after the window closed prints nothing.
    pub fn print(
        &self,
        code: &str,
        location: &BridgeStorageLocation,
        zone: Option<&DesktopTimeZone>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<Result<RestoreCodePrintAnswer, RestoreCodePrintError>> {
        let location = location.account_line(strings);
        let words = PageWords::new(code, &location, SystemTime::now(), zone, strings);
        let page = match RestoreCodePage::new(&words, strings) {
            Ok(page) => page,
            Err(reason) => {
                let bug =
                    AppBug::with_local_detail("Laying out the restore code's page failed", &reason);
                self.bugs.report("print the restore code", bug);
                return Task::ready(Err(RestoreCodePrintError::Failed(reason)));
            }
        };
        if let Err(reason) = &page.qr {
            let bug = AppBug::with_local_detail("Making the restore code's QR code failed", reason);
            self.bugs.report("print the restore code", bug);
        }
        let job_name = words.title;
        let system = self.system.clone();
        window.spawn(cx, async move |cx| {
            let printed = async {
                let Some(job) = system.choose(&job_name, cx).await? else {
                    return Ok(RestoreCodePrintAnswer::Cancelled);
                };
                // A closed window drops the request.
                if cx.update(|_, _| ()).is_err() {
                    return Ok(RestoreCodePrintAnswer::Cancelled);
                }
                system.print(job, &job_name, &page).await
            };
            printed.await.inspect_err(|error| warn_restore_code_print(&format!("{error:?}")))
        })
    }
}
