use super::*;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use tokio::time::Instant;

const INTERVAL: Duration = Duration::from_secs(1);

/// A limiter's clock on the test's paused tokio time.
fn clock() -> ClockRef {
    Arc::new(tokio_clock::TokioClock::new())
}

/// Spawned waiters reach the queue only when they run, so a test that cares
/// about arrival order waits for them to get there first.
async fn queued_reaches(limiter: &RateLimiter, priority: CallPriority, count: usize) {
    limiter.queued_tickets_reaching(priority, count).await;
}

fn spawn_wait(limiter: &Arc<RateLimiter>, class: CallClass) -> tokio::task::JoinHandle<()> {
    let limiter = Arc::clone(limiter);
    bae_util::test_spawn::task(async move { drop(limiter.wait(class).await) })
}

#[tokio::test(start_paused = true)]
async fn wait_spaces_calls_by_the_interval() {
    let limiter = RateLimiter::new(INTERVAL, clock());

    // First call returns immediately — no previous stamp.
    let start = Instant::now();
    drop(limiter.wait(CallClass::REQUESTED).await);
    assert!(start.elapsed() < Duration::from_millis(100));

    // Second call waits out the interval since the first.
    let start = Instant::now();
    drop(limiter.wait(CallClass::REQUESTED).await);
    assert!(start.elapsed() >= Duration::from_millis(900));
}

/// The one that fails if the priority is removed: with a single FIFO the
/// requested call is admitted 21 intervals in.
#[tokio::test(start_paused = true)]
async fn a_requested_call_overtakes_a_queued_background_flood() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    // Spend the free first slot, so everything below has to queue.
    drop(limiter.wait(CallClass::BACKGROUND).await);

    for _ in 0..20 {
        spawn_wait(&limiter, CallClass::BACKGROUND);
    }
    queued_reaches(&limiter, CallPriority::Background, 20).await;

    let start = Instant::now();
    drop(limiter.wait(CallClass::REQUESTED).await);
    assert!(
        start.elapsed() <= INTERVAL,
        "requested call waited {:?}, behind the background queue",
        start.elapsed()
    );
}

/// The guarantee that forbids giving background work its own limiter.
#[tokio::test(start_paused = true)]
async fn the_interval_bounds_both_classes_together() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    let admissions: Arc<Mutex<Vec<Instant>>> = Arc::default();

    let mut handles = Vec::new();
    for i in 0..10 {
        let class = if i % 2 == 0 { CallClass::REQUESTED } else { CallClass::BACKGROUND };
        let limiter = Arc::clone(&limiter);
        let admissions = Arc::clone(&admissions);
        handles.push(bae_util::test_spawn::task(async move {
            drop(limiter.wait(class).await);
            admissions.lock().unwrap().push(Instant::now());
        }));
    }
    for handle in handles {
        handle.await.unwrap();
    }

    let mut times = admissions.lock().unwrap().clone();
    times.sort();
    assert_eq!(times.len(), 10);
    for pair in times.windows(2) {
        assert!(
            pair[1] - pair[0] >= INTERVAL,
            "admissions {:?} apart, closer than the interval",
            pair[1] - pair[0]
        );
    }
}

#[tokio::test(start_paused = true)]
async fn background_drains_in_arrival_order_once_requested_is_idle() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    // Spend the free first slot, so every waiter below is queued.
    drop(limiter.wait(CallClass::REQUESTED).await);

    let order: Arc<Mutex<Vec<usize>>> = Arc::default();
    let mut handles = Vec::new();
    for i in 0..5 {
        let limiter_task = Arc::clone(&limiter);
        let order = Arc::clone(&order);
        handles.push(bae_util::test_spawn::task(async move {
            drop(limiter_task.wait(CallClass::BACKGROUND).await);
            order.lock().unwrap().push(i);
        }));
        queued_reaches(&limiter, CallPriority::Background, i + 1).await;
    }
    for handle in handles {
        handle.await.unwrap();
    }

    assert_eq!(*order.lock().unwrap(), vec![0, 1, 2, 3, 4]);
}

