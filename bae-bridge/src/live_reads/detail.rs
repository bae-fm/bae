//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer, work, or folder that failed import validation.

use super::*;
use bae_bridge_shared::live_reads::detail_read;

/// The head of the album page as it changes, read for the album the
/// subscription is set to; another album is a new id on the same read.
pub fn subscribe_album_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeAlbumHead> {
    let query = crate::reads::album_head::subscribe_album_head(store);
    detail_read(library, query, |head| head)
}

/// The release choices of the album page as they change, read for the
/// request the subscription is set to: the album, the release the person
/// chose and the track the page opens at.
pub fn subscribe_album_release_choices(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<
    crate::types::BridgeAlbumReleaseChoices,
    crate::types::BridgeAlbumDetailRequest,
> {
    let query = crate::reads::album_release_choices::subscribe_album_release_choices(store);
    detail_read(library, query, |choices| choices)
}

/// The release the album page shows as it changes, read for the request the
/// subscription is set to: its detail.
pub fn subscribe_album_release(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<
    crate::types::BridgeRelease,
    crate::types::BridgeAlbumDetailRequest,
> {
    let query = crate::reads::album_release::subscribe_album_release(store);
    detail_read(library, query, |release| release)
}

/// The track list of the album page as it changes, read for the request the
/// subscription is set to.
pub fn subscribe_album_track_list(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<
    crate::types::BridgeAlbumTrackList,
    crate::types::BridgeAlbumDetailRequest,
> {
    let query = crate::reads::album_track_list::subscribe_album_track_list(store);
    detail_read(library, query, |list| list)
}

/// A release's storage band as it changes, read for the release id the
/// subscription is set to.
pub fn subscribe_release_storage_band(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeReleaseStorageBand> {
    let query = crate::reads::release_storage::subscribe_release_storage_band(store);
    detail_read(library, query, |band| band)
}

/// An album's Details as they change, read for the release id the
/// subscription is set to: the release's facts, files and catalogs beside its
/// credits by section and its works.
pub fn subscribe_release_details(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeReleaseDetails> {
    let query = crate::reads::release_details::subscribe_release_details(store);
    detail_read(library, query, |details| details)
}

/// A track's Credits as they change, read for the track id the subscription
/// is set to.
pub fn subscribe_track_credits(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeTrackCredits> {
    let query = crate::reads::release_details::subscribe_track_credits(store);
    detail_read(library, query, |credits| credits)
}

/// The playlist page's head as it changes; another playlist is a new id on
/// the same read, and the value is none once the playlist is gone.
pub fn subscribe_playlist_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgePlaylistHead> {
    let query = crate::reads::playlists::subscribe_playlist_head(store, None);
    detail_read(library, query, std::convert::identity)
}

/// The playlist page's entries as they change; another playlist is a new id
/// on the same read.
pub fn subscribe_playlist_entries(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<Vec<crate::types::BridgePlaylistEntryRow>> {
    let query = crate::reads::playlists::subscribe_playlist_entries(store, None);
    detail_read(library, query, std::convert::identity)
}
