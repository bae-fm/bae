//! The album grid's rows: how they sort, flat or grouped by artist, how a
//! release leaving or an artist merging moves them, and every sort's windows
//! read from an index.

use super::*;
use crate::reads::album_grid::order::{GroupedSort, SortCode};
use crate::reads::album_grid::tests::{page_of, place_of};
use crate::reads::tests::library;
use crate::types::BridgeSortField;
use bae_bridge_shared::BridgeSortDirection;
use bae_records::test_fixtures::album_listing::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::people_apart::{
    meet_musicbrainz_artist, merge_apart, musicbrainz_artist,
};
use bae_records::test_fixtures::{
    credit, delete_release, test_records, PERSON_A, PERSON_B, PERSON_C,
};
use bae_records::DbPerson;
use bae_store::test_fixtures::query_plan::{sql_of, unbound_plan_steps_on, PlanOf};
use bae_store::test_fixtures::temp_db;
use bae_store::{ListWindow, WindowRead};
use bae_util::test_channels::HANG_GUARD;
use std::collections::BTreeSet;

#[path = "list_tests/reruns.rs"]
mod reruns;

/// The grid's album ids in `field` order, `direction`.
async fn album_ids(
    db: &Store,
    field: BridgeSortField,
    direction: BridgeSortDirection,
) -> Vec<String> {
    page_of(db, &[BridgeSortCriterion { field, direction }], 50)
        .await
        .into_iter()
        .map(|row| row.album.id)
        .collect()
}

/// The artist list: each artist's id and album count, by name.
async fn artists(db: &Store) -> Vec<(String, i64)> {
    db.read_rows(crate::reads::album_grid::EveryArtistListingParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.person_id, row.album_count))
        .collect()
}

/// The grid's artist sections under `sort`, as their live query first
/// delivers them.
async fn sections_under(
    db: &Store,
    sort: &[BridgeSortCriterion],
) -> Vec<BridgeLibraryBrowseSection> {
    subscribe_album_sections(db, sort).next_inline().await.expect("the query stays open").unwrap()
}

/// The window of the grid's first `limit` rows.
fn top(limit: u64) -> ListWindow {
    ListWindow::top(limit)
}

/// The window of `limit` rows of the grid from the row at `key`.
fn from_key(key: OrderKey, limit: u64) -> ListWindow {
    ListWindow { from: Some(key), limit }
}

/// What the grid's live query of `window` first delivers.
async fn window_under(
    db: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
    window: ListWindow,
) -> WindowRead<BridgeAlbumAppearance> {
    subscribe_album_window(db, sort, group_by_artist, window)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
}

/// A window's rows without their keys.
fn unkeyed(read: WindowRead<BridgeAlbumAppearance>) -> Vec<BridgeAlbumAppearance> {
    read.rows.into_iter().map(|(row, _key)| row).collect()
}

/// What the grid's live count first delivers.
async fn counts_of(db: &Store, group_by_artist: bool) -> AlbumCounts {
    subscribe_album_count(db, group_by_artist)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

/// The grid's count reports whether the grid groups its rows by artist, so the
/// grid can choose its layout from the count before any rows arrive, and
/// whether every card shows an artist line, as the flat grid's do.
#[tokio::test]
async fn the_grid_count_says_whether_the_grid_groups() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    for grouped in [false, true] {
        let counts = counts_of(&db, grouped).await;
        assert_eq!(counts.grouped, grouped);
        assert_eq!(counts.every_card_shows_artist_line, !grouped);
    }
}

const SHUFFLE_PERSON: &str = "1f5e2a30-5b7e-4a52-9c3a-6a0f1d2b3c01";
const SHUFFLE_ALBUM: &str = "1f5e2a30-5b7e-4a52-9c3a-6a0f1d2b3c02";
const SHUFFLE_RELEASE: &str = "1f5e2a30-5b7e-4a52-9c3a-6a0f1d2b3c03";
const SHUFFLE_ALBUM_WITH_TRACK: &str = "1f5e2a30-5b7e-4a52-9c3a-6a0f1d2b3c05";
const SHUFFLE_RELEASE_WITH_TRACK: &str = "1f5e2a30-5b7e-4a52-9c3a-6a0f1d2b3c06";
const SHUFFLE_TRACK: &str = "1f5e2a30-5b7e-4a52-9c3a-6a0f1d2b3c04";

