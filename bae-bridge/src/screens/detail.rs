//! The album, release, artist, composer, work, import candidate, invalid
//! import folder, and storage inspector detail views, each read live through
//! one subscription whose id the view changes when it shows another item.

use bae_bridge_shared::{detail_subscription, DetailValue};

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

detail_subscription! {
    // Gated on the target, as the export queue its transfers include is.
    #[cfg(desktop)]
    object: StorageInspectorSubscription,
    built by storage_inspector,
    snapshot: BridgeStorageInspectorSnapshot,
    record: crate::types::BridgeStorageInspector,
    id: String = String,
}

detail_subscription! {
    #[cfg(desktop)]
    object: StorageFileSubscription,
    built by storage_file,
    snapshot: BridgeStorageFileSnapshot,
    record: bae_bridge_shared::BridgeFile,
    id: String = String,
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
    record: crate::types::BridgeAlbumHead,
    id: String = String,
}

detail_subscription! {
    object: AlbumReleaseChoicesSubscription,
    built by album_release_choices,
    snapshot: BridgeAlbumReleaseChoicesSnapshot,
    record: crate::types::BridgeAlbumReleaseChoices,
    id: crate::types::BridgeAlbumDetailRequest = crate::types::BridgeAlbumDetailRequest,
}

detail_subscription! {
    object: AlbumReleaseSubscription,
    built by album_release,
    snapshot: BridgeAlbumReleaseSnapshot,
    record: crate::types::BridgeRelease,
    id: crate::types::BridgeAlbumDetailRequest = crate::types::BridgeAlbumDetailRequest,
}

detail_subscription! {
    object: AlbumTrackListSubscription,
    built by album_track_list,
    snapshot: BridgeAlbumTrackListSnapshot,
    record: crate::types::BridgeAlbumTrackList,
    id: crate::types::BridgeAlbumDetailRequest = crate::types::BridgeAlbumDetailRequest,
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
    record: crate::types::BridgePersonHead,
    id: String = String,
}

detail_subscription! {
    object: PersonEditTextSubscription,
    built by person_edit_text,
    snapshot: BridgePersonEditTextSnapshot,
    record: crate::types::BridgePersonEditText,
    id: bae_bridge_shared::BridgePersonEditTextRequest = bae_bridge_shared::BridgePersonEditTextRequest,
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
