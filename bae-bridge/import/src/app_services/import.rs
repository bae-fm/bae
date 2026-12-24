//! The import surface of [`ImportServices`]: identification triggers, the import
//! event bus, and the list and per-candidate subscriptions.

use super::ImportServices;
use bae_import::ImportCandidateHead;

impl ImportServices {
    /// The folders bae is scanning, each with how many folders its scan has
    /// stored, until the library closes.
    pub(crate) fn subscribe_scanning_folders(
        &self,
    ) -> bae_store::live_query::LiveValues<Vec<crate::types::BridgeScanningFolder>> {
        self.library.import().values_until_closed(
            crate::reads::folder_scans::subscribe_scanning_folders(self.library.store()),
        )
    }

    /// The query of [`Self::subscribe_scanning_folders`], for a test that
    /// counts its runs.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_scanning_folders_query_for_test(
        &self,
    ) -> coven::LiveQuery<Vec<crate::types::BridgeScanningFolder>, bae_store::DbError> {
        crate::reads::folder_scans::subscribe_scanning_folders(self.library.store())
    }
    /// How far the identifications and imports in flight have got, until the
    /// library closes.
    pub(crate) fn subscribe_import_counts(
        &self,
    ) -> bae_store::live_query::LiveValues<crate::types::BridgeImportCounts> {
        self.library.import().values_until_closed(
            crate::reads::list_status::subscribe_import_counts(self.library.store()),
        )
    }
    /// The match cards of the identify state `key`'s pane shows, until the
    /// library closes.
    pub(crate) fn subscribe_candidate_cards(
        &self,
        key: &bae_import::CandidateKey,
    ) -> bae_store::live_query::LiveValues<bae_identify::MatchCards> {
        self.library.import().values_until_closed(
            crate::reads::identify_state::subscribe_shown_cards(self.library.store(), key),
        )
    }
    /// The head of the typed search `key` holds, until the library
    /// closes.
    pub(crate) fn subscribe_candidate_search_head(
        &self,
        key: &bae_import::CandidateKey,
    ) -> bae_store::live_query::LiveValues<bae_import::SearchHead> {
        self.library.import().values_until_closed(
            crate::reads::typed_search::subscribe_search_head(self.library.store(), key),
        )
    }
    /// Each source's part of the typed search `key` holds, until the library
    /// closes.
    pub(crate) fn subscribe_candidate_search_sources(
        &self,
        key: &bae_import::CandidateKey,
    ) -> bae_store::live_query::LiveValues<
        Vec<(bae_catalogs::catalog::LookupCatalog, crate::reads::typed_search::SourceLine)>,
    > {
        self.library.import().values_until_closed(
            crate::reads::typed_search::subscribe_search_sources(self.library.store(), key),
        )
    }
    /// The match cards of the typed search `key` holds, until the library
    /// closes.
    pub(crate) fn subscribe_candidate_search_cards(
        &self,
        key: &bae_import::CandidateKey,
    ) -> bae_store::live_query::LiveValues<Vec<bae_identify::release_group::ReleaseGroup>> {
        self.library.import().values_until_closed(
            crate::reads::typed_search::subscribe_search_cards(self.library.store(), key),
        )
    }
    /// The identify state `key`'s pane shows and what runs for it, until the
    /// library closes.
    pub(crate) fn subscribe_candidate_runtime(
        &self,
        key: &bae_import::CandidateKey,
    ) -> bae_store::live_query::LiveValues<bae_import::CandidateRuntimeView> {
        self.library.import().values_until_closed(
            crate::reads::identify_state::subscribe_runtime_view(self.library.store(), key),
        )
    }

    /// Where the import pane's candidate stands as it changes, read for the
    /// key the subscription is set to: its folder, its placement,
    /// what is running for it and where its import stands. `None` once the
    /// key names no scanned folder, which is what clears a selection. Another
    /// candidate is a new key on the same read. While the read is set to a
    /// candidate, that candidate's identification goes ahead of every other.
    pub fn subscribe_import_candidate_head(&self) -> crate::live_reads::LiveImportCandidate {
        self.read_import_candidate_head(crate::reads::pane::subscribe_head(self.library.store()))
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
        crate::reads::pane::subscribe_head(self.library.store())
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
        crate::reads::pane::subscribe_summary(self.library.store())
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
        crate::reads::pane::subscribe_tracks(self.library.store())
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
        crate::reads::pane::subscribe_filed_album(self.library.store())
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
                |read, value| {
                    Some(bae_bridge_shared::live_reads::DetailSnapshot {
                        id: read.request.clone(),
                        value,
                    })
                },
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
            |read, value| {
                Some(bae_bridge_shared::live_reads::DetailSnapshot {
                    id: read.request.clone(),
                    value,
                })
            },
        )
    }
}

