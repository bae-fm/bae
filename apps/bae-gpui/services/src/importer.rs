//! The import flow's calls: the watched folders, identification and search, the edits of one
//! candidate's draft, the import itself and the import settings. Beside the calls, the writes
//! of each candidate's draft and cover that core has yet to answer.

use std::{collections::BTreeSet, future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAlbumPick, BridgeAudioFile, BridgeBarcodeChange, BridgeCandidateEditField,
    BridgeCatalogApply, BridgeCatalogService, BridgeCoverSelection, BridgeCreditsEdit, BridgeError,
    BridgeFolderReleaseDecisionKey, BridgeImport, BridgeImportDestination, BridgeLabelChange,
    BridgeLookupCatalog, BridgeLookupChoiceEdit, BridgePaneOutcome, BridgePressingFactEdit,
    BridgePressingLink, BridgeSearchQuery, BridgeSettings, BridgeSheetPlace, BridgeTrackChange,
    BridgeTrackPersonAssignments,
};
use bae_gpui_bae_kit_services::CatalogApply;
use bae_gpui_bae_kit_store::pulled;
use gpui::App;

use crate::{
    commit_fields::Stored,
    serial_commands::{all_stored, KeyedSerialCommands, SerialCommands},
};

/// The importer's writes to the found folders. Each open library has one set, which its import
/// list and a folder's pane share, so each change to a folder takes its turn behind the ones
/// before it, also after the person showed another folder and returned. Clones share the writes.
#[derive(Clone, Default)]
pub struct ImporterWrites {
    /// The changes to a candidate's draft and the commands that replace it.
    pub draft_writes: KeyedSerialCommands,
    /// The writes of the covers the person drops on a candidate's cover or picks in *Change
    /// cover*: core refuses a cover write that another one overtook. core runs one to its end, so
    /// nothing cancels one, and the person is told of a refused one whatever the pane shows by
    /// then.
    pub cover_writes: KeyedSerialCommands,
}

impl ImporterWrites {
    /// How many changes to the draft and the cover of the candidate at `key` core has refused.
    pub fn refused_changes(&self, key: &[u8]) -> usize {
        self.draft_writes.of(key).refused() + self.cover_writes.of(key).refused()
    }

    /// Answers once core has answered the writes of the drafts of the candidates at `keys` that
    /// are unanswered when the effects the caller has queued have run: the keys of those of
    /// which it refused one. A field that the caller asked to send its text takes the request in
    /// those effects, so its write is among these, and no task runs before them, so no write
    /// made after the caller's update is. The error says that the app closed before they ran.
    pub fn drain_drafts_after_effects(
        &self,
        keys: Vec<Vec<u8>>,
        cx: &mut App,
    ) -> impl Future<Output = Result<BTreeSet<Vec<u8>>, async_channel::RecvError>> + 'static {
        let writes = self.clone();
        let (taken, drain) = async_channel::bounded(1);
        cx.defer(move |_| {
            let drafts = keys.iter().map(|key| (key.clone(), writes.draft_writes.of(key).drain()));
            if taken.try_send(refused_among(drafts.collect())).is_err() {
                tracing::debug!("Nothing waits for the drafts' writes");
            }
        });
        async move { Ok(drain.recv().await?.await) }
    }

    /// Answers once core has answered the writes of the drafts and the covers of the candidates
    /// at `keys` that it has not answered now: the keys of those of which it refused one.
    pub fn drain_changes(
        &self,
        keys: &[Vec<u8>],
    ) -> impl Future<Output = BTreeSet<Vec<u8>>> + 'static {
        let changes = keys.iter().map(|key| {
            let drafts = self.draft_writes.of(key).drain();
            (key.clone(), all_stored([drafts, self.cover_writes.of(key).drain()]))
        });
        refused_among(changes.collect())
    }

    /// The writes of the drafts and covers of the candidates at `keys`.
    pub fn of_candidates(&self, keys: &[Vec<u8>]) -> Vec<SerialCommands> {
        let drafts = keys.iter().map(|key| self.draft_writes.of(key));
        drafts.chain(keys.iter().map(|key| self.cover_writes.of(key))).collect()
    }
}

