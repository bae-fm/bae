//! How a library close ends when it fails or panics.

use std::sync::{Arc, Mutex};

use super::{Session, SessionState};

/// A library no test asks for its standing.
struct Unasked;

impl crate::OpenStanding for Unasked {
    fn standing(
        self: Arc<Self>,
    ) -> std::pin::Pin<
        Box<
            dyn std::future::Future<
                    Output = Result<
                        bae_bridge_shared::BridgeLibraryStanding,
                        bae_bridge_shared::BridgeError,
                    >,
                > + Send,
        >,
    > {
        unreachable!("no test asks this library for its standing")
    }
}

fn store() -> coven::StoreId {
    coven::StoreId("00000000-0000-0000-0000-000000000001".parse().expect("a store id"))
}

/// A session open on a runtime of its own, in `sessions`' record of open
/// libraries.
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn open_session(sessions: &Arc<crate::host::LibrarySessions>) -> Session {
    Session(Mutex::new(SessionState::Open {
        runtime: tokio::runtime::Runtime::new().expect("build the session's runtime"),
        record: sessions.open(store(), Arc::new(Unasked)),
    }))
}

/// A close that breaks its guarantee partway, panicking with `message`.
async fn panicking_close(message: &'static str) -> super::Closing {
    if true {
        panic!("{message}");
    }
    Ok(())
}

/// A reporter that keeps what it is told, and the record.
fn reporting() -> (bae_diagnostics::Diagnostics, Arc<bae_diagnostics::RecordingBugReporter>) {
    let reports = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    (bae_diagnostics::Diagnostics::noop().reporting_bugs_to(reports.clone()), reports)
}

/// Released on a runtime thread, the close runs on a thread of its own; its
/// panic is caught there and reported once, by the panic hook, so the open
/// that later waits for that close is not failed by it.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_released_close_that_panics_on_its_thread_is_reported_not_raised_into_the_next_open() {
    let hooked = bae_diagnostics::test_panic::reported_panics();
    let message = "the close on its own thread broke its guarantee";
    let sessions = crate::host::LibrarySessions::new();
    let session = open_session(&sessions);
    let (diagnostics, reports) = reporting();
    let caller = tokio::runtime::Runtime::new().expect("build the caller's runtime");

    caller.block_on(async {
        session.end_released(panicking_close(message), &diagnostics);
    });

    assert!(
        caller.block_on(sessions.open_standing(store())).is_none(),
        "the closing library left the record"
    );
    sessions.wait(store());

    let (operation, _) =
        caller.block_on(bae_diagnostics::test_panic::report_about(hooked, message));
    assert_eq!(operation, super::CLOSE_RELEASED);
    assert!(!hooked.holds_about(message), "the panic is reported once");
    assert_eq!(reports.reports(), Vec::new());
}

/// Released off any runtime, the close runs inside the handle's `Drop`; its
/// panic is caught there and reported once, by the panic hook, never
/// unwinding out of the `Drop`.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "test code: the runtime it builds ends with the test"
)]
fn a_released_close_that_panics_inline_is_reported_not_unwound() {
    let hooked = bae_diagnostics::test_panic::reported_panics();
    let message = "the close inside the drop broke its guarantee";
    let sessions = crate::host::LibrarySessions::new();
    let session = open_session(&sessions);
    let (diagnostics, reports) = reporting();

    session.end_released(panicking_close(message), &diagnostics);

    let (operation, _) = tokio::runtime::Runtime::new()
        .expect("build a runtime to wait on")
        .block_on(bae_diagnostics::test_panic::report_about(hooked, message));
    assert_eq!(operation, super::CLOSE_RELEASED);
    assert!(!hooked.holds_about(message), "the panic is reported once");
    assert_eq!(reports.reports(), Vec::new());
}

/// A close the app asked for that fails reports its error as a bug, since
/// the library closed all the same, and still hands it to the caller.
#[test]
fn a_close_that_fails_is_reported_as_a_bug_and_returned() {
    let sessions = crate::host::LibrarySessions::new();
    let session = open_session(&sessions);
    let (diagnostics, reports) = reporting();

    let closed = session.end(
        async { Err(bae_app_base::LibraryError::Internal("the store did not close".to_string())) },
        &diagnostics,
    );

    assert!(closed.is_err(), "the caller hears the failure");
    let reported = reports.reports();
    assert_eq!(reported.len(), 1, "the failure is reported once: {reported:?}");
    assert_eq!(reported[0].0, super::CLOSE);
    assert!(reported[0].1.contains("the store did not close"), "{reported:?}");
}

/// Closing a session that already ended is a bug of the caller's, reported
/// as one and handed back.
#[test]
fn a_second_close_is_reported_as_a_bug_and_returned() {
    let sessions = crate::host::LibrarySessions::new();
    let session = open_session(&sessions);
    let (diagnostics, reports) = reporting();
    session.end(async { Ok(()) }, &diagnostics).expect("the first close passes");

    let closed = session.end(async { Ok(()) }, &diagnostics);

    assert!(closed.is_err(), "the caller hears the failure");
    let reported = reports.reports();
    assert_eq!(reported.len(), 1, "the second close is reported once: {reported:?}");
    assert_eq!(reported[0].0, super::CLOSE);
    assert!(reported[0].1.contains("already closed"), "{reported:?}");
}
