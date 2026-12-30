use super::*;
use crate::selected_reads::selection_params;
use bae_import_base::IdentificationStatus;
use bae_import_base::TriagePlacement;
use bae_import_base::TriageRuntimeFacts;
use bae_import_base::TriageTab;
use bae_store::WriteStatements as _;

/// One library for every call of a test: each call plants a row, reads its
/// commands and erases the row.
struct Library {
    pub db: bae_store::Store,
    _tmp: bae_util::test_files::TestFolder,
}

pub(crate) trait ActionsLibrary {
    async fn new() -> Self;
}

impl ActionsLibrary for Library {
    async fn new() -> Self {
        let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await;
        Self { db, _tmp }
    }
}

/// The columns of one release's `import_list_placement` row that its command
/// columns read. `lookup` is the stored `lookup` column: `"answered"`,
/// `"failed"`, or `None` with no lookup stored.
struct PlacementRow {
    actionable: bool,
    placement: TriagePlacement,
    draft_valid: bool,
    lookup: Option<&'static str>,
    separable: bool,
}

impl PlacementRow {
    fn of(
        actionable: bool,
        placement: &TriagePlacement,
        draft_valid: bool,
        lookup: Option<&'static str>,
        separable: bool,
    ) -> Self {
        Self { actionable, placement: *placement, draft_valid, lookup, separable }
    }

    /// The commands a release offers, read by the list's selection over a
    /// library that places it with these columns and holds a standing of
    /// the given facts.
    async fn actions(&self, lib: &Library, live: &TriageRuntimeFacts) -> Vec<CandidateAction> {
        let (tab, pending_state, failed) = match self.placement {
            TriagePlacement::Pending => ("pending", Some("not_looked_up"), false),
            TriagePlacement::Failed => ("pending", Some("import_error"), true),
            TriagePlacement::Done => ("done", None, false),
            TriagePlacement::Skipped => ("skipped", None, false),
        };
        let db = &lib.db;
        let key = bae_import_base::CandidateKey::from(b"k".to_vec());
        let planted = key.clone();
        let (actionable, draft_valid, lookup, separable) =
            (self.actionable, self.draft_valid, self.lookup, self.separable);
        let live = live.clone();
        db.call(move |sql| {
            bae_import_tables::import_state::plant_facts_on(sql, &planted, &live)?;
            sql.run(&super::test_reads::PlantPlacementParams {
                key: &planted,
                tab,
                pending_state,
                actionable,
                import_failed: failed,
                draft_valid,
                lookup,
                separable,
            })?;
            Ok(())
        })
        .await
        .unwrap();
        // Two keys naming the release select it twice, so the selection
        // offers Combine too, counting no row unless the release can join one.
        let rows = db.read_rows(selection_params(&[key.clone(), key.clone()])).await.unwrap();
        let actions = rows
            .into_iter()
            .filter_map(|row| Some((row.command?, row.offering?)))
            .filter(|(_, offering)| *offering > 0)
            .map(|(command, _)| CandidateAction::ALL[usize::try_from(command).unwrap()])
            .collect();
        // The next call plants its own row under the same key.
        db.call(move |sql| {
            bae_import_tables::import_state::plant_facts_on(
                sql,
                &key,
                &TriageRuntimeFacts::default(),
            )?;
            sql.run(&super::test_reads::ErasePlacementParams { key: &key })?;
            Ok(())
        })
        .await
        .unwrap();
        actions
    }
}

fn placed(placement: TriagePlacement, lookup: Option<&'static str>) -> PlacementRow {
    PlacementRow::of(true, &placement, true, lookup, false)
}

fn identifying(status: IdentificationStatus) -> TriageRuntimeFacts {
    TriageRuntimeFacts { identification: Some(status), import: None }
}

/// Import is offered for a candidate on Pending — a failed attempt
/// included — whose draft would import.
#[tokio::test]
async fn every_pending_candidate_with_a_valid_draft_offers_import() {
    let lib = Library::new().await;
    let rest = TriageRuntimeFacts::default();
    for placement in [
        TriagePlacement::Pending,
        TriagePlacement::Failed,
        TriagePlacement::Skipped,
        TriagePlacement::Done,
    ] {
        let pending = placement.tab() == TriageTab::Pending;
        assert_eq!(
            placed(placement, None).actions(&lib, &rest).await.contains(&CandidateAction::Import),
            pending,
            "{placement:?}"
        );
        assert!(!PlacementRow::of(true, &placement, false, None, false)
            .actions(&lib, &rest)
            .await
            .contains(&CandidateAction::Import));
        assert_eq!(
            PlacementRow::of(false, &placement, true, None, false)
                .actions(&lib, &TriageRuntimeFacts::default())
                .await,
            vec![CandidateAction::RevealFolder],
            "a candidate that cannot be acted on still shows where it is"
        );
    }
}

#[tokio::test]
async fn skipped_candidates_offer_restore_without_replacing_metadata() {
    let lib = Library::new().await;
    assert_eq!(
        placed(TriagePlacement::Skipped, None).actions(&lib, &TriageRuntimeFacts::default()).await,
        vec![CandidateAction::Combine, CandidateAction::Restore, CandidateAction::RevealFolder]
    );
}

