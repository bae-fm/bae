//! The album page's ratings as a person rates: the head's of the album and the
//! track list's of each track, under each rating system.

use bae_app_base::test_libraries::storage_library;
use bae_bridge_albums::{
    BridgeAlbumHead, BridgeAlbumRating, BridgeAlbumTrackList, BridgeHearter, BridgeRater,
};
use bae_bridge_shared::BridgeStars;
use bae_bridge_shared::BridgeTrackRating;
use bae_members::collections::{RatingTarget, Stars};
use bae_util::test_ids::test_uuid;

type TrackList = coven::ReconfigurableLiveQuery<
    Option<bae_bridge_albums::BridgeAlbumDetailRequest>,
    Option<BridgeAlbumTrackList>,
    bae_store::DbError,
>;

type Head =
    coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeAlbumHead>, bae_store::DbError>;

/// The page's head of the album `album`.
fn head_of(store: &bae_store::Store, album: &str) -> Head {
    let head = bae_bridge_albums::reads::album_head::subscribe_album_head(store);
    head.requests().set(Some(album.to_string())).unwrap();
    head
}

/// The page's track list of the album `album`.
fn track_list_of(store: &bae_store::Store, album: &str) -> TrackList {
    let tracks = bae_bridge_albums::reads::album_track_list::subscribe_album_track_list(store);
    tracks
        .requests()
        .set(Some(bae_bridge_albums::BridgeAlbumDetailRequest::album(album.to_string())))
        .unwrap();
    tracks
}

/// Rating an album or one of its tracks delivers a new album detail: the
/// person's stars on the album with them first among its raters, and on the
/// track.
#[tokio::test]
async fn rating_delivers_a_new_album_detail() {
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

    let mut heads = head_of(library.store(), &album);
    let mut tracks = track_list_of(library.store(), &album);
    let first = next_matching(&mut heads, |_| true).await;
    assert_eq!(first.rating, BridgeAlbumRating::Stars { mine: None, raters: None });

    profiles.set_rating(RatingTarget::Album(album.clone()), Some(Stars::Four)).await.unwrap();
    let rated = next_matching(&mut heads, |head| {
        head.rating != BridgeAlbumRating::Stars { mine: None, raters: None }
    })
    .await;
    assert_eq!(
        rated.rating,
        BridgeAlbumRating::Stars {
            mine: Some(BridgeStars::Four),
            raters: Some(vec![BridgeRater::You])
        }
    );

    profiles.set_rating(RatingTarget::Track(track.clone()), Some(Stars::Two)).await.unwrap();
    let tracked = next_matching(&mut tracks, |list| {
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
    let mut heads = head_of(library.store(), &album);
    let mut tracks = track_list_of(library.store(), &album);
    next_matching(&mut heads, |_| true).await;

    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Heart).await.unwrap();
    profiles.set_rating_system(RatedItems::Tracks, RatingSystem::Heart).await.unwrap();
    next_matching(&mut heads, |head| {
        head.rating == BridgeAlbumRating::Heart { hearted: false, hearters: None }
    })
    .await;
    next_matching(&mut tracks, |list| {
        list.track_groups[0].tracks[0].rating == (BridgeTrackRating::Heart { hearted: false })
    })
    .await;

    profiles.set_hearted(RatingTarget::Album(album.clone()), true).await.unwrap();
    profiles.set_hearted(RatingTarget::Track(track.clone()), true).await.unwrap();
    next_matching(&mut heads, |head| {
        head.rating
            == BridgeAlbumRating::Heart { hearted: true, hearters: Some(vec![BridgeHearter::You]) }
    })
    .await;
    next_matching(&mut tracks, |list| {
        list.track_groups[0].tracks[0].rating == (BridgeTrackRating::Heart { hearted: true })
    })
    .await;

    // The heart is five stars under *Stars*.
    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Stars).await.unwrap();
    next_matching(&mut heads, |head| {
        head.rating
            == BridgeAlbumRating::Stars {
                mine: Some(BridgeStars::Five),
                raters: Some(vec![BridgeRater::You]),
            }
    })
    .await;

    // Taking the heart off clears the rating.
    profiles.set_hearted(RatingTarget::Album(album.clone()), false).await.unwrap();
    next_matching(&mut heads, |head| {
        head.rating == BridgeAlbumRating::Stars { mine: None, raters: None }
    })
    .await;

    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Hidden).await.unwrap();
    next_matching(&mut heads, |head| head.rating == BridgeAlbumRating::Hidden).await;
    drop((heads, tracks));
    library.manager().close().await.unwrap();
}

/// The next value of the read `values` that `wanted` accepts, failing when none
/// comes.
async fn next_matching<Request, Value>(
    values: &mut coven::ReconfigurableLiveQuery<Request, Option<Value>, bae_store::DbError>,
    wanted: impl Fn(&Value) -> bool,
) -> Value
where
    Request: Clone + PartialEq + Send + Sync + 'static,
    Value: Clone + PartialEq + Send + 'static,
{
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = values.next_inline().await.expect("the read stays open");
            if let Some(value) = event.result.expect("the read reads") {
                if wanted(&value) {
                    return value;
                }
            }
        }
    })
    .await
    .expect("the read never showed the value waited for")
}
