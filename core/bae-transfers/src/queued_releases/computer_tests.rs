//! How long the queue leaves an entry whose work lost the computer.

use super::*;

/// The queue is held while no pass reaches the computer, so its next look
/// needs no wait.
#[test]
fn a_computer_that_is_away_needs_no_wait() {
    let mut lost = LostAnswers::default();
    assert_eq!(lost.after_pass(true), Duration::ZERO);
    assert_eq!(lost.after_pass(true), Duration::ZERO);
}

/// Nothing holds the queue, so the wait grows with each try, and an entry is
/// tried for as long as that takes.
#[test]
fn a_computer_that_answers_sync_is_tried_after_longer_waits() {
    let mut lost = LostAnswers::default();
    let waits: Vec<_> = (0..40).map(|_| lost.after_pass(false)).collect();
    assert!(waits.iter().all(|wait| !wait.is_zero()), "{waits:?}");
    assert!(waits[0] <= Duration::from_secs(1), "{waits:?}");
    assert!(waits[39] > Duration::from_secs(1), "{waits:?}");
    assert!(waits[39] <= Duration::from_secs(30), "{waits:?}");
}

#[test]
fn a_computer_that_was_away_starts_the_waits_again() {
    let mut lost = LostAnswers::default();
    for _ in 0..40 {
        lost.after_pass(false);
    }
    lost.after_pass(true);
    assert!(lost.after_pass(false) <= Duration::from_secs(1));
}