/// Shuffling the library plays tracks, so the grid's count says whether the
/// library holds one: not for an empty library, nor for albums whose releases
/// hold none, and from the first track on, flat or grouped.
#[tokio::test]
async fn the_grid_count_says_whether_the_library_has_a_track_to_shuffle() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    for grouped in [false, true] {
        assert!(!counts_of(&db, grouped).await.can_shuffle, "an empty library");
    }

    RecordsFixture::new()
        .artist(SHUFFLE_PERSON, "Shuffle Artist Name")
        .album(SHUFFLE_ALBUM, "Shuffle Album Title", Some(2026), &[SHUFFLE_PERSON])
        .release(SHUFFLE_ALBUM, SHUFFLE_RELEASE)
        .write(&test_records(&db))
        .await;
    for grouped in [false, true] {
        let counts = counts_of(&db, grouped).await;
        assert_eq!(counts.albums, 1);
        assert!(!counts.can_shuffle, "an album with no tracks");
    }

    RecordsFixture::new()
        .album(SHUFFLE_ALBUM_WITH_TRACK, "Shuffle Track Album", Some(2026), &[SHUFFLE_PERSON])
        .release(SHUFFLE_ALBUM_WITH_TRACK, SHUFFLE_RELEASE_WITH_TRACK)
        .tracks(SHUFFLE_RELEASE_WITH_TRACK, &[(SHUFFLE_TRACK, "Shuffle Track Title")])
        .write(&test_records(&db))
        .await;
    for grouped in [false, true] {
        assert!(counts_of(&db, grouped).await.can_shuffle, "a library with a track");
    }
}

/// The key of the grid's row at `position`.
async fn key_of_row(
    db: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
    position: u64,
) -> OrderKey {
    album_key_at(db, sort, group_by_artist, position)
        .await
        .unwrap()
        .expect("the grid has a row there")
}

/// The grid grouped by artist: each section's artist, its first row and its
/// length, and the album ids of the rows in order.
async fn grouped(db: &Store) -> (Vec<(String, u64, u64)>, Vec<String>) {
    let shown = window_under(db, &[], true, top(50)).await;
    (
        sections_under(db, &[])
            .await
            .iter()
            .map(|section| (section.id.clone(), section.first_position, section.album_count))
            .collect(),
        shown.rows.iter().map(|(row, _key)| row.album.id.clone()).collect(),
    )
}

#[tokio::test]
async fn album_grid_sorts_by_credits_as_their_artists_change() {
    let (db, _tmp) = listed_db(bae_app_base::SCHEMA).await;
    let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    // Alpha's album, then Bravo's, then Bravo and Alpha's: the credit list
    // compares in order, so a longer list sorts after its first name alone.
    assert_eq!(
        album_ids(&db, BridgeSortField::Artist, BridgeSortDirection::Ascending).await,
        ids(&[ALBUM_TWO, ALBUM_ONE, ALBUM_THREE])
    );

    // A credit naming Alpha by its catalog id, with a sort name, gives Alpha
    // the one it lacks.
    test_records(&db)
        .link_person_catalog_record_for_test(
            ALPHA,
            bae_catalogs::catalog::LookupCatalog::Discogs,
            "discogs-alpha",
        )
        .await
        .unwrap();
    test_records(&db)
        .find_or_create_people(&[DbPerson {
            sort_name: Some("Zulu Sort Name".to_string()),
            discogs_artist_id: Some("discogs-alpha".to_string()),
            ..credit("Artist Name Alpha")
        }])
        .await
        .unwrap();
    assert_eq!(
        album_ids(&db, BridgeSortField::Artist, BridgeSortDirection::Ascending).await,
        ids(&[ALBUM_ONE, ALBUM_THREE, ALBUM_TWO])
    );
    assert_eq!(
        album_ids(&db, BridgeSortField::Artist, BridgeSortDirection::Descending).await,
        ids(&[ALBUM_TWO, ALBUM_THREE, ALBUM_ONE])
    );
}

#[tokio::test]
async fn album_grid_puts_unknown_years_last_ascending_and_first_descending() {
    let (db, _tmp) = listed_db(bae_app_base::SCHEMA).await;
    let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();
    assert_eq!(
        album_ids(&db, BridgeSortField::Year, BridgeSortDirection::Ascending).await,
        ids(&[ALBUM_THREE, ALBUM_ONE, ALBUM_TWO])
    );
    assert_eq!(
        album_ids(&db, BridgeSortField::Year, BridgeSortDirection::Descending).await,
        ids(&[ALBUM_TWO, ALBUM_ONE, ALBUM_THREE])
    );

    // An edit giving the second album a year moves it among the years, and
    // one taking the year away moves it back.
    for (year, ascending) in [
        (Some(2000), [ALBUM_THREE, ALBUM_TWO, ALBUM_ONE]),
        (None, [ALBUM_THREE, ALBUM_ONE, ALBUM_TWO]),
    ] {
        test_records(&db)
            .save_release_metadata_for_test(RELEASE_TWO, |rows| rows.album.year = year)
            .await
            .unwrap();
        assert_eq!(
            album_ids(&db, BridgeSortField::Year, BridgeSortDirection::Ascending).await,
            ids(&ascending),
            "{year:?}"
        );
    }
}