/// An import owning the candidate takes every command away but cancelling
/// it, the skip included, wherever the tables still place it — whether it
/// is still waiting for the worker or running.
#[tokio::test]
async fn a_queued_or_running_import_offers_only_its_cancel() {
    let lib = Library::new().await;
    for step in [
        bae_import_base::ImportStep::Preparing(bae_import_base::PrepareStep::Queued),
        bae_import_base::ImportStep::Preparing(bae_import_base::PrepareStep::ValidatingSourceFiles),
        bae_import_base::ImportStep::Running(bae_import_base::ImportPhase::ReadingFiles),
    ] {
        let importing = TriageRuntimeFacts { identification: None, import: Some(step) };
        for placement in [TriagePlacement::Pending, TriagePlacement::Failed] {
            assert_eq!(
                placed(placement, None).actions(&lib, &importing).await,
                vec![CandidateAction::CancelImport, CandidateAction::RevealFolder],
                "{step:?}, {placement:?}"
            );
        }
    }
}

/// An import writing its release completes whatever is asked, so it is
/// not offered a cancel it would refuse.
#[tokio::test]
async fn an_import_writing_its_release_offers_no_cancel() {
    let lib = Library::new().await;
    let writing = TriageRuntimeFacts {
        identification: None,
        import: Some(bae_import_base::ImportStep::Running(
            bae_import_base::ImportPhase::Finalizing,
        )),
    };
    assert_eq!(
        placed(TriagePlacement::Pending, None).actions(&lib, &writing).await,
        vec![CandidateAction::RevealFolder]
    );
}

#[tokio::test]
async fn a_draft_cannot_be_replaced_while_identification_is_running() {
    let lib = Library::new().await;
    for status in [
        IdentificationStatus::Queued,
        IdentificationStatus::Running,
        IdentificationStatus::Finalizing,
    ] {
        assert_eq!(
            placed(TriagePlacement::Pending, Some("answered"))
                .actions(&lib, &identifying(status))
                .await,
            vec![
                CandidateAction::Combine,
                CandidateAction::CancelIdentification,
                CandidateAction::Skip,
                CandidateAction::RevealFolder
            ]
        );
    }
}

/// While the release a run picked unattended is read, the row offers
/// importing once it is stored — whether or not the draft stored now would
/// import, since it is not what imports — until that is asked.
#[tokio::test]
async fn a_pick_being_read_offers_import_until_it_is_asked() {
    let lib = Library::new().await;
    for draft_valid in [true, false] {
        let row = PlacementRow::of(true, &TriagePlacement::Pending, draft_valid, None, false);
        assert_eq!(
            row.actions(
                &lib,
                &identifying(IdentificationStatus::ReadingPick { import_asked: false })
            )
            .await,
            vec![
                CandidateAction::Import,
                CandidateAction::Combine,
                CandidateAction::CancelIdentification,
                CandidateAction::Skip,
                CandidateAction::RevealFolder
            ],
            "draft valid: {draft_valid}"
        );
        assert_eq!(
            row.actions(
                &lib,
                &identifying(IdentificationStatus::ReadingPick { import_asked: true })
            )
            .await,
            vec![
                CandidateAction::Combine,
                CandidateAction::CancelIdentification,
                CandidateAction::Skip,
                CandidateAction::RevealFolder
            ],
            "draft valid: {draft_valid}"
        );
    }
}

/// A candidate nobody has answered yet is Pending, and a run in flight for
/// it leaves only cancelling the run, the skip and the combine, which end the
/// run — it is about to write the answer every other command would overwrite.
#[tokio::test]
async fn active_identification_cannot_be_overwritten_by_a_bulk_action() {
    let lib = Library::new().await;
    for status in [
        IdentificationStatus::Queued,
        IdentificationStatus::Running,
        IdentificationStatus::Finalizing,
    ] {
        assert_eq!(
            placed(TriagePlacement::Pending, None).actions(&lib, &identifying(status)).await,
            vec![
                CandidateAction::Combine,
                CandidateAction::CancelIdentification,
                CandidateAction::Skip,
                CandidateAction::RevealFolder
            ]
        );
    }
}

