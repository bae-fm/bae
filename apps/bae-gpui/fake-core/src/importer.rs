use std::{
    collections::VecDeque,
    future::Future,
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    BridgeAlbumPick, BridgeAudioFile, BridgeBarcodeChange, BridgeCandidateEditField,
    BridgeCatalogApply, BridgeCatalogApplyStep, BridgeCatalogService, BridgeCoverSelection,
    BridgeCreditsEdit, BridgeError, BridgeFolderReleaseDecisionKey, BridgeImportDestination,
    BridgeLabelChange, BridgeLookupCatalog, BridgeLookupChoiceEdit, BridgePaneOutcome,
    BridgePressingFactEdit, BridgePressingLink, BridgeSearchQuery, BridgeSheetPlace,
    BridgeTrackChange, BridgeTrackPersonAssignments,
};
use bae_gpui_bae_kit_services::CatalogApply;
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::importer::Importer;

use crate::{FakeAnswers, FakeLibrary, FakeSettings, OwedAnswers, PullQueue};

/// The import flow's calls. Each call is recorded on the line under its bridge call's name, and
/// answers once the test hands it on: it succeeds unless the test gave another answer. The import
/// settings change the fake library's config as the bridge's settings do.
pub struct FakeImporter {
    settings: Arc<FakeSettings>,
    /// What the next pane commands and picks answer.
    pub outcomes: Mutex<VecDeque<Result<BridgePaneOutcome, BridgeError>>>,
    /// What the next writes and lookups fail with.
    pub failures: Mutex<VecDeque<BridgeError>>,
    /// The text each document's read answers, by the document's file id.
    pub documents: Mutex<FakeAnswers<String, String>>,
    /// The failure the next adds answer with.
    pub add_failure: Mutex<Option<BridgeError>>,
    /// The folders each candidate is read from, by the candidate's key.
    pub source_folders: Mutex<FakeAnswers<Vec<u8>, Vec<Vec<u8>>>>,
    /// The key each folder's combination answers with.
    pub combined: Mutex<FakeAnswers<BridgeFolderReleaseDecisionKey, Vec<u8>>>,
    steps: Mutex<Weak<PullQueue<Option<BridgeCatalogApplyStep>>>>,
}

impl FakeImporter {
    /// The calls of a library of its own.
    pub fn new(line: OwedAnswers) -> Arc<Self> {
        Self::for_settings(Arc::new(FakeSettings::new(line, Arc::new(FakeLibrary::new("import")))))
    }

    pub(super) fn for_settings(settings: Arc<FakeSettings>) -> Arc<Self> {
        Arc::new(Self {
            settings,
            outcomes: Mutex::default(),
            failures: Mutex::default(),
            documents: Mutex::default(),
            add_failure: Mutex::default(),
            source_folders: Mutex::default(),
            combined: Mutex::default(),
            steps: Mutex::default(),
        })
    }

    /// Give the newest catalog apply's read its next step.
    pub fn owe_step(&self, step: Option<BridgeCatalogApplyStep>) {
        self.steps.lock().unwrap().upgrade().expect("a pick follows its step").owe(Ok(step));
    }

    fn save<V: Send + 'static>(
        &self,
        name: &'static str,
        arguments: String,
        answer: Result<V, BridgeError>,
    ) -> impl Future<Output = Result<V, BridgeError>> + Send + 'static {
        let line = self.settings.line.clone();
        async move { line.write(name, &arguments, || answer).await }
    }

    fn outcome(
        &self,
        name: &'static str,
        arguments: String,
    ) -> impl Future<Output = Result<BridgePaneOutcome, BridgeError>> + Send + 'static {
        let answer =
            self.outcomes.lock().unwrap().pop_front().unwrap_or(Ok(BridgePaneOutcome::Done));
        self.save(name, arguments, answer)
    }

    fn write<V: Send + 'static>(
        &self,
        name: &'static str,
        arguments: String,
        value: V,
    ) -> impl Future<Output = Result<V, BridgeError>> + Send + 'static {
        let failure = self.failures.lock().unwrap().pop_front();
        self.save(name, arguments, failure.map_or(Ok(value), Err))
    }
}

