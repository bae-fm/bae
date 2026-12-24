//! The album grid's live reads: its window, count, selection and place, each
//! taking new requests on the same live query and woken by the writes that
//! change what it shows, its own or another device's.

use super::*;
use crate::types::BridgeSortField;
use crate::BridgeAlbumCard;
use bae_bridge_shared::BridgeSortDirection;
use bae_records::test_fixtures::aggregate_ordering::*;
use bae_records::test_fixtures::album_listing::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::library_rows;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_records::DbRelease;
use bae_store::test_fixtures::live_query::*;
use bae_store::test_fixtures::temp_db;
use bae_util::test_channels::HANG_GUARD;
use std::collections::BTreeSet;

/// The request of `window` with no card asked about.
pub(crate) fn unmarked(window: ListWindow) -> MarkedWindow<Vec<BridgeAlbumCard>> {
    MarkedWindow { window, marks: Vec::new() }
}

/// The albums of `picked` the grid under `sort` lists, in its order, as the
/// read of their tracks names them.
pub(super) async fn listed_in_order(
    db: &Store,
    sort: &[BridgeSortCriterion],
    picked: Vec<String>,
    group_by_artist: bool,
) -> Vec<String> {
    let rows = album_tracks_in_browse_order(db, sort, picked, group_by_artist).await.unwrap();
    let mut albums: Vec<String> = rows.into_iter().map(|row| row.album_id).collect();
    albums.dedup();
    albums
}

/// The first `limit` rows of the flat grid under `sort`, as its page reads
/// them.
pub(super) async fn page_of(
    db: &Store,
    sort: &[BridgeSortCriterion],
    limit: u64,
) -> Vec<BridgeAlbumAppearance> {
    subscribe_album_page(db, sort, ListPage { offset: 0, limit })
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

/// Where the grid places the album `album_id` under `sort`, as its live read
/// first answers.
pub(super) async fn place_of(
    db: &Store,
    sort: &[BridgeSortCriterion],
    album_id: &str,
    group_by_artist: bool,
    section: Option<&str>,
) -> Option<BridgeAlbumPlace> {
    subscribe_album_place(db, sort, album_id, group_by_artist, section)
        .next_inline()
        .await
        .expect("the place's read stays open")
        .unwrap()
}

/// The grid's selection reads through one subscription: its ids move in
/// place, it answers with the selected ids that name no album in the library,
/// and deleting a selected album's one release wakes the read that shows it
/// gone.
#[tokio::test]
async fn album_selection_follows_its_ids_on_one_subscription() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let mut live = subscribe_album_selection(&db, BTreeSet::new());
    let requests = live.requests();
    assert!(live.next_inline().await.expect("the query stays open").result.unwrap().is_empty());

    requests
        .set([ALBUM_ID.to_string(), "missing-album".to_string()].into_iter().collect())
        .unwrap();
    let selected = live.next_inline().await.expect("the query stays open");
    assert_eq!(selected.request.len(), 2);
    assert_eq!(selected.result.unwrap(), vec!["missing-album"]);

    delete_release(&test_records(&db), RELEASE_ID).await;
    let deleted = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("deleting a selected album's release wakes the selection")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(deleted, vec![ALBUM_ID, "missing-album"]);
}

/// The window of the albums' first `limit` rows.
fn top(limit: u64) -> ListWindow {
    ListWindow::top(limit)
}

#[tokio::test]
async fn album_window_delivers_rows_count_and_cover_versions() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let mut live = subscribe_album_window(&db, &[], false, top(50), Vec::new());
    let counts = subscribe_album_count(&db, false).next_inline().await.unwrap().unwrap();
    assert_eq!((counts.albums, counts.rows), (1, 1));

    let initial = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(initial.read.rows[0].0.album.title, "Album Title");
    assert_eq!(initial.read.rows[0].0.album.cover, None);

    let cover = bae_records::test_fixtures::write_cover(&records, RELEASE_ID, "cover bytes").await;

    let updated = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("cover write wakes album browse")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(
        updated.read.rows[0].0.album.cover.as_ref().map(|cover| cover.version.as_str()),
        Some(cover.as_str())
    );
}

