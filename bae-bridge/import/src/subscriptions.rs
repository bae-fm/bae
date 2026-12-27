//! `BridgeImport`'s calls that open a screen's live read of the library: each
//! hands back a pull object built in [`crate::screens`], over the services'
//! subscription.

use std::sync::Arc;

use crate::BridgeImport;

#[uniffi::export]
impl BridgeImport {
    /// The import list the app reads and acts on: its reads take the view and
    /// folds the app shows in their request, and it hands out the progress of
    /// the bulk actions over the app's selection.
    pub fn import_list(&self) -> std::sync::Arc<crate::ImportList> {
        crate::ImportList::new(self.services.clone(), self.library.clone(), self.runtime.clone())
    }

    /// Where each watched folder's scan stands, now and as it changes.
    pub fn subscribe_folder_scans(&self) -> std::sync::Arc<crate::FolderScansSubscription> {
        crate::screens::folder_scans(self.services.subscribe_folder_scans(), self.runtime.clone())
    }

    /// The folders bae is scanning, each with how many folders its scan has
    /// stored, now and as they change.
    pub fn subscribe_scanning_folders(&self) -> std::sync::Arc<crate::ScanningFoldersSubscription> {
        crate::screens::scanning_folders(
            self.services.subscribe_scanning_folders(),
            self.runtime.clone(),
        )
    }

    /// How far the identifications and imports in flight have got, now and
    /// as they change.
    pub fn subscribe_import_counts(&self) -> std::sync::Arc<crate::ImportCountsSubscription> {
        crate::screens::import_counts(self.services.subscribe_import_counts(), self.runtime.clone())
    }

    /// A new object that follows one catalog apply the app shows: a pick.
    /// The app subscribes to its step, then passes it as `apply` to
    /// `select_candidate_release`.
    pub fn catalog_apply(&self) -> std::sync::Arc<bae_bridge_shared::BridgeCatalogApply> {
        bae_bridge_shared::BridgeCatalogApply::new(self.library.import().new_catalog_apply())
    }

    /// The network read `apply` waits on, now and as it changes; `None`
    /// before it starts one, between reads, and once it ends.
    pub fn subscribe_catalog_apply_step(
        &self,
        apply: std::sync::Arc<bae_bridge_shared::BridgeCatalogApply>,
    ) -> std::sync::Arc<bae_bridge_shared::CatalogApplyStepSubscription> {
        bae_bridge_shared::CatalogApplyStepSubscription::new(
            self.library.import().subscribe_catalog_apply_step(apply.id()),
            self.runtime.pulls(),
        )
    }

    /// The match cards of the identify state one candidate's pane shows, now
    /// and as they change.
    pub fn subscribe_candidate_cards(
        &self,
        candidate_key: Vec<u8>,
    ) -> std::sync::Arc<crate::CandidateCardsSubscription> {
        crate::screens::candidate_cards(
            self.services.subscribe_candidate_cards(&candidate_key.into()),
            self.runtime.clone(),
        )
    }

    /// The head of the typed search one candidate holds, now and as it
    /// changes.
    pub fn subscribe_candidate_search_head(
        &self,
        candidate_key: Vec<u8>,
    ) -> std::sync::Arc<crate::CandidateSearchHeadSubscription> {
        crate::screens::candidate_search_head(
            self.services.subscribe_candidate_search_head(&candidate_key.into()),
            self.runtime.clone(),
        )
    }

    /// Each source's part of the typed search one candidate holds, now and as
    /// it changes.
    pub fn subscribe_candidate_search_sources(
        &self,
        candidate_key: Vec<u8>,
    ) -> std::sync::Arc<crate::CandidateSearchSourcesSubscription> {
        crate::screens::candidate_search_sources(
            self.services.subscribe_candidate_search_sources(&candidate_key.into()),
            self.runtime.clone(),
        )
    }

    /// The match cards of the typed search one candidate holds, now and as
    /// they change.
    pub fn subscribe_candidate_search_cards(
        &self,
        candidate_key: Vec<u8>,
    ) -> std::sync::Arc<crate::CandidateSearchCardsSubscription> {
        crate::screens::candidate_search_cards(
            self.services.subscribe_candidate_search_cards(&candidate_key.into()),
            self.runtime.clone(),
        )
    }

    /// The identify state one candidate's pane shows, now and as it changes.
    pub fn subscribe_candidate_runtime(
        &self,
        candidate_key: Vec<u8>,
    ) -> std::sync::Arc<crate::CandidateRuntimeSubscription> {
        crate::screens::candidate_runtime(
            self.services.subscribe_candidate_runtime(&candidate_key.into()),
            self.runtime.clone(),
        )
    }