/// Calls that answer what became of the pane they were made on.
macro_rules! pane_commands {
    ($($name:ident => $recorded:ident($($arg:ident: $type:ty),+);)+) => {
        $(
            fn $name(
                self: Arc<Self>,
                $($arg: $type),+
            ) -> impl Future<Output = Result<BridgePaneOutcome, BridgeError>> + Send + 'static {
                self.outcome(stringify!($recorded), [$(format!("{:?}", $arg)),+].join(", "))
            }
        )+
    };
}

/// Calls that answer nothing but a failure.
macro_rules! writes {
    ($($name:ident($($arg:ident: $type:ty),*);)+) => {
        $(
            fn $name(
                self: Arc<Self>,
                $($arg: $type),*
            ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
                let arguments: &[String] = &[$(format!("{:?}", $arg)),*];
                self.write(stringify!($name), arguments.join(", "), ())
            }
        )+
    };
}

impl Importer for FakeImporter {
    /// A new apply's read, which first says the apply waits on nothing.
    fn catalog_apply(&self) -> CatalogApply {
        let source = PullQueue::new(&self.settings.line, "subscribe_catalog_apply_step");
        source.owe(Ok(None));
        *self.steps.lock().unwrap() = Arc::downgrade(&source);
        CatalogApply { apply: None, steps: PulledValues::map(source, std::convert::identity) }
    }

    fn rerun_identify_for_candidate(&self, candidate_key: Vec<u8>) {
        self.settings
            .line
            .record_infallible(&format!("rerun_identify_for_candidate({candidate_key:?})"));
    }

    fn cancel_all_imports(&self) {
        self.settings.line.record_infallible("cancel_all_imports");
    }

    fn add_watched_folder(
        self: Arc<Self>,
        path: Vec<u8>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static {
        let answer = self.add_failure.lock().unwrap().clone().map_or(Ok(()), Err);
        self.save("add_watched_folder", format!("{path:?}"), answer)
    }

    fn candidate_source_folders(
        self: Arc<Self>,
        candidate_key: Vec<u8>,
    ) -> impl Future<Output = Result<Vec<Vec<u8>>, BridgeError>> + Send + 'static {
        let answer =
            self.source_folders.lock().unwrap().first("candidate_source_folders", &candidate_key);
        let arguments = format!("{candidate_key:?}");
        self.settings.line.call_owned("candidate_source_folders", arguments, answer)
    }

