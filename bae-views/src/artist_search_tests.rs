//! The artist picker's live search. Each window, the count and the position
//! of a key are separate live queries, and a write to an artist the search
//! finds reruns them.

use super::{
    ArtistSearchBefore, ArtistSearchCount, ArtistSearchKeyAt, ArtistSearchRequest,
    ArtistSearchWindow,
};
use crate::LibrarySearchQuery;
use crate::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::write_person_image;
use bae_records::test_fixtures::{credit, test_records};
use bae_store::test_fixtures::query_plan::{unbound_plan_steps, PlanOf};
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;

const FIRST: &str = "1a7c1f53-6d0e-4f43-9a52-0c3f3a9f0a01";
const SECOND: &str = "2b8d2a64-7e1f-4a54-8b63-1d4a4b0a1b02";
const THIRD: &str = "3c9e3b75-8f2a-4b65-9c74-2e5b5c1b2c03";
const OTHER: &str = "4daf4c86-9a3b-4c76-8d85-3f6c6d2c3d04";

async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(FIRST, "Artist Name A")
        .artist(SECOND, "Artist Name B")
        .artist(THIRD, "Artist Name C")
        .artist(OTHER, "Composer Name")
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

fn query(text: &str) -> Option<ArtistSearchRequest> {
    LibrarySearchQuery::parse(text).map(ArtistSearchRequest::finding)
}

/// A window of the first `limit` rows found.
fn first(limit: u64) -> ListWindow {
    ListWindow::top(limit)
}

fn ids(window: &WindowRead<DbArtistSearchRow>) -> Vec<&str> {
    window.rows.iter().map(|(row, _key)| row.artist.id.as_str()).collect()
}

/// The first window of what `text` finds, read once.
async fn found(db: &Store, text: &str) -> WindowRead<DbArtistSearchRow> {
    LibraryViews::new(db.clone())
        .subscribe_artist_search_window(query(text), first(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
}

/// Each window answers with its slice of what the text finds, and the count
/// is a separate query that counts every artist the text finds. A different
/// text opens different queries. An empty text returns no rows and a count of
/// zero.
#[tokio::test]
async fn artist_search_windows_hold_their_slices_and_the_count_its_own() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let mut top = views.subscribe_artist_search_window(query("artist name"), first(2));
    let top = top.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(ids(&top), vec![FIRST, SECOND]);
    let third = views.artist_search_key_at(query("artist name"), 2).await.unwrap().expect("a row");
    let below = views
        .subscribe_artist_search_window(
            query("artist name"),
            ListWindow { from: Some(third), limit: 2 },
        )
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(ids(&below), vec![THIRD]);
    let count = views
        .subscribe_artist_search_count(query("artist name"))
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    assert_eq!(count, 3);

    assert_eq!(ids(&found(&db, "composer").await), vec![OTHER]);
    let none = found(&db, "   ").await;
    assert!(none.rows.is_empty());
    let count =
        views.subscribe_artist_search_count(query("   ")).next_inline().await.unwrap().unwrap();
    assert_eq!(count, 0);
}

/// The position of a key in what the text finds counts the artists before it,
/// and a key at an offset is the row there.
#[tokio::test]
async fn artist_search_positions_and_jumps_by_key() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let second =
        views.artist_search_key_at(query("artist name"), 1).await.unwrap().expect("a row at 1");
    let position = views
        .subscribe_artist_search_position(query("artist name"), second.clone())
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(position, 1);
    let from_there = views
        .subscribe_artist_search_window(
            query("artist name"),
            ListWindow { from: Some(second), limit: 10 },
        )
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(ids(&from_there), vec![SECOND, THIRD]);
    let last = views.artist_search_key_at(query("artist name"), 99).await.unwrap();
    assert_eq!(
        last,
        views.artist_search_key_at(query("artist name"), 2).await.unwrap(),
        "a position past the end is the last row's key"
    );
    assert_eq!(views.artist_search_key_at(query("   "), 0).await.unwrap(), None);
}