#[tokio::test]
async fn an_album_leaves_the_lists_with_its_last_release() {
    let (db, _tmp) = listed_db(bae_app_base::SCHEMA).await;
    assert_eq!(counts_of(&db, false).await.albums, 3);
    assert_eq!(artists(&db).await, vec![(ALPHA.to_string(), 2), (BRAVO.to_string(), 2)]);

    delete_release(&test_records(&db), RELEASE_ONE).await;
    assert_eq!(counts_of(&db, false).await.albums, 2);
    assert!(!album_ids(&db, BridgeSortField::Title, BridgeSortDirection::Ascending)
        .await
        .contains(&ALBUM_ONE.to_string()));
    assert_eq!(artists(&db).await, vec![(ALPHA.to_string(), 2), (BRAVO.to_string(), 1)]);
    let people = crate::reads::artist_list::subscribe_artist_count(&db)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    assert_eq!(people, 2);

    assert!(test_records(&db).find_album_by_id(ALBUM_ONE).await.unwrap().is_none());
}

/// Alpha and Bravo each take one Discogs id on a device of their own, as two
/// devices apart do; the next write naming it merges Bravo into Alpha, the
/// smaller id, and Bravo's albums move under Alpha, whose page Bravo's shows.
#[test]
fn a_merge_moves_the_absorbed_artists_albums_under_the_survivor() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let db = devices.a();
        write_listed(&test_records(db)).await;
        devices
            .settle("the library", async |_, db| {
                test_records(db).find_album_by_id(ALBUM_THREE).await.unwrap().is_some()
            })
            .await;
        // Newest first under each artist; Alpha's section before Bravo's.
        assert_eq!(
            grouped(db).await,
            (
                vec![(ALPHA.to_string(), 0, 2), (BRAVO.to_string(), 2, 2)],
                vec![
                    ALBUM_THREE.to_string(),
                    ALBUM_TWO.to_string(),
                    ALBUM_THREE.to_string(),
                    ALBUM_ONE.to_string(),
                ]
            )
        );

        merge_apart(devices, ("Artist Name Alpha", "Artist Name Bravo"), "discogs-listed").await;
        assert_eq!(
            grouped(db).await,
            (
                vec![(ALPHA.to_string(), 0, 3)],
                vec![ALBUM_THREE.to_string(), ALBUM_TWO.to_string(), ALBUM_ONE.to_string(),]
            ),
            "the third album credits the survivor twice and lists once"
        );
        assert_eq!(artists(db).await, vec![(ALPHA.to_string(), 3)]);
        let albums = bae_bridge_people::reads::person_albums::subscribe_person_album_count(
            db,
            ALPHA,
            &bae_views::person_page::PersonSectionKind::Albums,
        )
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
        assert_eq!(albums, 3);
        let mut head = bae_bridge_people::reads::person_page::subscribe_person_head(db);
        head.requests().set(Some(BRAVO.into())).unwrap();
        let mut event = head.next_inline().await.expect("the query stays open");
        while event.request.as_deref() != Some(BRAVO) {
            event = head.next_inline().await.expect("the query stays open");
        }
        assert_eq!(
            event.result.unwrap().expect("shown as Alpha").person_id,
            ALPHA,
            "Bravo's page shows the artist it merged into"
        );
    });
}

/// Album `index` of [`write_grouped`]'s library.
fn grouped_album(index: u32) -> String {
    format!("00000000-0000-4000-8000-{index:012}")
}

/// Album `index`'s one release.
fn grouped_release(index: u32) -> String {
    format!("10000000-0000-4000-8000-{index:012}")
}

/// Artists A and B, sharing a sort name, and `third`, named "Artist Name C"
/// and sorted first; A's albums A and C, B's B and D and the third artist's
/// E, each on one release.
async fn write_grouped(records: &bae_records::Records, third: &str) {
    let mut library = RecordsFixture::new()
        .sorted_person(PERSON_A, "Artist Name A", "Same Sort Name")
        .sorted_person(PERSON_B, "Artist Name B", "Same Sort Name")
        .sorted_person(third, "Artist Name C", "Last Artist");
    for ((artist, title), index) in [
        (PERSON_A, "Album A"),
        (PERSON_B, "Album B"),
        (PERSON_A, "Album C"),
        (PERSON_B, "Album D"),
        (third, "Album E"),
    ]
    .into_iter()
    .zip(0..)
    {
        library = library
            .album(&grouped_album(index), title, None, &[artist])
            .release(&grouped_album(index), &grouped_release(index));
    }
    library.write(records).await;
}

async fn grouped_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = temp_db(bae_app_base::SCHEMA).await;
    write_grouped(&test_records(&db), PERSON_C).await;
    (db, dir)
}

/// The grid grouped by artist and sorted by title: the albums' titles in
/// order.
async fn grouped_by_title(db: &Store) -> Vec<String> {
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let shown = window_under(db, &sort, true, top(20)).await;
    shown.rows.iter().map(|(row, _key)| row.album.title.clone()).collect()
}

/// The titles of the album grid's rows a page of it delivers.
fn page_titles(rows: Vec<BridgeAlbumAppearance>) -> Vec<String> {
    rows.into_iter().map(|row| row.album.title).collect()
}