/// A check of a folder that already shows its answer waits behind every
/// background call, however early it was queued, until a person awaits its
/// work.
#[tokio::test(start_paused = true)]
async fn a_deferred_call_goes_after_every_background_one_until_it_is_awaited() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    // Spend the free first slot, so everything below has to queue.
    drop(limiter.wait(CallClass::BACKGROUND).await);
    let work = CallWork(1);
    spawn_wait(&limiter, CallClass::of_work(CallPriority::Deferred, work));
    queued_reaches(&limiter, CallPriority::Deferred, 1).await;
    let deferred = limiter.queued_tickets(CallPriority::Deferred);
    spawn_wait(&limiter, CallClass::BACKGROUND);
    queued_reaches(&limiter, CallPriority::Background, 1).await;
    let background = limiter.queued_tickets(CallPriority::Background);

    drop(limiter.wait(CallClass::BACKGROUND).await);

    assert_eq!(limiter.queued_tickets(CallPriority::Deferred), deferred);
    assert!(limiter.admitted_tickets().iter().any(|(_, id)| *id == background[0]));

    spawn_wait(&limiter, CallClass::BACKGROUND);
    queued_reaches(&limiter, CallPriority::Background, 1).await;
    limiter.set_awaited_work(&BTreeSet::from([work]));
    assert_eq!(limiter.queued_tickets(CallPriority::Awaited), deferred);
}

/// A call a person is looking at, such as a pick, goes ahead of the
/// requested calls already waiting, such as identifications a person asked
/// for: with awaited and requested in one queue it is admitted nine intervals
/// in.
#[tokio::test(start_paused = true)]
async fn an_awaited_call_goes_ahead_of_queued_requested_ones() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    // Spend the free first slot, so everything below has to queue.
    drop(limiter.wait(CallClass::REQUESTED).await);
    for _ in 0..8 {
        spawn_wait(&limiter, CallClass::REQUESTED);
    }
    queued_reaches(&limiter, CallPriority::Requested, 8).await;

    let start = Instant::now();
    drop(limiter.wait(CallClass::AWAITED).await);

    assert!(
        start.elapsed() <= INTERVAL,
        "the awaited call waited {:?}, behind the requested queue",
        start.elapsed()
    );
    assert_eq!(
        limiter.admitted_tickets().first().map(|(priority, _)| *priority),
        Some(CallPriority::Awaited),
        "a requested call was admitted first"
    );
}

/// A requested call already waiting behind others moves ahead of them once
/// a person awaits the work it is part of, and the work's later calls are
/// admitted as awaited too.
#[tokio::test(start_paused = true)]
async fn a_queued_call_moves_ahead_once_its_work_is_awaited() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    let work = CallWork(7);
    // Spend the free first slot, so everything below has to queue.
    drop(limiter.wait(CallClass::REQUESTED).await);
    for _ in 0..4 {
        spawn_wait(&limiter, CallClass::REQUESTED);
    }
    queued_reaches(&limiter, CallPriority::Requested, 4).await;
    let watched = spawn_wait(&limiter, CallClass::of_work(CallPriority::Requested, work));
    let queued = limiter.queued_tickets_reaching(CallPriority::Requested, 5).await;
    let watched_ticket = queued[4];

    limiter.set_awaited_work(&BTreeSet::from([work]));

    tokio::time::timeout(INTERVAL * 2, watched)
        .await
        .expect("the awaited work's call stayed behind the requested ones")
        .unwrap();
    assert_eq!(limiter.admitted_tickets().first(), Some(&(CallPriority::Awaited, watched_ticket)));

    let start = Instant::now();
    drop(limiter.wait(CallClass::of_work(CallPriority::Requested, work)).await);
    assert!(
        start.elapsed() <= INTERVAL,
        "the awaited work's later call waited {:?}, behind the requested queue",
        start.elapsed()
    );
}