#[test]
fn album_window_follows_the_primary_releases_audio_location() {
    use bae_records::test_fixtures::storage_listing::{import_file, write_library, RELEASE_EARLY};
    use bae_util::content_type::ContentType::Flac;

    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let (a, b) = (devices.a(), devices.b());
        let folder = bae_util::test_files::TestFolder::new();
        write_library(&test_records(a)).await;
        devices.converge_rows(library_rows::every_release).await;

        let mut remote = subscribe_album_window(b, &[], false, top(10), Vec::new());
        let initial = remote.next_inline().await.unwrap().result.unwrap();
        assert!(initial.read.rows.iter().all(|(row, _)| !row.primary_release_unplayable));

        import_file(a, &folder, RELEASE_EARLY, "track.flac", Flac).await;
        devices.converge_rows(library_rows::every_release_file).await;
        devices.converge_rows(bae_store::test_devices::every_coven_file).await;

        let updated = tokio::time::timeout(HANG_GUARD, remote.next_inline())
            .await
            .expect("the grid follows audio location")
            .unwrap()
            .result
            .unwrap();
        let unavailable =
            updated.read.rows.iter().find(|(row, _)| row.primary_release_unplayable).unwrap();
        assert_eq!(unavailable.0.album.primary_release_id, RELEASE_EARLY);

        let mut local = subscribe_album_window(a, &[], false, top(10), Vec::new());
        let local = local.next_inline().await.unwrap().result.unwrap();
        assert!(local.read.rows.iter().all(|(row, _)| !row.primary_release_unplayable));
    });
}

/// A grid card shows its album's primary release's cover, so that is the one
/// cover the browse reads: another release of the album gaining a cover is
/// not a change to the grid.
#[tokio::test]
async fn album_window_reads_only_the_primary_releases_cover() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    records.insert_release(&DbRelease::new_test(ALBUM_ID, OTHER_RELEASE_ID)).await.unwrap();
    let mut live = subscribe_album_window(&db, &[], false, top(50), Vec::new());
    live.next_inline().await.expect("the query stays open").result.unwrap();

    bae_records::test_fixtures::write_cover(
        &records,
        OTHER_RELEASE_ID,
        "other release cover bytes",
    )
    .await;
    let primary = bae_records::test_fixtures::write_cover(
        &records,
        RELEASE_ID,
        "primary release cover bytes",
    )
    .await;
    let updated = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("the primary release's cover wakes the browse")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(
        updated.read.rows[0].0.album.cover.as_ref().map(|cover| cover.version.as_str()),
        Some(primary.as_str())
    );
}

/// A window's request changes on the same live query, each value naming the
/// window it answers; a write inside its range wakes it, and a row whose sort
/// values move it above the window's start leaves its rows and counts in its
/// start.
#[tokio::test]
async fn album_window_subscription_moves_in_place_and_follows_its_range() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    RecordsFixture::new()
        .album(OTHER_ALBUM_ID, "Album Title Second", None, &[PERSON_ID])
        .release(OTHER_ALBUM_ID, OTHER_RELEASE_ID)
        .write(&records)
        .await;
    let mut live = subscribe_album_window(&db, &sort, false, top(50), Vec::new());
    let requests = live.requests();
    let initial_event = live.next_inline().await.expect("the query stays open");
    assert_eq!(initial_event.revision.0, 0);
    let initial = initial_event.result.unwrap();
    assert_eq!(initial.read.window, top(50));
    assert_eq!(
        initial.read.rows.iter().map(|(row, _key)| row.album.id.as_str()).collect::<Vec<_>>(),
        [ALBUM_ID, OTHER_ALBUM_ID]
    );

    // The window from the second album on.
    let second = album_key_at(&db, &sort, false, 1).await.unwrap().unwrap();
    let from_second = ListWindow { from: Some(second), limit: 50 };
    let revision = requests.set(unmarked(from_second.clone())).unwrap();
    let event = live.next_inline().await.expect("the query stays open");
    assert_eq!((&event.request.window, event.revision), (&from_second, revision));
    let moved = event.result.unwrap();
    assert_eq!(moved.read.window, from_second);
    assert_eq!(moved.read.rows.len(), 1);
    assert_eq!(moved.read.rows[0].0.album.id, OTHER_ALBUM_ID);

    // An edit that keeps the album in the range wakes it.
    records.rename_album_for_test(OTHER_ALBUM_ID, "Album Title Second Renamed").await.unwrap();
    let renamed = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("an album in the window's range wakes it")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(renamed.read.rows[0].0.album.title, "Album Title Second Renamed");

    // A cover on an album in the range wakes it.
    let cover_in_range =
        bae_records::test_fixtures::write_cover(&records, OTHER_RELEASE_ID, "inside").await;
    let covered = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a cover of an album in the range wakes the window")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(
        covered.read.rows[0].0.album.cover.as_ref().map(|cover| cover.version.as_str()),
        Some(cover_in_range.as_str())
    );

    // A title that sorts the album above the window's start takes it out of
    // the range: the window delivers none, and starts after both albums. An
    // edit to an album before the start reruns the window's count of them.
    records.rename_album_for_test(OTHER_ALBUM_ID, "Album Earlier Title").await.unwrap();
    let left = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("an album leaving the range wakes the window")
        .expect("the query stays open")
        .result
        .unwrap();
    assert!(left.read.rows.is_empty());
    assert_eq!(left.read.before.row, 2);
    records.rename_album_for_test(OTHER_ALBUM_ID, "Album Earlier Title Again").await.unwrap();
    assert!(live.is_marked_for_rerun(), "the window counts the albums before its start");

    // The top of the list holds it again, first.
    requests.set(unmarked(top(50))).unwrap();
    let top_again = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(top_again.read.rows[0].0.album.id, OTHER_ALBUM_ID);

    delete_release(&records, OTHER_RELEASE_ID).await;
    let deleted = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(deleted.read.rows.len(), 1);
    assert_eq!(subscribe_album_count(&db, false).next_inline().await.unwrap().unwrap().rows, 1);
}

