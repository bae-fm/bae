//! The detail views' live reads on [`AppServices`]: one read per view, whose
//! id the view changes on the same live query when it shows another album,
//! release, artist, composer, work, or folder that failed import validation.

use super::*;

/// Follow the album and the chosen release that the view last requested. The
/// live query returns the album's rows, with each release's pin marker,
/// download-queue entry and storage transition, and whether the library
/// syncs. `resolve_album_detail_projection` resolves the rows against that
/// state. When the view shows another album or release, the view sends a new
/// request to the same live query.
pub fn subscribe_album_detail(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<
    bae_views::album_detail::AlbumDetail,
    bae_views::album_detail::AlbumDetailRequest,
> {
    detail_read(
        library,
        library_views.subscribe_album_detail(None),
        bae_views::album::resolve_album_detail_projection,
    )
}

/// The detail view's release as it changes, read for the id the
/// subscription is set to: its rows, with its pin marker, download-queue
/// entry and storage transition, and whether the library syncs —
/// the state it is resolved against. Another release is a new id on the
/// same read.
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

/// The artist detail view's artist as it changes; another artist is a
/// new id on the same read.
pub fn subscribe_artist_detail(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::ArtistDetail> {
    detail_read(
        library,
        library_views.subscribe_artist_detail(None),
        bae_views::artist::resolve_artist_detail_projection,
    )
}

/// The composer detail view's composer and the work its page opens first,
/// as they change; another composer is a new id on the same read. The page's
/// rows are a list of their own (`AppServices::subscribe_composer_detail_rows`).
pub fn subscribe_composer_detail(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::album_detail::ComposerDetail> {
    detail_read(
        library,
        library_views.subscribe_composer_detail(None),
        bae_views::composer_detail::resolve_composer_detail_projection,
    )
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

/// The playlist page's playlist as it changes; another playlist is a new id
/// on the same read, and the value is none once the playlist is gone.
pub fn subscribe_playlist_detail(
    library: &LibraryManager,
    library_views: &LibraryViews,
) -> bae_library::LiveDetail<bae_views::playlists::PlaylistDetail> {
    detail_read(library, library_views.subscribe_playlist_detail(None), |detail| detail)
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