/// Work a person stops awaiting goes back to its own class: its waiting call
/// returns behind the requested calls that arrived before it.
#[tokio::test(start_paused = true)]
async fn a_call_goes_back_behind_once_its_work_is_no_longer_awaited() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    let work = CallWork(7);
    limiter.set_awaited_work(&BTreeSet::from([work]));
    // Spend the free first slot, so everything below has to queue.
    drop(limiter.wait(CallClass::REQUESTED).await);
    for _ in 0..2 {
        spawn_wait(&limiter, CallClass::REQUESTED);
    }
    queued_reaches(&limiter, CallPriority::Requested, 2).await;
    let left = spawn_wait(&limiter, CallClass::of_work(CallPriority::Requested, work));
    queued_reaches(&limiter, CallPriority::Awaited, 1).await;

    limiter.set_awaited_work(&BTreeSet::new());

    let queued = limiter.queued_tickets(CallPriority::Requested);
    assert_eq!(queued.len(), 3, "the call left the awaited queue for its own");
    left.await.unwrap();
    let admitted: Vec<u64> = limiter.admitted_tickets().iter().map(|(_, ticket)| *ticket).collect();
    assert_eq!(admitted, queued, "requested calls are admitted in arrival order");
}

/// The waiter behind a cancelled one keeps the schedule it would have had if
/// the cancelled call had never been made: it is admitted one interval after
/// the last *real* call, not one interval after the cancellation, and it is
/// admitted at all rather than stuck behind an abandoned ticket.
#[tokio::test(start_paused = true)]
async fn a_cancelled_waiter_costs_no_slot() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));
    // Spend the free first slot, so every waiter below is queued.
    drop(limiter.wait(CallClass::REQUESTED).await);

    let cancelled = spawn_wait(&limiter, CallClass::REQUESTED);
    queued_reaches(&limiter, CallPriority::Requested, 1).await;
    // Cancel partway into the interval, so a slot wrongly spent here would
    // push the next admission out by the part already served.
    tokio::time::sleep(INTERVAL / 2).await;
    cancelled.abort();
    // Joining an aborted task means its future — and the ticket it holds —
    // is really dropped.
    assert!(cancelled.await.unwrap_err().is_cancelled());

    let start = Instant::now();
    drop(
        tokio::time::timeout(INTERVAL * 5, limiter.wait(CallClass::BACKGROUND))
            .await
            .expect("the cancelled waiter left its ticket in the queue"),
    );
    assert!(
        start.elapsed() <= INTERVAL / 2,
        "waited {:?}: the cancelled waiter ate a slot",
        start.elapsed()
    );
}

#[tokio::test(start_paused = true)]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn an_uncontended_wait_neither_sleeps_nor_spawns_a_task() {
    let limiter = RateLimiter::new(INTERVAL, clock());
    let alive_before = tokio::runtime::Handle::current().metrics().num_alive_tasks();

    let start = Instant::now();
    drop(limiter.wait(CallClass::REQUESTED).await);

    assert_eq!(start.elapsed(), Duration::ZERO);
    assert_eq!(tokio::runtime::Handle::current().metrics().num_alive_tasks(), alive_before);
    assert!(!limiter.has_waiters_for_test());
}

/// A provider's limiter outlives any one runtime that asks through it —
/// the import worker builds and drops its own while the app's keeps going.
/// A waiter dying with its runtime must leave nothing behind that a later
/// runtime waits on, which is why admission cannot belong to a spawned
/// task.
#[test]
fn a_dropped_runtime_leaves_the_limiter_usable() {
    let limiter = Arc::new(RateLimiter::new(INTERVAL, clock()));

    fn runtime() -> tokio::runtime::Runtime {
        tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .unwrap()
    }

    let first = runtime();
    first.block_on(async {
        // Spend the free slot, then leave a waiter queued behind it.
        drop(limiter.wait(CallClass::REQUESTED).await);
        spawn_wait(&limiter, CallClass::BACKGROUND);
        queued_reaches(&limiter, CallPriority::Background, 1).await;
    });
    drop(first);

    let second = runtime();
    second.block_on(async {
        let start = Instant::now();
        drop(
            tokio::time::timeout(INTERVAL * 5, limiter.wait(CallClass::REQUESTED))
                .await
                .expect("the dropped runtime wedged the limiter"),
        );
        assert!(
            start.elapsed() <= INTERVAL,
            "waited {:?} behind a waiter that no longer exists",
            start.elapsed()
        );
    });
}

