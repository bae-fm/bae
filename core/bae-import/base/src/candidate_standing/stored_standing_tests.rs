//! Each owner's change to a candidate's identification, decided from the one
//! stored.

use super::*;

fn files(revision: u64) -> CandidateFiles {
    CandidateFiles { content_hash: "hash-1".to_string(), file_edit_revision: revision }
}

fn run(number: u64) -> IdentifyRunId {
    IdentifyRunId::for_test(number)
}

fn at(stage: IdentificationStage) -> Option<StoredIdentification> {
    Some(StoredIdentification { files: files(0), stage })
}

fn queued() -> Option<StoredIdentification> {
    waiting(1, None)
}

/// Waiting at `place`, or taken by `run`.
fn waiting(place: i64, run: Option<IdentifyRunId>) -> Option<StoredIdentification> {
    at(IdentificationStage::Queued {
        admission: Admission::Automatic,
        place: QueuePlace::of_number(place),
        run,
    })
}

fn failed() -> Option<StoredIdentification> {
    at(IdentificationStage::Failed {
        failure: SaveFailure::NotWritten { error: "the disk is full".to_string() },
    })
}

/// An admission waits for a run whatever stood before it.
#[test]
fn an_admission_waits_over_whatever_stood() {
    let place = QueuePlace::of_number(7);
    let admit =
        IdentificationChange::Admit { files: files(1), admission: Admission::Requested, place };
    for stored in [
        None,
        queued(),
        waiting(1, Some(run(1))),
        at(IdentificationStage::Finalizing { run: run(1) }),
        failed(),
    ] {
        assert_eq!(
            admit.applied(stored.as_ref()),
            Some(StoredIdentification {
                files: files(1),
                stage: IdentificationStage::Queued {
                    admission: Admission::Requested,
                    place,
                    run: None,
                },
            })
        );
    }
}

/// The queue takes a candidate that waits, and keeps its place and its run
/// until the run starts. A candidate that has a run is taken by no other.
#[test]
fn a_run_takes_only_a_candidate_that_waits() {
    let taken = IdentificationChange::Taken { run: run(2) };
    assert_eq!(taken.applied(waiting(3, None).as_ref()), waiting(3, Some(run(2))));
    for stored in
        [None, failed(), waiting(3, Some(run(1))), at(IdentificationStage::Running { run: run(1) })]
    {
        assert_eq!(taken.applied(stored.as_ref()), stored);
    }
    let moved = IdentificationChange::Move { place: QueuePlace::of_number(-1) };
    assert_eq!(moved.applied(queued().as_ref()), waiting(-1, None));
    for stored in [None, failed(), at(IdentificationStage::Running { run: run(1) })] {
        assert_eq!(moved.applied(stored.as_ref()), stored);
    }
}

/// A run starts only where it was taken from the queue: a run whose candidate
/// waits again reports into nothing.
#[test]
fn a_run_starts_only_where_it_was_taken() {
    let started = IdentificationChange::RunStarted { run: run(2) };
    assert_eq!(
        started.applied(waiting(1, Some(run(2))).as_ref()),
        at(IdentificationStage::Running { run: run(2) })
    );
    for stored in [
        None,
        failed(),
        queued(),
        waiting(1, Some(run(3))),
        at(IdentificationStage::Running { run: run(3) }),
    ] {
        assert_eq!(started.applied(stored.as_ref()), stored);
    }
}

/// A run that could not start fails its own candidate, a run's failure fails a
/// candidate that waited for it, and a check's failure never replaces a later
/// identification.
#[test]
fn a_failed_start_and_a_failed_check_leave_a_later_identification() {
    let failure = SaveFailure::NotWritten { error: "the disk is full".to_string() };
    let start = IdentificationChange::StartFailed { run: run(1), failure: failure.clone() };
    assert_eq!(start.applied(waiting(1, Some(run(1))).as_ref()), failed());
    for stored in [None, queued(), waiting(1, Some(run(2)))] {
        assert_eq!(start.applied(stored.as_ref()), stored);
    }
    let wait = IdentificationChange::WaitFailed { failure: failure.clone() };
    assert_eq!(wait.applied(queued().as_ref()), failed());
    assert_eq!(wait.applied(None), None);
    let check = IdentificationChange::CheckFailed { files: files(0), failure };
    assert_eq!(check.applied(None), failed());
    for stored in [queued(), at(IdentificationStage::Running { run: run(1) })] {
        assert_eq!(check.applied(stored.as_ref()), stored);
    }
}

