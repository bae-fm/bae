//! What a place that logs or reports a failure says of it and gets back to show.

use std::sync::Arc;

use bae_gpui::diagnostics::log_failure;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeErrorDetails, LocalizedFailure},
    diagnostics::BugReports,
    BridgeError, BridgeErrorCategory, BridgeOpenError, RecordingBugReporter,
};
use bae_gpui_test_support::logged;

use crate::test_strings::english;

#[test]
fn failure_logs_an_error() {
    let strings = english();
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "no such table: albums");

    let (shown, events) = logged(|| error.failure("rename failed", &strings));

    assert_eq!(shown, error.display_error(&strings));
    assert_eq!(events, [format!("ERROR message=rename failed;error={error:?};")]);
}

#[test]
fn nothing_to_show_logs_no_error() {
    assert_shows_nothing_and_logs_no_error(BridgeError::Cancelled);
}

#[test]
fn a_closed_librarys_call_logs_no_error() {
    assert_shows_nothing_and_logs_no_error(BridgeError::ShuttingDown);
}

fn assert_shows_nothing_and_logs_no_error(error: BridgeError) {
    let strings = english();

    let (shown, events) = logged(|| error.failure("rename failed", &strings));

    assert_eq!(shown, None);
    let line = format!("DEBUG message=rename failed, with nothing to show;error={error:?};");
    assert_eq!(events, [line]);
}

/// The desktop's own log of a failed operation asks too, a failed open's error included.
#[test]
fn a_failed_open_that_the_close_ended_logs_no_error() {
    let open = BridgeOpenError::Failed { error: BridgeError::ShuttingDown };

    let ((), events) = logged(|| log_failure("open failed", &open));

    let line = format!("DEBUG message=open failed, with nothing to show;error={open:?};");
    assert_eq!(events, [line]);
}

#[test]
fn a_failure_is_reported_as_a_bug_and_shown() {
    let strings = english();
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "no such table: albums");
    let reporter = Arc::new(RecordingBugReporter::default());

    let bugs = BugReports::new(reporter.clone());
    let shown = bugs.report_failure_as_bug("rename", "Renaming failed", &error, &strings);

    assert_eq!(shown, error.display_error(&strings));
    let operations: Vec<_> =
        reporter.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(operations, ["rename"]);
}

#[test]
fn nothing_to_show_reports_no_bug() {
    assert_shows_nothing_and_reports_no_bug(BridgeError::Cancelled);
}

#[test]
fn a_closed_librarys_call_reports_no_bug() {
    assert_shows_nothing_and_reports_no_bug(BridgeError::ShuttingDown);
}

fn assert_shows_nothing_and_reports_no_bug(error: BridgeError) {
    let strings = english();
    let reporter = Arc::new(RecordingBugReporter::default());
    let bugs = BugReports::new(reporter.clone());

    let (shown, events) =
        logged(|| bugs.report_failure_as_bug("rename", "Renaming failed", &error, &strings));

    assert_eq!(shown, None);
    assert!(reporter.reports().is_empty(), "{:?}", reporter.reports());
    let line = format!("DEBUG message=rename failed, with nothing to show;error={error:?};");
    assert_eq!(events, [line]);
}
