//! The album page's ratings as a person rates: the head's of the album and the
//! track list's of each track, under each rating system.

use bae_app_base::test_libraries::storage_library;
use bae_bridge::{BridgeAlbumTrackList, BridgeStars, BridgeTrackRating};
use bae_members::collections::{RatingTarget, Stars};
use bae_util::test_ids::test_uuid;

type TrackList = coven::ReconfigurableLiveQuery<
    Option<bae_views::album_detail::AlbumDetailRequest>,
    Option<BridgeAlbumTrackList>,
    bae_store::DbError,
>;

/// The page's track list of the album `album`.
fn track_list_of(store: &bae_store::Store, album: &str) -> TrackList {
    let tracks = bae_bridge::reads::album_track_list::subscribe_album_track_list(store);
    tracks
        .requests()
        .set(Some(bae_views::album_detail::AlbumDetailRequest::album(album.to_string())))
        .unwrap();
    tracks
}

/// Rating an album or one of its tracks delivers a new album detail: the
/// person's stars on the album with them first among its raters, and on the
/// track.
#[tokio::test]
async fn rating_delivers_a_new_album_detail() {
    use bae_views::album_detail::{AlbumRating, Rater};
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let release = test_uuid("rating-release");
    let track = test_uuid("rating-track");
    let album = test_uuid("rating-album");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&album, "Rated"),
        &release,
        &[(&track, "Only")],
    )
    .await;

    let views = bae_views::LibraryViews::new(library.store().clone());
    let mut heads = views.subscribe_album_head(Some(album.clone()));
    let mut tracks = track_list_of(library.store(), &album);
    let first = next_head_matching(&mut heads, |_| true).await;
    assert_eq!(first.rating, AlbumRating::Stars { mine: None, raters: None });

    profiles.set_rating(RatingTarget::Album(album.clone()), Some(Stars::Four)).await.unwrap();
    let rated = next_head_matching(&mut heads, |head| {
        head.rating != AlbumRating::Stars { mine: None, raters: None }
    })
    .await;
    assert_eq!(
        rated.rating,
        AlbumRating::Stars { mine: Some(Stars::Four), raters: Some(vec![Rater::You]) }
    );

    profiles.set_rating(RatingTarget::Track(track.clone()), Some(Stars::Two)).await.unwrap();
    let tracked = next_tracks_matching(&mut tracks, |list| {
        list.track_groups
            .iter()
            .flat_map(|group| &group.tracks)
            .any(|track| track.rating != (BridgeTrackRating::Stars { mine: None }))
    })
    .await;
    assert_eq!(
        tracked.track_groups[0].tracks[0].rating,
        BridgeTrackRating::Stars { mine: Some(BridgeStars::Two) }
    );
    drop((heads, tracks));
    library.manager().close().await.unwrap();
}

/// Each rating system draws the album's and its tracks' ratings its own way
/// from the same stored stars: a heart is five stars and no heart is no
/// rating, and *None* shows none.
#[tokio::test]
async fn the_rating_systems_shape_the_album_detail_s_ratings() {
    use bae_members::profiles::{RatedItems, RatingSystem};
    use bae_views::album_detail::{AlbumRating, Hearter, Rater};
    let directory = bae_util::test_files::TestFolder::new();
    let (library, _storage) = storage_library(
        directory.path(),
        bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let profiles =
        bae_members::Profiles::new(library.store().clone(), coven::FileBudget::for_test());
    let release = test_uuid("heart-release");
    let track = test_uuid("heart-track");
    let album = test_uuid("heart-album");
    bae_records::test_fixtures::album_with_tracks(
        library.records(),
        (&album, "Hearted"),
        &release,
        &[(&track, "Only")],
    )
    .await;
    let views = bae_views::LibraryViews::new(library.store().clone());
    let mut heads = views.subscribe_album_head(Some(album.clone()));
    let mut tracks = track_list_of(library.store(), &album);
    next_head_matching(&mut heads, |_| true).await;

    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Heart).await.unwrap();
    profiles.set_rating_system(RatedItems::Tracks, RatingSystem::Heart).await.unwrap();
    next_head_matching(&mut heads, |head| {
        head.rating == AlbumRating::Heart { hearted: false, hearters: None }
    })
    .await;
    next_tracks_matching(&mut tracks, |list| {
        list.track_groups[0].tracks[0].rating == (BridgeTrackRating::Heart { hearted: false })
    })
    .await;

    profiles.set_hearted(RatingTarget::Album(album.clone()), true).await.unwrap();
    profiles.set_hearted(RatingTarget::Track(track.clone()), true).await.unwrap();
    next_head_matching(&mut heads, |head| {
        head.rating == AlbumRating::Heart { hearted: true, hearters: Some(vec![Hearter::You]) }
    })
    .await;
    next_tracks_matching(&mut tracks, |list| {
        list.track_groups[0].tracks[0].rating == (BridgeTrackRating::Heart { hearted: true })
    })
    .await;

    // The heart is five stars under *Stars*.
    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Stars).await.unwrap();
    next_head_matching(&mut heads, |head| {
        head.rating
            == AlbumRating::Stars { mine: Some(Stars::Five), raters: Some(vec![Rater::You]) }
    })
    .await;

    // Taking the heart off clears the rating.
    profiles.set_hearted(RatingTarget::Album(album.clone()), false).await.unwrap();
    next_head_matching(&mut heads, |head| {
        head.rating == AlbumRating::Stars { mine: None, raters: None }
    })
    .await;

    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Hidden).await.unwrap();
    next_head_matching(&mut heads, |head| head.rating == AlbumRating::Hidden).await;
    drop((heads, tracks));
    library.manager().close().await.unwrap();
}

/// The album head's next value that `wanted` accepts, failing when none comes.
async fn next_head_matching(
    values: &mut coven::ReconfigurableLiveQuery<
        Option<String>,
        Option<bae_views::album_detail::AlbumHead>,
        bae_store::DbError,
    >,
    wanted: impl Fn(&bae_views::album_detail::AlbumHead) -> bool,
) -> bae_views::album_detail::AlbumHead {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = values.next_inline().await.expect("the album head's read stays open");
            if let Some(head) = event.result.expect("the album head reads") {
                if wanted(&head) {
                    return head;
                }
            }
        }
    })
    .await
    .expect("the album head never showed the value waited for")
}

/// The album's track list's next value that `wanted` accepts, failing when none
/// comes.
async fn next_tracks_matching(
    values: &mut TrackList,
    wanted: impl Fn(&BridgeAlbumTrackList) -> bool,
) -> BridgeAlbumTrackList {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = values.next_inline().await.expect("the track list's read stays open");
            if let Some(list) = event.result.expect("the track list reads") {
                if wanted(&list) {
                    return list;
                }
            }
        }
    })
    .await
    .expect("the track list never showed the value waited for")
}