/// A run's answer, its end and its write's failure each move that run alone.
#[test]
fn a_run_s_changes_move_that_run_alone() {
    let running = at(IdentificationStage::Running { run: run(1) });
    let other = at(IdentificationStage::Running { run: run(2) });

    let answered = IdentificationChange::RunAnswered { run: run(1), reads_pick: true };
    assert_eq!(
        answered.applied(running.as_ref()),
        at(IdentificationStage::ReadingPick { run: run(1), import_asked: false })
    );
    assert_eq!(answered.applied(other.as_ref()), other);
    assert_eq!(
        IdentificationChange::RunAnswered { run: run(1), reads_pick: false }
            .applied(running.as_ref()),
        at(IdentificationStage::Finalizing { run: run(1) })
    );

    let ended = IdentificationChange::RunEnded { run: run(1) };
    assert_eq!(ended.applied(running.as_ref()), None);
    assert_eq!(ended.applied(waiting(1, Some(run(1))).as_ref()), None);
    assert_eq!(ended.applied(queued().as_ref()), queued());
    assert_eq!(ended.applied(other.as_ref()), other);
    assert_eq!(
        ended.applied(at(IdentificationStage::Finalizing { run: run(1) }).as_ref()),
        at(IdentificationStage::Finalizing { run: run(1) }),
        "a run's end without an answer leaves its answer being written"
    );
}

/// An answer ends whether its stage was recorded or not, and only its own.
#[test]
fn an_answer_ends_its_own_run_whatever_stage_it_reached() {
    let ended = IdentificationChange::AnswerEnded { run: run(1) };
    for stored in [
        at(IdentificationStage::Running { run: run(1) }),
        at(IdentificationStage::Finalizing { run: run(1) }),
        at(IdentificationStage::ReadingPick { run: run(1), import_asked: true }),
    ] {
        assert_eq!(ended.applied(stored.as_ref()), None);
    }
    for stored in [queued(), failed(), at(IdentificationStage::Finalizing { run: run(2) })] {
        assert_eq!(ended.applied(stored.as_ref()), stored);
    }
}

/// A failure replaces its own answer, an earlier failure, or nothing; a
/// later identification keeps standing.
#[test]
fn a_failure_never_replaces_a_later_identification() {
    let failure = SaveFailure::Inapplicable { error: "a track has no title".to_string() };
    let failed_now = IdentificationChange::AnswerFailed {
        files: files(0),
        run: run(1),
        failure: failure.clone(),
    };
    let expected = at(IdentificationStage::Failed { failure });
    for stored in [None, failed(), at(IdentificationStage::Finalizing { run: run(1) })] {
        assert_eq!(failed_now.applied(stored.as_ref()), expected);
    }
    for stored in [queued(), at(IdentificationStage::Running { run: run(2) })] {
        assert_eq!(failed_now.applied(stored.as_ref()), stored);
    }
}

/// An Import is asked only of an answer that reads its pick, and goes with
/// it.
#[test]
fn an_import_is_asked_only_of_an_answer_reading_its_pick() {
    let reading = at(IdentificationStage::ReadingPick { run: run(1), import_asked: false });
    let asked = at(IdentificationStage::ReadingPick { run: run(1), import_asked: true });
    assert_eq!(IdentificationChange::ImportAsked.applied(reading.as_ref()), asked);
    let finalizing = at(IdentificationStage::Finalizing { run: run(1) });
    assert_eq!(IdentificationChange::ImportAsked.applied(finalizing.as_ref()), finalizing);
    let ended = IdentificationMove {
        before: asked.clone(),
        after: IdentificationChange::AnswerEnded { run: run(1) }.applied(asked.as_ref()),
    };
    assert!(ended.ended_with_import_asked());
}

/// A cancel ends a wait, a run or an answer, and leaves a failure.
#[test]
fn a_cancel_ends_whatever_is_in_flight() {
    let cancelled = IdentificationChange::Cancelled;
    for stored in [
        queued(),
        at(IdentificationStage::Running { run: run(1) }),
        at(IdentificationStage::Finalizing { run: run(1) }),
    ] {
        assert_eq!(cancelled.applied(stored.as_ref()), None);
    }
    assert_eq!(cancelled.applied(failed().as_ref()), failed());
    assert_eq!(IdentificationChange::Withdraw.applied(queued().as_ref()), None);
    assert_eq!(IdentificationChange::Withdraw.applied(failed().as_ref()), failed());
}