// ── What a provider says about its rate ─────────────────────────────────────

const WINDOW: Duration = Duration::from_secs(60);

fn spawn_stamped(
    limiter: &Arc<RateLimiter>,
    class: CallClass,
    admissions: &Arc<Mutex<Vec<Instant>>>,
) -> tokio::task::JoinHandle<()> {
    let limiter = Arc::clone(limiter);
    let admissions = Arc::clone(admissions);
    bae_util::test_spawn::task(async move {
        drop(limiter.wait(class).await);
        admissions.lock().unwrap().push(Instant::now());
    })
}

/// One request turned away for the rate holds every waiter — requested and
/// background, queued before the refusal came back or after it — until the
/// wait it asked for passes, rather than only the refused request waiting
/// while the rest keep sending.
#[tokio::test(start_paused = true)]
async fn a_refusal_holds_every_waiter_until_its_wait_passes() {
    let limiter = Arc::new(RateLimiter::counted(INTERVAL, WINDOW, clock()));
    let admissions: Arc<Mutex<Vec<Instant>>> = Arc::default();
    let refused = limiter.wait(CallClass::REQUESTED).await;

    let mut handles = Vec::new();
    for class in [CallClass::REQUESTED, CallClass::BACKGROUND, CallClass::BACKGROUND] {
        handles.push(spawn_stamped(&limiter, class, &admissions));
    }
    queued_reaches(&limiter, CallPriority::Requested, 1).await;
    queued_reaches(&limiter, CallPriority::Background, 2).await;

    let start = Instant::now();
    let told = Duration::from_secs(30);
    refused.answered(RateAnswer::Refused { wait: Some(told) });
    handles.push(spawn_stamped(&limiter, CallClass::REQUESTED, &admissions));
    for handle in handles {
        handle.await.unwrap();
    }

    let mut times = admissions.lock().unwrap().clone();
    times.sort();
    assert_eq!(times.len(), 4);
    assert!(times[0] >= start + told, "admitted {:?} into a {told:?} hold", times[0] - start);
    for pair in times.windows(2) {
        assert!(pair[1] - pair[0] >= INTERVAL, "the hold let a burst through");
    }
}

/// A refusal that names a wait no one could mean holds for the longest hold,
/// and does not overflow the limiter's clock.
#[tokio::test(start_paused = true)]
async fn a_refusal_naming_an_endless_wait_holds_the_longest_hold() {
    let limiter = RateLimiter::counted(INTERVAL, WINDOW, clock());
    let start = Instant::now();
    let refused = limiter.wait(CallClass::REQUESTED).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
    refused.answered(RateAnswer::Refused { wait: Some(Duration::from_secs(u64::MAX)) });
    drop(limiter.wait(CallClass::REQUESTED).await);
    assert_eq!(start.elapsed(), Duration::from_secs(1) + LONGEST_HOLD);
}

/// A refusal that names no wait holds until the window it counts over has
/// passed: every request the provider counted has left it by then.
#[tokio::test(start_paused = true)]
async fn a_refusal_without_a_wait_holds_one_window() {
    let limiter = RateLimiter::counted(INTERVAL, WINDOW, clock());
    let start = Instant::now();
    limiter.wait(CallClass::BACKGROUND).await.answered(RateAnswer::Refused { wait: None });

    drop(limiter.wait(CallClass::REQUESTED).await);
    assert_eq!(start.elapsed(), WINDOW);
}

