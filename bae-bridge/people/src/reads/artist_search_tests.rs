//! The artist picker's live search and a merge's finder. Each window, the
//! count and the position of a key are separate live queries, and a write to
//! an artist the search finds reruns them.

use super::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::write_person_image;
use bae_records::test_fixtures::{credit, test_records};
use bae_store::test_fixtures::query_plan::{unbound_plan_steps, PlanOf};
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRole, CreditRoleKind};
use bae_util::test_channels::HANG_GUARD;
use bae_views::person_page::PersonSectionKind;

const FIRST: &str = "1a7c1f53-6d0e-4f43-9a52-0c3f3a9f0a01";
const SECOND: &str = "2b8d2a64-7e1f-4a54-8b63-1d4a4b0a1b02";
const THIRD: &str = "3c9e3b75-8f2a-4b65-9c74-2e5b5c1b2c03";
const OTHER: &str = "4daf4c86-9a3b-4c76-8d85-3f6c6d2c3d04";

async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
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
    bae_views::LibrarySearchQuery::parse(text).map(ArtistSearchRequest::finding)
}

/// A window of the first `limit` rows found.
fn first(limit: u64) -> ListWindow {
    ListWindow::top(limit)
}

fn ids(window: &WindowRead<BridgeMergeCandidate>) -> Vec<&str> {
    window.rows.iter().map(|(row, _key)| row.found.artist.person_id.as_str()).collect()
}

/// The first window of what `text` finds, read once.
async fn found(db: &Store, text: &str) -> WindowRead<BridgeMergeCandidate> {
    subscribe_artist_search_window(db, query(text), first(10))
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
    let mut top = subscribe_artist_search_window(&db, query("artist name"), first(2));
    let top = top.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(ids(&top), vec![FIRST, SECOND]);
    let third = artist_search_key_at(&db, query("artist name"), 2).await.unwrap().expect("a row");
    let below = subscribe_artist_search_window(
        &db,
        query("artist name"),
        ListWindow { from: Some(third), limit: 2 },
    )
    .next_inline()
    .await
    .expect("the query stays open")
    .result
    .unwrap();
    assert_eq!(ids(&below), vec![THIRD]);
    let count = subscribe_artist_search_count(&db, query("artist name"))
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    assert_eq!(count, 3);

    assert_eq!(ids(&found(&db, "composer").await), vec![OTHER]);
    let none = found(&db, "   ").await;
    assert!(none.rows.is_empty());
    let count =
        subscribe_artist_search_count(&db, query("   ")).next_inline().await.unwrap().unwrap();
    assert_eq!(count, 0);
}

/// The position of a key in what the text finds counts the artists before it,
/// and a key at an offset is the row there.
#[tokio::test]
async fn artist_search_positions_and_jumps_by_key() {
    let (db, _tmp) = seeded().await;
    let second =
        artist_search_key_at(&db, query("artist name"), 1).await.unwrap().expect("a row at 1");
    let position = subscribe_artist_search_position(&db, query("artist name"), second.clone())
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(position, 1);
    let from_there = subscribe_artist_search_window(
        &db,
        query("artist name"),
        ListWindow { from: Some(second), limit: 10 },
    )
    .next_inline()
    .await
    .expect("the query stays open")
    .result
    .unwrap();
    assert_eq!(ids(&from_there), vec![SECOND, THIRD]);
    let last = artist_search_key_at(&db, query("artist name"), 99).await.unwrap();
    assert_eq!(
        last,
        artist_search_key_at(&db, query("artist name"), 2).await.unwrap(),
        "a position past the end is the last row's key"
    );
    assert_eq!(artist_search_key_at(&db, query("   "), 0).await.unwrap(), None);
}

/// A new artist appears in the window from the row before it, which holds
/// its sort values, and the count goes up by one. Coven reruns every window
/// of the search for the write, because the search's order depends on the
/// text and coven cannot limit the rerun to the rows up to a window's last
/// row; each window delivers only what changed.
#[tokio::test]
async fn a_new_artist_lands_in_the_window_its_range_holds_and_the_count_follows() {
    let (db, _tmp) = seeded().await;
    let second =
        artist_search_key_at(&db, query("artist name"), 1).await.unwrap().expect("a row there");
    let third =
        artist_search_key_at(&db, query("artist name"), 2).await.unwrap().expect("a row there");
    // A, then B and C, then C.
    let mut windows: Vec<_> = [
        ListWindow::top(1),
        ListWindow { from: Some(second), limit: 2 },
        ListWindow { from: Some(third), limit: 50 },
    ]
    .into_iter()
    .map(|window| subscribe_artist_search_window(&db, query("artist name"), window))
    .collect();
    let mut count = subscribe_artist_search_count(&db, query("artist name"));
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
        middle.rows.iter().map(|(row, _key)| row.found.artist.name.as_str()).collect::<Vec<_>>(),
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
    let mut live = subscribe_artist_search_window(&db, query("artist name"), first(10));
    let mut count = subscribe_artist_search_count(&db, query("artist name"));
    let initial = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 3);
    assert!(initial.rows.iter().all(|(row, _key)| row.found.matched_other_name.is_none()));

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
        .find(|(row, _key)| row.found.artist.person_id == FIRST)
        .expect("the artist is found")
        .0
        .found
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
        .find(|(row, _key)| row.found.artist.person_id == FIRST)
        .expect("the search finds the artist");
    assert_eq!(
        first.found.image.as_ref().map(|image| image.version.as_str()),
        Some(image.as_str())
    );
    assert_eq!(first.found.matched_other_name.as_deref(), Some("Alpha Alias"));
}