/// A new artist appears in the window from the row before it, which holds
/// its sort values, and the count goes up by one. Coven reruns every window
/// of the search for the write, because the search's order depends on the
/// text and coven cannot limit the rerun to the rows up to a window's last
/// row; each window delivers only what changed.
#[tokio::test]
async fn a_new_artist_lands_in_the_window_its_range_holds_and_the_count_follows() {
    let (db, _tmp) = seeded().await;
    let views = LibraryViews::new(db.clone());
    let second =
        views.artist_search_key_at(query("artist name"), 1).await.unwrap().expect("a row there");
    let third =
        views.artist_search_key_at(query("artist name"), 2).await.unwrap().expect("a row there");
    // A, then B and C, then C.
    let mut windows: Vec<_> = [
        ListWindow::top(1),
        ListWindow { from: Some(second), limit: 2 },
        ListWindow { from: Some(third), limit: 50 },
    ]
    .into_iter()
    .map(|window| views.subscribe_artist_search_window(query("artist name"), window))
    .collect();
    let mut count = views.subscribe_artist_search_count(query("artist name"));
    for window in &mut windows {
        tokio::time::timeout(HANG_GUARD, window.next_inline())
            .await
            .unwrap()
            .unwrap()
            .result
            .unwrap();
    }
    count.next_inline().await.expect("the query stays open").unwrap();

    // "Artist Name BB" sorts between B and C.
    test_records(&db).find_or_create_people(&[credit("Artist Name BB")]).await.unwrap();
    // The windows above and below hold what they held, so a rerun of either
    // delivers nothing new; the middle one delivers the artist.
    let middle = tokio::time::timeout(HANG_GUARD, windows[1].next_inline())
        .await
        .expect("coven reruns the window for a new artist the text finds")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(
        middle.rows.iter().map(|(row, _key)| row.artist.name.as_str()).collect::<Vec<_>>(),
        ["Artist Name B", "Artist Name BB"]
    );
    let counted =
        tokio::time::timeout(HANG_GUARD, count.next_inline()).await.unwrap().unwrap().unwrap();
    assert_eq!(counted, 4);
}