/// A fixed window nearly spent holds admission until it starts over; one
/// with room leaves only the interval.
#[tokio::test(start_paused = true)]
async fn a_spent_fixed_window_holds_until_it_resets() {
    let resets_in = Duration::from_millis(1500);
    for (remaining, expected) in [(3, resets_in), (10, INTERVAL)] {
        let limiter = RateLimiter::counted(INTERVAL, Duration::from_secs(2), clock());
        let start = Instant::now();
        limiter
            .wait(CallClass::BACKGROUND)
            .await
            .answered(RateAnswer::Counted(WindowCount::Fixed { remaining, resets_in }));

        drop(limiter.wait(CallClass::BACKGROUND).await);
        assert_eq!(start.elapsed(), expected, "{remaining} remaining");
    }
}

/// In a moving window, a count nearly spent waits for the first of this
/// limiter's own counted requests to leave it — a window after its answer
/// came back — rather than for the whole count to end, since the requests
/// the count holds that are not its own may stay that long.
#[tokio::test(start_paused = true)]
async fn a_spent_rolling_window_waits_for_its_own_request_to_leave() {
    let limiter = RateLimiter::counted(INTERVAL, WINDOW, clock());
    let start = Instant::now();
    let answer_after = Duration::from_millis(100);

    let first = limiter.wait(CallClass::BACKGROUND).await;
    tokio::time::sleep(answer_after).await;
    first.answered(RateAnswer::Silent);

    let counted = limiter.wait(CallClass::BACKGROUND).await;
    tokio::time::sleep(answer_after).await;
    counted.answered(RateAnswer::Counted(WindowCount::Rolling { remaining: 4 }));

    // One more fits above the reserve; after it the count is spent.
    let last = limiter.wait(CallClass::BACKGROUND).await;
    assert_eq!(start.elapsed(), INTERVAL * 2);
    tokio::time::sleep(answer_after).await;
    last.answered(RateAnswer::Silent);

    drop(limiter.wait(CallClass::BACKGROUND).await);
    assert_eq!(start.elapsed(), answer_after + WINDOW);
}

/// A count read off an earlier request's late answer says less than the one
/// already taken from a later request, and does not replace it.
#[tokio::test(start_paused = true)]
async fn a_late_count_does_not_replace_a_newer_one() {
    let limiter = RateLimiter::counted(Duration::ZERO, WINDOW, clock());
    let earlier = limiter.wait(CallClass::BACKGROUND).await;
    let later = limiter.wait(CallClass::BACKGROUND).await;

    later.answered(RateAnswer::Counted(WindowCount::Rolling { remaining: 50 }));
    earlier.answered(RateAnswer::Counted(WindowCount::Rolling { remaining: 0 }));

    assert_eq!(limiter.opens_at(), None);
}

/// The limiter keeps only the requests a current count could still hold, so
/// a long sweep does not grow it.
#[tokio::test(start_paused = true)]
async fn requests_no_count_can_hold_are_let_go() {
    let limiter = RateLimiter::counted(INTERVAL, WINDOW, clock());
    for _ in 0..500 {
        limiter
            .wait(CallClass::BACKGROUND)
            .await
            .answered(RateAnswer::Counted(WindowCount::Rolling { remaining: 50 }));
    }
    let held_at_most = (WINDOW * 2).as_secs() as usize / INTERVAL.as_secs() as usize + 1;
    assert!(limiter.sent_in_ledger() <= held_at_most, "{} requests kept", limiter.sent_in_ledger());
}

/// A count answered to a limiter that keeps none is a caller's bug: it panics,
/// but only once the bookkeeping's lock is released, so the limiter is left
/// whole and the next call is admitted as before.
#[tokio::test(start_paused = true)]
async fn a_count_the_limiter_cannot_read_panics_without_poisoning_it() {
    let limiter = RateLimiter::new(INTERVAL, clock());
    let admitted = limiter.wait(CallClass::REQUESTED).await;

    let answered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        admitted.answered(RateAnswer::Counted(WindowCount::Rolling { remaining: 1 }))
    }));

    assert!(answered.is_err(), "the unreadable count is a bug");
    assert!(!limiter.inner.is_poisoned());
    let start = Instant::now();
    drop(limiter.wait(CallClass::REQUESTED).await);
    assert!(start.elapsed() >= Duration::from_millis(900));
}