/// A page of the grid holds the rows at its places, none past the grid's
/// end, and follows a write to a row it holds and a write that moves a row
/// across its first place without changing the count.
#[tokio::test]
async fn a_page_holds_the_rows_from_its_first_place() {
    let (db, _dir) = grouped_library().await;
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let page = |offset| bae_store::ListPage { offset, limit: 2 };
    let first = |offset| {
        let values = bae_store::test_fixtures::live_query::page_values(subscribe_album_page(
            &db,
            &sort,
            page(offset),
        ));
        async move { bae_store::test_fixtures::live_query::next_page(&values).await }
    };
    assert_eq!(page_titles(first(1).await), ["Album B", "Album C"]);
    assert_eq!(page_titles(first(4).await), ["Album E"]);
    assert_eq!(page_titles(first(5).await), Vec::<String>::new());

    let live = bae_store::test_fixtures::live_query::page_values(subscribe_album_page(
        &db,
        &sort,
        page(1),
    ));
    assert_eq!(
        page_titles(bae_store::test_fixtures::live_query::next_page(&live).await),
        ["Album B", "Album C"]
    );
    test_records(&db).rename_album_for_test(&grouped_album(2), "Album C Renamed").await.unwrap();
    assert_eq!(
        page_titles(bae_store::test_fixtures::live_query::next_page(&live).await),
        ["Album B", "Album C Renamed"]
    );
    // "Album 0" sorts first, so the rows at the page's places move down one.
    test_records(&db).rename_album_for_test(&grouped_album(3), "Album 0").await.unwrap();
    assert_eq!(
        page_titles(bae_store::test_fixtures::live_query::next_page(&live).await),
        ["Album A", "Album B"]
    );
    assert_eq!(page_titles(first(1).await), ["Album A", "Album B"]);
    // "Album Z" sorts last, so they move back up.
    test_records(&db).rename_album_for_test(&grouped_album(3), "Album Z").await.unwrap();
    assert_eq!(
        page_titles(bae_store::test_fixtures::live_query::next_page(&live).await),
        ["Album B", "Album C Renamed"]
    );
}

/// Renaming an album moves it among its artist's albums in the grid grouped
/// by artist.
#[tokio::test]
async fn a_renamed_album_moves_among_its_artists_albums() {
    let (db, _dir) = grouped_library().await;
    let titles = grouped_by_title(&db).await;
    // The third artist sorts first, then B and A, which share a sort name,
    // by id.
    assert_eq!(titles, ["Album E", "Album B", "Album D", "Album A", "Album C"]);

    test_records(&db).rename_album_for_test(&grouped_album(0), "Album Z").await.unwrap();
    let renamed = grouped_by_title(&db).await;
    assert_eq!(renamed, ["Album E", "Album B", "Album D", "Album C", "Album Z"]);
}

#[tokio::test]
async fn artist_sections_cover_unloaded_albums_and_match_page_and_reveal_order() {
    let (db, _dir) = grouped_library().await;
    for direction in [BridgeSortDirection::Ascending, BridgeSortDirection::Descending] {
        let sort = [
            BridgeSortCriterion { field: BridgeSortField::Artist, direction },
            BridgeSortCriterion {
                field: BridgeSortField::Title,
                direction: BridgeSortDirection::Descending,
            },
        ];
        let at_two = key_of_row(&db, &sort, true, 2).await;
        let value = window_under(&db, &sort, true, from_key(at_two, 1)).await;
        assert_eq!(value.rows.len(), 1);
        let counts = counts_of(&db, true).await;
        assert_eq!(counts.rows, 5);
        assert_eq!(counts.albums, 5);
        let sections = sections_under(&db, &sort).await;
        assert_eq!(sections.len(), 3);
        let page: Vec<_> = page_of(&db, &sort, 10).await.into_iter().map(|row| row.album).collect();
        let mut offset = 0;
        for section in &sections {
            assert_eq!(section.first_position, offset);
            let albums = &page[offset as usize..(offset + section.album_count) as usize];
            assert!(albums.iter().all(|album| album.artist_line.plain_text() == section.title));
            assert!(albums.windows(2).all(|pair| pair[0].title > pair[1].title));
            for (position, album) in albums.iter().enumerate() {
                assert_eq!(
                    place_of(&db, &sort, &album.id, true, Some(&section.id)).await,
                    Some(BridgeAlbumPlace {
                        position: offset + position as u64,
                        section_id: Some(section.id.clone()),
                    })
                );
            }
            offset += section.album_count;
        }
        assert_eq!(offset, 5);
        assert_eq!(value.rows[0].0.album.id, page[2].id);
    }
}

