use std::sync::Arc;

use bae_util::task_failure::{caught, Bug};

use crate::test_panic::{self, reported_panics};
use crate::{Diagnostics, RecordingBugReporter};

/// A panic on a thread bae didn't spawn, such as a dependency's own, reaches
/// no catch of bae's. The panic hook reports it, once, naming no operation.
/// Sabotage: report only from catches, and nothing reports it.
#[tokio::test]
async fn a_panic_on_a_thread_bae_did_not_spawn_is_reported_once() {
    let hooked = reported_panics();
    let message = "a dependency's thread lost its socket";
    let thread = bae_util::test_spawn::thread(move || test_panic::panics(message));
    assert!(thread.join().is_err(), "the thread panicked");
    let operation = "work outside every catch";
    test_panic::assert_report(hooked, operation, message).await;
    assert!(!hooked.holds_about(message), "the panic is reported once");
}

/// A task tokio runs and catches on a thread that is inside a catch of bae's,
/// as a current-thread runtime runs a dependency's tasks under `block_on`,
/// never reaches that catch. The hook reports it, once, naming the catch the
/// thread was in.
#[tokio::test]
async fn a_panic_tokio_catches_inside_a_catch_is_reported_once() {
    let hooked = reported_panics();
    let message = "a connection's task read past its frame";
    let thread = Diagnostics::noop()
        .spawn_thread_reported(
            "bae-uploads",
            move || {
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .build()
                    .expect("build the thread's runtime");
                let task = runtime.block_on(async {
                    bae_util::test_spawn::task(async move { test_panic::panics(message) }).await
                });
                assert!(task.expect_err("the task panicked").is_panic());
            },
            |bug| panic!("the thread's own work did not panic: {bug}"),
        )
        .expect("spawn the thread");
    thread.join();
    test_panic::assert_report(hooked, "bae-uploads", message).await;
    assert!(!hooked.holds_about(message), "the panic is reported once");
}

/// A panic a catch hands back is reported once, by the hook as it began; the
/// sink the catch's owner tells of it only logs it.
#[tokio::test]
async fn a_caught_panic_is_reported_once() {
    let hooked = reported_panics();
    let message = "the queue's index ran past its end";
    let reports = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reports.clone());
    let failed = caught("follow the queue", async move { test_panic::panics(message) })
        .await
        .expect_err("the work panicked");
    assert_eq!(diagnostics.panicked(failed.clone()), failed);
    test_panic::assert_report(hooked, "follow the queue", message).await;
    assert!(!hooked.holds_about(message), "the hook reports the panic once");
    assert!(reports.reports().is_empty(), "the catch's owner doesn't report it again");
}

#[test]
fn a_report_stack_keeps_addresses_and_omits_frame_source_paths() {
    let mut detail = String::from("panic summary");
    super::append_report_stack(
        &mut detail,
        "   0: 0x1234 - example::panics\n             at /build/src/example.rs:5:3\n   1: 0x5678 - <unknown>\n",
    );
    assert_eq!(detail, "panic summary\n\n   0: 0x1234 - example::panics\n   1: 0x5678 - <unknown>");
}

/// A bug code found without a panic passes no hook, so where it lands
/// reports it.
#[test]
fn a_bug_found_without_a_panic_is_reported_where_it_lands() {
    let reports = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reports.clone());
    let found = Bug::new("release reserved names", "a name no one reserved");
    let found_on = line!() - 1;
    assert_eq!(diagnostics.panicked(found.clone()), found);
    assert_eq!(
        reports.reports(),
        [(
            "release reserved names".to_string(),
            format!(
                "release reserved names found a bug: a name no one reserved (at {}:{found_on}:17)",
                file!()
            )
        )]
    );
}