/// A new artist the text finds, and another name of a found artist
/// that the text matches, each wake the search with what it now finds.
#[tokio::test]
async fn artist_search_follows_writes_to_what_it_finds() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    let views = LibraryViews::new(db.clone());
    let mut live = views.subscribe_artist_search_window(query("artist name"), first(10));
    let mut count = views.subscribe_artist_search_count(query("artist name"));
    let initial = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 3);
    assert!(initial.rows.iter().all(|(row, _key)| row.matched_other_name.is_none()));

    records.find_or_create_people(&[credit("Artist Name D")]).await.unwrap();
    let added = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a new match wakes the search")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(added.rows.len(), 4);
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 4);

    records
        .edit_person(
            FIRST,
            bae_records::PersonEdit {
                added_names: vec![bae_store::EnteredName::parse("Artist Name Alias").unwrap()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let named = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a found artist's new name wakes the search")
        .expect("the query stays open")
        .result
        .unwrap();
    let matched = named
        .rows
        .iter()
        .find(|(row, _key)| row.artist.id == FIRST)
        .expect("the artist is found")
        .0
        .matched_other_name
        .as_deref();
    assert_eq!(matched, Some("Artist Name Alias"));
}

/// A found artist carries, in its own row, its image's version and, when the
/// text matched its other names, the first of them in name order.
#[tokio::test]
async fn a_found_artist_reads_its_image_and_names_in_its_row() {
    let (db, _tmp) = seeded().await;
    let records = test_records(&db);
    records
        .edit_person(
            FIRST,
            bae_records::PersonEdit {
                added_names: vec![bae_store::EnteredName::parse("Zed Alias").unwrap()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    records
        .edit_person(
            FIRST,
            bae_records::PersonEdit {
                added_names: vec![bae_store::EnteredName::parse("Alpha Alias").unwrap()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let image = write_person_image(&records, FIRST, "artist image bytes").await;

    let found = found(&db, "alias").await;
    let (first, _key) = found
        .rows
        .iter()
        .find(|(row, _key)| row.artist.id == FIRST)
        .expect("the search finds the artist");
    assert_eq!(first.image_version.as_deref(), Some(image.as_str()));
    assert_eq!(first.matched_other_name.as_deref(), Some("Alpha Alias"));
}

/// The picker folds case as library search does, past ASCII: a lowercase
/// accented letter finds the name printing it in capitals, and an exact
/// match ranks first.
#[tokio::test]
async fn the_picker_folds_case_past_ascii() {
    let (db, _tmp) = seeded().await;
    RecordsFixture::new()
        .artist("6fc16ea8-bc5d-4e98-8fa7-5b8e8f4e5f06", "Émile Artist Name")
        .artist("7ad27fb9-cd6e-4fa9-9ab8-6c9f9a5f6a07", "ÉMILE")
        .write(&test_records(&db))
        .await;

    assert_eq!(
        ids(&found(&db, "émile").await),
        vec!["7ad27fb9-cd6e-4fa9-9ab8-6c9f9a5f6a07", "6fc16ea8-bc5d-4e98-8fa7-5b8e8f4e5f06"]
    );
}

/// Every read of what the text finds reaches each artist it reads by an
/// index search, never a scan of the artists. The search's order depends on the text, so no index keeps
/// it, and the window sorts the artists the text finds.
#[tokio::test]
async fn artist_search_reads_scan_no_artists() {
    let (db, _tmp) = seeded().await;
    let reads: [PlanOf; 4] = [
        ArtistSearchWindow::SQL,
        ArtistSearchBefore::SQL,
        ArtistSearchKeyAt::SQL,
        ArtistSearchCount::SQL,
    ];
    for plan_of in reads {
        let steps = unbound_plan_steps(&db, plan_of).await;
        assert!(
            !steps.iter().any(|step| ["artist", "discogs", "musicbrainz"]
                .iter()
                .any(|alias| step.detail == format!("SCAN {alias}")
                    || step.detail.starts_with(&format!("SCAN {alias} ")))),
            "{steps:?}"
        );
    }
}

/// A merge's picker never finds the artist it leaves out, and reads how many
/// albums credit each artist it finds, none for an artist on no album.
#[tokio::test]
async fn a_search_leaves_out_the_artist_it_excludes_and_counts_albums() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(FIRST, "Artist Name A")
        .artist(SECOND, "Artist Name B")
        .artist(THIRD, "Artist Name C")
        .album("5e0f5d97-0b4c-4d87-9e96-4a7d7e3d4e05", "Album Title", None, &[SECOND])
        .release("5e0f5d97-0b4c-4d87-9e96-4a7d7e3d4e05", "6f1a6ea8-1c5d-4e98-8fa7-5b8e8f4e5f06")
        .write(&test_records(&db))
        .await;
    let request = ArtistSearchRequest {
        query: LibrarySearchQuery::parse("artist name").unwrap(),
        excluding: Some(FIRST.to_string()),
    };
    let views = LibraryViews::new(db.clone());

    let window = views
        .subscribe_artist_search_window(Some(request.clone()), first(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let count = views.subscribe_artist_search_count(Some(request)).next_inline().await.unwrap();

    let found: Vec<(&str, i64)> =
        window.rows.iter().map(|(row, _)| (row.artist.id.as_str(), row.album_count)).collect();
    assert_eq!(found, [(SECOND, 1), (THIRD, 0)]);
    assert_eq!(count.unwrap(), 2);
}

/// A found artist carries what MusicBrainz says of it, which a fill stored,
/// in its own row; an artist it says nothing of carries nothing.
#[tokio::test]
async fn a_found_artist_reads_what_musicbrainz_says_of_it() {
    let (db, _tmp) = seeded().await;
    let says = bae_catalogs::musicbrainz::MbArtistSays {
        disambiguation: Some("the test group".to_string()),
        country: Some("XX".to_string()),
        ..Default::default()
    };
    test_records(&db)
        .fill_person_for_test(
            FIRST,
            bae_catalogs::person_fill::PersonFill {
                says: Some(says.clone()),
                ..Default::default()
            },
        )
        .await;

    let found = found(&db, "artist name").await;
    let said = |id: &str| {
        found.rows.iter().find(|(row, _key)| row.artist.id == id).expect("found").0.says.clone()
    };
    assert_eq!(said(FIRST), Some(says));
    assert_eq!(said(SECOND), None);
}

/// The unheld people read answers the people asked about whose record no
/// library artist links, in the order asked, and follows a write that gives
/// an artist one of the records.
#[tokio::test]
async fn the_unheld_people_read_follows_the_artists_that_link_them() {
    use bae_catalogs::artist_search::{CatalogArtistMatch, CatalogPerson, CatalogSays};
    use bae_catalogs::catalog::LookupCatalog;
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(FIRST, "Artist Name A")
        .catalog_ids(FIRST, Some("d-1"), Some("mb-1"))
        .write(&test_records(&db))
        .await;
    let views = LibraryViews::new(db.clone());
    let person = |catalog, record: &str| CatalogPerson {
        catalog,
        found: CatalogArtistMatch {
            record_id: record.to_string(),
            name: "Artist Name".to_string(),
            says: CatalogSays::Discogs { thumbnail: None },
        },
    };
    let asked = vec![
        person(LookupCatalog::MusicBrainz, "mb-1"),
        person(LookupCatalog::MusicBrainz, "mb-2"),
        person(LookupCatalog::Discogs, "d-1"),
        person(LookupCatalog::Discogs, "d-9"),
    ];
    let mut query = views.subscribe_unheld_catalog_people();
    query.requests().set(asked.clone()).unwrap();
    let mut event = query.next_inline().await.unwrap();
    while event.request != asked {
        event = query.next_inline().await.unwrap();
    }
    assert_eq!(
        event.result.unwrap(),
        [person(LookupCatalog::MusicBrainz, "mb-2"), person(LookupCatalog::Discogs, "d-9")]
    );

    RecordsFixture::new()
        .artist(SECOND, "Artist Name B")
        .catalog_ids(SECOND, None, Some("mb-2"))
        .write(&test_records(&db))
        .await;
    let unheld = tokio::time::timeout(HANG_GUARD, query.next_inline())
        .await
        .expect("an artist linking an asked record wakes the read")
        .unwrap()
        .result
        .unwrap();
    assert_eq!(unheld, [person(LookupCatalog::Discogs, "d-9")]);
}
