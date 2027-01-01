//! How long an entry waits whose work lost the computer.

use super::*;

fn no_answer() -> coven::RetryOutcome {
    let error = coven::StorageError::from(coven::StorageFailure::ComputerNotReached);
    coven::PassFailure::Offline { error: error.into() }.into()
}

fn answered() -> coven::RetryOutcome {
    coven::RetryOutcome::Synced { finished_at: std::time::SystemTime::UNIX_EPOCH }
}

/// How far each try of these tests gets.
const PART: u64 = 1000;

/// Lose `release`'s answer as many times in a row as the queue tries again.
fn lose_each_try(lost: &mut LostAnswers, release: &str) {
    for lose in 1..TRIES.attempts() {
        let wait = lost.after_pass(release, PART, &answered());
        assert!(wait.is_some_and(|wait| !wait.is_zero()), "try {lose} waits: {wait:?}");
    }
}

/// The queue is held while no pass reaches the computer, so its next look
/// needs no wait, and an entry never fails for it.
#[test]
fn a_computer_that_is_away_holds_the_entry_however_often_it_is_lost() {
    let mut lost = LostAnswers::default();
    for _ in 0..2 * TRIES.attempts() {
        assert_eq!(lost.after_pass("release", PART, &no_answer()), Some(Duration::ZERO));
    }
}

#[test]
fn a_computer_that_answers_ends_the_entry_after_its_tries() {
    let mut lost = LostAnswers::default();
    lose_each_try(&mut lost, "release");
    assert_eq!(lost.after_pass("release", PART, &answered()), None);
}

#[test]
fn an_entry_that_failed_has_each_try_again_once_the_person_retries_it() {
    let mut lost = LostAnswers::default();
    lose_each_try(&mut lost, "release");
    assert_eq!(lost.after_pass("release", PART, &answered()), None);
    lose_each_try(&mut lost, "release");
}

#[test]
fn work_that_got_further_starts_the_count_again() {
    let mut lost = LostAnswers::default();
    lose_each_try(&mut lost, "release");
    assert!(lost.after_pass("release", PART + 1, &answered()).is_some());
}

#[test]
fn another_release_starts_the_count_again() {
    let mut lost = LostAnswers::default();
    lose_each_try(&mut lost, "release");
    assert!(lost.after_pass("another release", PART, &answered()).is_some());
}

#[test]
fn with_sync_stopped_the_entry_fails() {
    let mut lost = LostAnswers::default();
    assert_eq!(lost.after_pass("release", PART, &coven::RetryOutcome::NotSyncing), None);
}
