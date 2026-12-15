//! A release as the Storage Manager's rows show it.

use bae_bridge_shared::{
    BridgeImageRef, BridgeMediaCount, BridgeReleaseStorageAction, BridgeReleaseUpload,
};

/// Slim per-release row for list views (storage manager, release pickers). The
/// fat sibling is `BridgeRelease`; the bridge mirrors each half as its own type
/// so UI consumers can populate separate summary and detail stores.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeReleaseSummary {
    pub id: String,
    pub album_id: String,
    /// What the release is made of, each carrier with its count.
    pub media: Vec<BridgeMediaCount>,
    /// The same media worded, as [`bae_bridge_shared::bridge_media_terms`] words
    /// them, so a surface draws them with no call into the bridge.
    pub media_terms: Vec<bae_bridge_shared::BridgeFactTerm>,
    /// Storage transitions available right now, gated by the core on whether
    /// the library syncs, and empty while an upload or a transfer of the
    /// release is under way. The Storage Manager row context menu renders
    /// these.
    pub storage_actions: Vec<BridgeReleaseStorageAction>,
    /// What of the release waits in this device's upload queue; `None` when
    /// nothing does.
    pub upload: Option<BridgeReleaseUpload>,
    pub file_count: i64,
    pub total_size: u64,
    /// Reference to this release's own cover (image id + version), or `None` when
    /// it has no cover. Keyed on the release id so each release renders its own
    /// art; the UI caches the bytes under `(id, version)`.
    pub cover: Option<BridgeImageRef>,
}

/// Not a `mirror_struct`: the media cross worded as well as typed, so a
/// surface draws them without asking the bridge.
impl BridgeReleaseSummary {
    pub(crate) fn from_core(summary: bae_views::album_detail::ReleaseSummary) -> Self {
        let bae_views::album_detail::ReleaseSummary {
            id,
            album_id,
            media,
            // The apps read where a storage row's files are and whether it
            // moves from the row's status, never from its release.
            storage_state: _,
            storage_actions,
            upload,
            transitioning: _,
            file_count,
            total_size,
            cover,
        } = summary;
        let media: Vec<bae_bridge_shared::BridgeMediaCount> =
            media.into_iter().map(bae_bridge_shared::BridgeMediaCount::from_core).collect();
        BridgeReleaseSummary {
            id,
            album_id,
            media_terms: bae_bridge_shared::bridge_media_terms(media.clone()),
            media,
            storage_actions: storage_actions
                .into_iter()
                .map(BridgeReleaseStorageAction::from_core)
                .collect(),
            upload: upload.map(bae_bridge_shared::BridgeReleaseUpload::from_core),
            file_count,
            total_size,
            cover,
        }
    }
}
