use crate::profiles::{RatedItems, RatingSystem, RatingSystems, RatingSystemsSettings};
use crate::Profiles;
use bae_util::test_channels::HANG_GUARD;

/// The next value `query` delivers; the test fails if none ever comes.
async fn next_systems(
    query: &mut coven::LiveQuery<RatingSystemsSettings, bae_store::DbError>,
) -> RatingSystemsSettings {
    tokio::time::timeout(HANG_GUARD, query.next_inline())
        .await
        .expect("the query delivers")
        .expect("the query stays open")
        .expect("the query reads")
}

/// A library starts with stars for albums and for tracks, which its first
/// write sets as the library is created.
#[tokio::test]
async fn a_new_library_rates_albums_and_tracks_with_stars() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let profiles = Profiles::new(db, coven::FileBudget::for_test());

    let mut systems = profiles.subscribe_rating_systems();

    assert_eq!(
        next_systems(&mut systems).await,
        RatingSystemsSettings {
            systems: RatingSystems { albums: RatingSystem::Stars, tracks: RatingSystem::Stars },
            can_change: true,
        }
    );
}

/// The library's creator is its admin: each change sets the system of the
/// items it names, keeps the other, and reaches the live query.
#[tokio::test]
async fn an_admin_sets_each_rating_system_on_its_own() {
    let (db, _temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let profiles = Profiles::new(db, coven::FileBudget::for_test());
    let mut systems = profiles.subscribe_rating_systems();
    next_systems(&mut systems).await;

    profiles.set_rating_system(RatedItems::Albums, RatingSystem::Heart).await.unwrap();
    assert_eq!(
        next_systems(&mut systems).await.systems,
        RatingSystems { albums: RatingSystem::Heart, tracks: RatingSystem::Stars }
    );

    profiles.set_rating_system(RatedItems::Tracks, RatingSystem::Hidden).await.unwrap();
    assert_eq!(
        next_systems(&mut systems).await.systems,
        RatingSystems { albums: RatingSystem::Heart, tracks: RatingSystem::Hidden }
    );
}

/// Under *Stars* a track's row shows its stars, none for an unrated track.
#[test]
fn stars_show_a_tracks_stars() {
    use super::track_rating_shown_under as shown;
    use crate::profiles::TrackRating;
    use bae_types::stars::Stars;
    assert_eq!(
        shown(RatingSystem::Stars, Some(Stars::Four)),
        TrackRating::Stars(Some(Stars::Four))
    );
    assert_eq!(shown(RatingSystem::Stars, None), TrackRating::Stars(None));
}

/// Under *Heart* a track's row shows a heart on three stars or more.
#[test]
fn heart_shows_a_heart_from_three_stars() {
    use super::track_rating_shown_under as shown;
    use crate::profiles::TrackRating;
    use bae_types::stars::Stars;
    assert_eq!(shown(RatingSystem::Heart, Some(Stars::Two)), TrackRating::Heart(false));
    assert_eq!(shown(RatingSystem::Heart, Some(Stars::Three)), TrackRating::Heart(true));
    assert_eq!(shown(RatingSystem::Heart, None), TrackRating::Heart(false));
}

/// Under *None* a track's row shows nothing, rated or not.
#[test]
fn none_shows_nothing() {
    use super::track_rating_shown_under as shown;
    use crate::profiles::TrackRating;
    use bae_types::stars::Stars;
    assert_eq!(shown(RatingSystem::Hidden, Some(Stars::Five)), TrackRating::Hidden);
    assert_eq!(shown(RatingSystem::Hidden, None), TrackRating::Hidden);
}

/// The document the SQL function writes for the rating a row shows reads back
/// as that rating.
#[test]
fn a_shown_rating_reads_back_from_its_document() {
    use super::track_rating_shown_under as shown;
    use bae_types::stars::Stars;
    let rating = shown(RatingSystem::Stars, Some(Stars::Two));
    let written = serde_json::to_string(&rating).unwrap();
    assert_eq!(serde_json::from_str::<crate::profiles::TrackRating>(&written).unwrap(), rating);
}