/// The pane's reads of the parts of a candidate's draft. Each is read for the key the subscription is set to; another
/// candidate is a new key on the same read, and each shows nothing once the
/// key names no scanned folder, or a folder this device imported a release
/// from (the images read shows the folder's images for that one too).
macro_rules! import_candidate_parts {
    ($($(#[$doc:meta])* $subscribe:ident => $read:ident, $query:ident;)+) => {
        #[cfg(desktop)]
        impl ImportServices {$(
            $(#[$doc])*
            pub fn $subscribe(&self) -> crate::live_reads::$read {
                self.import_candidate_part_read(crate::reads::pane::$query(self.library.store()))
            }
        )+}
    };
}

import_candidate_parts! {
    /// The summary of the import pane's candidate's draft: its values, cover,
    /// link and linked records, and the tallies of its tracks.
    subscribe_import_candidate_summary
        => LiveImportCandidateSummary, subscribe_summary;
    /// The album artists of the import pane's candidate's draft.
    subscribe_import_candidate_album_artists
        => LiveImportCandidateAlbumArtists, subscribe_album_artists;
    /// The track table of the import pane's candidate's draft.
    subscribe_import_candidate_tracks
        => LiveImportCandidateTracks, subscribe_tracks;
    /// The files of the import pane's candidate's folder that no track plays from.
    subscribe_import_candidate_files
        => LiveImportCandidateFiles, subscribe_files;
    /// The images of the import pane's candidate's folder.
    subscribe_import_candidate_images
        => LiveImportCandidateImages, subscribe_images;
    /// The album an import of the import pane's candidate's draft files under.
    subscribe_import_candidate_filed_album
        => LiveImportCandidateFiledAlbum, subscribe_filed_album;
    /// The audio an import of the import pane's candidate's draft leaves out.
    subscribe_import_candidate_left_out
        => LiveImportCandidateLeftOut, subscribe_left_out;
}

#[cfg(desktop)]
impl ImportServices {
    /// Return a live read of the covers that the cover picker shows for the
    /// import candidate this subscription names, updated as they change. To
    /// show another candidate, set it on the same read. The read delivers
    /// nothing while it names no candidate.
    pub fn subscribe_cover_gallery(&self) -> crate::live_reads::LiveCoverGallery {
        bae_store::live_query::LiveRead::new(
            self.library.manager().until_closed(
                crate::reads::cover_gallery::subscribe_cover_gallery(self.library.store()),
            ),
            |_read, snapshot| snapshot,
        )
    }

    /// The query of [`Self::subscribe_cover_gallery`], for a test that counts
    /// its runs.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn subscribe_cover_gallery_query_for_test(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Option<crate::types::BridgeCoverGalleryRequest>,
        Option<crate::types::BridgeCoverGallerySnapshot>,
        bae_store::DbError,
    > {
        crate::reads::cover_gallery::subscribe_cover_gallery(self.library.store())
    }

    /// Return a live read of where each watched folder's scan stands, with
    /// an alert for each problem not among the alerts the app raised. The
    /// app sets the alerts it raised on the same read as it raises them; the
    /// read starts with none.
    pub fn subscribe_folder_scans(&self) -> crate::live_reads::LiveFolderScans {
        bae_store::live_query::LiveRead::new(
            self.library.manager().until_closed(
                crate::reads::folder_scans::subscribe_folder_scans(self.library.store()),
            ),
            |_read, scans| Some(scans),
        )
    }

    /// The head of the folder that failed validation the import pane looks
    /// into, which starts with no key.
    pub fn subscribe_invalid_candidate_head(
        &self,
    ) -> bae_bridge_shared::live_reads::LiveDetail<
        crate::types::BridgeInvalidCandidate,
        bae_import::CandidateKey,
    > {
        bae_bridge_shared::live_reads::detail_read(
            self.library.manager(),
            crate::reads::invalid_folder::subscribe_invalid_head(self.library.store()),
            |head| head,
        )
    }

    /// The images of the folder that failed validation the import pane looks
    /// into, which start with no key.
    pub fn subscribe_invalid_candidate_images(
        &self,
    ) -> bae_bridge_shared::live_reads::LiveDetail<
        crate::types::BridgeCandidateImages,
        bae_import::CandidateKey,
    > {
        bae_bridge_shared::live_reads::detail_read(
            self.library.manager(),
            crate::reads::invalid_folder::subscribe_invalid_images(self.library.store()),
            |images| images,
        )
    }

    /// The files besides its images of the folder that failed validation the
    /// import pane looks into, which start with no key.
    pub fn subscribe_invalid_candidate_files(
        &self,
    ) -> bae_bridge_shared::live_reads::LiveDetail<
        crate::types::BridgeInvalidCandidateFiles,
        bae_import::CandidateKey,
    > {
        bae_bridge_shared::live_reads::detail_read(
            self.library.manager(),
            crate::reads::invalid_folder::subscribe_invalid_files(self.library.store()),
            |files| files,
        )
    }

    /// Return a live read of the images the lightbox of the candidate's
    /// folder this subscription names shows, updated as they change. To show
    /// another image, set a new request on the same read.
    pub fn subscribe_folder_images(&self) -> crate::live_reads::LiveFolderImages {
        bae_bridge_shared::live_reads::follow_request(
            self.library.manager(),
            crate::reads::folder_images::subscribe_folder_images(self.library.store()),
            |request, images| crate::types::BridgeFolderImagesSnapshot {
                request: request.clone(),
                images,
            },
        )
    }
}
