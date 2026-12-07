//! The import surface of [`AppServices`]: identification triggers, the import
//! event bus, and the list and per-candidate subscriptions.

use super::*;
use bae_import::ImportCandidateHead;

impl AppServices {
    delegate_async!(import, import_candidate_source_folders => candidate_source_folders(key: &bae_import::CandidateKey) -> Result<Vec<std::path::PathBuf>, bae_import::ImportError>);
    delegate_async!(import, import_combine_candidates => combine_candidates(keys: Vec<bae_import::CandidateKey>) -> Result<bae_import::CandidateKey, bae_import::ImportError>);
    delegate_async!(import, import_combine_folder => combine_folder(folder: bae_import::FolderReleaseDecisionKey) -> Result<bae_import::CandidateKey, bae_import::ImportError>);
    delegate_async!(import, import_separate_candidate => separate_candidate(key: &bae_import::CandidateKey) -> Result<Vec<bae_import::CandidateKey>, bae_import::ImportError>);
    delegate_async!(import, import_add_watched_folder => add_watched_folder(path: std::path::PathBuf) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_cancel => cancel_import(candidate_key: &bae_import::CandidateKey) -> Result<(), bae_import::ImportError>);
    delegate_sync!(import, import_cancel_all_in_background => cancel_all_imports_in_background() -> ());
    delegate_async!(import, import_remove_watched_folder => remove_watched_folder(path: std::path::PathBuf) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_scan_watched_folders => scan_watched_folders() -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_watched_folders => watched_folders() -> Result<Vec<bae_import::WatchedFolder>, bae_import::ImportError>);
    delegate_sync!(#[cfg(any(test, feature = "test-utils"))] import, import_emit_event_for_test => emit_event_for_test(event: bae_import::ImportEvent) -> ());
    delegate_async!(#[cfg(any(test, feature = "test-utils"))] import, import_get_candidate => get_candidate(key: &bae_import::CandidateKey) -> Result<Option<bae_import::ImportCandidateSnapshot>, bae_import::ImportError>);
    delegate_async!(import, import_holds_candidate => holds_candidate(key: &bae_import::CandidateKey) -> Result<bool, bae_import::ImportError>);
    delegate_async!(import, import_read_watched_folders => read_watched_folders() -> Result<Vec<bae_import::WatchedFolderScanStatus>, bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_skipped => set_candidate_skipped(candidate_key: bae_import::CandidateKey, skipped: bool) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_search_with_status => search_with_status(query: bae_catalogs::SearchQuery, source: bae_catalogs::catalog::LookupCatalog) -> Result<bae_import::GroupedSearchResults, bae_import::ImportError>);
    delegate_async!(import, import_retry_candidate_search => retry_candidate_search(candidate_key: bae_import::CandidateKey) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_start_import => start_import(candidate_key: &bae_import::CandidateKey) -> Result<bae_import::ImportStart, bae_import::ImportError>);
    delegate_async!(import, import_selected => import_selected(candidate_key: &bae_import::CandidateKey) -> Result<bae_import::ImportStart, bae_import::ImportError>);
    delegate_async!(import, import_save_discogs_token => save_discogs_token(token: &str) -> Result<bae_catalogs::providers::DiscogsCheck, bae_import::ImportError>);
    delegate_async!(import, import_revalidate_discogs_token => revalidate_discogs_token() -> Result<(), bae_import::ImportError>);
    delegate_async!(import, get_discogs_token => discogs_token() -> Result<Option<String>, bae_import::ImportError>);
    delegate_async!(import, import_select_candidate_release => select_candidate_release(candidate_key: bae_import::CandidateKey, link: bae_identify::PressingLink, steps: bae_import::CatalogApplySteps) -> Result<u64, bae_import::ImportError>);
    delegate_async!(import, import_select_candidate_file_tags => select_candidate_file_tags(candidate_key: bae_import::CandidateKey) -> Result<u64, bae_import::ImportError>);
    delegate_async!(import, import_clear_candidate_metadata => clear_candidate_metadata(candidate_key: bae_import::CandidateKey) -> Result<u64, bae_import::ImportError>);
    delegate_async!(import, import_refresh_watched_folder => refresh_watched_folder(path: std::path::PathBuf) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_set_sheet_binding => set_sheet_binding(candidate_key: bae_import::CandidateKey, sheet_file_id: String, file_reference: String, audio_file_id: Option<String>) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_set_sheet_place => set_sheet_place(candidate_key: bae_import::CandidateKey, sheet_file_id: String, place: bae_import::folder_scanner::SheetPlace) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_refresh_candidate_covers => refresh_candidate_covers(candidate_key: &bae_import::CandidateKey) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_refresh_release_covers => refresh_release_covers(release_id: &str) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_fetch_remote_image_bytes => fetch_remote_image_bytes(image: bae_catalogs::remote_image::RemoteImageSet, pixels: Option<u32>) -> Result<Option<bae_catalogs::remote_image::RemoteImage>, bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_cover => set_candidate_cover(candidate_key: &bae_import::CandidateKey, cover: bae_import::CoverSelection) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_read_picture => read_picture(source: bae_import::ImportPicture, pixels: u32, turn: bae_import::AskedTurn) -> Result<Vec<u8>, bae_import::ImportError>);
    delegate_async!(import, import_read_candidate_document => read_candidate_document(candidate_key: &bae_import::CandidateKey, file_id: &str) -> Result<String, bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_album => set_candidate_album(candidate_key: &bae_import::CandidateKey, pick: bae_import::AlbumPick) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_edit_field => set_candidate_edit_field(candidate_key: &bae_import::CandidateKey, edit: bae_import::DraftFieldEdit) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_album_people => set_candidate_album_people(candidate_key: &bae_import::CandidateKey, assignments: Vec<bae_import::Credited>) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_track_edit => set_candidate_track_edit(candidate_key: &bae_import::CandidateKey, track: bae_import::RawTrackEdit) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, import_set_candidate_track_people => set_candidate_track_people(candidate_key: &bae_import::CandidateKey, track_ids: Vec<String>, assignments: bae_import::TrackPersonAssignments) -> Result<(), bae_import::ImportError>);
    delegate_async!(import, load_listed_candidates => load_listed() -> Result<Vec<bae_import::ListedCandidate>, bae_import::ImportError>);
    delegate_async!(import, load_listed_candidate => load_listed_candidate(key: &bae_import::CandidateKey) -> Result<Option<bae_import::ListedCandidate>, bae_import::ImportError>);
    delegate_sync!(import, subscribe_scanning_folders => subscribe_scanning_folders() -> bae_store::live_query::LiveValues<Vec<bae_import::ScanningFolder>>);
    delegate_sync!(import, subscribe_import_counts => subscribe_counts() -> bae_store::live_query::LiveValues<bae_import::ImportCounts>);
    delegate_sync!(import, subscribe_candidate_cards => subscribe_candidate_cards(key: &bae_import::CandidateKey) -> bae_store::live_query::LiveValues<bae_identify::MatchCards>);
    delegate_sync!(import, subscribe_candidate_search_head => subscribe_candidate_search_head(key: &bae_import::CandidateKey) -> bae_store::live_query::LiveValues<bae_import::SearchHead>);
    delegate_sync!(import, subscribe_candidate_search_sources => subscribe_candidate_search_sources(key: &bae_import::CandidateKey) -> bae_store::live_query::LiveValues<Vec<(bae_catalogs::catalog::LookupCatalog, bae_import::SourceSearch)>>);
    delegate_sync!(import, subscribe_candidate_search_cards => subscribe_candidate_search_cards(key: &bae_import::CandidateKey) -> bae_store::live_query::LiveValues<Vec<bae_identify::release_group::ReleaseGroup>>);
    delegate_sync!(import, subscribe_candidate_runtime => subscribe_candidate_runtime(key: &bae_import::CandidateKey) -> bae_store::live_query::LiveValues<bae_import::CandidateRuntimeView>);
    delegate_sync!(import, new_catalog_apply_id => new_catalog_apply_id() -> bae_import::CatalogApplyId);
    delegate_sync!(import, catalog_apply_steps => catalog_apply_steps(id: bae_import::CatalogApplyId) -> bae_import::CatalogApplySteps);
    delegate_sync!(import, subscribe_catalog_apply_step => subscribe_catalog_apply_step(apply: &bae_import::CatalogApplyId) -> bae_store::live_query::LiveValues<Option<bae_import::CatalogApplyStep>>);

    /// Register the platform's artwork analyzer, which extraction reads
    /// barcodes and text off a candidate's images with.
    pub fn extraction_register_analyzer(
        &self,
        analyzer: std::sync::Arc<dyn bae_import::extraction::ArtworkAnalyzer>,
    ) {
        self.library.import().register_artwork_analyzer(analyzer);
    }

    /// Identify an existing library release after the person opens the
    /// re-identify sheet, asking about what this session's choices say.
    pub async fn identify_release_for_lookup(
        &self,
        release_id: String,
    ) -> Result<(), bae_library::LibraryError> {
        Ok(self.library.import().identify_release(release_id).await?)
    }

    /// Make one change to what a library release's session asks about, and
    /// identify it again from the changed choices.
    pub async fn edit_release_lookup_choices(
        &self,
        release_id: String,
        edit: bae_identify::LookupChoiceEdit,
    ) -> Result<(), bae_library::LibraryError> {
        Ok(self.library.import().edit_release_lookup_choices(release_id, edit).await?)
    }

    delegate_async!(import, end_release_identification => end_release_identification(release_id: &str) -> Result<(), bae_import::ImportError>);

    /// Identify a folder candidate again, reading what the candidate says its
    /// lookup asks about and the sources the library asks now. A run takes its
    /// inputs once, at its start, so asking for it again is asking for a new
    /// run: whatever is going for this candidate is cancelled and a fresh
    /// requested run replaces it, along with any stored answer.
    ///
    /// This is also what re-asking a failed provider is. Every lookup goes out
    /// again; the response cache answers the ones that had already succeeded,
    /// so what is bought is exactly what failed.
    pub fn rerun_identify(&self, candidate_key: bae_import::CandidateKey) {
        self.library.identification().rerun_identify(candidate_key);
    }

    /// Stop these candidates' identification, however it was started, and
    /// store nothing.
    pub async fn cancel_identification(
        &self,
        candidate_keys: Vec<bae_import::CandidateKey>,
    ) -> Result<(), bae_import::ImportError> {
        self.library.identification().cancel(candidate_keys).await
    }

    /// Take every candidate off the identification queue.
    pub async fn cancel_all_identification(&self) -> Result<(), bae_import::ImportError> {
        self.library.identification().cancel_all().await
    }

    /// What is in flight for one key right now, read from the standings table
    /// and the runtime.
    pub async fn candidate_runtime(
        &self,
        key: &bae_import::CandidateKey,
    ) -> Result<Option<bae_import::CandidateRuntimeSnapshot>, bae_import::ImportError> {
        self.library.import().candidate_runtime(key).await
    }

    /// Claim a candidate the way committing an import does, for a test with
    /// no worker behind it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn claim_candidate_for_import_for_test(
        &self,
        candidate_key: &bae_import::CandidateKey,
        import_id: &str,
    ) {
        self.library.import().claim_candidate_for_import_for_test(candidate_key, import_id).await;
    }

    /// Move an import's claim the way the worker's steps do, for a test with
    /// no worker behind it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn move_candidate_import_for_test(
        &self,
        candidate_key: &bae_import::CandidateKey,
        import_id: &str,
        step: bae_import::ImportStep,
    ) {
        self.library.import().move_candidate_import_for_test(candidate_key, import_id, step).await;
    }