#[tokio::test]
async fn album_window_ignores_an_unread_table() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let mut live = subscribe_album_window(&db, &[], false, top(50), Vec::new());
    let initial = live.next_inline().await.expect("the query stays open").result.unwrap();

    bae_playback::tables::PlaybackQueueTables::new(db.clone())
        .save_playback_state(&bae_playback::tables::PlaybackResumeRow {
            current: None,
            position_ms: Some(0),
        })
        .await
        .unwrap();

    assert!(
        !live.is_marked_for_rerun(),
        "a write to a table the window does not read does not rerun the window"
    );
    let moved = next_run_is_only_the_request(&mut live, unmarked(top(49))).await.result.unwrap();
    assert_eq!(moved.read.rows, initial.read.rows);
}

#[test]
fn album_page_subscription_delivers_a_write_materialized_by_sync() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let writer = devices.a();
        let reader = devices.b();
        let mut live = subscribe_album_window(reader, &[], false, top(50), Vec::new());
        assert!(live
            .next_inline()
            .await
            .expect("the query stays open")
            .result
            .unwrap()
            .read
            .rows
            .is_empty());
        RecordsFixture::new()
            .artist(PERSON_ID, "Artist Name")
            .album(ALBUM_ID, "Synced Album", None, &[PERSON_ID])
            .release(ALBUM_ID, RELEASE_ID)
            .write(&test_records(writer))
            .await;
        devices
            .settle("the remote album", async |_, db| {
                bae_records::test_fixtures::test_records(db)
                    .find_album_by_id(ALBUM_ID)
                    .await
                    .unwrap()
                    .is_some()
            })
            .await;
        let updated = tokio::time::timeout(HANG_GUARD, live.next_inline())
            .await
            .unwrap()
            .expect("the query stays open")
            .result
            .unwrap();
        assert_eq!(updated.read.rows[0].0.album.title, "Synced Album");
    });
}

const PAGED_PERSON: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5021";
const PLAYABLE_ALBUM: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5011";
const PLAYABLE_RELEASE: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5012";

/// `find_album_item` returns an album the grid lists with its primary
/// release's cover, and none for an unknown album.
#[tokio::test]
async fn an_album_item_is_read_by_its_id() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PAGED_PERSON, "Paged Artist")
        .album(PLAYABLE_ALBUM, "Picked Album", Some(2026), &[PAGED_PERSON])
        .release(PLAYABLE_ALBUM, PLAYABLE_RELEASE)
        .write(&test_records(&db))
        .await;
    write_cover(&test_records(&db), PLAYABLE_RELEASE, "cover bytes").await;

    let album = find_album_item(&db, PLAYABLE_ALBUM).await.unwrap().expect("album");
    assert_eq!(album.title, "Picked Album");
    assert_eq!(album.cover.map(|cover| cover.id), Some(PLAYABLE_RELEASE.to_string()));
    assert!(find_album_item(&db, PLAYABLE_RELEASE).await.unwrap().is_none());
}

/// "A" sorts before "A & B", which sorts before "A & C", whatever the titles
/// say, in the grid.
#[tokio::test]
async fn sorting_by_artist_compares_every_credit_in_order() {
    const PERSON_AB: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a11";
    const PERSON_AC: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a12";
    const PERSON_VARIOUS: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a14";
    let albums = [
        ("5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f01", "Third", vec![PERSON_A]),
        ("5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f02", "First", vec![PERSON_A, PERSON_AB]),
        ("5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f03", "Second", vec![PERSON_A, PERSON_AC]),
        ("5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f04", "Compilation", vec![PERSON_VARIOUS]),
    ];
    let (db, _dir) = temp_db(bae_app_base::SCHEMA).await;
    let mut library = RecordsFixture::new()
        .artist(PERSON_A, "Artist A")
        .artist(PERSON_AB, "Artist B")
        .artist(PERSON_AC, "Artist C")
        .artist(PERSON_VARIOUS, "Various Artists");
    for (index, (album, title, credits)) in albums.iter().enumerate() {
        library = library
            .album(album, title, None, credits)
            .release(album, &format!("9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e0{index}"));
    }
    library.write(&test_records(&db)).await;

    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Artist,
        direction: BridgeSortDirection::Ascending,
    }];
    let listed: Vec<String> =
        page_of(&db, &sort, 10).await.into_iter().map(|row| row.album.id).collect();
    assert_eq!(listed, albums.map(|(album, ..)| album.to_string()));
}

