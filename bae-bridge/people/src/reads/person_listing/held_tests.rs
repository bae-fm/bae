//! What a listing's lists show of what the library holds: the cards of the
//! *Albums* and role sections and the rows of the *Works* section, with each
//! window's end and how windows and counts follow writes.

use super::*;
use crate::reads::person_page::tests::{
    seeded, seven_works, ALBUM_GUEST, ALBUM_NEW, ALBUM_OLD, FIRST_OF_SEVEN, PERSON, RELEASE_GUEST,
    RELEASE_OLD,
};
use crate::types::BridgePersonWork;
use bae_bridge_shared::BridgeAlbumAppearance;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, library_rows, test_records, PERSON_A};
use bae_store::test_fixtures::live_query::top_window;
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::CreditRole;
use bae_util::test_channels::HANG_GUARD;

/// The card of a row of an album section, which the library holds.
fn card(row: BridgeListedAlbum) -> BridgeAlbumAppearance {
    match row {
        BridgeListedAlbum::Held { album } => album,
        BridgeListedAlbum::Lacked { item } => panic!("no catalog lists an album: {item:?}"),
    }
}

/// The cards of a window of an album section, and how many albums the section
/// has.
fn cards_and_count(window: ListingWindow) -> (Vec<BridgeAlbumAppearance>, u64) {
    match window {
        ListingWindow::Albums { read, count, discogs_page: _ } => {
            (read.rows.into_iter().map(|(row, _key)| card(row)).collect(), count)
        }
        ListingWindow::Works { .. } => panic!("an album section's window"),
    }
}

/// The albums of a window by id, and how many albums its section has.
fn ids_and_count(window: ListingWindow) -> (Vec<String>, u64) {
    let (cards, count) = cards_and_count(window);
    (cards.into_iter().map(|card| card.album.id).collect(), count)
}

/// One window of the list of `section` of `person`'s page, as it reads now.
async fn read_window(
    db: &Store,
    person: &str,
    section: &PersonSectionKind,
    window: ListWindow,
) -> ListingWindow {
    subscribe_person_listing_window(db, person, section.clone(), window)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
}

/// The albums of a section from its top, at most `limit`, by id.
async fn album_ids(db: &Store, section: &PersonSectionKind, limit: u64) -> Vec<String> {
    ids_and_count(read_window(db, PERSON, section, ListWindow { from: None, limit }).await).0
}

