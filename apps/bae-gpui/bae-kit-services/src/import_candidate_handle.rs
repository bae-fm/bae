use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbumPick, BridgeCandidateEditField, BridgeCatalogApply, BridgeCatalogApplyStep,
    BridgeCoverSelection, BridgeCredited, BridgeError, BridgeImport, BridgeLookupChoiceEdit,
    BridgePaneOutcome, BridgePressingFactEdit, BridgePressingLink, BridgeRawLabelEdit,
    BridgeRawTrackEdit, BridgeSearchQuery, BridgeSheetPlace, BridgeTrackPersonAssignments,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::ImportAnswer;

/// One apply of a catalog release the app follows: the bridge's apply, which core writes the
/// apply's steps to, and the step the apply waits on.
pub struct CatalogApply {
    /// `None` where no core runs the apply.
    pub apply: Option<Arc<BridgeCatalogApply>>,
    pub steps: Arc<PulledValues<Option<BridgeCatalogApplyStep>>>,
}

/// A command on one candidate's pane, whose failure core states on that pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaneCommand {
    ReadFileTags,
    KeepDraft,
    LinkSharedAlbum,
    Unlink,
    StartImport,
    EditLookupChoices(BridgeLookupChoiceEdit),
}

/// One change to what core holds for a candidate.
#[derive(Clone, Debug)]
pub enum CandidateEdit {
    Cover(BridgeCoverSelection),
    Field { field: BridgeCandidateEditField, value: String },
    Labels(Vec<BridgeRawLabelEdit>),
    Barcodes(Vec<String>),
    PressingFact(BridgePressingFactEdit),
    Album(BridgeAlbumPick),
    AlbumPeople(Vec<BridgeCredited>),
    Track(BridgeRawTrackEdit),
    TrackPeople { track_ids: Vec<String>, assignments: BridgeTrackPersonAssignments },
    SheetBinding { sheet_file_id: String, file_reference: String, audio_file_id: Option<String> },
    SheetPlace { sheet_file_id: String, place: BridgeSheetPlace },
    StartSearch(BridgeSearchQuery),
    RetrySearch,
    IdentifyAutomatically,
    CancelIdentification,
}

/// A change to the identification of a library release the person identifies again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseIdentification {
    Identify,
    EditLookupChoices(BridgeLookupChoiceEdit),
    End,
}

type SelectRelease = Box<
    dyn Fn(
        Vec<u8>,
        BridgePressingLink,
        Option<Arc<BridgeCatalogApply>>,
    ) -> ImportAnswer<BridgePaneOutcome>,
>;

/// The commands on import candidates.
pub struct ImportCandidateHandle {
    pub catalog_apply: Box<dyn Fn() -> CatalogApply>,
    pub select_release: SelectRelease,
    pub run: Box<dyn Fn(Vec<u8>, PaneCommand) -> ImportAnswer<BridgePaneOutcome>>,
    pub edit: Box<dyn Fn(Vec<u8>, CandidateEdit) -> ImportAnswer<()>>,
    pub clear_metadata: Box<dyn Fn(Vec<u8>) -> ImportAnswer<u64>>,
    pub read_document: Box<dyn Fn(Vec<u8>, String) -> ImportAnswer<String>>,
    pub rerun_identify: Box<dyn Fn(Vec<u8>)>,
    pub identify_release: Box<dyn Fn(String, ReleaseIdentification) -> ImportAnswer<()>>,
    /// Fetch what the catalogs offer the candidate's cover picker and store it.
    pub refresh_candidate_covers: Box<dyn Fn(Vec<u8>) -> ImportAnswer<()>>,
    /// Fetch what the catalogs offer the library release's cover picker and store it.
    pub refresh_release_covers: Box<dyn Fn(String) -> ImportAnswer<()>>,
}

