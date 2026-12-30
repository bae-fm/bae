use super::*;
use std::future::Future;
use std::pin::{pin, Pin};
use std::sync::atomic::Ordering;
use std::task::Poll;

/// One poll of `future`, in the test's own task.
async fn poll_once<F: Future>(mut future: Pin<&mut F>) -> Poll<F::Output> {
    std::future::poll_fn(|cx| Poll::Ready(future.as_mut().poll(cx))).await
}

/// How many callers count as queued for the lock.
fn queued(commit: &FolderStateCommit) -> usize {
    commit.waiting.count.load(Ordering::SeqCst)
}

/// Everything logged at `level` and above by one hold of the lock that
/// lasts `held_for`.
fn logs_of_a_hold(level: tracing::Level, held_for: Duration) -> String {
    bae_util::test_logs::capture_logs_at(level, || {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .unwrap()
            .block_on(async {
                let commit = FolderStateCommit::new();
                let guard = commit.lock("store scan items").await;
                tokio::time::advance(held_for).await;
                drop(guard);
            });
    })
}

#[test]
fn a_long_hold_warns_naming_the_operation_that_held_it() {
    let logs = logs_of_a_hold(tracing::Level::WARN, NOTICEABLE_HOLD + Duration::from_millis(20));
    assert!(logs.contains("WARN"), "{logs}");
    assert!(logs.contains("operation=\"store scan items\""), "{logs}");
    assert!(logs.contains("held_ms="), "{logs}");
    assert!(logs.contains("waited_ms="), "{logs}");
}

#[test]
fn a_short_hold_is_logged_at_debug_only() {
    assert_eq!(logs_of_a_hold(tracing::Level::WARN, Duration::ZERO), "");
    let logs = logs_of_a_hold(tracing::Level::DEBUG, Duration::ZERO);
    assert!(logs.contains("DEBUG"), "{logs}");
    assert!(logs.contains("operation=\"store scan items\""), "{logs}");
}

#[tokio::test(start_paused = true)]
async fn the_wait_is_how_long_the_lock_was_held_by_another() {
    let commit = FolderStateCommit::new();
    let first = commit.lock("hold for a test").await;
    let waiter = bae_util::test_spawn::task({
        let commit = commit.clone();
        async move { commit.lock("wait for a test").await.waited }
    });
    // On this one-thread runtime the waiter runs when the test yields, and
    // parks on the lock after taking the time it asked.
    tokio::task::yield_now().await;
    tokio::time::advance(Duration::from_millis(30)).await;
    drop(first);
    assert_eq!(waiter.await.unwrap(), Duration::from_millis(30));
}

#[tokio::test]
async fn a_waiting_caller_counts_from_its_first_poll() {
    let commit = FolderStateCommit::new();
    let _held = commit.lock("hold for a test").await;
    let mut waiter = pin!(commit.lock("wait for a test"));
    assert_eq!(queued(&commit), 0);
    assert!(poll_once(waiter.as_mut()).await.is_pending());
    assert_eq!(queued(&commit), 1);
}

#[tokio::test]
async fn a_caller_that_gets_the_lock_at_once_does_not_count() {
    let commit = FolderStateCommit::new();
    let mut arrived = pin!(commit.waiting.arrived.notified());
    arrived.as_mut().enable();
    let _held = commit.lock("hold for a test").await;
    assert!(poll_once(arrived).await.is_pending(), "no caller was counted");
}

#[tokio::test]
async fn a_dropped_caller_leaves_the_count() {
    let commit = FolderStateCommit::new();
    let _held = commit.lock("hold for a test").await;
    let mut waiter = Box::pin(commit.lock("wait for a test"));
    assert!(poll_once(waiter.as_mut()).await.is_pending());
    assert_eq!(queued(&commit), 1);
    drop(waiter);
    assert_eq!(queued(&commit), 0);
}

#[tokio::test]
async fn a_counted_caller_with_no_budget_left_is_ahead_of_a_later_one() {
    let commit = FolderStateCommit::new();
    let held = commit.lock("hold for a test").await;
    while tokio::task::coop::has_budget_remaining() {
        tokio::task::consume_budget().await;
    }
    let mut first = pin!(commit.lock("ask with no budget left"));
    assert!(poll_once(first.as_mut()).await.is_pending());
    assert_eq!(queued(&commit), 1);
    // Unconstrained, so that pending means the lock is not this caller's and
    // not that the task has no budget left.
    let mut later = pin!(tokio::task::unconstrained(commit.lock("ask after it")));
    assert!(poll_once(later.as_mut()).await.is_pending());

    drop(held);
    assert!(poll_once(later.as_mut()).await.is_pending(), "the later caller got the lock first");
    drop(first.await);
    drop(later.await);
}