    /// Where an import candidate stands, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_head(&self) -> Arc<crate::ImportCandidateHeadSubscription> {
        crate::screens::import_candidate_head(
            self.services.subscribe_import_candidate_head(),
            self.runtime.clone(),
        )
    }

    /// The summary of an import candidate's draft, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_summary(
        &self,
    ) -> Arc<crate::ImportCandidateSummarySubscription> {
        crate::screens::import_candidate_summary(
            self.services.subscribe_import_candidate_summary(),
            self.runtime.clone(),
        )
    }

    /// The album artists of an import candidate's draft, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_album_artists(
        &self,
    ) -> Arc<crate::ImportCandidateAlbumArtistsSubscription> {
        crate::screens::import_candidate_album_artists(
            self.services.subscribe_import_candidate_album_artists(),
            self.runtime.clone(),
        )
    }

    /// The track table of an import candidate's draft, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_tracks(
        &self,
    ) -> Arc<crate::ImportCandidateTracksSubscription> {
        crate::screens::import_candidate_tracks(
            self.services.subscribe_import_candidate_tracks(),
            self.runtime.clone(),
        )
    }

    /// The files of an import candidate's folder that no track plays from, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_files(&self) -> Arc<crate::ImportCandidateFilesSubscription> {
        crate::screens::import_candidate_files(
            self.services.subscribe_import_candidate_files(),
            self.runtime.clone(),
        )
    }

    /// The images of an import candidate's folder, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_images(
        &self,
    ) -> Arc<crate::ImportCandidateImagesSubscription> {
        crate::screens::import_candidate_images(
            self.services.subscribe_import_candidate_images(),
            self.runtime.clone(),
        )
    }

    /// The album an import of an import candidate's draft files under, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_filed_album(
        &self,
    ) -> Arc<crate::ImportCandidateFiledAlbumSubscription> {
        crate::screens::import_candidate_filed_album(
            self.services.subscribe_import_candidate_filed_album(),
            self.runtime.clone(),
        )
    }

    /// The audio an import of an import candidate's draft leaves out, showing nothing until `set_id`.
    pub fn subscribe_import_candidate_left_out(
        &self,
    ) -> Arc<crate::ImportCandidateLeftOutSubscription> {
        crate::screens::import_candidate_left_out(
            self.services.subscribe_import_candidate_left_out(),
            self.runtime.clone(),
        )
    }

    /// The audio files that a FILE line of a CUE sheet in an import candidate's folder can play
    /// from, showing nothing until `set_id`.
    pub fn subscribe_sheet_line_choices(&self) -> Arc<crate::SheetLineChoicesSubscription> {
        crate::screens::sheet_line_choices(
            self.services.subscribe_sheet_line_choices(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's head, showing nothing until `set_id`.
    pub fn subscribe_invalid_candidate_head(&self) -> Arc<crate::InvalidCandidateHeadSubscription> {
        crate::screens::invalid_candidate_head(
            self.services.subscribe_invalid_candidate_head(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's images, showing nothing until `set_id`.
    pub fn subscribe_invalid_candidate_images(
        &self,
    ) -> Arc<crate::InvalidCandidateImagesSubscription> {
        crate::screens::invalid_candidate_images(
            self.services.subscribe_invalid_candidate_images(),
            self.runtime.clone(),
        )
    }

    /// An invalid import folder's files besides its images, showing nothing
    /// until `set_id`.
    pub fn subscribe_invalid_candidate_files(
        &self,
    ) -> Arc<crate::InvalidCandidateFilesSubscription> {
        crate::screens::invalid_candidate_files(
            self.services.subscribe_invalid_candidate_files(),
            self.runtime.clone(),
        )
    }

    /// The covers a library release's picker shows, showing nothing until
    /// `set_request` names a release.
    pub fn subscribe_cover_gallery(&self) -> Arc<crate::CoverGallerySubscription> {
        crate::screens::cover_gallery(self.services.subscribe_cover_gallery(), self.runtime.clone())
    }

    /// The images the lightbox of a candidate's folder shows, showing
    /// nothing until `set_request` names a candidate.
    pub fn subscribe_folder_images(&self) -> Arc<crate::FolderImagesSubscription> {
        crate::screens::folder_images(self.services.subscribe_folder_images(), self.runtime.clone())
    }
}
