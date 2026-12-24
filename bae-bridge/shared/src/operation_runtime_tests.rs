use std::future::pending;
use std::sync::{mpsc, Arc};

use bae_diagnostics::RecordingBugReporter;
use bae_store::live_query::UndeliveredChanges;
use bae_store::live_results::LiveResults;
use tokio::sync::oneshot;

use super::*;
use crate::test_queries::AnswersOnce;
use bae_util::test_channels::HANG_GUARD;

struct DropSignal(Option<oneshot::Sender<()>>);

impl Drop for DropSignal {
    fn drop(&mut self) {
        if let Some(sender) = self.0.take() {
            sender.send(()).expect("test observes the owned task being dropped");
        }
    }
}

fn owned_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("owned-operation-test")
        .thread_stack_size(16 * 1024 * 1024)
        .enable_all()
        .build()
        .expect("build owned runtime")
}

/// Operations on `owned` whose panics reach the returned reporter.
fn reporting_operations(
    owned: &tokio::runtime::Runtime,
) -> (OperationRuntime, Arc<RecordingBugReporter>) {
    let bugs = Arc::new(RecordingBugReporter::default());
    let operations = OperationRuntime::new(
        owned.handle().clone(),
        Diagnostics::noop().reporting_bugs_to(bugs.clone()),
    );
    (operations, bugs)
}

#[test]
fn run_constructs_and_polls_on_the_owned_runtime() {
    let owned = owned_runtime();
    let operations = OperationRuntime::new(owned.handle().clone(), Diagnostics::noop());
    let (result_tx, result_rx) = mpsc::sync_channel(1);

    bae_util::test_spawn::thread_with(
        std::thread::Builder::new()
            .name("foreign-operation-test".to_string())
            .stack_size(544 * 1024),
        move || {
            let caller = std::thread::current().id();
            let result = owned.block_on(operations.run("test operation", move || {
                let constructed = std::thread::current().id();
                async move {
                    let polled = std::thread::current().id();
                    Ok((caller, constructed, polled))
                }
            }));
            result_tx.send(result).expect("return test result");
        },
    )
    .expect("spawn foreign caller")
    .join()
    .expect("foreign caller does not panic");

    let (caller, constructed, polled) =
        result_rx.recv().expect("receive test result").expect("owned operation succeeds");
    assert_ne!(caller, constructed);
    assert_eq!(constructed, polled);
}

/// A call of the app's counts as a change on its way from when it is made
/// until it returns; other work on the runtime counts nothing.
#[test]
fn a_call_counts_until_it_returns() {
    let owned = owned_runtime();
    owned.block_on(async {
        let changes = UndeliveredChanges::new(coven::task::HeardBugs::shared());
        let operations = OperationRuntime::new(owned.handle().clone(), Diagnostics::noop())
            .with_changes(changes.clone());
        let (finish, finished) = oneshot::channel::<()>();
        let (started, starting) = oneshot::channel::<()>();
        let mut call = std::pin::pin!(operations.clone().call("test call", move || async move {
            started.send(()).expect("the test waits for the call");
            finished.await.expect("the test lets the call finish");
            Ok(())
        }));
        tokio::select! {
            biased;
            _ = &mut call => panic!("the call waits to finish"),
            started = starting => started.expect("the call starts"),
        }
        assert_eq!(changes.count(), 1);

        finish.send(()).expect("the call still waits");
        tokio::time::timeout(HANG_GUARD, call)
            .await
            .expect("the call returns")
            .expect("the call succeeds");
        assert_eq!(changes.count(), 0);

        let counted = changes.clone();
        operations
            .run("test read", move || async move { Ok(counted.count()) })
            .await
            .map(|during| assert_eq!(during, 0))
            .expect("the read succeeds");
    });
}

#[tokio::test]
async fn dropping_run_aborts_the_owned_task() {
    let owned = owned_runtime();
    let operations = OperationRuntime::new(owned.handle().clone(), Diagnostics::noop());
    let (started_tx, started_rx) = oneshot::channel();
    let (dropped_tx, dropped_rx) = oneshot::channel();

    let caller = bae_util::test_spawn::task(operations.run("test operation", move || async move {
        let _drop_signal = DropSignal(Some(dropped_tx));
        started_tx.send(()).expect("test receives task start");
        pending::<Result<(), BridgeError>>().await
    }));
    started_rx.await.expect("owned task starts");
    caller.abort();

    tokio::time::timeout(HANG_GUARD, dropped_rx)
        .await
        .expect("cancellation aborts the owned task")
        .expect("owned task holds the drop signal");
    owned.shutdown_background();
}

#[tokio::test]
async fn dropping_run_to_completion_keeps_the_owned_task_alive() {
    let owned = owned_runtime();
    let operations = OperationRuntime::new(owned.handle().clone(), Diagnostics::noop());
    let (started_tx, started_rx) = oneshot::channel();
    let (continue_tx, continue_rx) = oneshot::channel();
    let (completed_tx, completed_rx) = oneshot::channel();

    let caller = bae_util::test_spawn::task(operations.run_to_completion(
        (),
        "test persistent operation",
        move || async move {
            started_tx.send(()).expect("test receives task start");
            continue_rx.await.expect("test releases operation");
            completed_tx.send(()).expect("test observes completion");
            Ok(())
        },
    ));
    started_rx.await.expect("owned task starts");
    caller.abort();
    continue_tx.send(()).expect("release owned operation");
    tokio::time::timeout(HANG_GUARD, completed_rx)
        .await
        .expect("owned operation completes after caller disappears")
        .expect("completion signal remains connected");
    owned.shutdown_background();
}

