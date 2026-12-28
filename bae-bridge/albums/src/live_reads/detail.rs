use super::*;
use bae_bridge_shared::live_reads::{detail_read, follow_request, DetailSnapshot};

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
pub(crate) fn subscribe_album_release_choices(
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
pub(crate) fn subscribe_album_release(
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
pub(crate) fn subscribe_album_track_list(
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
/// credits by section and its works. While the read lives, `looked_at` says
/// which release it read last, so that the data of the people it credits
/// downloads first.
pub(crate) fn subscribe_release_details(
    library: &LibraryManager,
    store: &bae_store::Store,
    looked_at: bae_records::ReleaseLookedAt,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeReleaseDetails> {
    let query = crate::reads::release_details::subscribe_release_details(store);
    follow_request(library, query, move |id: &Option<String>, details| {
        looked_at.at(id.as_deref());
        DetailSnapshot { id: id.clone(), value: details }
    })
}

/// A track's Credits as they change, read for the track id the subscription
/// is set to.
pub(crate) fn subscribe_track_credits(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeTrackCredits> {
    let query = crate::reads::release_details::subscribe_track_credits(store);
    detail_read(library, query, |credits| credits)
}

/// The title of the page of an album the library lacks as it changes, read for the item id
/// the subscription is set to. Unlike [`subscribe_lacked_album`], reading it has bae read
/// nothing of the album.
pub(crate) fn subscribe_lacked_album_title(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> bae_bridge_shared::live_reads::LiveDetail<String> {
    let query = crate::reads::lacked_album::subscribe_lacked_album_title(store);
    detail_read(library, query, |title| title)
}

/// The page of an album the library lacks as it changes, read for the item id the
/// subscription is set to. While the read lives, bae reads the release of the album it was
/// last set to.
pub(crate) fn subscribe_lacked_album(
    library: &LibraryManager,
    store: &bae_store::Store,
    looked_at: bae_records::LackedPageLookedAt,
) -> bae_bridge_shared::live_reads::LiveDetail<crate::types::BridgeLackedAlbum> {
    let query = crate::reads::lacked_album::subscribe_lacked_album(store);
    follow_request(library, query, move |id: &Option<String>, album| {
        looked_at.at(id.clone().map(bae_records::LackedPage::Album));
        DetailSnapshot { id: id.clone(), value: album }
    })
}
