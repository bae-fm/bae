//! The album page's head: the album it shows, its linked credit line, its
//! ratings and its cover.

use super::*;
use crate::types::{BridgeHearter, BridgeRater};
use bae_bridge_shared::BridgeStars;
use bae_members::collections::{AlbumRatings, OtherRating, Stars};
use bae_members::profiles::{RatedItems, RatingSystem};
use bae_records::test_fixtures::aggregate_ordering::aggregate_db;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::live_query::next_run_is_only_the_request;
use bae_store::test_fixtures::{temp_db, temp_db_hearing_bugs};
use bae_types::credits::PersonPageLink;
use bae_util::test_channels::HANG_GUARD;

/// A library of one album by one artist, with one release of one track.
async fn one_album() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    write_one_album(&db).await;
    (db, tmp)
}

async fn write_one_album(db: &Store) {
    RecordsFixture::new()
        .artist(PERSON_ALBUM, "Album Artist A")
        .album(ALBUM_A, "Album Title A", None, &[PERSON_ALBUM])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(TRACK_A, "Track A")])
        .write(&test_records(db))
        .await;
}

async fn head_of(db: &Store, album_id: &str) -> BridgeAlbumHead {
    find_album_head(db, album_id).await.unwrap().expect("the album has releases")
}

async fn find_album_head(
    store: &Store,
    album_id: &str,
) -> Result<Option<BridgeAlbumHead>, DbError> {
    let mut query = subscribe_album_head(store);
    next_run_is_only_the_request(&mut query, Some(album_id.to_string())).await.result
}

/// An album's page reads its head in one statement, whatever the number of its
/// releases.
#[tokio::test]
async fn the_head_is_one_statement() {
    let (db, _temp) = aggregate_db(bae_app_base::SCHEMA).await;
    let log = db.record_statements_for_test().await.unwrap();

    let head = head_of(&db, ALBUM_A).await;

    assert_eq!(log.take().len(), 1);
    assert_eq!(head.album.primary_release_id, RELEASE_Z);
}

#[tokio::test]
async fn the_head_delivers_absence_after_deletion() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let mut head = subscribe_album_head(&db);
    head.requests().set(Some(ALBUM_ID.to_string())).unwrap();
    loop {
        let event = head.next_inline().await.expect("the query stays open");
        if event.result.unwrap().is_some() {
            break;
        }
    }

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, head.next_inline())
        .await
        .expect("deleting the album's one release reruns the head")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}

#[tokio::test]
async fn the_head_reports_a_missing_rating_system_and_keeps_following() {
    let (db, tmp, heard) = temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    write_one_album(&db).await;
    bae_members::profiles::rating_systems::remove_rating_systems_for_test(tmp.path()).await;

    let mut head = subscribe_album_head(&db);
    let failed = next_run_is_only_the_request(&mut head, Some(ALBUM_A.to_string())).await;
    let bugs = heard.take();
    let error = failed.result.expect_err("a missing rating system fails the read");
    assert!(!head.has_ended());
    assert_eq!(bugs.len(), 1, "{error}");
    assert_eq!(bugs[0].message, "the library has no album rating system");
    assert_eq!(
        bae_diagnostics::database_category(&error),
        bae_diagnostics::UiErrorCategory::Internal
    );

    delete_release(&test_records(&db), RELEASE_A).await;
    let deleted = tokio::time::timeout(HANG_GUARD, head.next_inline())
        .await
        .expect("deleting the album's one release reruns the head")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(deleted.is_none());
}

/// An album with no release has no head.
#[tokio::test]
async fn an_album_with_no_release_has_no_head() {
    let (db, _temp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON_ALBUM, "Album Artist A")
        .album(ALBUM_A, "Album Title A", None, &[PERSON_ALBUM])
        .write(&test_records(&db))
        .await;

    assert!(find_album_head(&db, ALBUM_A).await.unwrap().is_none());
}

/// An album no one rated shows no stars of this person's and no one who rated
/// it.
#[tokio::test]
async fn an_album_no_one_rated_shows_no_ratings() {
    let (db, _temp) = one_album().await;
    assert_eq!(
        head_of(&db, ALBUM_A).await.rating,
        BridgeAlbumRating::Stars { mine: None, raters: None }
    );

    bae_members::Profiles::new(db.clone(), coven::FileBudget::for_test())
        .set_rating_system(RatedItems::Albums, RatingSystem::Heart)
        .await
        .unwrap();

    assert_eq!(
        head_of(&db, ALBUM_A).await.rating,
        BridgeAlbumRating::Heart { hearted: false, hearters: None }
    );
}

/// The album's artist line names the id of each artist it credits, which the
/// apps link to the artist's page.
#[tokio::test]
async fn the_album_head_artist_line_names_each_artist_it_credits() {
    let (db, _temp) = one_album().await;

    let head = head_of(&db, ALBUM_A).await;

    let linked: Vec<(&str, Option<PersonPageLink>)> = head
        .album
        .artist_line
        .names
        .iter()
        .map(|credited| (credited.name.as_str(), credited.link.clone()))
        .collect();
    let album_artist = PersonPageLink::Artist { id: PERSON_ALBUM.to_string() };
    assert_eq!(linked, [("Album Artist A", Some(album_artist))]);
}

/// The head's cover carries the cover's version: none before a cover is
/// stored, and another once new bytes replace it, which is what makes the
/// apps load the cover again.
#[tokio::test]
async fn the_head_s_cover_is_versioned_and_moves_on_overwrite() {
    let (db, _temp) = one_album().await;
    let records = test_records(&db);
    assert!(head_of(&db, ALBUM_A).await.album.cover.is_none());

    write_cover(&records, RELEASE_A, "cover").await;
    let before = head_of(&db, ALBUM_A).await.album.cover.expect("the cover is stored");
    assert_eq!(before.id, RELEASE_A);

    write_cover(&records, RELEASE_A, "replacement cover").await;
    let after = head_of(&db, ALBUM_A).await.album.cover.expect("the cover is stored");
    assert_ne!(before.version, after.version);
}

/// The page names who rated an album with this person first, when they did,
/// then each other person, and draws another person's heart as theirs.
#[test]
fn the_raters_are_this_person_first_then_the_others() {
    let ratings = || AlbumRatings {
        mine: Some(Stars::Four),
        others: vec![OtherRating { name: "Member A".to_string(), stars: Stars::Two }],
        has_raters: true,
    };

    assert_eq!(
        BridgeAlbumRating::of(RatingSystem::Stars, ratings()),
        BridgeAlbumRating::Stars {
            mine: Some(BridgeStars::Four),
            raters: Some(vec![
                BridgeRater::You,
                BridgeRater::Member { name: "Member A".to_string(), stars: BridgeStars::Two },
            ]),
        }
    );
    assert_eq!(
        BridgeAlbumRating::of(RatingSystem::Heart, ratings()),
        BridgeAlbumRating::Heart {
            hearted: true,
            hearters: Some(vec![
                BridgeHearter::You,
                BridgeHearter::Member { name: "Member A".to_string() },
            ]),
        }
    );
}
