//! What core hands a bug to: the platform's crash reporter, and the reporters
//! that keep what they are handed for tests.

#[cfg(any(test, feature = "test-utils"))]
use std::collections::VecDeque;

use crate::ErrorFields;

/// The platform's crash reporter, as core reports a bug to it: one non-fatal
/// event naming the operation that broke, with the fields of its error.
pub trait BugReporter: Send + Sync {
    /// Report a bug with a `detail` that may leave the device and `fields`,
    /// which have no text of the error's.
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields);

    /// A bug whose text is for this device alone, so the reporter is told a
    /// fixed description in its place, with the error's `fields`.
    fn report_private(&self, operation: &'static str, _local_detail: &str, fields: &ErrorFields) {
        self.report(operation, "An internal operation failed", fields);
    }

    /// A panic, with the location and stack that the hook captured on the
    /// panicking thread. A reporter that uploads sends
    /// [`PanicDetails::upload_description`], not the panic's own text.
    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>);
}

/// A panic's local message and the fields a reporter can send separately.
pub struct PanicDetails<'a> {
    pub local_detail: &'a str,
    pub location: Option<(&'a str, u32, u32)>,
    /// The panicking thread's stack as text, with the names this process can
    /// give its frames.
    pub stack: &'a str,
    /// The instruction addresses of the same stack ([`stack_addresses`]).
    pub addresses: &'a [usize],
}

impl PanicDetails<'_> {
    /// The description of the panic that may leave the device: where it
    /// began.
    pub fn upload_description(&self) -> String {
        match self.location {
            Some((file, line, column)) => {
                format!("The operation panicked at {file}:{line}:{column}")
            }
            None => "The operation panicked".to_owned(),
        }
    }
}

/// A bug reporter that keeps every report, with the full text of an error and
/// its fields, for a test asserting that a broken guarantee reached the crash
/// reporter.
#[cfg(any(test, feature = "recording-bug-reporter"))]
#[derive(Default)]
pub struct RecordingBugReporter {
    reports: std::sync::Mutex<Vec<(String, String, ErrorFields)>>,
    /// Told of each report as it is kept.
    #[cfg(any(test, feature = "test-utils"))]
    notice: tokio::sync::Notify,
}

#[cfg(any(test, feature = "recording-bug-reporter"))]
impl RecordingBugReporter {
    /// Every `(operation, detail)` reported so far, in order.
    pub fn reports(&self) -> Vec<(String, String)> {
        let reports = self.reports.lock().expect("bug reports mutex poisoned");
        reports.iter().map(|(operation, detail, _)| (operation.clone(), detail.clone())).collect()
    }

    /// The fields of each report in [`Self::reports`], in the same order.
    pub fn report_fields(&self) -> Vec<ErrorFields> {
        let reports = self.reports.lock().expect("bug reports mutex poisoned");
        reports.iter().map(|(_, _, fields)| fields.clone()).collect()
    }

    /// Resolves once a report whose detail holds `text` is kept: for a test
    /// whose bug is reported after the call it made returned.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn reported_about(&self, text: &str) {
        let heard = async {
            loop {
                let notified = self.notice.notified();
                if self.reports().iter().any(|(_, detail)| detail.contains(text)) {
                    return;
                }
                notified.await;
            }
        };
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, heard)
            .await
            .expect("the bug is reported");
    }
}

#[cfg(any(test, feature = "recording-bug-reporter"))]
impl BugReporter for RecordingBugReporter {
    fn report(&self, operation: &str, detail: &str, fields: &ErrorFields) {
        self.reports.lock().expect("bug reports mutex poisoned").push((
            operation.to_string(),
            detail.to_string(),
            fields.clone(),
        ));
        #[cfg(any(test, feature = "test-utils"))]
        self.notice.notify_waiters();
    }

    fn report_private(&self, operation: &'static str, detail: &str, fields: &ErrorFields) {
        self.report(operation, detail, fields);
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

/// A report that [`HeardBugReports`] heard.
#[cfg(any(test, feature = "test-utils"))]
pub(crate) struct HeardReport {
    pub(crate) operation: String,
    pub(crate) detail: String,
    /// The addresses of a panic's stack, and `None` for another bug.
    pub(crate) addresses: Option<Vec<usize>>,
}

/// A bug reporter a test waits on for its next report: for a test whose bug
/// is reported after the call it made returned, by work its caller stopped
/// waiting for.
#[cfg(any(test, feature = "test-utils"))]
pub struct HeardBugReports {
    heard: std::sync::Mutex<VecDeque<HeardReport>>,
    /// Told of each report as it is heard.
    notice: tokio::sync::Notify,
}

#[cfg(any(test, feature = "test-utils"))]
impl HeardBugReports {
    /// A reporter that has heard nothing.
    pub fn new() -> Self {
        Self { heard: std::sync::Mutex::new(VecDeque::new()), notice: tokio::sync::Notify::new() }
    }

    /// Whether every report heard so far has been taken.
    pub fn all_taken(&self) -> bool {
        self.heard.lock().expect("bug reports mutex poisoned").is_empty()
    }

    /// Wait for the first report not yet taken whose detail holds `text`,
    /// and take it, leaving the rest: for a test that shares the reporter
    /// with the tests running beside it, as the panic hook's is.
    pub(crate) async fn next_report_about(&self, text: &str) -> HeardReport {
        loop {
            let notified = self.notice.notified();
            {
                let mut heard = self.heard.lock().expect("bug reports mutex poisoned");
                if let Some(at) = heard.iter().position(|report| report.detail.contains(text)) {
                    return heard.remove(at).expect("the position is in the queue");
                }
            }
            notified.await;
        }
    }

    fn hear(&self, operation: &str, detail: String, addresses: Option<Vec<usize>>) {
        self.heard.lock().expect("bug reports mutex poisoned").push_back(HeardReport {
            operation: operation.to_string(),
            detail,
            addresses,
        });
        self.notice.notify_waiters();
    }

    /// Whether a report not yet taken holds `text` in its detail.
    pub fn holds_about(&self, text: &str) -> bool {
        self.heard
            .lock()
            .expect("bug reports mutex poisoned")
            .iter()
            .any(|report| report.detail.contains(text))
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl BugReporter for HeardBugReports {
    fn report(&self, operation: &str, detail: &str, _fields: &ErrorFields) {
        self.hear(operation, detail.to_string(), None);
    }

    fn report_private(&self, operation: &'static str, detail: &str, fields: &ErrorFields) {
        self.report(operation, detail, fields);
    }

    /// Hears the panic's message and stack, which a test tells panics apart by.
    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        let text = format!("{}\n\n{}", panic.local_detail, panic.stack);
        self.hear(operation, text, Some(panic.addresses.to_vec()));
    }
}
