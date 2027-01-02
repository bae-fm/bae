//! Cancelling an import: one waiting for the worker ends at once, one running
//! is dropped before it writes, and either leaves the candidate as it stood
//! before the import was asked for — nothing written, nothing running — ready
//! to be imported again.

use super::*;
use crate::handle::tests::*;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;
use std::path::Path;
use std::path::PathBuf;

/// Two picked candidates with their artists named, on one handle: enough to
/// have one import running while another waits behind it.
async fn two_importable(
) -> (ImportServiceHandle, [TestFolder; 2], crate::CandidateKey, crate::CandidateKey) {
    let (parts, db, tmp) = setup_test_import().await;
    let tables = crate::tables::ImportTables::new(db);
    let other = TestFolder::new();
    let (_, first, _) = picked_candidate(&tables, &tmp, "First Album").await;
    let (_, second, _) = picked_candidate(&tables, &other, "Second Album").await;
    let handle = parts.start().await.unwrap();
    for key in [&first, &second] {
        handle.select_candidate_file_tags(key.clone()).await.unwrap();
        handle
            .set_candidate_album_people(
                key,
                vec![crate::Credited::plain(crate::PersonAssignment::named("Artist"))],
            )
            .await
            .unwrap();
    }
    (handle, [tmp, other], first, second)
}

/// Wait for every one of `import_ids` to end cancelled, in whatever order
/// they end.
async fn await_cancelled(events: &mut crate::ImportEvents, import_ids: &[&str]) {
    let mut pending: std::collections::HashSet<String> =
        import_ids.iter().map(|id| id.to_string()).collect();
    while !pending.is_empty() {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("the import reports its end")
            .expect("the import event stream remains open");
        match event {
            ImportEvent::ImportProgress {
                progress: crate::ImportProgress::Cancelled { import_id },
                ..
            } => {
                pending.remove(&import_id);
            }
            ImportEvent::ImportProgress {
                progress:
                    crate::ImportProgress::Complete { import_id, .. }
                    | crate::ImportProgress::Failed { import_id, .. },
                ..
            } if pending.contains(&import_id) => {
                panic!("the cancelled import {import_id} ended some other way")
            }
            _ => {}
        }
    }
}

/// What a cancelled import leaves: nothing running for the candidate and no
/// failure on its row.
async fn assert_left_as_it_stood(handle: &ImportServiceHandle, key: &crate::CandidateKey) {
    assert!(handle.candidate_runtime(key).await.unwrap().is_none(), "nothing is running for {key}");
    let pane = handle.load_candidate(key).await.unwrap().expect("the candidate reads back");
    assert!(pane.import_status.is_none(), "{key} records no failure");
}

/// The candidate imports once more, now that nothing holds it.
async fn assert_imports_again(handle: &ImportServiceHandle, key: &crate::CandidateKey) {
    let mut events = handle.every_event();
    let import_id = handle
        .start_import(key)
        .await
        .expect("a cancelled candidate imports again")
        .expect_queued();
    await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("the import after the cancel failed: {error}"));
}

async fn album_count(handle: &ImportServiceHandle) -> i64 {
    crate::test_fixtures::library_rows::library_counts(&handle.services.store).await.albums
}

#[tokio::test(flavor = "multi_thread")]
async fn a_running_import_cancelled_writes_nothing() {
    let (handle, _tmp, key, _) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let import_id = handle.start_import(&key).await.unwrap().expect_queued();

    handle.cancel_import(&key).await.unwrap();
    await_cancelled(&mut events, &[&import_id]).await;
    runs.release();

    assert_eq!(album_count(&handle).await, 0, "no release was written");
    assert_left_as_it_stood(&handle, &key).await;
    assert_imports_again(&handle, &key).await;
    shut_down(handle).await;
}

