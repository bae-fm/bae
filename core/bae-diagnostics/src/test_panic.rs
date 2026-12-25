//! A panic at one known place, for a test that checks where a panic's report
//! says it began, and the reports the panic hook makes in a test process.

use std::sync::{Arc, OnceLock};

use bae_util::task_failure::{Bug, BugKind};

use crate::{HeardBugReports, HeardReport};

/// The line of the `panic!` in [`panics`].
pub const PANIC_LINE: u32 = line!() + 11;

/// Panics with `message`, on line [`PANIC_LINE`] of this file, at column 5.
///
/// `export_name` makes the function's symbol external, so a stack names it on
/// Windows too. Development builds have no debug info, and Microsoft's linker
/// then writes only external symbols to a program's PDB: a stack gives a
/// function with an internal symbol the name of another function. rustc makes a
/// symbol internal when only the function's own codegen unit uses it.
#[export_name = "bae_diagnostics_test_panics"]
pub fn panics(message: &str) -> ! {
    panic!("{message}")
}

/// The bug `operation` gives once [`panics`] panics in it with `message`.
pub fn bug(operation: &'static str, message: &str) -> Bug {
    Bug {
        operation,
        message: message.to_string(),
        location: Some(coven::task::SourceLocation {
            file: file!().to_string(),
            line: PANIC_LINE,
            column: 5,
        }),
        kind: BugKind::Panic,
    }
}

/// Check the summary and the stack in the hook's report of a panic from
/// [`panics`]. The stack's text includes frame addresses and omits source
/// locations, and the report's addresses include the frame of [`panics`].
pub async fn assert_report(reports: &HeardBugReports, operation: &str, message: &str) {
    let HeardReport { operation: reported_operation, detail, addresses } =
        heard_about(reports, message).await;
    assert_eq!(reported_operation, operation);
    let at = format!("{}:{PANIC_LINE}:5", file!());
    let summary = format!("{operation} panicked: {message} (at {at})");
    let stack =
        detail.strip_prefix(&summary).and_then(|rest| rest.strip_prefix("\n\n")).unwrap_or_else(
            || panic!("expected the panic summary followed by the stack, got: {detail}"),
        );
    let mut saw_frame = false;
    let mut panicked_at = None;
    for line in stack.lines().map(str::trim_start) {
        assert!(!line.starts_with("at "), "the stack exposes a frame source location: {line}");

        // Rust prints the address on the numbered line. Inlined symbols can
        // follow on unnumbered lines that share that frame's address.
        let Some((index, frame)) = line.split_once(':') else { continue };
        if index.parse::<usize>().is_err() {
            continue;
        }
        saw_frame = true;
        let address = frame.split_whitespace().next().and_then(|word| word.strip_prefix("0x"));
        let address = address
            .and_then(|hex| usize::from_str_radix(hex, 16).ok())
            .unwrap_or_else(|| panic!("expected a frame address in: {line}"));
        if frame.contains("bae_diagnostics_test_panics") {
            panicked_at = Some(address);
        }
    }
    assert!(saw_frame, "expected numbered frames in the stack: {stack}");
    let panicked_at = panicked_at
        .unwrap_or_else(|| panic!("the stack includes the original panic frame: {stack}"));
    let addresses = addresses.expect("a panic's report carries its stack's addresses");
    assert!(
        addresses.contains(&panicked_at),
        "the addresses include the original panic frame at {panicked_at:#x}: {addresses:#x?}"
    );
}

/// The crash reports the panic hook makes in this test process
/// (`report_panics`), added the first time a test asks and kept for the rest
/// of the process. Tests run side by side in one process, so a test takes
/// the reports about its own panic's message ([`report_about`],
/// [`assert_report`]).
pub fn reported_panics() -> &'static HeardBugReports {
    static REPORTS: OnceLock<Arc<HeardBugReports>> = OnceLock::new();
    REPORTS.get_or_init(|| {
        let reports = Arc::new(HeardBugReports::new());
        let _queue =
            crate::report_panics(reports.clone()).expect("start the panic reporting thread");
        reports
    })
}

/// Wait for the report about `message` in `reports`, the panic hook's
/// reports from [`reported_panics`], and take it: the test asks for
/// `reports` before its panic, which the hook reports only once added.
pub async fn report_about(reports: &HeardBugReports, message: &str) -> (String, String) {
    let HeardReport { operation, detail, .. } = heard_about(reports, message).await;
    (operation, detail)
}

async fn heard_about(reports: &HeardBugReports, message: &str) -> HeardReport {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, reports.next_report_about(message))
        .await
        .expect("the panic hook reports the panic")
}