#[tokio::test]
async fn artist_search_ranks_exact_prefix_and_substring_matches() {
    let (db, _tmp) = seeded().await;
    let exact = "0d3d77ce-a3ea-4d31-b5ff-e10facb0cc0b";
    RecordsFixture::new()
        .artist(exact, "Artist Search")
        .catalog_ids(exact, Some("discogs-exact"), Some("mb-exact"))
        .artist("6b312597-2c63-454e-9341-065704bd5f9f", "Artist Search Alpha")
        .artist("ef0f40c5-83b9-4e14-be41-210438e73ef1", "Artist Search Beta")
        .artist("d5cfb57f-0df4-4c99-9a1a-a634161c2e2c", "Name With Artist Search Inside")
        .sorted_person(
            "1dd8239d-493b-434a-b0dd-d2838a9b404a",
            "Displayed Name",
            "Artist Search Sort",
        )
        .write(&test_records(&db))
        .await;

    let matches = found(&db, "artist search").await;
    assert_eq!(
        ids(&matches),
        vec![
            "0d3d77ce-a3ea-4d31-b5ff-e10facb0cc0b",
            "6b312597-2c63-454e-9341-065704bd5f9f",
            "ef0f40c5-83b9-4e14-be41-210438e73ef1",
            "1dd8239d-493b-434a-b0dd-d2838a9b404a",
            "d5cfb57f-0df4-4c99-9a1a-a634161c2e2c",
        ]
    );
    assert_eq!(matches.rows[0].0.found.artist.discogs_artist_id.as_deref(), Some("discogs-exact"));
    assert_eq!(matches.rows[0].0.found.artist.musicbrainz_artist_id.as_deref(), Some("mb-exact"));

    assert_eq!(ids(&found(&db, "mb-exact").await), [exact]);
    assert_eq!(ids(&found(&db, exact).await), [exact]);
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

/// A found artist's row carries every identity field the library stores, so
/// that artists sharing a name stay apart.
#[tokio::test]
async fn a_found_artist_keeps_its_identity_fields() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .sorted_person(FIRST, "Artist Name", "Name, Artist")
        .catalog_ids(FIRST, Some("discogs-1"), Some("musicbrainz-1"))
        .write(&test_records(&db))
        .await;

    let artist = found(&db, "artist name").await.rows.remove(0).0.found.artist;

    assert_eq!(
        artist,
        BridgeExistingPerson {
            person_id: FIRST.to_string(),
            name: "Artist Name".to_string(),
            sort_name: Some("Name, Artist".to_string()),
            musicbrainz_artist_id: Some("musicbrainz-1".to_string()),
            discogs_artist_id: Some("discogs-1".to_string()),
        }
    );
}

/// A merge's picker never finds the artist it leaves out.
#[tokio::test]
async fn a_search_leaves_out_the_artist_it_excludes() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(FIRST, "Artist Name A")
        .artist(SECOND, "Artist Name B")
        .artist(THIRD, "Artist Name C")
        .write(&test_records(&db))
        .await;
    let request = ArtistSearchRequest {
        query: bae_views::LibrarySearchQuery::parse("artist name").unwrap(),
        excluding: Some(FIRST.to_string()),
    };

    let window = subscribe_artist_search_window(&db, Some(request.clone()), first(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    let count = subscribe_artist_search_count(&db, Some(request)).next_inline().await.unwrap();

    assert_eq!(ids(&window), [SECOND, THIRD]);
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
        found
            .rows
            .iter()
            .find(|(row, _key)| row.found.artist.person_id == id)
            .expect("found")
            .0
            .found
            .says
            .clone()
    };
    assert_eq!(said(FIRST), Some(BridgeCatalogSays::of_musicbrainz(says)));
    assert_eq!(said(SECOND), None);
}

fn finding(text: &str, excluding: &str) -> Option<ArtistSearchRequest> {
    bae_views::LibrarySearchQuery::parse(text)
        .map(|query| ArtistSearchRequest { query, excluding: Some(excluding.to_string()) })
}

async fn candidates(
    db: &Store,
    text: &str,
    excluding: &str,
) -> Vec<(String, Vec<BridgePersonSectionKind>)> {
    subscribe_artist_search_window(db, finding(text, excluding), ListWindow::top(10))
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .into_iter()
        .map(|(row, _key)| (row.found.artist.name, row.sections))
        .collect()
}
/// Everyone bae knows is found, a person with no album of their own too, and
/// each shows the sections their page has in page order, never a count.
#[tokio::test]
async fn each_found_person_shows_the_sections_their_page_has() {
    let (db, _tmp) = crate::reads::person_page::tests::seeded().await;

    let found = candidates(&db, "name", crate::reads::person_page::tests::OTHER).await;

    let shown: Vec<_> = found.iter().map(|(name, sections)| (name.as_str(), sections)).collect();
    assert_eq!(
        shown,
        [
            ("Lone Name", &vec![]),
            (
                "Person Name",
                &vec![
                    BridgePersonSectionKind::Albums,
                    BridgePersonSectionKind::Works,
                    BridgePersonSectionKind::from_core(PersonSectionKind::Role(
                        CreditRole::Performer(None)
                    )),
                    BridgePersonSectionKind::from_core(PersonSectionKind::Role(CreditRole::Kind(
                        CreditRoleKind::Producer
                    ))),
                ]
            ),
        ]
    );
}