/// The waiting import ends the moment it is cancelled, not when the worker
/// reaches it, and the worker then skips it.
#[tokio::test(flavor = "multi_thread")]
async fn a_waiting_import_cancelled_ends_at_once_and_never_runs() {
    let (handle, _tmp, running, waiting) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let running_id = handle.start_import(&running).await.unwrap().expect_queued();
    let waiting_id = handle.start_import(&waiting).await.unwrap().expect_queued();

    handle.cancel_import(&waiting).await.unwrap();
    await_cancelled(&mut events, &[&waiting_id]).await;
    assert_left_as_it_stood(&handle, &waiting).await;
    handle.cancel_import(&running).await.unwrap();
    await_cancelled(&mut events, &[&running_id]).await;
    runs.release();

    assert_eq!(album_count(&handle).await, 0, "neither import wrote a release");
    assert_imports_again(&handle, &waiting).await;
    shut_down(handle).await;
}

/// Ask to import `key`, and cancel it with `cancel` once its claim is stored
/// and before its command is on its way to the worker.
async fn cancel_between_claim_and_command<F>(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
    cancel: impl FnOnce(ImportServiceHandle) -> F,
) where
    F: std::future::Future<Output = Result<(), crate::ImportError>>,
{
    let claimed = handle.hold_imports(crate::import_cancel::HoldPoint::Claimed);
    let mut events = handle.every_event();
    let start = bae_util::test_spawn::task({
        let (handle, key) = (handle.clone(), key.clone());
        async move { handle.start_import(&key).await }
    });
    claimed.reached().await;

    cancel(handle.clone()).await.unwrap();

    assert_left_as_it_stood(handle, key).await;
    claimed.release();
    let import_id = start.await.unwrap().unwrap().expect_queued();
    await_cancelled(&mut events, &[&import_id]).await;
    // The worker takes the cancelled import's command up before this one's.
    assert_imports_again(handle, key).await;
    assert_eq!(album_count(handle).await, 1, "the cancelled import wrote no release");
}

/// A Cancel that arrives once an import has its candidate, and before its
/// command is on its way to the worker, stops it.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_cancelled_before_its_command_is_sent_never_runs() {
    let (handle, _tmp, key, _) = two_importable().await;
    let cancelled = key.clone();
    cancel_between_claim_and_command(&handle, &key, |handle| async move {
        handle.cancel_import(&cancelled).await
    })
    .await;
    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_every_import_ends_one_whose_command_is_not_sent() {
    let (handle, _tmp, key, _) = two_importable().await;
    cancel_between_claim_and_command(&handle, &key, |handle| async move {
        handle.cancel_all_imports().await
    })
    .await;
    shut_down(handle).await;
}