    fn combine_folder(
        self: Arc<Self>,
        key: BridgeFolderReleaseDecisionKey,
    ) -> impl Future<Output = Result<Vec<u8>, BridgeError>> + Send + 'static {
        let answer = self.combined.lock().unwrap().first("combine_folder", &key);
        self.save("combine_folder", format!("{key:?}"), answer)
    }

    fn apply_candidate_external_metadata(
        self: Arc<Self>,
        candidate_key: Vec<u8>,
        link: BridgePressingLink,
        _: Option<Arc<BridgeCatalogApply>>,
    ) -> impl Future<Output = Result<BridgePaneOutcome, BridgeError>> + Send + 'static {
        self.outcome("select_candidate_release", format!("{candidate_key:?}, {link:?}"))
    }

    pane_commands! {
        apply_candidate_file_metadata => read_candidate_file_tags(candidate_key: Vec<u8>);
        keep_candidate_draft => keep_candidate_draft(candidate_key: Vec<u8>);
        retry_candidate_cover => retry_candidate_cover(candidate_key: Vec<u8>);
        link_candidate_shared_album => link_candidate_shared_album(candidate_key: Vec<u8>);
        unlink_candidate_release => unlink_candidate_release(candidate_key: Vec<u8>);
        start_import => start_import(candidate_key: Vec<u8>);
        edit_candidate_lookup_choices => edit_candidate_lookup_choices(
            candidate_key: Vec<u8>,
            edit: BridgeLookupChoiceEdit
        );
    }

    fn clear_candidate_metadata(
        self: Arc<Self>,
        candidate_key: Vec<u8>,
    ) -> impl Future<Output = Result<u64, BridgeError>> + Send + 'static {
        self.write("clear_candidate_metadata", format!("{candidate_key:?}"), 0)
    }

    fn read_candidate_document(
        self: Arc<Self>,
        candidate_key: Vec<u8>,
        file_id: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static {
        let answer = self.documents.lock().unwrap().first("read_candidate_document", &file_id);
        let arguments = format!("{candidate_key:?}, {file_id:?}");
        self.settings.line.call_owned("read_candidate_document", arguments, answer)
    }

    writes! {
        remove_watched_folder(path: Vec<u8>);
        refresh_watched_folder(path: Vec<u8>);
        separate_candidate(candidate_key: Vec<u8>);
        set_candidate_cover(candidate_key: Vec<u8>, cover: BridgeCoverSelection);
        set_candidate_edit_field(
            candidate_key: Vec<u8>,
            field: BridgeCandidateEditField,
            value: String
        );
        change_candidate_labels(candidate_key: Vec<u8>, changes: Vec<BridgeLabelChange>);
        change_candidate_barcodes(candidate_key: Vec<u8>, changes: Vec<BridgeBarcodeChange>);
        set_candidate_pressing_fact(candidate_key: Vec<u8>, fact: BridgePressingFactEdit);
        set_candidate_album(candidate_key: Vec<u8>, pick: BridgeAlbumPick);
        edit_candidate_album_people(candidate_key: Vec<u8>, edit: BridgeCreditsEdit);
        change_candidate_track(
            candidate_key: Vec<u8>,
            id: String,
            file: Option<BridgeAudioFile>,
            change: BridgeTrackChange
        );
        set_candidate_track_people(
            candidate_key: Vec<u8>,
            track_ids: Vec<String>,
            assignments: BridgeTrackPersonAssignments
        );
        set_sheet_binding(
            candidate_key: Vec<u8>,
            sheet_file_id: String,
            file_reference: String,
            audio_file_id: Option<String>
        );
        set_sheet_place(candidate_key: Vec<u8>, sheet_file_id: String, place: BridgeSheetPlace);
        start_candidate_search(candidate_key: Vec<u8>, query: BridgeSearchQuery);
        retry_candidate_search(candidate_key: Vec<u8>);
        identify_automatically(candidate_key: Vec<u8>);
        cancel_candidate_identification(candidate_key: Vec<u8>);
        cancel_all_identification();
        auto_identify_release(release_id: String);
        edit_release_lookup_choices(release_id: String, edit: BridgeLookupChoiceEdit);
        end_release_identification(release_id: String);
        refresh_candidate_covers(candidate_key: Vec<u8>);
        refresh_release_covers(release_id: String);
    }

    async fn set_identify_automatically(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.settings.config.set_identify_automatically(enabled).await
    }

    async fn set_metadata_source_enabled(
        self: Arc<Self>,
        source: BridgeLookupCatalog,
        service: BridgeCatalogService,
        enabled: bool,
    ) -> Result<(), BridgeError> {
        self.settings.config.set_metadata_source_enabled(source, service, enabled).await
    }

    async fn set_metadata_source_first(
        self: Arc<Self>,
        source: BridgeLookupCatalog,
        service: BridgeCatalogService,
    ) -> Result<(), BridgeError> {
        self.settings.config.set_metadata_source_first(source, service).await
    }

    async fn set_import_when_identified(self: Arc<Self>, enabled: bool) -> Result<(), BridgeError> {
        self.settings.config.set_import_when_identified(enabled).await
    }

    async fn set_import_destination(
        self: Arc<Self>,
        destination: BridgeImportDestination,
    ) -> Result<(), BridgeError> {
        self.settings.config.set_import_destination(destination).await
    }
}