/// Moving the grid to other windows delivers its rows; a write that changes
/// an artist delivers the new sections from their own query.
#[tokio::test]
async fn the_artist_sections_are_their_own_live_query() {
    let (db, _dir) = grouped_library().await;
    let mut browse = subscribe_album_window(&db, &[], true, top(1));
    let mut sections = subscribe_album_sections(&db, &[]);
    let requests = browse.requests();
    browse.next_inline().await.expect("the query stays open").result.unwrap();
    let first = sections.next_inline().await.expect("the query stays open").unwrap();
    assert_eq!(first.len(), 3);

    for position in [2, 0, 4] {
        let key = key_of_row(&db, &[], true, position).await;
        let window = from_key(key, 1);
        requests.set(window.clone()).unwrap();
        let moved = browse.next_inline().await.expect("the query stays open").result.unwrap();
        assert_eq!(moved.window, window);
    }

    delete_release(&test_records(&db), &grouped_release(4)).await;
    let changed = tokio::time::timeout(HANG_GUARD, sections.next_inline())
        .await
        .expect("deleting an artist's last release wakes the sections")
        .expect("the query stays open")
        .unwrap();
    assert_eq!(changed.len(), 2);
    assert_eq!(changed.iter().map(|section| section.album_count).sum::<u64>(), 4);
}

/// The MusicBrainz artist whose library artist is the renames test's third.
const RENAMED_MUSICBRAINZ_ARTIST: &str = "mb-artist-c";

/// Another device naming the third artist otherwise moves its section where
/// its new sort name goes; its last release deleted, its section goes.
#[test]
fn artist_sections_follow_renames_and_disappearing_groups() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let db = devices.a();
        let third = musicbrainz_artist(RENAMED_MUSICBRAINZ_ARTIST);
        devices.pause().await;
        write_grouped(&test_records(db), &third).await;
        let sort = [BridgeSortCriterion {
            field: BridgeSortField::Artist,
            direction: BridgeSortDirection::Ascending,
        }];
        let mut sections = subscribe_album_sections(db, &sort);
        let initial = sections.next_inline().await.expect("the query stays open").unwrap();
        assert_eq!(initial[0].id, third);

        meet_musicbrainz_artist(
            &test_records(devices.b()),
            RENAMED_MUSICBRAINZ_ARTIST,
            "Renamed Artist",
            Some("Z"),
        )
        .await;
        devices.resume().await;
        let renamed = loop {
            let shown = tokio::time::timeout(HANG_GUARD, sections.next_inline())
                .await
                .expect("the other device's name reaches the sections")
                .expect("the query stays open")
                .unwrap();
            if shown.iter().any(|section| section.title == "Renamed Artist") {
                break shown;
            }
        };
        assert_eq!(renamed[2].title, "Renamed Artist");
        assert_eq!(renamed[2].first_position, 4);
        assert_eq!(
            grouped_by_title(db).await,
            ["Album B", "Album D", "Album A", "Album C", "Album E"],
            "the renamed artist's album moves where its section went"
        );

        delete_release(&test_records(db), &grouped_release(4)).await;
        let removed = sections.next_inline().await.expect("the query stays open").unwrap();
        assert_eq!(removed.len(), 2);
        assert!(!removed.iter().any(|section| section.id == third));
    });
}

#[tokio::test]
async fn collaborations_appear_under_each_credit_but_count_once() {
    let (db, _dir) = grouped_library().await;
    let album_id = grouped_album(0);
    let album_id = album_id.as_str();
    let records = test_records(&db);
    records.credit_album_for_test(album_id, &[PERSON_A, PERSON_B]).await.unwrap();
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Descending,
    }];
    let value = window_under(&db, &sort, true, top(20)).await;
    let counts = counts_of(&db, true).await;
    assert_eq!((counts.albums, counts.rows), (5, 6));
    let rows = &unkeyed(value);
    let mut appearances = Vec::new();
    let sections = sections_under(&db, &sort).await;
    for section in &sections {
        let start = section.first_position as usize;
        let end = start + section.album_count as usize;
        let albums = &rows[start..end];
        assert!(albums.windows(2).all(|pair| pair[0].album.title > pair[1].album.title));
        if albums.iter().any(|row| row.album.id == album_id) {
            appearances.push(section.id.as_str());
        }
    }
    assert_eq!(appearances.into_iter().collect::<BTreeSet<_>>(), [PERSON_A, PERSON_B].into());
    let first = place_of(&db, &sort, album_id, true, None).await;
    assert_eq!(
        first.map(|place| place.position),
        rows.iter().position(|row| row.album.id == album_id).map(|i| i as u64)
    );
    // Each of its artists' groups holds a card of the album, at its place in
    // that group.
    for section in sections.iter().filter(|section| [PERSON_A, PERSON_B].contains(&&*section.id)) {
        let place = place_of(&db, &sort, album_id, true, Some(&section.id)).await;
        let place = place.expect("the album has a card in each of its artists' groups");
        assert_eq!(place.section_id.as_deref(), Some(section.id.as_str()));
        let start = section.first_position;
        assert!((start..start + section.album_count).contains(&place.position));
        assert_eq!(rows[place.position as usize].album.id, album_id);
    }
    let flat = window_under(&db, &sort, false, top(20)).await;
    let counts = counts_of(&db, false).await;
    assert_eq!((counts.albums, counts.rows), (5, 5));
    assert_eq!(flat.rows.iter().filter(|(row, _key)| row.album.id == album_id).count(), 1);
    records.credit_album_for_test(album_id, &[PERSON_A]).await.unwrap();
    let counts = counts_of(&db, true).await;
    assert_eq!((counts.albums, counts.rows), (5, 5));
    // B's group no longer holds a card of the album, so its place is its
    // first card, in A's group.
    let place = place_of(&db, &sort, album_id, true, Some(PERSON_B)).await;
    assert_eq!(place.and_then(|place| place.section_id).as_deref(), Some(PERSON_A));
}