/// A cancel whose caller leaves while its write runs still stops the import's
/// work and says so.
async fn cancel_with_the_caller_gone<F>(
    cancel: impl FnOnce(ImportServiceHandle, crate::CandidateKey) -> F,
) where
    F: std::future::Future<Output = Result<(), crate::ImportError>>,
{
    let (handle, _tmp, key, _) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let import_id = handle.start_import(&key).await.unwrap().expect_queued();
    runs.reached().await;

    {
        let mut cancel = std::pin::pin!(cancel(handle.clone(), key.clone()));
        let asked = std::future::poll_fn(|cx| std::task::Poll::Ready(cancel.as_mut().poll(cx)));
        assert!(asked.await.is_pending(), "the cancel waits for its write");
    }

    await_cancelled(&mut events, &[&import_id]).await;
    runs.release();
    assert_left_as_it_stood(&handle, &key).await;
    shut_down(handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_whose_caller_leaves_ends_the_import() {
    cancel_with_the_caller_gone(|handle, key| async move { handle.cancel_import(&key).await })
        .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_of_every_import_whose_caller_leaves_ends_them() {
    cancel_with_the_caller_gone(|handle, _| async move { handle.cancel_all_imports().await }).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_every_import_ends_the_running_and_the_waiting() {
    let (handle, _tmp, running, waiting) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let running_id = handle.start_import(&running).await.unwrap().expect_queued();
    let waiting_id = handle.start_import(&waiting).await.unwrap().expect_queued();

    handle.cancel_all_imports().await.unwrap();
    await_cancelled(&mut events, &[&running_id, &waiting_id]).await;
    runs.release();

    assert_eq!(album_count(&handle).await, 0, "no release was written");
    for key in [&running, &waiting] {
        assert_left_as_it_stood(&handle, key).await;
    }
    assert_imports_again(&handle, &running).await;
    shut_down(handle).await;
}

/// A stop waits for no import to run to its end: it cancels the running one
/// and each one waiting behind it, and the worker ends them before it exits.
#[tokio::test(flavor = "multi_thread")]
async fn a_stop_cancels_the_running_import_and_each_waiting_one() {
    let (handle, _tmp, running, waiting) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let running_id = handle.start_import(&running).await.unwrap().expect_queued();
    let waiting_id = handle.start_import(&waiting).await.unwrap().expect_queued();
    runs.reached().await;

    let stopping = handle.clone();
    let stopped = bae_util::test_spawn::on_blocking_pool(move || stopping.stop_and_join());
    tokio::time::timeout(HANG_GUARD, stopped).await.expect("the stop waits for no held import");
    await_cancelled(&mut events, &[&running_id, &waiting_id]).await;

    assert_eq!(album_count(&handle).await, 0, "no release was written");
    for key in [&running, &waiting] {
        assert_left_as_it_stood(&handle, key).await;
    }
    runs.release();
}

/// The store refuses to change `key`'s row away from a queued import.
async fn refuse_ending_the_queued_import(library: &TestFolder) {
    crate::tables::ImportTables::fail_standing_writes_leaving_for_test(
        library.path(),
        crate::tables::import_state::StandingColumn::ImportStep,
        "queued",
    )
    .await;
}

async fn allow_ending_the_queued_import(library: &TestFolder) {
    crate::tables::ImportTables::allow_standing_writes_leaving_for_test(
        library.path(),
        crate::tables::import_state::StandingColumn::ImportStep,
        "queued",
    )
    .await;
}

/// A Cancel that can't be written fails and leaves the import waiting, and a
/// second one ends it once the store takes writes again.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_that_cannot_be_stored_fails_and_can_be_asked_again() {
    let (handle, tmp, running, waiting) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let running_id = handle.start_import(&running).await.unwrap().expect_queued();
    let waiting_id = handle.start_import(&waiting).await.unwrap().expect_queued();
    runs.reached().await;
    refuse_ending_the_queued_import(&tmp[0]).await;

    handle.cancel_import(&waiting).await.unwrap_err();
    handle.cancel_all_imports().await.unwrap_err();

    for key in [&running, &waiting] {
        let runtime = handle.candidate_runtime(key).await.unwrap().expect("the import goes on");
        assert!(runtime.import.is_some(), "{key} still imports");
    }

    allow_ending_the_queued_import(&tmp[0]).await;
    handle.cancel_import(&waiting).await.unwrap();
    await_cancelled(&mut events, &[&waiting_id]).await;
    handle.cancel_all_imports().await.unwrap();
    await_cancelled(&mut events, &[&running_id]).await;
    runs.release();
    assert_left_as_it_stood(&handle, &waiting).await;
    assert_left_as_it_stood(&handle, &running).await;
    shut_down(handle).await;
}

/// Once an import writes its release, a Cancel says that it came too late, a
/// Cancel all leaves the import alone, and the release lands.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancel_of_an_import_that_writes_its_release_comes_too_late() {
    let (handle, _tmp, key, _) = two_importable().await;
    let writes = handle.hold_imports(crate::import_cancel::HoldPoint::Write);
    let mut events = handle.every_event();
    let import_id = handle.start_import(&key).await.unwrap().expect_queued();
    writes.reached().await;

    let refused = handle.cancel_import(&key).await;
    handle.cancel_all_imports().await.unwrap();
    writes.release();

    assert!(matches!(refused, Err(crate::ImportError::ImportWriting)), "{refused:?}");
    await_import_outcome(&mut events, &import_id).await.expect("the release lands");
    shut_down(handle).await;
}

/// Cancelling what is not importing changes nothing and is not an error.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_importing_is_nothing_to_cancel() {
    let (handle, _tmp, key, _) = two_importable().await;
    handle.cancel_import(&key).await.unwrap();
    handle.cancel_all_imports().await.unwrap();
    assert!(handle.candidate_runtime(&key).await.unwrap().is_none());
    shut_down(handle).await;
}

/// Everything an import could leave behind: the library's records, the
/// candidates' recorded failures, where the import list places each row and
/// what it counts, and every file under the library's directory apart from
/// the database's own.
#[derive(Debug, PartialEq)]
struct StoreState {
    library: crate::test_fixtures::library_rows::LibraryTotals,
    failures: Vec<crate::tables::import_state::test_reads::RecordedImportFailure>,
    placements: Vec<crate::import_list::test_reads::PlacementStanding>,
    counts: Vec<crate::import_list::test_reads::PlacementCount>,
    files: Vec<PathBuf>,
}

async fn store_state(handle: &ImportServiceHandle, library_dir: &Path) -> StoreState {
    let store = &handle.services.store;
    let files = coven::files_under(library_dir)
        .into_iter()
        .filter(|path| {
            !path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("test.db"))
        })
        .collect();
    StoreState {
        library: crate::test_fixtures::library_rows::library_counts(store).await,
        failures: crate::tables::import_state::test_reads::every_import_failure(store).await,
        placements: crate::import_list::test_reads::every_placement_standing(store).await,
        counts: crate::import_list::test_reads::stored_counts(store).await,
        files,
    }
}

