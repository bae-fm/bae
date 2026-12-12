//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer, work, or folder that failed import validation.

use super::*;

/// The head of the album page as it changes, read for the album the
/// subscription is set to; another album is a new id on the same read.
pub fn subscribe_album_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<crate::types::BridgeAlbumHead> {
    let query = crate::reads::album_head::subscribe_album_head(store);
    detail_read(library, query, |head| head)
}

/// The release choices of the album page as they change, read for the
/// request the subscription is set to: the album, the release the person
/// chose and the track the page opens at.
pub fn subscribe_album_release_choices(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<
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
) -> crate::live_reads::LiveDetail<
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
) -> crate::live_reads::LiveDetail<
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
) -> crate::live_reads::LiveDetail<crate::types::BridgeReleaseStorageBand> {
    let query = crate::reads::release_storage::subscribe_release_storage_band(store);
    detail_read(library, query, |band| band)
}

/// An album's Details as they change, read for the release id the
/// subscription is set to: the release's facts, files and catalogs beside its
/// credits by section and its works.
pub fn subscribe_release_details(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<crate::types::BridgeReleaseDetails> {
    let query = crate::reads::release_details::subscribe_release_details(store);
    detail_read(library, query, |details| details)
}

/// A track's Credits as they change, read for the track id the subscription
/// is set to.
pub fn subscribe_track_credits(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<crate::types::BridgeTrackCredits> {
    let query = crate::reads::release_details::subscribe_track_credits(store);
    detail_read(library, query, |credits| credits)
}

/// The header of the person page as it changes: the person the read is set
/// to, shown as the artist it merged into; another person is a new id on
/// the same read.
pub fn subscribe_person_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<crate::types::BridgePersonHead> {
    let query = crate::reads::person_page::subscribe_person_head(store);
    detail_read(library, query, |head| head)
}

/// The text the person editor's fields show as it changes, read for the
/// person and language the subscription is set to.
pub fn subscribe_person_edit_text(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<
    crate::types::BridgePersonEditText,
    crate::types::BridgePersonEditTextRequest,
> {
    let query = crate::reads::person_text::subscribe_person_edit_text(store);
    detail_read(library, query, |text| text)
}

/// The playlist page's head as it changes; another playlist is a new id on
/// the same read, and the value is none once the playlist is gone.
pub fn subscribe_playlist_head(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> crate::live_reads::LiveDetail<bae_views::playlists::PlaylistHead> {
    detail_read(library, library_views.subscribe_playlist_head(None), |head| head)
}

/// The playlist page's entries as they change; another playlist is a new id
/// on the same read.
pub fn subscribe_playlist_entries(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> crate::live_reads::LiveDetail<bae_views::playlists::PlaylistEntries> {
    detail_read(library, library_views.subscribe_playlist_entries(None), |entries| entries)
}

/// The page of a work shows the work itself as it changes; another work is a new id on
/// the same read.
pub fn subscribe_work_head(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<crate::types::BridgeWorkSummary> {
    let query = crate::reads::work_page::subscribe_work_head(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the parts of a work as it changes; another work is a new id on
/// the same read.
pub fn subscribe_work_parts(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<Vec<crate::types::BridgeWorkSummary>> {
    let query = crate::reads::work_page::subscribe_work_parts(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the releases that perform a work as it changes; another work is a new id on
/// the same read.
pub fn subscribe_work_releases(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<Vec<crate::types::BridgeWorkReleaseSummary>> {
    let query = crate::reads::work_page::subscribe_work_releases(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the tracks that perform a work as it changes; another work is a new id on
/// the same read.
pub fn subscribe_work_tracks(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<Vec<crate::types::BridgeListedTrack>> {
    let query = crate::reads::work_page::subscribe_work_tracks(store);
    detail_read(library, query, |value| value)
}

/// The page of a work shows the sizes of its sections as they change; another work
/// is a new id on the same read.
pub fn subscribe_work_sections(
    library: &LibraryManager,
    store: &bae_store::Store,
) -> crate::live_reads::LiveDetail<crate::types::BridgeWorkSections> {
    let query = crate::reads::work_page::subscribe_work_sections(store);
    detail_read(library, query, |value| value)
}

/// A detail read through `query`, which starts with no id: each value
/// resolved for the id it was read for. A new id points the same query at it.
pub fn detail_read<Projection, Value, Id>(
    library: &LibraryManager,
    query: coven::ReconfigurableLiveQuery<Option<Id>, Projection, bae_store::DbError>,
    resolve: impl Fn(Projection) -> Option<Value> + Send + 'static,
) -> crate::live_reads::LiveDetail<Value, Id>
where
    Projection: Clone + PartialEq + Send + 'static,
    Value: Send + 'static,
    Id: Clone + PartialEq + Send + Sync + 'static,
{
    follow_request(library, query, move |id, projection| crate::live_reads::DetailSnapshot {
        id: id.clone(),
        value: resolve(projection),
    })
}