/// An album crediting A twice, then B, lists once under each; once A and B
/// take one Discogs id on devices of their own and the next write naming it
/// merges A into B, the smaller id, the album lists once under B.
#[test]
fn merged_and_repeated_credits_make_one_appearance_per_artist() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let db = devices.a();
        let records = test_records(db);
        write_grouped(&records, PERSON_C).await;
        let album_id = grouped_album(0);
        records.credit_album_for_test(&album_id, &[PERSON_A, PERSON_A, PERSON_B]).await.unwrap();
        devices
            .settle("the library", async |_, db| {
                test_records(db).find_album_by_id(&grouped_album(4)).await.unwrap().is_some()
            })
            .await;
        let mut counts = subscribe_album_count(db, true);
        assert_eq!(counts.next_inline().await.expect("the query stays open").unwrap().rows, 6);

        merge_apart(devices, ("Artist Name A", "Artist Name B"), "discogs-grouped").await;
        let merged = loop {
            let shown = tokio::time::timeout(HANG_GUARD, counts.next_inline())
                .await
                .expect("the merge reaches the count")
                .expect("the query stays open")
                .unwrap();
            if shown.rows == 5 {
                break shown;
            }
        };
        assert_eq!(merged.albums, 5);
        let sections = sections_under(db, &[]).await;
        assert_eq!(sections.len(), 2);
        assert!(sections.iter().all(|section| section.id != PERSON_A));
        let rows = unkeyed(window_under(db, &[], true, top(20)).await);
        assert_eq!(rows.iter().filter(|row| row.album.id == album_id).count(), 1);
    });
}

/// The grid's selection comes back in the grid's order, whatever order its
/// albums were picked in: by title one way, by artist and then title grouped,
/// each album once, and an album the library no longer holds left out.
#[tokio::test]
async fn a_selection_is_read_in_the_grids_order() {
    let (db, _dir) = grouped_library().await;
    let album = grouped_album;
    let picked = vec![album(3), album(0), "no-such-album".to_string(), album(4), album(1)];
    let titles =
        |albums: Vec<BridgeAlbum>| albums.into_iter().map(|album| album.title).collect::<Vec<_>>();
    let by_title = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Descending,
    }];
    assert_eq!(
        titles(albums_in_browse_order(&db, &by_title, picked.clone(), false).await.unwrap()),
        ["Album E", "Album D", "Album B", "Album A"]
    );
    let by_artist = [
        BridgeSortCriterion {
            field: BridgeSortField::Artist,
            direction: BridgeSortDirection::Ascending,
        },
        BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Ascending,
        },
    ];
    let grouped = albums_in_browse_order(&db, &by_artist, picked, true).await.unwrap();
    let page = page_of(&db, &by_artist, 10).await;
    let expected: Vec<String> = page
        .into_iter()
        .map(|row| row.album)
        .filter(|album| grouped.iter().any(|picked| picked.id == album.id))
        .map(|album| album.title)
        .collect();
    assert_eq!(titles(grouped), expected);
}

/// Grouped by artist, a row names the album's other credits beside the
/// artist whose group lists it, and nothing when that artist is the only
/// credit. A flat row names all the album's credits.
#[tokio::test]
async fn a_grouped_row_names_the_albums_other_credits() {
    let (db, _dir) = grouped_library().await;
    test_records(&db)
        .credit_album_for_test(&grouped_album(0), &[PERSON_A, PERSON_B])
        .await
        .unwrap();
    let grouped = window_under(&db, &[], true, top(20)).await;
    let rows = &unkeyed(grouped);
    let mut credited_with = BTreeSet::new();
    let sections = sections_under(&db, &[]).await;
    for section in &sections {
        let start = section.first_position as usize;
        let end = start + section.album_count as usize;
        for row in &rows[start..end] {
            credited_with.insert((
                section.id.as_str(),
                row.album.title.as_str(),
                row.display_artist_line.as_ref().map(|line| line.plain_text()),
            ));
        }
    }
    assert_eq!(
        credited_with,
        [
            (PERSON_A, "Album A", Some("Artist Name B".to_string())),
            (PERSON_A, "Album C", None),
            (PERSON_B, "Album A", Some("Artist Name A".to_string())),
            (PERSON_B, "Album B", None),
            (PERSON_B, "Album D", None),
            (PERSON_C, "Album E", None),
        ]
        .into()
    );
    let flat = window_under(&db, &[], false, top(20)).await;
    assert!(flat
        .rows
        .iter()
        .all(|(row, _key)| { row.display_artist_line.as_ref() == Some(&row.album.artist_line) }));
}