/// A row of refusals of everyone keeps waiting each work with a call out,
/// from its first refusal to the first answer. A call that hears no answer
/// says nothing of the row, and a call given up leaves it at once.
#[tokio::test(start_paused = true)]
async fn a_row_of_overloads_keeps_the_calling_work_waiting_until_an_answer() {
    let limiter = RateLimiter::new(INTERVAL, clock());
    let (work, given_up) = (CallWork(1), CallWork(2));
    let class = CallClass::of_work(CallPriority::Requested, work);
    let overloaded = RateAnswer::Overloaded { wait: Some(Duration::from_secs(2)) };

    let _calling = limiter.calling(class);
    let other = limiter.calling(CallClass::of_work(CallPriority::Requested, given_up));
    assert!(limiter.callers.held_up_now().is_empty(), "no refusal yet");

    let began = limiter.wait(class).await.answered(overloaded);
    assert_eq!(began, Some(RowChange::Began { hold: Duration::from_secs(2) }));
    assert_eq!(limiter.callers.held_up_now(), BTreeSet::from([work, given_up]));
    drop(other);
    assert_eq!(limiter.callers.held_up_now(), BTreeSet::from([work]));

    drop(limiter.wait(class).await);
    assert_eq!(limiter.wait(class).await.answered(overloaded), None);
    assert_eq!(limiter.callers.held_up_now(), BTreeSet::from([work]));

    let ended = limiter.wait(class).await.answered(RateAnswer::Silent);
    assert!(
        matches!(ended, Some(RowChange::Ended { refusals: 2, .. })),
        "the answer ends the row of two: {ended:?}"
    );
    assert!(limiter.callers.held_up_now().is_empty());
}

/// The answer that ends a row lifts the row's hold, however much of it is
/// left: a request sent before the last refusal can be answered after it.
#[tokio::test(start_paused = true)]
async fn the_answer_that_ends_a_row_lifts_its_hold() {
    let limiter = RateLimiter::new(INTERVAL, clock());
    let earlier = limiter.wait(CallClass::REQUESTED).await;
    let refused = limiter.wait(CallClass::REQUESTED).await;
    refused.answered(RateAnswer::Overloaded { wait: Some(Duration::from_secs(40)) });
    assert!(limiter.opens_at().is_some(), "the refusal holds");

    earlier.answered(RateAnswer::Silent);

    let start = Instant::now();
    drop(limiter.wait(CallClass::REQUESTED).await);
    assert!(start.elapsed() <= INTERVAL, "held {:?} past the answer", start.elapsed());
}

/// A row that every caller gave up on is over once its hold has passed: the
/// next call is not kept waiting, and its first refusal holds as a first one
/// does.
#[tokio::test(start_paused = true)]
async fn a_row_nobody_is_left_asking_in_ends_with_its_hold() {
    let limiter = RateLimiter::new(INTERVAL, clock());
    let class = CallClass::of_work(CallPriority::Requested, CallWork(1));
    let overloaded = RateAnswer::Overloaded { wait: Some(Duration::from_secs(2)) };

    let calling = limiter.calling(class);
    limiter.wait(class).await.answered(overloaded);
    drop(calling);
    // While the hold lasts, the row still keeps a new call waiting.
    let calling = limiter.calling(class);
    assert_eq!(calling.abandoned(), None);
    assert_eq!(limiter.callers.held_up_now(), BTreeSet::from([CallWork(1)]));
    drop(calling);

    tokio::time::advance(Duration::from_secs(3600)).await;
    let calling = limiter.calling(class);

    assert!(matches!(calling.abandoned(), Some(RowChange::Abandoned { refusals: 1, .. })));
    assert!(limiter.callers.held_up_now().is_empty());
    assert_eq!(
        limiter.wait(class).await.answered(overloaded),
        Some(RowChange::Began { hold: Duration::from_secs(2) })
    );
}
