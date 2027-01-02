use super::*;

const WORK: CandidateWork = CandidateWork::Extraction;

fn run(id: u64) -> IdentifyRunId {
    IdentifyRunId::for_test(id)
}

/// Start `work` of `run` for `key`, and return its token.
fn start(
    runtime: &CandidateRuntime,
    work: CandidateWork,
    key: &CandidateKey,
    run: IdentifyRunId,
) -> CancellationToken {
    runtime.start_work(work, key.clone(), run, Default::default(), |token| token)
}

#[tokio::test]
async fn starting_a_key_again_cancels_the_last() {
    let runtime = CandidateRuntime::for_test().await;
    let key = CandidateKey::test("cand");
    let first = start(&runtime, WORK, &key, run(1));
    let second = start(&runtime, WORK, &key, run(2));

    assert!(first.is_cancelled());
    assert!(!second.is_cancelled());
}

#[tokio::test]
async fn only_the_current_run_emits() {
    let runtime = CandidateRuntime::for_test().await;
    let key = CandidateKey::test("cand");
    let emitted = |id| runtime.while_work_current(WORK, &key, run(id), || "sent");
    start(&runtime, WORK, &key, run(1));
    assert_eq!(emitted(1), Some("sent"));

    start(&runtime, WORK, &key, run(2));
    assert_eq!(emitted(1), None);
    assert_eq!(emitted(2), Some("sent"));

    runtime.cancel_work(WORK, &key);
    assert_eq!(emitted(2), None);
}

#[tokio::test]
async fn a_release_removes_only_the_current_run() {
    let runtime = CandidateRuntime::for_test().await;
    let key = CandidateKey::test("cand");
    start(&runtime, WORK, &key, run(1));
    let live = start(&runtime, WORK, &key, run(2));

    runtime.release_work(WORK, &key, run(1)).expect("the lock is sound");
    assert!(runtime.is_working(WORK, &key));
    assert!(!live.is_cancelled());

    runtime.release_work(WORK, &key, run(2)).expect("the lock is sound");
    assert!(!runtime.is_working(WORK, &key));
}

/// Ending the work a key had when it was read ends each kind of it, and not
/// what started for the key since, nor another key's.
#[tokio::test]
async fn ending_work_ends_what_was_read_and_nothing_later() {
    let runtime = CandidateRuntime::for_test().await;
    let key = CandidateKey::test("decided");
    let extraction = start(&runtime, CandidateWork::Extraction, &key, run(1));
    let identify = start(&runtime, CandidateWork::Identify, &key, run(1));
    let kept = CandidateKey::test("kept");
    let other = start(&runtime, CandidateWork::Identify, &kept, run(2));
    let read = runtime.work_in_flight(&key);
    let later = start(&runtime, CandidateWork::Identify, &key, run(3));
    assert!(identify.is_cancelled(), "a later start ends the one before it");

    runtime.end_work(&key, read);

    assert!(extraction.is_cancelled());
    assert!(!later.is_cancelled() && !other.is_cancelled());
    let read = runtime.work_in_flight(&key);
    runtime.end_work(&key, read);
    assert!(later.is_cancelled());
    assert_eq!(runtime.working_keys(CandidateWork::Identify), vec![kept]);
}

/// Ending a run leaves the check that started under its key since, and the
/// extraction that feeds the check.
#[tokio::test]
async fn ending_a_run_leaves_a_later_runs_extraction() {
    let runtime = CandidateRuntime::for_test().await;
    let key = CandidateKey::test("cand");
    let identify = start(&runtime, CandidateWork::Identify, &key, run(1));
    let extraction = start(&runtime, CandidateWork::Extraction, &key, run(2));
    let check = start(&runtime, CandidateWork::PictureCheck, &key, run(2));

    runtime.end_work(&key, KeyWork::of_run(run(1)));

    assert!(identify.is_cancelled());
    assert!(!extraction.is_cancelled() && !check.is_cancelled());

    runtime.end_work(&key, KeyWork::extraction_of(run(2)));

    assert!(extraction.is_cancelled());
    assert!(!check.is_cancelled(), "the run goes on without its extraction");
}

/// A release made while an unwind is under way must not panic again, which
/// ends the process: a poisoned lock is an error the caller reports.
#[tokio::test]
async fn a_released_extraction_reports_a_poisoned_lock_without_panicking() {
    let runtime = CandidateRuntime::for_test().await;
    let key = CandidateKey::test("cand");
    start(&runtime, WORK, &key, run(1));
    runtime.poison_work_lock();

    let released = runtime.release_work(WORK, &key, run(1));

    assert!(released.is_err());
}