    /// End an import's claim on a candidate the way the import's own ending
    /// does, for a test with no worker behind it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn end_candidate_import_for_test(
        &self,
        candidate_key: &bae_import::CandidateKey,
        import_id: &str,
    ) {
        self.library.import().end_candidate_import_for_test(candidate_key, import_id).await;
    }

    /// Each running import's percent, by candidate key, as its import last
    /// reported.
    pub fn import_percents(&self) -> std::collections::HashMap<bae_import::CandidateKey, u32> {
        self.library.import().import_percents()
    }

    /// Each running import's percent, by candidate key, now and as it moves.
    pub fn watch_import_percents(&self) -> bae_import::ImportPercentsWatch {
        self.library.import().watch_import_percents()
    }

    /// Every key's runtime as each write of its standing leaves it, in the
    /// order they land, from now on, for a test.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn every_candidate_runtime_change_for_test(&self) -> bae_import::CandidateRuntimeChanges {
        self.library.import().every_runtime_change_for_test()
    }

    /// Every scan event from now on, none dropped, for a test.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn every_scan_event_for_test(&self) -> bae_import::ScanEvents {
        self.library.import().every_scan_event_for_test()
    }

    /// Where the import pane's candidate stands as it changes, read for the
    /// key the subscription is set to: its folder, its placement,
    /// what is running for it and where its import stands. `None` once the
    /// key names no scanned folder, which is what clears a selection. Another
    /// candidate is a new key on the same read. While the read is set to a
    /// candidate, that candidate's identification goes ahead of every other.
    pub fn subscribe_import_candidate_head(&self) -> crate::live_reads::LiveImportCandidate {
        self.read_import_candidate_head(self.library.import().subscribe_candidate_head(None))
    }

    /// The live query [`Self::subscribe_import_candidate_head`] reads
    /// through, with no key, for a test that counts its runs as it reads it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_import_candidate_head_query_for_test(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Option<bae_import::CandidateKey>,
        Option<ImportCandidateHead>,
        bae_import::ImportError,
    > {
        self.library.import().subscribe_candidate_head(None)
    }

    /// The live query [`Self::subscribe_import_candidate_summary`] reads
    /// through, with no key, for a test that counts its runs as it reads it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_import_candidate_summary_query_for_test(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Option<bae_import::CandidateKey>,
        Option<bae_import::CandidateDraftSummary>,
        bae_import::ImportError,
    > {
        self.library.import().subscribe_candidate_summary(None)
    }

    /// The live query [`Self::subscribe_import_candidate_tracks`] reads
    /// through, with no key, for a test that counts its runs as it reads it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_import_candidate_tracks_query_for_test(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Option<bae_import::CandidateKey>,
        Option<Vec<bae_import::TrackTableSide>>,
        bae_import::ImportError,
    > {
        self.library.import().subscribe_candidate_tracks(None)
    }

    /// The live query [`Self::subscribe_import_candidate_filed_album`] reads
    /// through, with no key, for a test that counts its runs as it reads it.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_import_candidate_filed_album_query_for_test(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Option<bae_import::CandidateKey>,
        Option<bae_import::DraftAlbum>,
        bae_import::ImportError,
    > {
        self.library.import().subscribe_candidate_filed_album(None)
    }

    /// The pane's head read through `query`, which starts with no key.
    fn read_import_candidate_head(
        &self,
        query: coven::ReconfigurableLiveQuery<
            Option<bae_import::CandidateKey>,
            Option<ImportCandidateHead>,
            bae_import::ImportError,
        >,
    ) -> crate::live_reads::LiveImportCandidate {
        crate::live_reads::LiveImportCandidate::new(
            bae_store::live_query::LiveRead::new(
                self.library.manager().until_closed(query),
                |read, value| Some(bae_library::DetailSnapshot { id: read.request.clone(), value }),
            ),
            self.library.identification().shown_candidate(),
        )
    }

    /// The pane's read of one part of the candidate's draft through `query`,
    /// which starts with no key.
    fn import_candidate_part_read<Value>(
        &self,
        query: coven::ReconfigurableLiveQuery<
            Option<bae_import::CandidateKey>,
            Option<Value>,
            bae_import::ImportError,
        >,
    ) -> crate::live_reads::LiveImportCandidatePart<Value>
    where
        Value: Clone + PartialEq + Send + 'static,
    {
        bae_store::live_query::LiveRead::new(
            self.library.manager().until_closed(query),
            |read, value| Some(bae_library::DetailSnapshot { id: read.request.clone(), value }),
        )
    }
}

