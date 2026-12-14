//! The artist list's rows under each sort, and which writes rerun its reads.

use super::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::{test_records, PERSON_A, PERSON_B, PERSON_C, PERSON_PRIMARY};
use bae_store::test_fixtures::live_query::*;
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;
use BridgeArtistSortField::{AlbumCount, Name};
use BridgeSortDirection::{Ascending, Descending};

const ALBUM_A: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f01";
const ALBUM_AB: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f02";
const ARTIST_VARIOUS: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a04";
const ARTIST_EXTRA: &str = "7fa00099-f5d8-4ec2-88bd-e19d8edd7bb8";
const PERSON_SOLO: &str = "49549823-0e72-4747-891e-ee50e1611e3a";
const PERSON_WORK_ONLY: &str = "b96d8066-777d-408d-8ae4-ed58c767e40c";

/// The first 100 rows of the artist list under `sort`, as its window reads
/// them.
async fn listed_people(db: &Store, sort: &[BridgeArtistSortCriterion]) -> Vec<BridgeArtistSummary> {
    let sort = artist_sort(sort);
    db.read(move |sql| artist_window_on(&sql, &sort, &ListWindow::top(100)))
        .await
        .unwrap()
        .rows
        .into_iter()
        .map(|(row, _key)| row)
        .collect()
}

/// Artists covering every membership case: a primary-FK artist that is
/// also a junction artist elsewhere, a junction-only artist, the Various
/// Artists row as a compilation's primary, a work-only composer (no album
/// links), and a fully unlinked artist.
async fn seeded_db() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    let album_a = "a67c03ad-425f-45e9-8279-0144c852aaa5";
    let album_b = "a0231b0b-549b-4e4d-806f-a4b66373e087";
    let compilation = "20022731-6ca1-4bf3-8d27-1e2b2e5e9816";
    let work = "432c8996-8af0-43dc-868a-822a256f65c4";
    RecordsFixture::new()
        .artist(PERSON_PRIMARY, "Artist Name B")
        .artist(ARTIST_EXTRA, "Artist Name A")
        .artist(ARTIST_VARIOUS, "Various Artists")
        .catalog_ids(ARTIST_VARIOUS, Some("194"), None)
        .artist(PERSON_WORK_ONLY, "Composer Name A")
        .catalog_ids(PERSON_WORK_ONLY, None, Some("mb-artist-work-only"))
        .artist("7d8362d9-b321-495a-89f7-4cd8998449a4", "Artist Name C")
        // The primary artist credited twice on album A must not count it
        // twice.
        .album(album_a, "Album Title A", Some(2001), &[PERSON_PRIMARY, PERSON_PRIMARY])
        .album(album_b, "Album Title B", Some(1999), &[PERSON_PRIMARY, ARTIST_EXTRA])
        .album(compilation, "Compilation Title A", Some(2005), &[ARTIST_VARIOUS])
        .compilation(compilation)
        .release(album_a, "0252dedb-ee39-4547-8803-438dbeb57a64")
        .release(album_b, "64e79a1f-404a-4c34-809a-a3cb44bf1942")
        .release(compilation, "77f4af5a-9661-4fb7-845b-73901b0a3ebd")
        .work(work, "Work Title A")
        .composer(work, PERSON_WORK_ONLY)
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

// By name, then id, these artists run second, fourth, first, third; the
// second has one album and each other one two.
const FIRST: &str = PERSON_A;
const SECOND: &str = PERSON_B;
const THIRD: &str = PERSON_C;
const FOURTH: &str = ARTIST_VARIOUS;

fn by(field: BridgeArtistSortField, direction: BridgeSortDirection) -> BridgeArtistSortCriterion {
    BridgeArtistSortCriterion { field, direction }
}

