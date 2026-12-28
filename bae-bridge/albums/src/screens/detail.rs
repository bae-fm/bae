use bae_bridge_shared::detail_subscription;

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
    object: LackedAlbumTitleSubscription,
    built by lacked_album_title,
    snapshot: BridgeLackedAlbumTitleSnapshot,
    record: String,
    id: String = String,
}

detail_subscription! {
    object: LackedAlbumSubscription,
    built by lacked_album,
    snapshot: BridgeLackedAlbumSnapshot,
    record: crate::types::BridgeLackedAlbum,
    id: String = String,
}

detail_subscription! {
    object: TrackCreditsSubscription,
    built by track_credits,
    snapshot: BridgeTrackCreditsSnapshot,
    record: crate::types::BridgeTrackCredits,
    id: String = String,
}
