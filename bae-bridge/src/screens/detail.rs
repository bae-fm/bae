//! The album, release, artist, composer, work, import candidate, invalid
//! import folder, and storage inspector detail views, each read live through
//! one subscription whose id the view changes when it shows another item.

use crate::types::BridgeError;

/// A macro rather than a generic: uniffi exports concrete objects and records,
/// so each detail needs its own named types. A detail that only some builds
/// have takes its `#[cfg]` inside the braces, as `pulled_read!` does, and the
/// macro puts it on each item it makes. A detail whose value is a record that
/// its read generates names it with `record:`, and the macro passes the value
/// on as the read gives it.
macro_rules! detail_subscription {
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
    ) => {
        detail_subscription! {
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $bridge_value,
            id: String = String,
        }
    };
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
        id: $id:ty = $core_id:ty,
    ) => {
        detail_subscription! {
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $bridge_value,
            id: $id = $core_id,
            read: crate::live_reads::LiveDetail<<$bridge_value as DetailValue>::Core, $core_id>,
        }
    };
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        record: $record:ty,
        id: $id:ty = $core_id:ty,
    ) => {
        detail_subscription! {
            @build
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $record,
            id: $id = $core_id,
            read: crate::live_reads::LiveDetail<$record, $core_id>,
            core: $record,
            converted by std::convert::identity,
        }
    };
    (
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
        id: $id:ty = $core_id:ty,
        read: $read:ty,
    ) => {
        detail_subscription! {
            @build
            $(#[cfg($cfg)])?
            object: $object,
            built by $make,
            snapshot: $snapshot,
            value: $bridge_value,
            id: $id = $core_id,
            read: $read,
            core: <$bridge_value as DetailValue>::Core,
            converted by <$bridge_value>::from_core,
        }
    };
    (
        @build
        $(#[cfg($cfg:meta)])?
        object: $object:ident,
        built by $make:ident,
        snapshot: $snapshot:ident,
        value: $bridge_value:ty,
        id: $id:ty = $core_id:ty,
        read: $read:ty,
        core: $core:ty,
        converted by $convert:expr,
    ) => {
        /// One value a detail read delivered: the id it was read for, and that
        /// item's detail, or none once no such item exists.
        $(#[cfg($cfg)])?
        #[derive(Debug, Clone, uniffi::Record)]
        pub struct $snapshot {
            pub id: Option<$id>,
            pub value: Option<$bridge_value>,
        }

        pulled_read! {
            $(#[cfg($cfg)])?
            /// A read that shows nothing until `set_id` names an item.
            $object: $read => $snapshot,
            converted by |snapshot: crate::live_reads::DetailSnapshot<$core, $core_id>| $snapshot {
                id: snapshot.id.map(<$id>::from),
                value: snapshot.value.map($convert),
            },
            built by $make
        }

        $(#[cfg($cfg)])?
        #[uniffi::export]
        impl $object {
            /// Show `id` from now on. A view that stops showing anything
            /// cancels the read rather than pointing it at nothing.
            pub fn set_id(&self, id: $id) -> Result<(), BridgeError> {
                self.inner
                    .set(Some(<$core_id>::from(id)))
                    .map(|_revision| ())
                    .map_err(BridgeError::from)
            }
        }
    };
}

/// The core detail each bridge detail mirrors.
pub(crate) trait DetailValue {
    type Core;
}

impl DetailValue for crate::types::BridgeAlbumHead {
    type Core = bae_views::album_detail::AlbumHead;
}

impl DetailValue for crate::types::BridgePersonHead {
    type Core = bae_views::person_page::PersonHead;
}

impl DetailValue for crate::types::BridgePlaylistHead {
    type Core = bae_views::playlists::PlaylistHead;
}

impl DetailValue for crate::types::BridgePlaylistEntries {
    type Core = bae_views::playlists::PlaylistEntries;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeImportCandidateHead {
    type Core = bae_import::ImportCandidateHead;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeCandidateDraftSummary {
    type Core = bae_import::CandidateDraftSummary;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeArtistField {
    type Core = bae_import::ArtistField;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeCandidateTracks {
    type Core = Vec<bae_import::TrackTableSide>;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeCandidateUnplayedFiles {
    type Core = Vec<bae_import::MappingFileRow>;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeCandidateImages {
    type Core = Vec<bae_import::MappingImage>;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeDraftAlbum {
    type Core = bae_import::DraftAlbum;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeLeftOutAudio {
    type Core = bae_import::LeftOutAudio;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeInvalidCandidate {
    type Core = bae_import::triage::InvalidRow;
}

#[cfg(desktop)]
impl DetailValue for crate::types::BridgeInvalidCandidateFiles {
    type Core = Vec<bae_import::MappingFile>;
}

// Gated on the target, as the export queue its transfers include is.
#[cfg(desktop)]
impl DetailValue for crate::types::BridgeStorageInspector {
    type Core = bae_views::storage_inspector::StorageInspector;
}

detail_subscription! {
    #[cfg(desktop)]
    object: StorageInspectorSubscription,
    built by storage_inspector,
    snapshot: BridgeStorageInspectorSnapshot,
    value: crate::types::BridgeStorageInspector,
}

impl DetailValue for crate::types::BridgeFile {
    type Core = bae_views::album_detail::FileDetail;
}

detail_subscription! {
    #[cfg(desktop)]
    object: StorageFileSubscription,
    built by storage_file,
    snapshot: BridgeStorageFileSnapshot,
    value: crate::types::BridgeFile,
}

detail_subscription! {
    #[cfg(desktop)]
    object: InvalidCandidateHeadSubscription,
    built by invalid_candidate_head,
    snapshot: BridgeInvalidCandidateHeadSnapshot,
    value: crate::types::BridgeInvalidCandidate,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveInvalidCandidateHead,
}

detail_subscription! {
    #[cfg(desktop)]
    object: InvalidCandidateImagesSubscription,
    built by invalid_candidate_images,
    snapshot: BridgeInvalidCandidateImagesSnapshot,
    value: crate::types::BridgeCandidateImages,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateImages,
}

detail_subscription! {
    #[cfg(desktop)]
    object: InvalidCandidateFilesSubscription,
    built by invalid_candidate_files,
    snapshot: BridgeInvalidCandidateFilesSnapshot,
    value: crate::types::BridgeInvalidCandidateFiles,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveInvalidCandidateFiles,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateHeadSubscription,
    built by import_candidate_head,
    snapshot: BridgeImportCandidateHeadSnapshot,
    value: crate::types::BridgeImportCandidateHead,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidate,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateSummarySubscription,
    built by import_candidate_summary,
    snapshot: BridgeImportCandidateSummarySnapshot,
    value: crate::types::BridgeCandidateDraftSummary,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateSummary,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateAlbumArtistsSubscription,
    built by import_candidate_album_artists,
    snapshot: BridgeImportCandidateAlbumArtistsSnapshot,
    value: crate::types::BridgeArtistField,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateAlbumArtists,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateTracksSubscription,
    built by import_candidate_tracks,
    snapshot: BridgeImportCandidateTracksSnapshot,
    value: crate::types::BridgeCandidateTracks,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateTracks,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateFilesSubscription,
    built by import_candidate_files,
    snapshot: BridgeImportCandidateFilesSnapshot,
    value: crate::types::BridgeCandidateUnplayedFiles,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateFiles,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateImagesSubscription,
    built by import_candidate_images,
    snapshot: BridgeImportCandidateImagesSnapshot,
    value: crate::types::BridgeCandidateImages,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateImages,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateFiledAlbumSubscription,
    built by import_candidate_filed_album,
    snapshot: BridgeImportCandidateFiledAlbumSnapshot,
    value: crate::types::BridgeDraftAlbum,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateFiledAlbum,
}

detail_subscription! {
    #[cfg(desktop)]
    object: ImportCandidateLeftOutSubscription,
    built by import_candidate_left_out,
    snapshot: BridgeImportCandidateLeftOutSnapshot,
    value: crate::types::BridgeLeftOutAudio,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateLeftOut,
}

detail_subscription! {
    object: AlbumHeadSubscription,
    built by album_head,
    snapshot: BridgeAlbumHeadSnapshot,
    value: crate::types::BridgeAlbumHead,
}

detail_subscription! {
    object: AlbumReleaseChoicesSubscription,
    built by album_release_choices,
    snapshot: BridgeAlbumReleaseChoicesSnapshot,
    record: crate::types::BridgeAlbumReleaseChoices,
    id: crate::types::BridgeAlbumDetailRequest = bae_views::album_detail::AlbumDetailRequest,
}

detail_subscription! {
    object: AlbumReleaseSubscription,
    built by album_release,
    snapshot: BridgeAlbumReleaseSnapshot,
    record: crate::types::BridgeRelease,
    id: crate::types::BridgeAlbumDetailRequest = bae_views::album_detail::AlbumDetailRequest,
}

detail_subscription! {
    object: AlbumTrackListSubscription,
    built by album_track_list,
    snapshot: BridgeAlbumTrackListSnapshot,
    record: crate::types::BridgeAlbumTrackList,
    id: crate::types::BridgeAlbumDetailRequest = bae_views::album_detail::AlbumDetailRequest,
}

detail_subscription! {
    object: PlaylistHeadSubscription,
    built by playlist_head,
    snapshot: BridgePlaylistHeadSnapshot,
    value: crate::types::BridgePlaylistHead,
}

detail_subscription! {
    object: PlaylistEntriesSubscription,
    built by playlist_entries,
    snapshot: BridgePlaylistEntriesSnapshot,
    value: crate::types::BridgePlaylistEntries,
}

detail_subscription! {
    object: ReleaseStorageBandSubscription,
    built by release_storage_band,
    snapshot: BridgeReleaseStorageBandSnapshot,
    record: crate::types::BridgeReleaseStorageBand,
    id: String = String,
}

detail_subscription! {
    object: ReleaseDetailsSubscription,
    built by release_details,
    snapshot: BridgeReleaseDetailsSnapshot,
    record: crate::types::BridgeReleaseDetails,
    id: String = String,
}

detail_subscription! {
    object: TrackCreditsSubscription,
    built by track_credits,
    snapshot: BridgeTrackCreditsSnapshot,
    record: crate::types::BridgeTrackCredits,
    id: String = String,
}

detail_subscription! {
    object: PersonHeadSubscription,
    built by person_head,
    snapshot: BridgePersonHeadSnapshot,
    value: crate::types::BridgePersonHead,
}

detail_subscription! {
    object: PersonEditTextSubscription,
    built by person_edit_text,
    snapshot: BridgePersonEditTextSnapshot,
    record: crate::types::BridgePersonEditText,
    id: crate::types::BridgePersonEditTextRequest = crate::types::BridgePersonEditTextRequest,
}

detail_subscription! {
    object: WorkHeadSubscription,
    built by work_head,
    snapshot: BridgeWorkHeadSnapshot,
    record: crate::types::BridgeWorkSummary,
    id: String = String,
}

detail_subscription! {
    object: WorkPartsSubscription,
    built by work_parts,
    snapshot: BridgeWorkPartsSnapshot,
    record: Vec<crate::types::BridgeWorkSummary>,
    id: String = String,
}

detail_subscription! {
    object: WorkReleasesSubscription,
    built by work_releases,
    snapshot: BridgeWorkReleasesSnapshot,
    record: Vec<crate::types::BridgeWorkReleaseSummary>,
    id: String = String,
}

detail_subscription! {
    object: WorkTracksSubscription,
    built by work_tracks,
    snapshot: BridgeWorkTracksSnapshot,
    record: Vec<crate::types::BridgeListedTrack>,
    id: String = String,
}

detail_subscription! {
    object: WorkSectionsSubscription,
    built by work_sections,
    snapshot: BridgeWorkSectionsSnapshot,
    record: crate::types::BridgeWorkSections,
    id: String = String,
}