/// Asserts that under `sort` the artist list's window from a key, position
/// and jump all read the order `expected`: the criteria in turn, then name,
/// then id.
async fn assert_one_order(sort: &[BridgeArtistSortCriterion], expected: [&str; 4]) {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(FIRST, "Artist Name B")
        .artist(SECOND, "Artist Name A")
        .artist(THIRD, "Artist Name C")
        .artist(FOURTH, "Artist Name A")
        .album(ALBUM_A, "Album Title A", None, &[FIRST, SECOND, THIRD, FOURTH])
        .album(ALBUM_AB, "Album Title B", None, &[FIRST, THIRD, FOURTH])
        .release(ALBUM_A, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e01")
        .release(ALBUM_AB, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e02")
        .write(&test_records(&db))
        .await;
    for (position, _) in expected.iter().enumerate() {
        let key = artist_key_at(&db, sort, position as u64).await.unwrap().expect("a key");
        let window = ListWindow { from: Some(key.clone()), limit: 10 };
        let mut live = subscribe_artist_window(&db, sort, window);
        let held = live.next_inline().await.expect("the query stays open").result.unwrap();
        let ids: Vec<String> = held.rows.into_iter().map(|(row, _key)| row.person_id).collect();
        assert_eq!(ids, expected[position..], "from {position}");
        let before = subscribe_artist_position(&db, sort, key)
            .next_inline()
            .await
            .expect("the query stays open")
            .result
            .unwrap();
        assert_eq!(before, position as u64);
    }
    assert_eq!(
        artist_key_at(&db, sort, 10).await.unwrap(),
        artist_key_at(&db, sort, 3).await.unwrap(),
        "a jump past the end finds the last row"
    );
}

#[tokio::test]
async fn an_artist_sort_by_name_pages_windows_counts_and_jumps_in_one_order() {
    assert_one_order(&[], [SECOND, FOURTH, FIRST, THIRD]).await;
}

#[tokio::test]
async fn an_artist_sort_by_name_descending_pages_windows_counts_and_jumps_in_one_order() {
    assert_one_order(&[by(Name, Descending)], [THIRD, FIRST, SECOND, FOURTH]).await;
}

#[tokio::test]
async fn an_artist_sort_by_album_count_pages_windows_counts_and_jumps_in_one_order() {
    assert_one_order(&[by(AlbumCount, Ascending)], [SECOND, FOURTH, FIRST, THIRD]).await;
}

#[tokio::test]
async fn an_artist_sort_by_album_count_descending_pages_windows_counts_and_jumps_in_one_order() {
    assert_one_order(&[by(AlbumCount, Descending)], [FOURTH, FIRST, THIRD, SECOND]).await;
}

#[tokio::test]
async fn an_artist_sort_by_album_count_descending_then_name_descending_pages_windows_counts_and_jumps_in_one_order(
) {
    assert_one_order(
        &[by(AlbumCount, Descending), by(Name, Descending)],
        [THIRD, FIRST, FOURTH, SECOND],
    )
    .await;
}

#[tokio::test]
async fn an_artist_sort_by_album_count_then_name_descending_pages_windows_counts_and_jumps_in_one_order(
) {
    assert_one_order(
        &[by(AlbumCount, Ascending), by(Name, Descending)],
        [SECOND, THIRD, FIRST, FOURTH],
    )
    .await;
}

#[tokio::test]
async fn an_artist_sort_by_name_descending_then_album_count_descending_pages_windows_counts_and_jumps_in_one_order(
) {
    assert_one_order(
        &[by(Name, Descending), by(AlbumCount, Descending)],
        [THIRD, FIRST, FOURTH, SECOND],
    )
    .await;
}

#[tokio::test]
async fn an_artist_sort_by_name_then_album_count_pages_windows_counts_and_jumps_in_one_order() {
    assert_one_order(
        &[by(Name, Ascending), by(AlbumCount, Ascending)],
        [SECOND, FOURTH, FIRST, THIRD],
    )
    .await;
}

#[tokio::test]
async fn artist_page_sorts_by_album_count() {
    let (db, _tmp) = seeded_db().await;

    let sort = [BridgeArtistSortCriterion {
        field: BridgeArtistSortField::AlbumCount,
        direction: BridgeSortDirection::Descending,
    }];
    let page = listed_people(&db, &sort).await;

    let ids: Vec<&str> = page.iter().map(|a| a.person_id.as_str()).collect();
    assert_eq!(ids, vec![PERSON_PRIMARY, ARTIST_EXTRA, ARTIST_VARIOUS]);
}

#[tokio::test]
async fn artist_page_uses_id_tiebreaker() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    // Three artists sharing a name, told apart by their MusicBrainz ids, each
    // credited on one album.
    let mut library = RecordsFixture::new();
    for (artist, album, title, release) in [
        (
            PERSON_C,
            "881dc5cf-0686-456a-87c9-98c50e775177",
            "Album Title C",
            "599bc437-136f-4643-87a6-ac30c3fae614",
        ),
        (
            PERSON_A,
            "a67c03ad-425f-45e9-8279-0144c852aaa5",
            "Album Title A",
            "0252dedb-ee39-4547-8803-438dbeb57a64",
        ),
        (
            PERSON_B,
            "a0231b0b-549b-4e4d-806f-a4b66373e087",
            "Album Title B",
            "64e79a1f-404a-4c34-809a-a3cb44bf1942",
        ),
    ] {
        library = library
            .artist(artist, "Artist Name Shared")
            .catalog_ids(artist, None, Some(&format!("mb-{artist}")))
            .album(album, title, Some(2026), &[artist])
            .release(album, release);
    }
    library.write(&test_records(&db)).await;

    let sort = [BridgeArtistSortCriterion {
        field: BridgeArtistSortField::AlbumCount,
        direction: BridgeSortDirection::Descending,
    }];
    let page_ids: Vec<String> =
        listed_people(&db, &sort).await.into_iter().map(|row| row.person_id).collect();

    // Equal album counts, so the id breaks the tie ascending. The ids are
    // UUIDs, so the expectation is those same three sorted — asserting the
    // rule rather than a hand-written order that depends on which UUID the
    // fixture happened to mint.
    let mut expected = vec![PERSON_A, PERSON_B, PERSON_C];
    expected.sort();
    assert_eq!(page_ids, expected);
}

/// A secondary criterion applies before the name-ASC tail. Two artists tie on
/// `AlbumCount` but differ in name, so `[AlbumCount DESC, Name DESC]` must order
/// the tied pair by name descending — a single-criterion implementation would
/// fall through to the tail's `ar.name ASC` and order them the other way.
#[tokio::test]
async fn artist_page_applies_secondary_criterion() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let mut library = RecordsFixture::new()
        .artist(PERSON_A, "Artist Name A")
        .artist(PERSON_B, "Artist Name B")
        .artist(PERSON_SOLO, "Artist Name Solo");
    for (artist, album, title, release) in [
        (
            PERSON_A,
            "1ac5b125-782f-4dab-8669-417e804d02bb",
            "Album Title A1",
            "5611ca91-e045-490a-8c14-89c3181a92ab",
        ),
        (
            PERSON_A,
            "f270285f-ef24-4daa-8058-0dd91571843e",
            "Album Title A2",
            "48c59983-901e-455e-8cb0-ac0011c08bb4",
        ),
        (
            PERSON_B,
            "2d705181-42c1-47bd-822c-245d8db41d60",
            "Album Title B1",
            "7680c516-307b-4a2a-8aea-850f976e006e",
        ),
        (
            PERSON_B,
            "191beebd-146b-431f-8a87-ed4be0db20b7",
            "Album Title B2",
            "51ca3994-c53d-45e4-8ad2-04ac3f4181c8",
        ),
        (
            PERSON_SOLO,
            "831374ed-abd3-4b6d-84b1-15a9974ecadc",
            "Album Title Solo",
            "7ae8e6fc-98bd-46e2-82c0-4b913087deb1",
        ),
    ] {
        library = library.album(album, title, Some(2026), &[artist]).release(album, release);
    }
    library.write(&test_records(&db)).await;

    let sort = [
        BridgeArtistSortCriterion {
            field: BridgeArtistSortField::AlbumCount,
            direction: BridgeSortDirection::Descending,
        },
        BridgeArtistSortCriterion {
            field: BridgeArtistSortField::Name,
            direction: BridgeSortDirection::Descending,
        },
    ];
    let page = listed_people(&db, &sort).await;
    let ids: Vec<&str> = page.iter().map(|a| a.person_id.as_str()).collect();

    // artist-a and artist-b tie on album_count (2 each); the secondary
    // Name DESC criterion orders artist-b before artist-a.
    assert_eq!(ids, vec![PERSON_B, PERSON_A, PERSON_SOLO]);
}