/// Each group says, for each of its albums in the grid's order, whether the
/// card shows an artist line: whether the album's credits name another
/// artist, under every order of the group's albums.
#[tokio::test]
async fn a_section_says_for_each_album_whether_its_card_shows_an_artist_line() {
    let (db, _dir) = grouped_library().await;
    test_records(&db)
        .credit_album_for_test(&grouped_album(0), &[PERSON_A, PERSON_B])
        .await
        .unwrap();
    for sort in [
        Vec::new(),
        vec![BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Descending,
        }],
        vec![BridgeSortCriterion {
            field: BridgeSortField::Artist,
            direction: BridgeSortDirection::Descending,
        }],
    ] {
        let rows = unkeyed(window_under(&db, &sort, true, top(20)).await);
        let sections = sections_under(&db, &sort).await;
        for section in &sections {
            let start = section.first_position as usize;
            let end = start + section.album_count as usize;
            let expected: Vec<bool> =
                rows[start..end].iter().map(|row| row.display_artist_line.is_some()).collect();
            assert_eq!(section.artist_lines, expected, "{sort:?} {}", section.id);
        }
        assert_eq!(
            sections.iter().flat_map(|section| &section.artist_lines).filter(|line| **line).count(),
            2,
            "the one album credited to two artists shows a line in each group"
        );
    }
}

