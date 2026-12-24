//! The pulls the playlist screens read through.

use bae_bridge_shared::detail_subscription;
use bae_store::live_query::LiveValues;

pulled_read! {
    /// Every playlist this device holds, for the sidebar.
    PlaylistsSubscription:
        LiveValues<Vec<crate::BridgePlaylistListRow>> => Vec<crate::BridgePlaylistListRow>,
    converted by std::convert::identity,
    built by playlists
}

pulled_read! {
    /// The person's own playlists: the Add to playlist menu's targets.
    PlaylistAddTargetsSubscription:
        LiveValues<Vec<crate::BridgePlaylistCard>> => Vec<crate::BridgePlaylistCard>,
    converted by std::convert::identity,
    built by playlist_add_targets
}

pulled_read! {
    /// Whether the requested listing has no playlist: a live query of its
    /// own, beside the listing's rows.
    PlaylistsEmptySubscription: LiveValues<bool> => bool,
    converted by std::convert::identity,
    built by playlists_empty
}

pulled_read! {
    /// Whether the person can make a playlist.
    CanCreatePlaylistSubscription:
        LiveValues<crate::BridgeCanCreatePlaylist> => crate::BridgeCanCreatePlaylist,
    converted by std::convert::identity,
    built by can_create_playlist
}

detail_subscription! {
    object: PlaylistHeadSubscription,
    built by playlist_head,
    snapshot: BridgePlaylistHeadSnapshot,
    record: crate::BridgePlaylistHead,
    id: String = String,
}

detail_subscription! {
    object: PlaylistEntriesSubscription,
    built by playlist_entries,
    snapshot: BridgePlaylistEntriesSnapshot,
    record: Vec<crate::BridgePlaylistEntryRow>,
    id: String = String,
}
