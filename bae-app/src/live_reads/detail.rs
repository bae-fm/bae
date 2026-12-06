//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer, work, or folder that failed import validation.

use super::*;

/// The head of the album page as it changes, read for the album the
/// subscription is set to; another album is a new id on the same read.
pub fn subscribe_album_head(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::AlbumHead> {
    detail_read(library, library_views.subscribe_album_head(None), |head| head)
}

/// The release choices of the album page as they change, read for the
/// request the subscription is set to: the album, the release the person
/// chose and the track the page opens at.
pub fn subscribe_album_release_choices(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<
    bae_views::album_detail::AlbumReleaseChoices,
    bae_views::album_detail::AlbumDetailRequest,
> {
    detail_read(library, library_views.subscribe_album_release_choices(None), |choices| choices)
}

/// The release the album page shows as it changes, read for the request the
/// subscription is set to: its detail as the release detail view shows it.
pub fn subscribe_album_release(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<
    bae_views::album_detail::ReleaseDetail,
    bae_views::album_detail::AlbumDetailRequest,
> {
    detail_read(
        library,
        library_views.subscribe_album_release(None),
        bae_views::release::resolve_album_release_projection,
    )
}

/// The track list of the album page as it changes, read for the request the
/// subscription is set to.
pub fn subscribe_album_track_list(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<
    bae_views::album_detail::AlbumTrackList,
    bae_views::album_detail::AlbumDetailRequest,
> {
    detail_read(
        library,
        library_views.subscribe_album_track_list(None),
        bae_views::album::resolve_album_track_list,
    )
}

/// The detail view's release as it changes, read for the id the
/// subscription is set to: its rows, with its pin marker, download-queue
/// entry and storage transition, and whether the library syncs —
/// the state it is resolved against. Another release is a new id on the
/// same read. The release's tracks are the album page's track list.
#[expect(
    clippy::read_filter,
    reason = "kept finding: the release detail's gallery leaves the cover's own file out of the release's image files"
)]
pub fn subscribe_release_detail(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::ReleaseDetail> {
    follow_request(library, library_views.subscribe_release_detail(None), |id, projection| {
        bae_library::DetailSnapshot {
            id: id.clone(),
            value: id.as_ref().and_then(|release_id| {
                bae_views::release::resolve_release_detail_projection(release_id, projection)
            }),
        }
    })
}

/// An album's Details as they change, read for the release id the
/// subscription is set to: the release's facts, files and catalogs beside its
/// credits by section and its works.
pub fn subscribe_release_details(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::ReleaseDetails> {
    detail_read(library, library_views.subscribe_release_details(None), |details| details)
}

/// A track's Credits as they change, read for the track id the subscription
/// is set to.
pub fn subscribe_track_credits(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::TrackCredits> {
    detail_read(library, library_views.subscribe_track_credits(None), |credits| credits)
}

/// The header of the person page as it changes: the person the read is set
/// to, shown as the artist it merged into; another person is a new id on
/// the same read.
pub fn subscribe_person_head(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::person_page::PersonHead> {
    detail_read(library, library_views.subscribe_person_head(None), |head| head)
}

/// The text the person editor's fields show as it changes, read for the
/// person and language the subscription is set to.
pub fn subscribe_person_edit_text(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<
    bae_views::person_editor::PersonEditText,
    bae_views::person_editor::PersonEditTextRequest,
> {
    detail_read(library, library_views.subscribe_person_edit_text(None), |text| text)
}

/// The playlist page's head as it changes; another playlist is a new id on
/// the same read, and the value is none once the playlist is gone.
pub fn subscribe_playlist_head(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::playlists::PlaylistHead> {
    detail_read(library, library_views.subscribe_playlist_head(None), |head| head)
}

/// The playlist page's entries as they change; another playlist is a new id
/// on the same read.
pub fn subscribe_playlist_entries(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::playlists::PlaylistEntries> {
    detail_read(library, library_views.subscribe_playlist_entries(None), |entries| entries)
}

/// The work detail view's work as it changes; another work is a new id
/// on the same read.
pub fn subscribe_work_detail(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::WorkDetail> {
    detail_read(
        library,
        library_views.subscribe_work_detail(None),
        bae_views::composer::resolve_work_detail_projection,
    )
}

/// A detail read through `query`, which starts with no id: each value
/// resolved for the id it was read for. A new id points the same query at it.
pub fn detail_read<Projection, Value, Id>(
    library: &LibraryManager,
    query: coven::ReconfigurableLiveQuery<Option<Id>, Projection, bae_store::DbError>,
    resolve: impl Fn(Projection) -> Option<Value> + Send + 'static,
) -> bae_library::LiveDetail<Value, Id>
where
    Projection: Clone + PartialEq + Send + 'static,
    Value: Send + 'static,
    Id: Clone + PartialEq + Send + Sync + 'static,
{
    follow_request(library, query, move |id, projection| bae_library::DetailSnapshot {
        id: id.clone(),
        value: resolve(projection),
    })
}