/// A grid row lists its album's credits in order, and an album with none has
/// an empty credit line.
#[tokio::test]
async fn album_pages_list_credits_in_order_and_allow_none() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let (first, second) =
        ("7e7d8df5-8292-4287-80be-7abd24f5a992", "863911c6-a6b6-40a7-8096-b85eb877f7c7");
    let (empty, extra) =
        ("f6506bc5-0b41-44de-862f-1668e72c08c6", "049faa5b-52d9-4109-832b-f6853740c876");
    RecordsFixture::new()
        .artist(first, "Artist Name First")
        .artist(second, "Artist Name Second")
        .album(empty, "Album Title Empty", Some(2026), &[])
        .album(extra, "Album Title Extra", Some(2026), &[first, second])
        .release(empty, "7c3d0881-e6d0-4252-8075-709b2282bcc1")
        .release(extra, "ba00ebe0-da50-428a-8ceb-2389d9a9f232")
        .write(&test_records(&db))
        .await;

    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let albums = page_of(&db, &sort, 10).await;
    assert_eq!(albums.len(), 2);
    assert_eq!(albums[0].album.artist_line.plain_text(), "");
    assert_eq!(albums[1].album.artist_line.plain_text(), "Artist Name First, Artist Name Second");
}

async fn retitle(db: &Store, titles: [&str; 3]) {
    for (album, title) in [ALBUM_ONE, ALBUM_TWO, ALBUM_THREE].into_iter().zip(titles) {
        test_records(db).rename_album_for_test(album, title).await.unwrap();
    }
}

fn first_window() -> ListWindow {
    ListWindow::top(50)
}

async fn album_titles_next(
    live: &mut coven::ReconfigurableLiveQuery<
        MarkedWindow<Vec<BridgeAlbumCard>>,
        AlbumWindowRead,
        DbError,
    >,
) -> Vec<String> {
    let shown = live.next_inline().await.expect("the query stays open").result.unwrap();
    shown.read.rows.iter().map(|(row, _key)| row.album.title.clone()).collect()
}

#[tokio::test]
async fn a_language_change_reorders_the_window_a_list_shows() {
    let (db, _tmp) = listed_db(bae_app_base::SCHEMA).await;
    retitle(&db, ["Öl", "Zebra", "Åke"]).await;
    let by_title = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let mut live = subscribe_album_window(&db, &by_title, false, first_window(), Vec::new());

    assert_eq!(
        album_titles_next(&mut live).await,
        ["Åke", "Öl", "Zebra"],
        "the root order puts å and ö with a and o"
    );
    test_records(&db).set_sort_language("sv").await.unwrap();
    assert_eq!(
        album_titles_next(&mut live).await,
        ["Zebra", "Åke", "Öl"],
        "Swedish puts them after z, and the window that was showing follows"
    );
    test_records(&db).set_sort_language("sv").await.unwrap();
    assert!(!live.is_marked_for_rerun(), "the language it already has writes nothing");
}

#[tokio::test]
async fn cyrillic_titles_sort_by_letter_whatever_their_case() {
    let (db, _tmp) = listed_db(bae_app_base::SCHEMA).await;
    retitle(&db, ["Яблоко", "арбуз", "Борщ"]).await;
    test_records(&db).set_sort_language("ru").await.unwrap();
    let by_title = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let titles = page_of(&db, &by_title, 50)
        .await
        .into_iter()
        .map(|row| row.album.title)
        .collect::<Vec<_>>();
    assert_eq!(titles, ["арбуз", "Борщ", "Яблоко"]);
}

#[tokio::test]
async fn album_summary_orders_artist_names_and_releases_inside_aggregates() {
    let (db, _tmp) = aggregate_db(bae_app_base::SCHEMA).await;
    // The one album in the fixture, read the way the library page reads it.
    let summary = page_of(&db, &[], 1).await.pop().expect("album summary row").album;

    assert_eq!(
        summary.artist_line.plain_text(),
        "Artist Name Primary, Artist Name First, Artist Name Second"
    );
    assert_eq!(summary.primary_release_id, RELEASE_Z);
}