/// How a candidate's folders are read is offered while no import runs for it
/// and it is not imported, whatever its identification stands at: a grouping
/// separates — even one that cannot be worked on, which separating fixes —
/// and anything else that can be acted on combines.
#[tokio::test]
async fn a_candidate_offers_separating_or_combining_unless_it_is_importing_or_imported() {
    let lib = Library::new().await;
    let rest = TriageRuntimeFacts::default();
    let grouped = PlacementRow::of(true, &TriagePlacement::Pending, true, None, true);
    assert!(grouped.actions(&lib, &rest).await.contains(&CandidateAction::Separate));
    assert!(!grouped.actions(&lib, &rest).await.contains(&CandidateAction::Combine));
    let blocked = PlacementRow::of(false, &TriagePlacement::Failed, true, None, true);
    assert_eq!(
        blocked.actions(&lib, &rest).await,
        vec![CandidateAction::Separate, CandidateAction::RevealFolder]
    );
    let lone = placed(TriagePlacement::Pending, Some("answered"));
    assert!(lone.actions(&lib, &rest).await.contains(&CandidateAction::Combine));
    let done = PlacementRow::of(true, &TriagePlacement::Done, true, None, true);
    assert_eq!(done.actions(&lib, &rest).await, vec![CandidateAction::RevealFolder]);
    let importing = TriageRuntimeFacts {
        identification: None,
        import: Some(bae_import_base::ImportStep::Running(
            bae_import_base::ImportPhase::ReadingFiles,
        )),
    };
    assert!(!grouped.actions(&lib, &importing).await.contains(&CandidateAction::Separate));
    assert!(!lone.actions(&lib, &importing).await.contains(&CandidateAction::Combine));
}

/// A release that is being identified offers both too, since either command
/// ends the identification.
async fn an_identifying_candidate_offers_separating_or_combining(status: IdentificationStatus) {
    let lib = Library::new().await;
    let grouped = PlacementRow::of(true, &TriagePlacement::Pending, true, None, true);
    let lone = placed(TriagePlacement::Pending, Some("answered"));
    let identifying = identifying(status);
    assert!(grouped.actions(&lib, &identifying).await.contains(&CandidateAction::Separate));
    assert!(lone.actions(&lib, &identifying).await.contains(&CandidateAction::Combine));
}

macro_rules! an_identifying_candidate_offers_separating_or_combining {
    ($($test:ident: $status:expr;)*) => {$(
        #[tokio::test]
        async fn $test() {
            an_identifying_candidate_offers_separating_or_combining($status).await;
        }
    )*};
}

an_identifying_candidate_offers_separating_or_combining! {
    a_queued_candidate_offers_separating_or_combining: IdentificationStatus::Queued;
    a_running_candidate_offers_separating_or_combining: IdentificationStatus::Running;
    a_finalizing_candidate_offers_separating_or_combining: IdentificationStatus::Finalizing;
    a_candidate_reading_its_pick_offers_separating_or_combining:
        IdentificationStatus::ReadingPick { import_asked: false };
    a_candidate_asked_to_import_offers_separating_or_combining:
        IdentificationStatus::ReadingPick { import_asked: true };
}

/// A candidate is offered identifying only while no lookup is stored for
/// its files — the rule Automatic follows, which shows a stored one as it
/// stood. A failed lookup is retried rather than identified again.
#[tokio::test]
async fn only_a_candidate_with_no_stored_lookup_offers_identify() {
    let lib = Library::new().await;
    let rest = TriageRuntimeFacts::default();
    for placement in [TriagePlacement::Pending, TriagePlacement::Failed] {
        assert!(placed(placement, None)
            .actions(&lib, &rest)
            .await
            .contains(&CandidateAction::Identify));
        for lookup in ["answered", "failed"] {
            assert!(
                !placed(placement, Some(lookup))
                    .actions(&lib, &rest)
                    .await
                    .contains(&CandidateAction::Identify),
                "{placement:?} with a stored {lookup:?} lookup"
            );
        }
    }
}

#[tokio::test]
async fn lookup_and_finalization_failures_offer_retry() {
    let lib = Library::new().await;
    for placement in [TriagePlacement::Pending, TriagePlacement::Failed] {
        assert!(placed(placement, Some("failed"))
            .actions(&lib, &TriageRuntimeFacts::default())
            .await
            .contains(&CandidateAction::RetryIdentification));
    }
    let failure = identifying(IdentificationStatus::FinalizationFailed {
        failure: bae_import_base::SaveFailure::NotWritten {
            error: "Provider unavailable".to_owned(),
        },
    });
    assert!(placed(TriagePlacement::Pending, None)
        .actions(&lib, &failure)
        .await
        .contains(&CandidateAction::RetryIdentification));
    assert!(!placed(TriagePlacement::Pending, None)
        .actions(&lib, &TriageRuntimeFacts::default())
        .await
        .contains(&CandidateAction::RetryIdentification));
    assert!(
        !placed(TriagePlacement::Pending, Some("answered"))
            .actions(&lib, &TriageRuntimeFacts::default())
            .await
            .contains(&CandidateAction::RetryIdentification),
        "a lookup that finished offers no retry"
    );
}

/// An answer whose release cannot be read into the draft fails the same
/// way on every run, so neither identifying nor retrying is offered.
#[tokio::test]
async fn an_answer_that_fails_again_offers_no_retry() {
    let lib = Library::new().await;
    let failure = identifying(IdentificationStatus::FinalizationFailed {
        failure: bae_import_base::SaveFailure::Inapplicable {
            error: "the release lists a track with no title".to_owned(),
        },
    });
    let actions = placed(TriagePlacement::Pending, None).actions(&lib, &failure).await;
    assert!(!actions.contains(&CandidateAction::RetryIdentification));
    assert!(!actions.contains(&CandidateAction::Identify));
}
