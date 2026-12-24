//! The calls that open the playlist screens' live reads.

use std::sync::Arc;

use bae_bridge_shared::live_reads::detail_read;

use crate::reads::playlists as reads;
use crate::screens;
use crate::BridgePlaylists;

#[uniffi::export]
impl BridgePlaylists {
    /// Every playlist this device holds, now and after each change.
    pub fn subscribe_playlists(&self) -> Arc<crate::PlaylistsSubscription> {
        let query = reads::subscribe_playlists(self.library.store());
        screens::playlists(self.library.manager().values_until_closed(query), self.runtime.clone())
    }

    /// The person's own playlists, now and after each change: the Add to
    /// playlist menu's targets.
    pub fn subscribe_playlist_add_targets(&self) -> Arc<crate::PlaylistAddTargetsSubscription> {
        let query = reads::subscribe_playlist_add_targets(self.library.store());
        screens::playlist_add_targets(
            self.library.manager().values_until_closed(query),
            self.runtime.clone(),
        )
    }

    /// Whether this device holds no playlist, or none of the person's own when
    /// `own` is true, now and each time that changes.
    pub fn subscribe_playlists_empty(&self, own: bool) -> Arc<crate::PlaylistsEmptySubscription> {
        let query = reads::subscribe_playlists_empty(self.library.store(), own);
        screens::playlists_empty(
            self.library.manager().values_until_closed(query),
            self.runtime.clone(),
        )
    }

    /// Whether the person can make a playlist, now and after each change.
    pub fn subscribe_can_create_playlist(&self) -> Arc<crate::CanCreatePlaylistSubscription> {
        let query = reads::subscribe_can_create_playlist(self.library.store());
        screens::can_create_playlist(
            self.library.manager().values_until_closed(query),
            self.runtime.clone(),
        )
    }

    /// The playlist page head's read, showing nothing until `set_id`; the
    /// value is none once the playlist is gone.
    pub fn subscribe_playlist_head(&self) -> Arc<crate::PlaylistHeadSubscription> {
        let query = reads::subscribe_playlist_head(self.library.store(), None);
        screens::playlist_head(
            detail_read(self.library.manager(), query, std::convert::identity),
            self.runtime.clone(),
        )
    }

    /// The playlist page entries' read, showing nothing until `set_id`.
    pub fn subscribe_playlist_entries(&self) -> Arc<crate::PlaylistEntriesSubscription> {
        let query = reads::subscribe_playlist_entries(self.library.store(), None);
        screens::playlist_entries(
            detail_read(self.library.manager(), query, std::convert::identity),
            self.runtime.clone(),
        )
    }
}