/// An artist's group carries the artist's picture, and follows it as it
/// changes; an artist without one carries none.
#[tokio::test]
async fn an_artist_section_carries_the_artists_picture() {
    let (db, _dir) = grouped_library().await;
    let records = bae_records::test_fixtures::test_records(&db);
    let mut sections = subscribe_album_sections(&db, &[]);
    let initial = sections.next_inline().await.expect("the query stays open").unwrap();
    assert!(initial.iter().all(|section| section.image.is_none()));
    let version = bae_records::test_fixtures::live_query::write_person_image(
        &records,
        PERSON_B,
        "artist image bytes",
    )
    .await;
    let pictured = sections.next_inline().await.expect("the query stays open").unwrap();
    let images = pictured
        .iter()
        .map(|section| {
            (section.id.as_str(), section.image.as_ref().map(|image| image.version.as_str()))
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(
        images,
        [(PERSON_A, None), (PERSON_B, Some(version.as_str())), (PERSON_C, None)].into()
    );
}

/// The SQL of the flat grid's window from a key, sorted first by `sort`.
fn flat_window(sort: SortCode) -> PlanOf {
    let [key_0, key_1, key_2, key_3, key_4, key_5, key_6, key_7] =
        std::array::from_fn(|_| bae_store::list_windows::SortValue::Null);
    let [first, second, third, fourth] = std::array::from_fn(|_| String::new());
    #[rustfmt::skip]
    let params = FlatWindowParams {
        sort, first, second, third, fourth, limit: 0,
        key_0, key_1, key_2, key_3, key_4, key_5, key_6, key_7,
    };
    sql_of(&params)
}

/// The SQL of the grouped grid's window from a key, sorted first by `sort`.
fn grouped_window(sort: GroupedSort) -> PlanOf {
    let [key_0, key_1, key_2, key_3, key_4, key_5, key_6, key_7] =
        std::array::from_fn(|_| bae_store::list_windows::SortValue::Null);
    let [first, second, third, fourth] = std::array::from_fn(|_| String::new());
    #[rustfmt::skip]
    let params = GroupedWindowParams {
        sort, first, second, third, fourth, limit: 0,
        key_0, key_1, key_2, key_3, key_4, key_5, key_6, key_7,
    };
    sql_of(&params)
}

/// The SQL of the flat grid's window from its top, sorted first by `sort`.
fn flat_top(sort: SortCode) -> PlanOf {
    let [first, second, third, fourth] = std::array::from_fn(|_| String::new());
    sql_of(&FlatTopParams { sort, first, second, third, fourth, limit: 0 })
}

/// The SQL of the grouped grid's window from its top, sorted first by `sort`.
fn grouped_top(sort: GroupedSort) -> PlanOf {
    let [first, second, third, fourth] = std::array::from_fn(|_| String::new());
    sql_of(&GroupedTopParams { sort, first, second, third, fourth, limit: 0 })
}

/// The window `plan_of` reads first does `read` (`SEARCH` from a key, `SCAN`
/// from the top) on `index`, the index that leads with its first sort's
/// column, and sorts only the rows that tie on it: the plan never sorts the
/// whole grid.
fn seeks_its_window_through(plan_of: PlanOf, read: &str, index: &str) {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    bae_app_base::SCHEMA.open_bare_library(&conn);
    let steps = unbound_plan_steps_on(&conn, plan_of);
    let own: Vec<&str> =
        steps.iter().filter(|step| step.own()).map(|step| step.detail.as_str()).collect();
    // The statement names the table by the alias its fragment gives it.
    let first = own.first().and_then(|step| step.split(" (").next()).map(|step| {
        let mut words = step.split(' ');
        let (verb, _alias) = (words.next(), words.next());
        format!("{} {}", verb.unwrap_or(""), words.collect::<Vec<_>>().join(" "))
    });
    assert_eq!(first, Some(format!("{read} USING INDEX {index}")), "{steps:?}");
    assert!(!own.contains(&"USE TEMP B-TREE FOR ORDER BY"), "{index}: {steps:?}");
}

/// Whatever the grid sorts by first, flat or grouped by artist, its window
/// searches the index that leads with that sort's column from a key, or reads
/// it from its start from the top: one test for each sort and each read.
macro_rules! seeks_its_window_through_its_index {
    ($($name:ident: $plan_of:expr, $read:literal, $index:literal;)*) => {
        $(
            #[test]
            fn $name() {
                seeks_its_window_through($plan_of, $read, $index);
            }
        )*
    };
}

seeks_its_window_through_its_index! {
    flat_window_by_title: flat_window(SortCode::Title), "SEARCH", "idx_album_listing_title";
    flat_window_by_title_back: flat_window(SortCode::TitleBack), "SEARCH", "idx_album_listing_title_back";
    flat_window_by_artist: flat_window(SortCode::Artist), "SEARCH", "idx_album_listing_artist";
    flat_window_by_artist_back: flat_window(SortCode::ArtistBack), "SEARCH", "idx_album_listing_artist_back";
    flat_window_by_year: flat_window(SortCode::Year), "SEARCH", "idx_album_listing_year";
    flat_window_by_year_back: flat_window(SortCode::YearBack), "SEARCH", "idx_album_listing_year_back";
    flat_window_by_added: flat_window(SortCode::Added), "SEARCH", "idx_album_listing_added";
    flat_window_by_added_back: flat_window(SortCode::AddedBack), "SEARCH", "idx_album_listing_added_back";
    grouped_window_by_artist: grouped_window(GroupedSort::Artist), "SEARCH", "idx_album_person_link_people";
    grouped_window_by_artist_back: grouped_window(GroupedSort::ArtistBack), "SEARCH", "idx_album_person_link_people_back";
    flat_top_by_title: flat_top(SortCode::Title), "SCAN", "idx_album_listing_title";
    flat_top_by_title_back: flat_top(SortCode::TitleBack), "SCAN", "idx_album_listing_title_back";
    flat_top_by_artist: flat_top(SortCode::Artist), "SCAN", "idx_album_listing_artist";
    flat_top_by_artist_back: flat_top(SortCode::ArtistBack), "SCAN", "idx_album_listing_artist_back";
    flat_top_by_year: flat_top(SortCode::Year), "SCAN", "idx_album_listing_year";
    flat_top_by_year_back: flat_top(SortCode::YearBack), "SCAN", "idx_album_listing_year_back";
    flat_top_by_added: flat_top(SortCode::Added), "SCAN", "idx_album_listing_added";
    flat_top_by_added_back: flat_top(SortCode::AddedBack), "SCAN", "idx_album_listing_added_back";
    grouped_top_by_artist: grouped_top(GroupedSort::Artist), "SCAN", "idx_album_person_link_people";
    grouped_top_by_artist_back: grouped_top(GroupedSort::ArtistBack), "SCAN", "idx_album_person_link_people_back";
}

/// A window from the top holds the grid's first rows under every sort, flat
/// and grouped by artist, and under no sort.
#[tokio::test]
async fn every_grid_sorts_window_from_the_top_holds_its_first_rows() {
    let (db, _tmp) = library().await;
    db.read(|sql| {
        let mut sorts = bae_store::test_fixtures::list_checks::sorts_of(&[
            BridgeSortField::Title,
            BridgeSortField::Artist,
            BridgeSortField::Year,
            BridgeSortField::DateAdded,
        ]);
        sorts.push(Vec::new());
        for sort in sorts {
            let criteria: Vec<_> = sort
                .iter()
                .map(|&(field, direction)| BridgeSortCriterion {
                    field,
                    direction: BridgeSortDirection::from_core(direction),
                })
                .collect();
            for group_by_artist in [false, true] {
                let order = AlbumOrder::new(&criteria, group_by_artist);
                bae_store::test_fixtures::list_checks::assert_top_is_first_rows(
                    &format!("{criteria:?}, grouped {group_by_artist}"),
                    || album_key_at_on(&sql, &order, 0),
                    |window| {
                        let rows = sql.reads(&album_window_read(&order, window)?)?;
                        album_window_of(window, rows)
                    },
                )?;
            }
        }
        Ok(())
    })
    .await
    .unwrap();
}