impl ImportCandidateHandle {
    pub(crate) fn bridge(import: Arc<BridgeImport>) -> Self {
        let applies = import.clone();
        let select = import.clone();
        let run = import.clone();
        let edit = import.clone();
        let clear = import.clone();
        let document = import.clone();
        let rerun = import.clone();
        let candidate_covers = import.clone();
        let release_covers = import.clone();
        Self {
            refresh_candidate_covers: Box::new(move |key| {
                Box::pin(candidate_covers.clone().refresh_candidate_covers(key))
            }),
            refresh_release_covers: Box::new(move |release| {
                Box::pin(release_covers.clone().refresh_release_covers(release))
            }),
            catalog_apply: Box::new(move || {
                let apply = applies.catalog_apply();
                let steps = crate::people_reads::pulled!(
                    applies.subscribe_catalog_apply_step(apply.clone())
                );
                CatalogApply { apply: Some(apply), steps }
            }),
            select_release: Box::new(move |key, link, apply| {
                Box::pin(select.clone().select_candidate_release(key, link, apply))
            }),
            run: Box::new(move |key, command| Box::pin(run_command(run.clone(), key, command))),
            edit: Box::new(move |key, change| Box::pin(write_edit(edit.clone(), key, change))),
            clear_metadata: Box::new(move |key| {
                Box::pin(clear.clone().clear_candidate_metadata(key))
            }),
            read_document: Box::new(move |key, file| {
                Box::pin(document.clone().read_candidate_document(key, file))
            }),
            rerun_identify: Box::new(move |key| rerun.rerun_identify_for_candidate(key)),
            identify_release: Box::new(move |release, change| {
                let import = import.clone();
                Box::pin(async move {
                    match change {
                        ReleaseIdentification::Identify => {
                            import.auto_identify_release(release).await
                        }
                        ReleaseIdentification::EditLookupChoices(edit) => {
                            import.edit_release_lookup_choices(release, edit).await
                        }
                        ReleaseIdentification::End => {
                            import.end_release_identification(release).await
                        }
                    }
                })
            }),
        }
    }
}

async fn run_command(
    import: Arc<BridgeImport>,
    key: Vec<u8>,
    command: PaneCommand,
) -> Result<BridgePaneOutcome, BridgeError> {
    match command {
        PaneCommand::ReadFileTags => import.read_candidate_file_tags(key).await,
        PaneCommand::KeepDraft => import.keep_candidate_draft(key).await,
        PaneCommand::LinkSharedAlbum => import.link_candidate_shared_album(key).await,
        PaneCommand::Unlink => import.unlink_candidate_release(key).await,
        PaneCommand::StartImport => import.start_import(key).await,
        PaneCommand::EditLookupChoices(edit) => {
            import.edit_candidate_lookup_choices(key, edit).await
        }
    }
}

async fn write_edit(
    import: Arc<BridgeImport>,
    key: Vec<u8>,
    edit: CandidateEdit,
) -> Result<(), BridgeError> {
    match edit {
        CandidateEdit::Cover(cover) => import.set_candidate_cover(key, cover).await,
        CandidateEdit::Field { field, value } => {
            import.set_candidate_edit_field(key, field, value).await
        }
        CandidateEdit::Labels(labels) => import.set_candidate_labels(key, labels).await,
        CandidateEdit::Barcodes(barcodes) => import.set_candidate_barcodes(key, barcodes).await,
        CandidateEdit::PressingFact(fact) => import.set_candidate_pressing_fact(key, fact).await,
        CandidateEdit::Album(pick) => import.set_candidate_album(key, pick).await,
        CandidateEdit::AlbumPeople(people) => import.set_candidate_album_people(key, people).await,
        CandidateEdit::Track(track) => import.set_candidate_track_edit(key, track).await,
        CandidateEdit::TrackPeople { track_ids, assignments } => {
            import.set_candidate_track_people(key, track_ids, assignments).await
        }
        CandidateEdit::SheetBinding { sheet_file_id, file_reference, audio_file_id } => {
            import.set_sheet_binding(key, sheet_file_id, file_reference, audio_file_id).await
        }
        CandidateEdit::SheetPlace { sheet_file_id, place } => {
            import.set_sheet_place(key, sheet_file_id, place).await
        }
        CandidateEdit::StartSearch(query) => import.start_candidate_search(key, query).await,
        CandidateEdit::RetrySearch => import.retry_candidate_search(key).await,
        CandidateEdit::IdentifyAutomatically => import.identify_automatically(key).await,
        CandidateEdit::CancelIdentification => import.cancel_candidate_identification(key).await,
    }
}
