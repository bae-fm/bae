//! The pictures kept for an artist: any number, one of them main, and a merge
//! keeping both artists' pictures.

use super::*;
use crate::test_fixtures::library::RecordsFixture;

const FIRST: &str = "1a000000-0000-4000-8000-000000000001";
const SECOND: &str = "2b000000-0000-4000-8000-000000000002";
const ABSENT: &str = "9f000000-0000-4000-8000-000000000009";

async fn two_artists() -> (Records, bae_util::test_files::TestFolder) {
    let (db, temp) = bae_store::test_fixtures::temp_db(crate::test_fixtures::TEST_SCHEMA).await;
    let records = crate::test_fixtures::test_records(&db);
    RecordsFixture::new()
        .artist(FIRST, "First Name")
        .artist(SECOND, "Second Name")
        .write(&records)
        .await;
    (records, temp)
}

async fn kept(records: &Records, artist: &str) -> Vec<(String, bool)> {
    let statement = PicturesOfParams { artist: artist.to_string() };
    records
        .store
        .read_rows(statement)
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.id, row.is_main))
        .collect()
}

async fn keep(records: &Records, artist: &str, content: &str) -> String {
    records.keep_artist_picture(artist, content.as_bytes().to_vec(), None).await.unwrap()
}

#[tokio::test]
async fn the_first_kept_picture_is_main_and_later_ones_are_not() {
    let (records, _temp) = two_artists().await;
    let first = keep(&records, FIRST, "one").await;
    let second = keep(&records, FIRST, "two").await;
    assert_eq!(kept(&records, FIRST).await, [(first, true), (second, false)]);
    assert_eq!(kept(&records, SECOND).await, []);
}

#[tokio::test]
async fn use_as_main_moves_the_main_picture() {
    let (records, _temp) = two_artists().await;
    let first = keep(&records, FIRST, "one").await;
    let second = keep(&records, FIRST, "two").await;
    records.set_main_artist_picture(FIRST, &second).await.unwrap();
    assert_eq!(kept(&records, FIRST).await, [(first, false), (second, true)]);
}

#[tokio::test]
async fn removing_the_main_picture_makes_the_earliest_left_main() {
    let (records, _temp) = two_artists().await;
    let first = keep(&records, FIRST, "one").await;
    let second = keep(&records, FIRST, "two").await;
    let third = keep(&records, FIRST, "three").await;
    records.set_main_artist_picture(FIRST, &third).await.unwrap();
    records.remove_artist_picture(FIRST, &third).await.unwrap();
    assert_eq!(kept(&records, FIRST).await, [(first.clone(), true), (second.clone(), false)]);
    records.remove_artist_picture(FIRST, &first).await.unwrap();
    records.remove_artist_picture(FIRST, &second).await.unwrap();
    assert_eq!(kept(&records, FIRST).await, []);
}

#[tokio::test]
async fn a_change_to_a_missing_artist_or_a_picture_of_another_is_refused() {
    let (records, _temp) = two_artists().await;
    let theirs = keep(&records, SECOND, "one").await;
    let refused = records.keep_artist_picture(ABSENT, b"x".to_vec(), None).await;
    assert!(matches!(refused, Err(WriteError::Refused(ArtistPictureRefusal::ArtistMissing(_)))));
    let refused = records.set_main_artist_picture(FIRST, &theirs).await;
    assert!(matches!(
        refused,
        Err(WriteError::Refused(ArtistPictureRefusal::PictureMissing { .. }))
    ));
    let refused = records.remove_artist_picture(FIRST, &theirs).await;
    assert!(matches!(
        refused,
        Err(WriteError::Refused(ArtistPictureRefusal::PictureMissing { .. }))
    ));
    assert_eq!(kept(&records, SECOND).await, [(theirs, true)]);
}

#[tokio::test]
async fn a_merge_keeps_both_artists_pictures_and_the_survivors_main() {
    let (records, _temp) = two_artists().await;
    let first = keep(&records, FIRST, "one").await;
    let second = keep(&records, SECOND, "two").await;
    records.merge_artists(FIRST, SECOND, crate::KeptName::This).await.unwrap();
    assert_eq!(kept(&records, FIRST).await, [(first, true), (second, false)]);
    assert_eq!(kept(&records, SECOND).await, []);
}

#[tokio::test]
async fn a_merge_gives_a_survivor_without_pictures_the_absorbed_artists_main() {
    let (records, _temp) = two_artists().await;
    let second = keep(&records, SECOND, "two").await;
    records.merge_artists(FIRST, SECOND, crate::KeptName::This).await.unwrap();
    assert_eq!(kept(&records, FIRST).await, [(second, true)]);
}
