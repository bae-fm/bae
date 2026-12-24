//! What a candidate's row says about its release and its import.

use bae_gpui_bae_kit::{
    BridgeAlbumLine, BridgeImportedRelease, BridgeTriageImportStatus, BridgeTriageReading,
    BridgeTriageRow,
};

/// The album title and credits the row shows. None for a row with no draft, which names its
/// folder.
pub fn reading_album(reading: &BridgeTriageReading) -> Option<&BridgeAlbumLine> {
    match reading {
        BridgeTriageReading::Unidentified => None,
        BridgeTriageReading::Prefilled { album }
        | BridgeTriageReading::Identified { album, .. }
        | BridgeTriageReading::IdentifiedAlbum { album, .. } => Some(album),
    }
}

/// Whether the candidate is linked to a catalog's pressing or album.
pub(crate) fn read_from_record(reading: &BridgeTriageReading) -> bool {
    match reading {
        BridgeTriageReading::Identified { .. } | BridgeTriageReading::IdentifiedAlbum { .. } => {
            true
        }
        BridgeTriageReading::Prefilled { .. } | BridgeTriageReading::Unidentified => false,
    }
}

/// The release this device imported from the row's files.
pub fn imported_release(row: &BridgeTriageRow) -> Option<&BridgeImportedRelease> {
    match &row.import_status {
        Some(BridgeTriageImportStatus::Complete { release }) => Some(release),
        Some(BridgeTriageImportStatus::Error { .. }) | None => None,
    }
}
