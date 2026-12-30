//! The identification tests' view of the imports identification starts.

use super::*;

/// Every import the worker reports on for `key` until one ends: the ids it
/// reported under, and the error the ending one failed with, if it failed.
pub(crate) async fn await_import_ending(
    events: &mut crate::ImportEvents,
    key: &crate::CandidateKey,
) -> (std::collections::BTreeSet<String>, Option<String>) {
    let mut ids = std::collections::BTreeSet::new();
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = events.recv().await.expect("the import event bus stays open");
            let ImportEvent::ImportProgress { candidate_key, progress } = event else {
                continue;
            };
            if candidate_key != key.clone() {
                continue;
            }
            match progress {
                crate::ImportProgress::Preparing { import_id, .. }
                | crate::ImportProgress::Progress { import_id, .. }
                | crate::ImportProgress::RemoteUploadQueued { import_id, .. } => {
                    ids.insert(import_id);
                }
                crate::ImportProgress::Complete { import_id, .. } => {
                    ids.insert(import_id);
                    return None;
                }
                crate::ImportProgress::Failed { import_id, error } => {
                    ids.insert(import_id);
                    return Some(error);
                }
                crate::ImportProgress::Cancelled { import_id } => {
                    ids.insert(import_id);
                    return Some("cancelled".to_string());
                }
            }
        }
    })
    .await
    .map(|failure| (ids, failure))
    .expect("an import of the candidate ends")
}

/// Nothing imported `key`, asked once the queue is done with it: the worker
/// runs every import it was handed before it stops, so `events` then holds
/// every report there will be.
pub(crate) async fn assert_no_import(
    fixture: &Fixture,
    events: &mut crate::ImportEvents,
    key: &crate::CandidateKey,
    after: &str,
) {
    let import = fixture.import.clone();
    bae_util::test_spawn::on_blocking_pool(move || import.stop_and_join()).await;
    for event in drain_events(events) {
        if let ImportEvent::ImportProgress { candidate_key, progress } = event {
            assert_ne!(
                &candidate_key, key,
                "nothing imports {key} after {after}, got {progress:?}"
            );
        }
    }
}

/// Stand in for starting an import: the claim, then the worker's first
/// `ImportProgress`, in that order.
pub(crate) async fn start_import_for(fixture: &Fixture, candidate: &Path) {
    let candidate_key = crate::CandidateKey::folder(candidate);
    fixture.import.claim_candidate_for_import(&candidate_key, "import-running").await;
    fixture.import.emit_event_for_test(ImportEvent::ImportProgress {
        candidate_key,
        progress: crate::ImportProgress::Preparing {
            import_id: "import-running".to_string(),
            step: crate::PrepareStep::ValidatingSourceFiles,
        },
    });
}