/// The pane's reads of the parts of a candidate's draft. Each is read for the key the subscription is set to; another
/// candidate is a new key on the same read, and each shows nothing once the
/// key names no scanned folder, or a folder this device imported a release
/// from (the images read shows the folder's images for that one too).
macro_rules! import_candidate_parts {
    ($($(#[$doc:meta])* $subscribe:ident => $read:ident, $handle:ident;)+) => {
        #[cfg(desktop)]
        impl AppServices {$(
            $(#[$doc])*
            pub fn $subscribe(&self) -> crate::live_reads::$read {
                self.import_candidate_part_read(self.library.import().$handle(None))
            }
        )+}
    };
}

import_candidate_parts! {
    /// The summary of the import pane's candidate's draft: its values, cover,
    /// link and linked records, and the tallies of its tracks.
    subscribe_import_candidate_summary
        => LiveImportCandidateSummary, subscribe_candidate_summary;
    /// The album artists of the import pane's candidate's draft.
    subscribe_import_candidate_album_artists
        => LiveImportCandidateAlbumArtists, subscribe_candidate_album_artists;
    /// The track table of the import pane's candidate's draft.
    subscribe_import_candidate_tracks
        => LiveImportCandidateTracks, subscribe_candidate_tracks;
    /// The files of the import pane's candidate's folder that no track plays from.
    subscribe_import_candidate_files
        => LiveImportCandidateFiles, subscribe_candidate_files;
    /// The images of the import pane's candidate's folder.
    subscribe_import_candidate_images
        => LiveImportCandidateImages, subscribe_candidate_images;
    /// The album an import of the import pane's candidate's draft files under.
    subscribe_import_candidate_filed_album
        => LiveImportCandidateFiledAlbum, subscribe_candidate_filed_album;
    /// The audio an import of the import pane's candidate's draft leaves out.
    subscribe_import_candidate_left_out
        => LiveImportCandidateLeftOut, subscribe_candidate_left_out;
    /// The head of the folder that failed validation the import pane looks
    /// into.
    subscribe_invalid_candidate_head
        => LiveInvalidCandidateHead, subscribe_invalid_candidate_head;
    /// The images of the folder that failed validation the import pane looks
    /// into.
    subscribe_invalid_candidate_images
        => LiveImportCandidateImages, subscribe_invalid_candidate_images;
    /// The files besides its images of the folder that failed validation the
    /// import pane looks into.
    subscribe_invalid_candidate_files
        => LiveInvalidCandidateFiles, subscribe_invalid_candidate_files;
}

#[cfg(desktop)]
impl AppServices {
    /// Return a live read of the covers that the cover picker shows for the
    /// import candidate this subscription names, updated as they change. To
    /// show another candidate, set it on the same read. The read delivers
    /// nothing while it names no candidate.
    pub fn subscribe_cover_gallery(&self) -> crate::live_reads::LiveCoverGallery {
        bae_store::live_query::LiveRead::new(
            self.library
                .manager()
                .until_closed(self.library.import().subscribe_cover_gallery(None)),
            |read, gallery| {
                read.request
                    .clone()
                    .zip(gallery)
                    .map(|(request, gallery)| bae_import::CoverGallerySnapshot { request, gallery })
            },
        )
    }

    /// Return a live read of where each watched folder's scan stands, with
    /// an alert for each problem not among the alerts the app raised. The
    /// app sets the alerts it raised on the same read as it raises them; the
    /// read starts with none.
    pub fn subscribe_folder_scans(&self) -> crate::live_reads::LiveFolderScans {
        bae_store::live_query::LiveRead::new(
            self.library.manager().until_closed(self.library.import().subscribe_folder_scans()),
            |_read, progress| Some(progress),
        )
    }

    /// Return a live read of the images the lightbox of the candidate's
    /// folder this subscription names shows, updated as they change. To show
    /// another image, set a new request on the same read.
    pub fn subscribe_folder_images(&self) -> crate::live_reads::LiveFolderImages {
        crate::live_reads::follow_request(
            &self.library.manager(),
            self.library.import().subscribe_folder_images(None),
            |request, images| bae_import::FolderImagesSnapshot { request: request.clone(), images },
        )
    }
}