/// The next `phase` percent `import_id` reports on the stream.
async fn await_progress_of(
    events: &mut crate::ImportEvents,
    import_id: &str,
    phase: crate::ImportPhase,
) {
    loop {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("the progress arrives")
            .expect("the import event stream remains open");
        if let ImportEvent::ImportProgress {
            progress:
                crate::ImportProgress::Progress { import_id: reported, phase: reported_phase, .. },
            ..
        } = event
        {
            if reported == import_id && reported_phase == phase {
                return;
            }
        }
    }
}

/// A measuring thread held by [`ImportEventBus::hold_progress_at`], let go on
/// [`Self::release`] or on drop, so a test that fails first does not leave it
/// waiting.
struct HeldProgress<'a>(&'a crate::ImportEventBus);

impl<'a> HeldProgress<'a> {
    fn at(bus: &'a crate::ImportEventBus, phase: crate::ImportPhase) -> Self {
        bus.hold_progress_at(phase);
        Self(bus)
    }

    fn release(self) {}
}

impl Drop for HeldProgress<'_> {
    fn drop(&mut self) {
        self.0.release_send();
    }
}

/// Which step an import is at, in the order an import takes them.
fn import_position(import: &crate::ImportInFlight) -> u8 {
    use crate::{ImportPhase, ImportStep, PrepareStep};
    match import.step {
        ImportStep::Preparing(PrepareStep::Queued) => 0,
        ImportStep::Preparing(PrepareStep::ValidatingSourceFiles) => 1,
        ImportStep::Running(ImportPhase::ReadingFiles) => 2,
        ImportStep::Running(ImportPhase::MeasuringLoudness) => 3,
        ImportStep::Running(ImportPhase::Finalizing) => 4,
    }
}

/// Import `key` once more and follow what the candidate shows while it does:
/// it starts from the queue, its steps only ever move forward, and
/// the release lands.
async fn assert_imports_again_from_the_start(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
) {
    let mut events = handle.every_event();
    let mut changes = handle.runtime.every_change();
    let import_id =
        handle.start_import(key).await.expect("the candidate imports again").expect_queued();
    await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("the import after the first attempt failed: {error}"));

    let mut shown = Vec::new();
    while let Ok(change) = changes.try_recv() {
        match change {
            crate::candidate_runtime::CandidateRuntimeChange::Updated { key: changed, runtime }
                if changed == key.clone() =>
            {
                shown.extend(runtime.import)
            }
            _ => {}
        }
    }
    assert_eq!(
        shown.first(),
        Some(&crate::ImportInFlight {
            step: crate::ImportStep::Preparing(crate::PrepareStep::Queued),
        }),
        "the import starts from the queue, not where the last attempt stopped"
    );
    let positions: Vec<u8> = shown.iter().map(import_position).collect();
    assert!(
        positions.windows(2).all(|pair| pair[0] <= pair[1]),
        "the candidate's progress only moves forward: {shown:?}"
    );
}

