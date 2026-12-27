use std::sync::Arc;

use super::*;
use crate::test_panic::{self, reported_panics};
use crate::RecordingBugReporter;

#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
fn tasks() -> (OwnedTasks, Arc<RecordingBugReporter>) {
    let reports = Arc::new(RecordingBugReporter::default());
    let diagnostics = Diagnostics::noop().reporting_bugs_to(reports.clone());
    let tasks =
        OwnedTasks::new(diagnostics, tokio::runtime::Handle::current(), CancellationToken::new());
    (tasks, reports)
}

/// Tracked work that panics hands its end the panic, which the hook
/// reported and nothing reports again, and leaves the owner able to close.
#[tokio::test]
async fn tracked_work_that_panics_ends_with_its_bug_and_lets_the_owner_close() {
    let hooked = reported_panics();
    let message = "the operation broke";
    let (tasks, reports) = tasks();

    let ended = tasks
        .run_tracked(
            "test operation",
            |_closing| async move { test_panic::panics(message) },
            |ended: Result<(), Bug>| ended,
        )
        .await
        .expect("an open owner runs the work to its end");

    assert_eq!(ended, Err(test_panic::bug("test operation", message)));
    test_panic::assert_report(hooked, "test operation", message).await;
    assert!(reports.reports().is_empty(), "{:?}", reports.reports());
    tasks.close().await;
}

/// Closing cancels tracked work's token, waits for the work to end, and
/// refuses work asked after it began.
#[tokio::test]
async fn close_waits_for_tracked_work_and_refuses_new_work() {
    let (tasks, _reports) = tasks();
    let (admitted, admission) = tokio::sync::oneshot::channel();
    let (entered, reached) = tokio::sync::oneshot::channel();
    let (release, released) = tokio::sync::oneshot::channel::<()>();
    let running = tasks.clone();
    let operation = bae_util::test_spawn::task(async move {
        running
            .run_tracked(
                "rollback test",
                move |closing| async move {
                    admitted.send(()).unwrap();
                    closing.cancelled().await;
                    entered.send(()).unwrap();
                    released.await.unwrap();
                    "rolled back"
                },
                |ended| ended.unwrap(),
            )
            .await
    });
    admission.await.unwrap();
    let closing = tasks.clone();
    let close = bae_util::test_spawn::task(async move { closing.close().await });
    reached.await.unwrap();

    assert!(matches!(
        tasks.run_tracked("late operation", |_| async {}, |_| ()).await,
        Err(TrackedRunError::Closed(TasksClosed("late operation")))
    ));
    assert!(!close.is_finished(), "close waits for the rollback");
    release.send(()).unwrap();
    assert_eq!(operation.await.unwrap().unwrap(), "rolled back");
    close.await.unwrap();
}

/// A supervised task asked of a closed owner starts nothing, and the
/// caller hears so.
#[tokio::test]
async fn a_closed_owner_starts_no_supervised_task() {
    let (tasks, _reports) = tasks();
    tasks.close().await;
    assert_eq!(
        tasks.spawn_supervised("startup sync attachment", async {}, |_| {}),
        Err(TasksClosed("startup sync attachment"))
    );
}

/// Closing cancels a run-to-end task's stop token and waits for the task,
/// dropping none of what it does after the token.
#[tokio::test]
async fn close_waits_for_a_task_that_runs_to_its_end() {
    let (tasks, _reports) = tasks();
    let (ended, end) = tokio::sync::oneshot::channel();
    let stop = tasks.stop_token();
    tasks
        .spawn_to_end(
            "a write",
            async move {
                stop.cancelled().await;
                tokio::task::yield_now().await;
                ended.send(()).unwrap();
            },
            |_| {},
        )
        .unwrap();

    tasks.close().await;

    end.await.expect("the task ran to its end");
    assert!(tasks.stop_token().is_cancelled(), "a closed owner's work is told to stop");
}