/// How many rows the list of `section` has and how many items they show.
async fn counted(db: &Store, person: &str, section: &PersonSectionKind) -> (u64, u64) {
    subscribe_person_listing_count(db, person, section)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

/// Read a window of one row of the section `section`, delete `release`, the
/// release of its album, and give back the window before and after.
async fn around_the_first_album_leaving(
    db: &Store,
    section: &PersonSectionKind,
    release: &str,
) -> [(Vec<String>, u64); 2] {
    let top = ListWindow { from: None, limit: 1 };
    let mut live = subscribe_person_listing_window(db, PERSON, section.clone(), top);
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    delete_release(&test_records(db), release).await;
    let after = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("an album that leaves wakes the window")
        .expect("the query stays open")
        .result
        .unwrap();
    [ids_and_count(first), ids_and_count(after)]
}

fn piano() -> PersonSectionKind {
    PersonSectionKind::Role(CreditRole::Performer(None))
}

#[tokio::test]
async fn an_album_that_leaves_changes_a_short_window_and_its_count_together() {
    let (db, _tmp) = seeded().await;
    assert_eq!(
        around_the_first_album_leaving(&db, &PersonSectionKind::Albums, RELEASE_OLD).await,
        [(vec![ALBUM_OLD.into()], 2), (vec![ALBUM_NEW.into()], 1)]
    );
}

#[tokio::test]
async fn a_role_section_s_window_and_count_change_together() {
    let (db, _tmp) = seeded().await;
    assert_eq!(
        around_the_first_album_leaving(&db, &piano(), RELEASE_GUEST).await,
        [(vec![ALBUM_GUEST.into()], 2), (vec![ALBUM_NEW.into()], 1)]
    );
}

#[tokio::test]
async fn the_albums_window_runs_by_year_and_cuts_at_its_limit() {
    let (db, _tmp) = seeded().await;
    assert_eq!(album_ids(&db, &PersonSectionKind::Albums, 1).await, [ALBUM_OLD]);
    assert_eq!(album_ids(&db, &PersonSectionKind::Albums, 5).await, [ALBUM_OLD, ALBUM_NEW]);
    assert_eq!(counted(&db, PERSON, &PersonSectionKind::Albums).await, (2, 2));
}

#[tokio::test]
async fn a_window_from_a_key_of_a_held_album_starts_at_the_key_s_position() {
    let (db, _tmp) = seeded().await;
    let section = PersonSectionKind::Albums;
    let key = person_listing_key_at(&db, PERSON, section.clone(), 1).await.unwrap().expect("a key");
    let from = ListWindow { from: Some(key), limit: 5 };
    let read = read_window(&db, PERSON, &section, from).await;
    let ListingWindow::Albums { read: rows, .. } = &read else {
        panic!("an album section's window");
    };
    assert_eq!(rows.before.row, 1);
    assert_eq!(ids_and_count(read), (vec![ALBUM_NEW.into()], 2));
}

#[tokio::test]
async fn a_role_section_lists_each_album_once_whichever_credit_holds_the_role() {
    let (db, _tmp) = seeded().await;
    assert_eq!(album_ids(&db, &piano(), 5).await, [ALBUM_GUEST, ALBUM_NEW]);
}

/// An artist's page marks an album whose primary release has audio that
/// another device alone holds, and stops marking it once that device is the
/// one reading.
#[test]
fn person_albums_follow_the_primary_releases_audio_location() {
    use bae_records::test_fixtures::storage_listing::import_file;
    use bae_util::content_type::ContentType::Flac;

    const AUDIO_RELEASE: &str = "5b2f7f4d-1d58-4a1c-9c60-0c0f1c0b7a11";
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let (a, b) = (devices.a(), devices.b());
        let folder = bae_util::test_files::TestFolder::new();
        RecordsFixture::new()
            .artist(PERSON_A, "Artist Name A")
            .album(ALBUM_OLD, "Album Title 1999", Some(1999), &[PERSON_A])
            .release(ALBUM_OLD, AUDIO_RELEASE)
            .write(&test_records(a))
            .await;
        devices.converge_rows(library_rows::every_release).await;
        let unplayable = |store: Store| async move {
            let top = ListWindow { from: None, limit: 10 };
            let read = read_window(&store, PERSON_A, &PersonSectionKind::Albums, top).await;
            let (cards, _count) = cards_and_count(read);
            cards.iter().map(|card| card.primary_release_unplayable).collect::<Vec<_>>()
        };
        assert_eq!(unplayable(b.clone()).await, vec![false]);

        import_file(a, &folder, AUDIO_RELEASE, "track.flac", Flac).await;
        devices.converge_rows(library_rows::every_release_file).await;
        devices.converge_rows(bae_store::test_devices::every_coven_file).await;

        assert_eq!(unplayable(b.clone()).await, vec![true]);
        assert_eq!(unplayable(a.clone()).await, vec![false]);
    });
}

const COMPOSER: &str = "1c2f7a4e-0b1d-4c3e-8f5a-6b7c8d9e0a01";
const PARENT: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b01";
/// A part of the parent's.
const MOVEMENT: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b03";
/// A work part of none, with no parts.
const SOLO: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b07";

/// The rows of a *Works* window, how many rows of the list come before them, and
/// how many rows from the list's top the page shows.
fn works_before_and_shown(window: ListingWindow) -> (Vec<BridgePersonWork>, u64, u64) {
    let ListingWindow::Works { read, shown } = window else {
        panic!("the Works section's window");
    };
    let rows = read
        .rows
        .into_iter()
        .map(|(row, _key)| match row {
            BridgeListedWork::Credited { work } => work,
            other => panic!("no catalog lists a work: {other:?}"),
        })
        .collect();
    (rows, read.before.row, shown)
}