/// The artist grid reads the artists its window holds, and follows the images
/// of those artists only: the artist count comes from a separate live query.
#[tokio::test]
async fn artist_window_reads_its_rows_and_their_images() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let mut live = subscribe_artist_window(&db, &[], top_window());
    let mut count = subscribe_artist_count(&db);

    let initial = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 1);
    assert_eq!(initial.rows[0].0.person_id, PERSON_ID);
    assert!(initial.rows[0].0.image.is_none());

    let person_image = write_person_image(&records, PERSON_ID, "artist image bytes").await;
    let imaged = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("an image on a listed artist wakes artist browse")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(
        imaged.rows[0].0.image.as_ref().map(|image| image.version.as_str()),
        Some(person_image.as_str())
    );
}

/// Windows of the artist list and the list's count run as separate live
/// queries. A write that adds a row at or before a full window's last row
/// reruns that window and the count; a row after a full window's last row
/// reruns no window, and a row anywhere after the start of a window that
/// reaches the list's end reruns that window.
#[tokio::test]
async fn an_artist_write_reruns_the_window_it_lands_in_and_the_count_alone() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let mut library = RecordsFixture::new();
    for (at, name) in ["A", "C", "E", "G", "I"].into_iter().enumerate() {
        let (artist, album, release) = (person_id(at), album_id(at), release_id(at));
        library = library
            .artist(&artist, &format!("Artist Name {name}"))
            .album(&album, &format!("Album {name}"), None, &[&artist])
            .release(&album, &release);
    }
    library.write(&test_records(&db)).await;
    let second = artist_key_at(&db, &[], 1).await.unwrap().expect("a row there");
    let fourth = artist_key_at(&db, &[], 3).await.unwrap().expect("a row there");
    // A, then C and E, then G and I.
    let windows = [
        ListWindow::top(1),
        ListWindow { from: Some(second), limit: 2 },
        ListWindow { from: Some(fourth), limit: 50 },
    ];
    let mut live: Vec<_> =
        windows.into_iter().map(|window| subscribe_artist_window(&db, &[], window)).collect();
    let mut count = subscribe_artist_count(&db);
    for query in &mut live {
        tokio::time::timeout(HANG_GUARD, query.next_inline())
            .await
            .unwrap()
            .unwrap()
            .result
            .unwrap();
    }
    count.next_inline().await.expect("the query stays open").unwrap();

    // "D" sorts between the second row and the fourth.
    let (artist, album) = (person_id(5), album_id(5));
    RecordsFixture::new()
        .artist(&artist, "Artist Name D")
        .album(&album, "Album D", None, &[&artist])
        .release(&album, &release_id(5))
        .write(&test_records(&db))
        .await;
    let marked: Vec<bool> = live.iter().map(|query| query.is_marked_for_rerun()).collect();
    assert_eq!(marked, [false, true, false]);
    assert!(count.is_marked_for_rerun());
    tokio::time::timeout(HANG_GUARD, live[1].next_inline()).await.unwrap().unwrap();

    // "B" sorts after the first window's last row and before the second's
    // start, "Z" after every row: only the window that reaches the end reruns.
    for (at, name, expected) in [(6, "B", [false, false, false]), (7, "Z", [false, false, true])] {
        let (artist, album) = (person_id(at), album_id(at));
        RecordsFixture::new()
            .artist(&artist, &format!("Artist Name {name}"))
            .album(&album, &format!("Album {name}"), None, &[&artist])
            .release(&album, &release_id(at))
            .write(&test_records(&db))
            .await;
        let marked: Vec<bool> = live.iter().map(|query| query.is_marked_for_rerun()).collect();
        assert_eq!(marked, expected, "Artist Name {name}");
    }
}

fn person_id(at: usize) -> String {
    format!("5e6f7a8b-0c1d-4e2f-8a3b-4c5d6e7f80{at:02}")
}

fn album_id(at: usize) -> String {
    format!("6f7a8b9c-1d2e-4f3a-9b4c-5d6e7f8a90{at:02}")
}

fn release_id(at: usize) -> String {
    format!("7a8b9c0d-2e3f-4a4b-8c5d-6e7f8a9b00{at:02}")
}