/// An import cancelled part way through its work — every file read and
/// hashed, its tracks being measured — leaves the store exactly as it was.
/// What its measuring threads report after the cancel is not the
/// candidate's, and the next import starts from the beginning.
#[tokio::test(flavor = "multi_thread")]
async fn cancelled_mid_run_leaves_the_store_as_it_was_and_starts_over() {
    let (handle, tmp, key, _) = two_importable().await;
    let library_dir = tmp[0].path().to_path_buf();
    let before = store_state(&handle, &library_dir).await;
    let held = HeldProgress::at(&handle.services.event_tx, crate::ImportPhase::MeasuringLoudness);
    let mut events = handle.every_event();
    let import_id = handle.start_import(&key).await.unwrap().expect_queued();
    tokio::time::timeout(HANG_GUARD, handle.services.event_tx.send_held())
        .await
        .expect("the import reaches its measurement");

    handle.cancel_import(&key).await.unwrap();
    await_cancelled(&mut events, &[&import_id]).await;
    // The measuring thread says where it had got after the import ended.
    held.release();
    await_progress_of(&mut events, &import_id, crate::ImportPhase::MeasuringLoudness).await;

    assert_left_as_it_stood(&handle, &key).await;
    assert_eq!(
        store_state(&handle, &library_dir).await,
        before,
        "the cancelled import left nothing behind"
    );
    assert_imports_again_from_the_start(&handle, &key).await;
    shut_down(handle).await;
}