#[tokio::test]
async fn the_works_window_lists_each_work_with_its_parts_beneath() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(COMPOSER, "Composer Name")
        .work(PARENT, "Alpha Parent")
        .work_of_type(MOVEMENT, "Movement", "part")
        .work(SOLO, "Solo Work")
        .part(PARENT, MOVEMENT)
        .composer(MOVEMENT, COMPOSER)
        .composer(SOLO, COMPOSER)
        .write(&test_records(&db))
        .await;
    let works = |window| {
        let db = &db;
        async move {
            let read = read_window(db, COMPOSER, &PersonSectionKind::Works, window).await;
            let (rows, _before, shown) = works_before_and_shown(read);
            let rows: Vec<_> = rows
                .into_iter()
                .map(|row| (row.work.work_id, row.part, row.page_work_id))
                .collect();
            (rows, shown)
        }
    };
    let under = |work: &str, part, page: &str| (work.to_string(), part, page.to_string());
    let rows =
        [under(PARENT, false, PARENT), under(MOVEMENT, true, PARENT), under(SOLO, false, SOLO)];
    // With fewer than five works, the page shows every row of the section.
    assert_eq!(works(top_window()).await, (rows.to_vec(), 3));
    let from = person_listing_key_at(&db, COMPOSER, PersonSectionKind::Works, 1)
        .await
        .unwrap()
        .expect("the part's key");
    assert_eq!(works(ListWindow { from: Some(from), limit: 1 }).await.0, rows[1..2]);

    // The list's items are the works, not the parts beneath them.
    assert_eq!(counted(&db, COMPOSER, &PersonSectionKind::Works).await, (3, 2));
}

/// Where a *Works* window's value places its first row, how many rows it has,
/// and how many rows from the list's top the page shows.
fn extent(window: ListingWindow) -> (u64, usize, u64) {
    let (rows, before, shown) = works_before_and_shown(window);
    (before, rows.len(), shown)
}

/// Write a third part under the first of the [`seven_works`], and give back
/// the extent of `live`'s next value.
async fn after_a_part_under_the_first_work(
    db: &Store,
    live: &mut coven::ReconfigurableLiveQuery<ListWindow, ListingWindow, DbError>,
) -> (u64, usize, u64) {
    const THIRD: &str = "0a1b2c3d-0005-4000-8000-000000000103";
    RecordsFixture::new()
        .work_of_type(THIRD, "Part A3", "part")
        .part(FIRST_OF_SEVEN, THIRD)
        .composer(THIRD, PERSON)
        .write(&test_records(db))
        .await;
    let after = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a part wakes the window")
        .expect("the query stays open")
        .result
        .unwrap();
    extent(after)
}

#[tokio::test]
async fn a_part_under_one_of_the_first_five_works_moves_the_end_of_the_rows_with_them() {
    let (db, _tmp) = seven_works().await;
    let mut live =
        subscribe_person_listing_window(&db, PERSON, PersonSectionKind::Works, top_window());
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(extent(first), (0, 21, 15));

    assert_eq!(after_a_part_under_the_first_work(&db, &mut live).await, (0, 22, 16));
}

#[tokio::test]
async fn a_works_window_from_a_key_says_the_same_end_of_the_rows() {
    let (db, _tmp) = seven_works().await;
    let from = person_listing_key_at(&db, PERSON, PersonSectionKind::Works, 10)
        .await
        .unwrap()
        .expect("a row at 10");
    let from = ListWindow { from: Some(from), limit: 50 };
    let mut live = subscribe_person_listing_window(&db, PERSON, PersonSectionKind::Works, from);
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(extent(first), (10, 11, 15));

    // The part is above the window's rows, which move down the list.
    assert_eq!(after_a_part_under_the_first_work(&db, &mut live).await, (11, 11, 16));
}
