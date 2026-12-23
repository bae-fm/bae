//! These tests check where core places an album's card in the grid, read
//! live, and which albums a shift-click selects between two cards. Each test
//! writes its library through the records domain's own writes.

use super::*;
use crate::types::BridgeSortField;
use bae_bridge_shared::BridgeSortDirection;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

/// The artist who made every album of the test's library.
const ARTIST: &str = "20000000-0000-4000-8000-000000000001";

/// Album `index` of the test's library.
fn album(index: u32) -> String {
    format!("00000000-0000-4000-8000-{index:012}")
}

/// The open album's place follows a write that moves its card without
/// changing how many cards the grid has: renaming an album above it under a
/// title sort moves the card up a place.
#[tokio::test]
async fn an_albums_place_follows_a_rename_that_moves_its_card() {
    let (db, _dir) = temp_db(bae_app_base::SCHEMA).await;
    let mut library = RecordsFixture::new().artist(ARTIST, "Artist Name A");
    for (title, index) in ["Album A", "Album B", "Album C"].into_iter().zip(0..) {
        let release = format!("10000000-0000-4000-8000-{index:012}");
        library =
            library.album(&album(index), title, None, &[ARTIST]).release(&album(index), &release);
    }
    library.write(&test_records(&db)).await;
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let mut place = subscribe_album_place(&db, &sort, &album(2), false, None);
    let first = place.next_inline().await.expect("the query stays open").unwrap();
    assert_eq!(first, Some(BridgeAlbumPlace { position: 2, section_id: None }));

    test_records(&db).rename_album_for_test(&album(0), "Album Z").await.unwrap();
    let moved = tokio::time::timeout(HANG_GUARD, place.next_inline())
        .await
        .expect("the rename reruns the place")
        .expect("the query stays open")
        .unwrap();
    assert_eq!(moved, Some(BridgeAlbumPlace { position: 1, section_id: None }));
}

/// The second artist of the grouped library.
const OTHER_PERSON: &str = "20000000-0000-4000-8000-000000000002";

/// Album 0 by the first artist, album 1 by both artists and album 2 by the
/// second artist, titled in that order: grouped by artist under a title
/// sort, the grid's cards are album 0 and album 1 in the first artist's
/// group, then album 1 and album 2 in the second's.
async fn shared_album_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = temp_db(bae_app_base::SCHEMA).await;
    let credits: [&[&str]; 3] = [&[ARTIST], &[ARTIST, OTHER_PERSON], &[OTHER_PERSON]];
    let mut library =
        RecordsFixture::new().artist(ARTIST, "Artist Name A").artist(OTHER_PERSON, "Artist Name B");
    for (index, artists) in (0..).zip(credits) {
        let release = format!("10000000-0000-4000-8000-{index:012}");
        library = library
            .album(&album(index), &format!("Album {index}"), None, artists)
            .release(&album(index), &release);
    }
    library.write(&test_records(&db)).await;
    (db, dir)
}

/// Grouped by artist, the place of the card an album has in an artist's group
/// follows a write that moves another album out from above it.
#[tokio::test]
async fn a_grouped_cards_place_follows_a_rename_above_it() {
    let (db, _dir) = shared_album_library().await;
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let mut place = subscribe_album_place(&db, &sort, &album(1), true, Some(OTHER_PERSON));
    let first = place.next_inline().await.expect("the query stays open").unwrap();
    let under_other =
        |position| Some(BridgeAlbumPlace { position, section_id: Some(OTHER_PERSON.to_string()) });
    assert_eq!(first, under_other(2));

    // Album 2 sorts before album 1 in the second artist's group.
    test_records(&db).rename_album_for_test(&album(2), "Album 0a").await.unwrap();
    let moved = tokio::time::timeout(HANG_GUARD, place.next_inline())
        .await
        .expect("the rename reruns the place")
        .expect("the query stays open")
        .unwrap();
    assert_eq!(moved, under_other(3));
}

/// The albums between two cards, as a shift-click reads them.
async fn between(
    db: &Store,
    group_by_artist: bool,
    from: (&str, Option<&str>),
    to: (&str, Option<&str>),
) -> Vec<String> {
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let card = |(album_id, section_id)| AlbumCard { album_id, section_id };
    album_ids_between(db, &sort, group_by_artist, card(from), card(to)).await.unwrap()
}

/// A shift-click selects the albums of the cards from one card to the
/// other in the grid's order, whichever comes first, each album once, from
/// the card in the group it was clicked in.
#[tokio::test]
async fn the_albums_between_two_cards_are_those_of_the_cards_between_them() {
    let (db, _dir) = shared_album_library().await;
    let (first, shared, last) = (album(0), album(1), album(2));
    assert_eq!(
        between(&db, false, (&first, None), (&last, None)).await,
        [first.clone(), shared.clone(), last.clone()]
    );
    assert_eq!(
        between(&db, false, (&last, None), (&shared, None)).await,
        [shared.clone(), last.clone()]
    );
    // Grouped, the shared album's card in the second artist's group comes
    // after the first artist's group.
    assert_eq!(
        between(&db, true, (&shared, Some(OTHER_PERSON)), (&last, None)).await,
        [shared.clone(), last.clone()]
    );
    assert_eq!(
        between(&db, true, (&first, None), (&shared, Some(OTHER_PERSON))).await,
        [first.clone(), shared.clone()]
    );
    assert_eq!(
        between(&db, true, (&shared, Some(ARTIST)), (&last, Some(OTHER_PERSON))).await,
        [shared.clone(), last.clone()],
        "an album with two cards between the ends is selected once"
    );
}

/// With no card of the album a shift-click extends from, it selects the
/// clicked album alone; with no card of the clicked album, nothing.
#[tokio::test]
async fn the_albums_between_a_missing_card_and_another_are_the_others_alone() {
    let (db, _dir) = shared_album_library().await;
    let (first, last) = (album(0), album(2));
    assert_eq!(between(&db, false, ("no-such-album", None), (&last, None)).await, [last]);
    assert!(between(&db, false, (&first, None), ("no-such-album", None)).await.is_empty());
}
