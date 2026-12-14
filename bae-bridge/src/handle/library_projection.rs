use super::*;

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
                .map(crate::types::BridgeReleaseStorageAction::from_core)
                .collect(),
            upload: upload.map(bae_bridge_shared::BridgeReleaseUpload::from_core),
            file_count,
            total_size,
            cover,
        }
    }
}

mirror_enum! {
    crate::types::BridgePausedBy = bae_records::PausedBy,
    from_core: pub(crate) fn,
    variants: {
        Person,
        SyncStopped,
    },
}

mirror_enum! {
    crate::types::BridgeUploadQueueWait = bae_records::UploadQueueWait,
    from_core: pub(crate) fn,
    variants: {
        Paused { by: (crate::types::BridgePausedBy) },
        Offline,
        Metered,
        Retrying { at_ms },
    },
}