/// A failed import leaves its failure and nothing else, and the next import
/// starts from the beginning.
#[tokio::test(flavor = "multi_thread")]
async fn a_failed_import_leaves_only_its_failure_and_starts_over() {
    let (handle, tmp, key, _) = two_importable().await;
    let library_dir = tmp[0].path().to_path_buf();
    let mut before = store_state(&handle, &library_dir).await;
    let blocked = crate::tests::files::UnopenableFile::block(
        &tmp[0],
        &key.test_folder().join("02 Track.flac"),
    );
    let mut events = handle.every_event();
    let import_id = handle.start_import(&key).await.unwrap().expect_queued();
    await_import_outcome(&mut events, &import_id)
        .await
        .expect_err("a source that will not open fails the import");
    drop(blocked);

    let mut after = store_state(&handle, &library_dir).await;
    assert_eq!(std::mem::take(&mut before.failures), Vec::new());
    assert_eq!(std::mem::take(&mut after.failures).len(), 1, "the failure is recorded");
    // The list places the release by its failure — Found's import error,
    // under Needs You, with its last import failed — and no other row moves.
    let expected = std::mem::take(&mut before.placements)
        .into_iter()
        .map(|placed| match placed.key.as_slice() == key.as_bytes() && placed.item == "candidate" {
            true => crate::import_list::test_reads::PlacementStanding {
                pending_state: Some("import_error".to_string()),
                pending_entry: Some("needs_you".to_string()),
                import_failed: Some(1),
                ..placed
            },
            false => placed,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        std::mem::take(&mut after.placements),
        expected,
        "the failed release is Found's import error"
    );
    // Found's counts count it under Needs You with it.
    let counts = |state: &mut StoreState| {
        std::mem::take(&mut state.counts)
            .into_iter()
            .map(|kept| {
                format!("{} | {} | {:?} | {}", kept.tab, kept.item, kept.pending_entry, kept.count)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(&mut before), ["pending | candidate | Some(\"not_looked_up\") | 2"]);
    assert_eq!(
        counts(&mut after),
        [
            "pending | candidate | Some(\"needs_you\") | 1",
            "pending | candidate | Some(\"not_looked_up\") | 1"
        ]
    );
    assert_eq!(after, before, "the failed import left nothing else behind");
    assert!(handle.candidate_runtime(&key).await.unwrap().is_none(), "nothing is running");

    assert_imports_again_from_the_start(&handle, &key).await;
    let pane = handle.load_candidate(&key).await.unwrap().unwrap();
    assert!(
        matches!(pane.import_status, Some(crate::CandidateImportStatus::Complete { .. })),
        "the import that landed answers the one that failed"
    );
    shut_down(handle).await;
}

/// A retry of a failed import that is cancelled leaves the failure it was
/// retrying: the candidate is as it stood before the retry was asked for.
#[tokio::test(flavor = "multi_thread")]
async fn a_cancelled_retry_leaves_the_failure_it_retried() {
    let (handle, tmp, key, _) = two_importable().await;
    let library_dir = tmp[0].path().to_path_buf();
    let blocked = crate::tests::files::UnopenableFile::block(
        &tmp[0],
        &key.test_folder().join("02 Track.flac"),
    );
    let mut events = handle.every_event();
    let failed = handle.start_import(&key).await.unwrap().expect_queued();
    let error = await_import_outcome(&mut events, &failed)
        .await
        .expect_err("a source that will not open fails the import");
    drop(blocked);
    let before = store_state(&handle, &library_dir).await;

    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let retry = handle.start_import(&key).await.unwrap().expect_queued();
    handle.cancel_import(&key).await.unwrap();
    await_cancelled(&mut events, &[&retry]).await;
    runs.release();

    assert_eq!(
        store_state(&handle, &library_dir).await,
        before,
        "the cancelled retry left the store as it was"
    );
    let pane = handle.load_candidate(&key).await.unwrap().unwrap();
    assert_eq!(
        pane.failure().map(|failure| failure.error),
        Some(bae_diagnostics::UiError::diagnostic(bae_diagnostics::UiErrorCategory::Import, error)),
        "the failure the retry was answering still stands"
    );
    shut_down(handle).await;
}

/// A waiting import cancelled and asked for again before the worker reaches
/// it: the command the cancel left in the queue is skipped, and the import
/// asked for since is the one that runs and lands.
#[tokio::test(flavor = "multi_thread")]
async fn an_import_asked_for_again_after_a_waiting_cancel_is_the_one_that_runs() {
    let (handle, _tmp, running, waiting) = two_importable().await;
    let runs = handle.hold_imports(crate::import_cancel::HoldPoint::Run);
    let mut events = handle.every_event();
    let running_id = handle.start_import(&running).await.unwrap().expect_queued();
    let cancelled_id = handle.start_import(&waiting).await.unwrap().expect_queued();
    handle.cancel_import(&waiting).await.unwrap();
    await_cancelled(&mut events, &[&cancelled_id]).await;

    let again_id = handle
        .start_import(&waiting)
        .await
        .expect("the cancelled candidate is asked for again")
        .expect_queued();
    runs.release();

    let mut outcomes = std::collections::HashMap::new();
    while !(outcomes.contains_key(&running_id) && outcomes.contains_key(&again_id)) {
        let event = tokio::time::timeout(HANG_GUARD, events.recv())
            .await
            .expect("both imports end")
            .expect("the import event stream remains open");
        if let ImportEvent::ImportProgress { progress, .. } = event {
            match progress {
                crate::ImportProgress::Complete { .. }
                | crate::ImportProgress::Failed { .. }
                | crate::ImportProgress::Cancelled { .. } => {
                    let import_id = progress.import_id().to_string();
                    assert_ne!(import_id, cancelled_id, "the cancelled command ran");
                    outcomes.insert(import_id, progress_kind(&progress));
                }
                crate::ImportProgress::Preparing { .. }
                | crate::ImportProgress::Progress { .. }
                | crate::ImportProgress::RemoteUploadQueued { .. } => {}
            }
        }
    }
    assert_eq!(outcomes[&running_id], "complete");
    assert_eq!(outcomes[&again_id], "complete");
    assert_eq!(album_count(&handle).await, 2);
    assert!(handle.candidate_runtime(&waiting).await.unwrap().is_none(), "nothing is left running");
    shut_down(handle).await;
}

fn progress_kind(progress: &crate::ImportProgress) -> &'static str {
    match progress {
        crate::ImportProgress::Complete { .. } => "complete",
        crate::ImportProgress::Failed { .. } => "failed",
        crate::ImportProgress::Cancelled { .. } => "cancelled",
        crate::ImportProgress::Preparing { .. }
        | crate::ImportProgress::Progress { .. }
        | crate::ImportProgress::RemoteUploadQueued { .. } => "running",
    }
}