/// Answers once each of `waits` has: the keys of those that answer a refusal.
async fn refused_among(waits: Vec<(Vec<u8>, impl Future<Output = Stored>)>) -> BTreeSet<Vec<u8>> {
    let mut refused = BTreeSet::new();
    for (key, wait) in waits {
        if wait.await.is_err() {
            refused.insert(key);
        }
    }
    refused
}

/// The bridge's objects behind an open library's [`Importer`].
pub struct AppHandleImporter {
    import: Arc<BridgeImport>,
    settings: Arc<BridgeSettings>,
}

impl AppHandleImporter {
    pub(crate) fn new(import: Arc<BridgeImport>, settings: Arc<BridgeSettings>) -> Self {
        Self { import, settings }
    }
}

/// Declares [`Importer`] and its bridge implementation from one list, where each call names the
/// part of [`AppHandleImporter`] and the call of it that it makes.
macro_rules! importer {
    ($(
        $(#[$doc:meta])*
        fn $name:ident($($arg:ident: $type:ty),*) -> $value:ty = $part:ident.$call:ident;
    )+) => {
        pub trait Importer: Send + Sync + 'static {
            /// A new apply of a catalog release, which the pick that follows its step names.
            fn catalog_apply(&self) -> CatalogApply;
            fn rerun_identify_for_candidate(&self, candidate_key: Vec<u8>);
            fn cancel_all_imports(&self);
            $(
                $(#[$doc])*
                fn $name(
                    self: Arc<Self>,
                    $($arg: $type),*
                ) -> impl Future<Output = Result<$value, BridgeError>> + Send + 'static;
            )+
        }

        impl Importer for AppHandleImporter {
            fn catalog_apply(&self) -> CatalogApply {
                let apply = self.import.catalog_apply();
                let steps = pulled!(self.import.subscribe_catalog_apply_step(apply.clone()));
                CatalogApply { apply: Some(apply), steps }
            }

            fn rerun_identify_for_candidate(&self, candidate_key: Vec<u8>) {
                self.import.rerun_identify_for_candidate(candidate_key)
            }

            fn cancel_all_imports(&self) {
                self.import.cancel_all_imports()
            }

            $(
                async fn $name(
                    self: Arc<Self>,
                    $($arg: $type),*
                ) -> Result<$value, BridgeError> {
                    self.$part.clone().$call($($arg),*).await
                }
            )+
        }
    };
}

importer! {
    /// Watch the folder at `path`, or read again the watched folder that covers it.
    fn add_watched_folder(path: Vec<u8>) -> () = import.add_watched_folder;
    fn remove_watched_folder(path: Vec<u8>) -> () = import.remove_watched_folder;
    fn refresh_watched_folder(path: Vec<u8>) -> () = import.refresh_watched_folder;
    fn combine_folder(key: BridgeFolderReleaseDecisionKey) -> Vec<u8> = import.combine_folder;
    fn separate_candidate(candidate_key: Vec<u8>) -> () = import.separate_candidate;
    /// The folders the release at `candidate_key` is read from, as coven's bytes for each path.
    fn candidate_source_folders(candidate_key: Vec<u8>) -> Vec<Vec<u8>> =
        import.candidate_source_folders;
    fn apply_candidate_external_metadata(
        candidate_key: Vec<u8>,
        link: BridgePressingLink,
        apply: Option<Arc<BridgeCatalogApply>>
    ) -> BridgePaneOutcome = import.select_candidate_release;
    fn apply_candidate_file_metadata(candidate_key: Vec<u8>) -> BridgePaneOutcome =
        import.read_candidate_file_tags;
    fn keep_candidate_draft(candidate_key: Vec<u8>) -> BridgePaneOutcome =
        import.keep_candidate_draft;
    /// Fetch again the cover of the candidate's pick, whose fetch failed.
    fn retry_candidate_cover(candidate_key: Vec<u8>) -> BridgePaneOutcome =
        import.retry_candidate_cover;
    fn link_candidate_shared_album(candidate_key: Vec<u8>) -> BridgePaneOutcome =
        import.link_candidate_shared_album;
    fn unlink_candidate_release(candidate_key: Vec<u8>) -> BridgePaneOutcome =
        import.unlink_candidate_release;
    fn start_import(candidate_key: Vec<u8>) -> BridgePaneOutcome = import.start_import;
    fn edit_candidate_lookup_choices(
        candidate_key: Vec<u8>,
        edit: BridgeLookupChoiceEdit
    ) -> BridgePaneOutcome = import.edit_candidate_lookup_choices;
    fn clear_candidate_metadata(candidate_key: Vec<u8>) -> u64 = import.clear_candidate_metadata;
    fn read_candidate_document(candidate_key: Vec<u8>, file_id: String) -> String =
        import.read_candidate_document;
    fn set_candidate_cover(candidate_key: Vec<u8>, cover: BridgeCoverSelection) -> () =
        import.set_candidate_cover;
    fn set_candidate_edit_field(
        candidate_key: Vec<u8>,
        field: BridgeCandidateEditField,
        value: String
    ) -> () = import.set_candidate_edit_field;
    fn change_candidate_labels(candidate_key: Vec<u8>, changes: Vec<BridgeLabelChange>) -> () =
        import.change_candidate_labels;
    fn change_candidate_barcodes(candidate_key: Vec<u8>, changes: Vec<BridgeBarcodeChange>) -> () =
        import.change_candidate_barcodes;
    fn set_candidate_pressing_fact(candidate_key: Vec<u8>, fact: BridgePressingFactEdit) -> () =
        import.set_candidate_pressing_fact;
    fn set_candidate_album(candidate_key: Vec<u8>, pick: BridgeAlbumPick) -> () =
        import.set_candidate_album;
    fn edit_candidate_album_people(candidate_key: Vec<u8>, edit: BridgeCreditsEdit) -> () =
        import.edit_candidate_album_people;
    fn change_candidate_track(
        candidate_key: Vec<u8>,
        id: String,
        file: Option<BridgeAudioFile>,
        change: BridgeTrackChange
    ) -> () = import.change_candidate_track;
    fn set_candidate_track_people(
        candidate_key: Vec<u8>,
        track_ids: Vec<String>,
        assignments: BridgeTrackPersonAssignments
    ) -> () = import.set_candidate_track_people;
    fn set_sheet_binding(
        candidate_key: Vec<u8>,
        sheet_file_id: String,
        file_reference: String,
        audio_file_id: Option<String>
    ) -> () = import.set_sheet_binding;
    fn set_sheet_place(
        candidate_key: Vec<u8>,
        sheet_file_id: String,
        place: BridgeSheetPlace
    ) -> () = import.set_sheet_place;
    fn start_candidate_search(candidate_key: Vec<u8>, query: BridgeSearchQuery) -> () =
        import.start_candidate_search;
    fn retry_candidate_search(candidate_key: Vec<u8>) -> () = import.retry_candidate_search;
    fn identify_automatically(candidate_key: Vec<u8>) -> () = import.identify_automatically;
    fn cancel_candidate_identification(candidate_key: Vec<u8>) -> () =
        import.cancel_candidate_identification;
    fn cancel_all_identification() -> () = import.cancel_all_identification;
    fn auto_identify_release(release_id: String) -> () = import.auto_identify_release;
    fn edit_release_lookup_choices(release_id: String, edit: BridgeLookupChoiceEdit) -> () =
        import.edit_release_lookup_choices;
    fn end_release_identification(release_id: String) -> () = import.end_release_identification;
    /// Fetch what the catalogs offer the candidate's cover picker and store it.
    fn refresh_candidate_covers(candidate_key: Vec<u8>) -> () = import.refresh_candidate_covers;
    /// Fetch what the catalogs offer the library release's cover picker and store it.
    fn refresh_release_covers(release_id: String) -> () = import.refresh_release_covers;
    fn set_identify_automatically(enabled: bool) -> () = settings.set_identify_automatically;
    fn set_metadata_source_enabled(
        source: BridgeLookupCatalog,
        service: BridgeCatalogService,
        enabled: bool
    ) -> () = settings.set_metadata_source_enabled;
    fn set_metadata_source_first(
        source: BridgeLookupCatalog,
        service: BridgeCatalogService
    ) -> () = settings.set_metadata_source_first;
    fn set_import_when_identified(enabled: bool) -> () = settings.set_import_when_identified;
    fn set_import_destination(destination: BridgeImportDestination) -> () =
        settings.set_import_destination;
}