/// A panic in an operation fails it with the internal error the host
/// shows as "Something went wrong", and the operation doesn't report it
/// again: the panic hook reported it.
#[tokio::test]
async fn a_panicking_operation_fails_as_internal() {
    let owned = owned_runtime();
    let (operations, bugs) = reporting_operations(&owned);

    let result = operations
        .run("test operation", || async {
            if true {
                panic!("the operation broke its guarantee");
            }
            Ok(())
        })
        .await;

    let error = result.expect_err("a panicked operation fails");
    assert!(
        matches!(
            error,
            BridgeError::Diagnostic { category: crate::BridgeErrorCategory::Internal, .. }
        ),
        "{error:?}"
    );
    assert_eq!(bugs.reports(), Vec::new());
    owned.shutdown_background();
}

/// An operation the runtime drops as it shuts down fails as `ShuttingDown`,
/// a case of its own, so a reader of a stream ends on it by type.
#[tokio::test]
async fn an_operation_dropped_by_a_shutting_down_runtime_fails_as_shutting_down() {
    let owned = owned_runtime();
    let operations = OperationRuntime::new(owned.handle().clone(), Diagnostics::noop());
    let (started_tx, started_rx) = oneshot::channel();

    let caller = bae_util::test_spawn::task(operations.run("test operation", move || async move {
        started_tx.send(()).expect("test receives task start");
        pending::<Result<(), BridgeError>>().await
    }));
    started_rx.await.expect("owned task starts");
    owned.shutdown_background();

    let result = tokio::time::timeout(HANG_GUARD, caller)
        .await
        .expect("the dropped operation answers")
        .expect("the caller task runs to its end");
    assert!(matches!(result, Err(BridgeError::ShuttingDown)), "{result:?}");
}

/// A lifecycle operation that panics after its caller left runs on, and its
/// panic is reported once, by the panic hook, naming the operation.
#[tokio::test]
async fn a_persistent_operation_panicking_after_its_caller_left_is_reported() {
    let hooked = bae_diagnostics::test_panic::reported_panics();
    let message = "the lifecycle operation broke its guarantee";
    let owned = owned_runtime();
    let reports = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let operations = OperationRuntime::new(
        owned.handle().clone(),
        Diagnostics::noop().reporting_bugs_to(reports.clone()),
    );
    let (started_tx, started_rx) = oneshot::channel();
    let (continue_tx, continue_rx) = oneshot::channel::<()>();

    let caller = bae_util::test_spawn::task(operations.run_to_completion(
        (),
        "test persistent operation",
        move || async move {
            started_tx.send(()).expect("test receives task start");
            continue_rx.await.expect("test releases operation");
            if true {
                panic!("{message}");
            }
            Ok(())
        },
    ));
    started_rx.await.expect("owned task starts");
    caller.abort();
    continue_tx.send(()).expect("release owned operation");

    let (operation, _) = bae_diagnostics::test_panic::report_about(hooked, message).await;
    assert_eq!(operation, "test persistent operation");
    assert!(!hooked.holds_about(message), "the panic is reported once");
    assert_eq!(reports.reports(), Vec::new());
    owned.shutdown_background();
}

/// A save that has waited long for a read logs the call and the screen read it
/// waits for, keeps waiting, and logs how long it waited once it returns.
#[test]
fn a_save_that_waits_long_logs_the_read_it_waits_for() {
    // The clock is paused, so a sleep passes as soon as each task is idle.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .start_paused(true)
        .build()
        .expect("build a paused runtime");
    let logs = bae_util::test_logs::capture_warn_logs(|| {
        runtime.block_on(async {
            let changes = UndeliveredChanges::new(coven::task::HeardBugs::shared());
            let mut results = LiveResults::new(
                AnswersOnce(Some(1)),
                coven::task::HeardBugs::shared(),
                changes.clone(),
            );
            results.delivery().hand_to_app_as("StuckSubscription");
            // The reader takes the value and never asks past it.
            let taken = results.next_counted().await.expect("the query answers once");
            let operations = OperationRuntime::new(runtime.handle().clone(), Diagnostics::noop())
                .with_changes(changes.clone());
            let save =
                bae_util::test_spawn::task(operations.save("test save", || async { Ok(()) }));

            tokio::time::sleep(SAVE_WAIT_LOGGED_AFTER * 2).await;
            assert_eq!(
                changes.saves_waiting(),
                [("test save", vec!["StuckSubscription".to_string()])]
            );
            assert!(!save.is_finished());
            drop(taken);
            save.await.expect("the save's task ends").expect("the save succeeds");
        });
    });
    assert!(logs.contains("a save waits for screen reads to deliver"), "{logs}");
    assert!(logs.contains("test save") && logs.contains("StuckSubscription"), "{logs}");
    assert!(logs.contains("the save that waited for screen reads returned"), "{logs}");
}
