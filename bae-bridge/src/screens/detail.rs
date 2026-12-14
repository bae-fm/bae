//! Live reads of import and storage details.

use bae_bridge_shared::{detail_subscription, DetailValue};

impl DetailValue for crate::types::BridgeImportCandidateHead {
    type Core = bae_import::ImportCandidateHead;
}

impl DetailValue for crate::types::BridgeCandidateDraftSummary {
    type Core = bae_import::CandidateDraftSummary;
}

impl DetailValue for crate::types::BridgeArtistField {
    type Core = bae_import::ArtistField;
}

impl DetailValue for crate::types::BridgeCandidateTracks {
    type Core = Vec<bae_import::TrackTableSide>;
}

impl DetailValue for crate::types::BridgeCandidateUnplayedFiles {
    type Core = Vec<bae_import::MappingFileRow>;
}

impl DetailValue for crate::types::BridgeCandidateImages {
    type Core = Vec<bae_import::MappingImage>;
}

impl DetailValue for crate::types::BridgeDraftAlbum {
    type Core = bae_import::DraftAlbum;
}

impl DetailValue for crate::types::BridgeLeftOutAudio {
    type Core = bae_import::LeftOutAudio;
}

impl DetailValue for crate::types::BridgeInvalidCandidate {
    type Core = bae_import::triage::InvalidRow;
}

impl DetailValue for crate::types::BridgeInvalidCandidateFiles {
    type Core = Vec<bae_import::MappingFile>;
}

detail_subscription! {
    object: StorageInspectorSubscription,
    built by storage_inspector,
    snapshot: BridgeStorageInspectorSnapshot,
    record: crate::types::BridgeStorageInspector,
    id: String = String,
}

detail_subscription! {
    object: StorageFileSubscription,
    built by storage_file,
    snapshot: BridgeStorageFileSnapshot,
    record: bae_bridge_shared::BridgeFile,
    id: String = String,
}

detail_subscription! {
    object: InvalidCandidateHeadSubscription,
    built by invalid_candidate_head,
    snapshot: BridgeInvalidCandidateHeadSnapshot,
    value: crate::types::BridgeInvalidCandidate,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveInvalidCandidateHead,
}

detail_subscription! {
    object: InvalidCandidateImagesSubscription,
    built by invalid_candidate_images,
    snapshot: BridgeInvalidCandidateImagesSnapshot,
    value: crate::types::BridgeCandidateImages,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateImages,
}

detail_subscription! {
    object: InvalidCandidateFilesSubscription,
    built by invalid_candidate_files,
    snapshot: BridgeInvalidCandidateFilesSnapshot,
    value: crate::types::BridgeInvalidCandidateFiles,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveInvalidCandidateFiles,
}

detail_subscription! {
    object: ImportCandidateHeadSubscription,
    built by import_candidate_head,
    snapshot: BridgeImportCandidateHeadSnapshot,
    value: crate::types::BridgeImportCandidateHead,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidate,
}

detail_subscription! {
    object: ImportCandidateSummarySubscription,
    built by import_candidate_summary,
    snapshot: BridgeImportCandidateSummarySnapshot,
    value: crate::types::BridgeCandidateDraftSummary,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateSummary,
}

detail_subscription! {
    object: ImportCandidateAlbumArtistsSubscription,
    built by import_candidate_album_artists,
    snapshot: BridgeImportCandidateAlbumArtistsSnapshot,
    value: crate::types::BridgeArtistField,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateAlbumArtists,
}

detail_subscription! {
    object: ImportCandidateTracksSubscription,
    built by import_candidate_tracks,
    snapshot: BridgeImportCandidateTracksSnapshot,
    value: crate::types::BridgeCandidateTracks,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateTracks,
}

detail_subscription! {
    object: ImportCandidateFilesSubscription,
    built by import_candidate_files,
    snapshot: BridgeImportCandidateFilesSnapshot,
    value: crate::types::BridgeCandidateUnplayedFiles,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateFiles,
}

detail_subscription! {
    object: ImportCandidateImagesSubscription,
    built by import_candidate_images,
    snapshot: BridgeImportCandidateImagesSnapshot,
    value: crate::types::BridgeCandidateImages,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateImages,
}

detail_subscription! {
    object: ImportCandidateFiledAlbumSubscription,
    built by import_candidate_filed_album,
    snapshot: BridgeImportCandidateFiledAlbumSnapshot,
    value: crate::types::BridgeDraftAlbum,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateFiledAlbum,
}

detail_subscription! {
    object: ImportCandidateLeftOutSubscription,
    built by import_candidate_left_out,
    snapshot: BridgeImportCandidateLeftOutSnapshot,
    value: crate::types::BridgeLeftOutAudio,
    id: Vec<u8> = bae_import::CandidateKey,
    read: crate::live_reads::LiveImportCandidateLeftOut,
}
