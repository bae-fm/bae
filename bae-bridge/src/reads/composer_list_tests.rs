//! The composer list's rows under each sort, and which writes rerun its
//! reads.

use super::*;
use crate::reads::tests::library;
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::people_apart::{
    meet_musicbrainz_artist, merge_apart, musicbrainz_artist,
};
use bae_records::test_fixtures::*;
use bae_store::test_fixtures::live_query::*;
use bae_store::test_fixtures::*;
use bae_util::test_channels::HANG_GUARD;

const COMPOSER_A: &str = "5dcc4999-03bd-42cc-8d14-8bf0a05effa3";
const COMPOSER_B: &str = "2b748d47-e5b7-4c40-8716-1e608b9dfc3d";
const COMPOSER_C: &str = "80cd3a5e-7fb7-4766-8ec3-d8e86575743b";
const COMPOSER_SOLO: &str = "4d93d615-4549-45d9-81d9-644f079d59bf";

/// The MusicBrainz artist the browse test's second composer is.
const SECOND_COMPOSER_MUSICBRAINZ: &str = "mb-composer-second";

/// The composer list's rows at the places from `offset`, at most `limit`.
async fn composer_page(
    db: &Store,
    sort: &[BridgeComposerSortCriterion],
    offset: u64,
    limit: u64,
) -> Vec<BridgeComposerSummary> {
    let sort = composer_sort(sort);
    db.read(move |sql| composer_page_on(&sql, &sort, ListPage { offset, limit })).await.unwrap()
}

/// Whether the composer page of `person_id` holds no rows yet.
async fn composer_page_is_empty(db: &Store, person_id: &str) -> bool {
    bae_views::LibraryViews::new(db.clone())
        .subscribe_composer_detail_window(person_id, ListWindow { from: None, limit: 1 })
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .is_empty()
}

/// A media browser's composer item shows what the list's row shows, and there
/// is none for an artist the composer list doesn't show.
#[tokio::test]
async fn a_composer_item_is_read_by_id() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let composer = find_composer_item(&db, PERSON_COMPOSER).await.unwrap().expect("composer");
    assert_eq!(composer.person_id, PERSON_COMPOSER);
    assert_eq!(vec![composer], composer_page(&db, &[], 0, 10).await);
    assert!(find_composer_item(&db, WORK_CHILD_A).await.unwrap().is_none());
}

/// Three stacked criteria, which read each of the composer list's terms.
fn three_criteria() -> [BridgeComposerSortCriterion; 3] {
    [
        (BridgeComposerSortField::WorkCount, BridgeSortDirection::Descending),
        (BridgeComposerSortField::LinkedReleaseCount, BridgeSortDirection::Ascending),
        (BridgeComposerSortField::Name, BridgeSortDirection::Descending),
    ]
    .map(|(field, direction)| BridgeComposerSortCriterion { field, direction })
}

/// Asserts that the window of 50 rows from `from`, under [`three_criteria`],
/// holds the rows a page reads from `position`.
async fn assert_window_holds_the_rows_at(db: &Store, from: Option<OrderKey>, position: u64) {
    let sort = three_criteria();
    let mut live = subscribe_composer_window(db, &sort, ListWindow { from, limit: 50 });
    let held = live.next_inline().await.expect("the query stays open").result.unwrap();
    let held: Vec<BridgeComposerSummary> = held.rows.into_iter().map(|(row, _key)| row).collect();
    assert_eq!(held.len(), 50);
    assert_eq!(held, composer_page(db, &sort, position, 50).await);
}

#[tokio::test]
async fn a_composer_window_from_the_top_under_three_criteria_holds_the_first_rows() {
    let (db, _tmp) = library().await;
    assert_window_holds_the_rows_at(&db, None, 0).await;
}

/// The window from a key holds the rows from the key's place, and the
/// position of the key is that place.
#[tokio::test]
async fn a_composer_window_from_a_key_under_three_criteria_holds_the_rows_at_its_places() {
    let (db, _tmp) = library().await;
    let sort = three_criteria();
    let key = composer_key_at(&db, &sort, 150).await.unwrap().expect("a row there");
    assert_window_holds_the_rows_at(&db, Some(key.clone()), 150).await;
    let before = subscribe_composer_position(&db, &sort, key)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(before, 150);
}

#[tokio::test]
async fn composer_page_uses_id_tiebreaker() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    // Three artists sharing a name, told apart by their MusicBrainz ids.
    let mut library = RecordsFixture::new();
    for (composer, work, title) in [
        (COMPOSER_C, "00e1ff99-c327-477d-846d-28d2f27fa004", "Work Title C"),
        (COMPOSER_A, "432c8996-8af0-43dc-868a-822a256f65c4", "Work Title A"),
        (COMPOSER_B, "d866f97d-e57f-45e8-8c4e-f81ad8717882", "Work Title B"),
    ] {
        library = library
            .artist(composer, "Composer Name Shared")
            .catalog_ids(composer, None, Some(&format!("mb-{composer}")))
            .work(work, title)
            .composer(work, composer);
    }
    library.write(&test_records(&db)).await;

    let sort = [BridgeComposerSortCriterion {
        field: BridgeComposerSortField::WorkCount,
        direction: BridgeSortDirection::Descending,
    }];
    let mut page_ids = Vec::new();
    for offset in 0..3 {
        let page = composer_page(&db, &sort, offset, 1).await;
        assert_eq!(page.len(), 1);
        page_ids.push(page[0].person_id.clone());
    }

    // Equal work counts, so the id breaks the tie ascending — see the
    // artist-page tiebreaker test for why the expectation is sorted.
    let mut expected = vec![COMPOSER_A, COMPOSER_B, COMPOSER_C];
    expected.sort();
    assert_eq!(page_ids, expected);
}

/// A secondary criterion applies before the name-ASC tail. Two composers tie on
/// `WorkCount` but differ in name, so `[WorkCount DESC, Name DESC]` must order
/// the tied pair by name descending — a single-criterion implementation would
/// fall through to the tail's `composer.name ASC` and order them the other way.
#[tokio::test]
async fn composer_page_applies_secondary_criterion() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(COMPOSER_A, "Composer Name A")
        .artist(COMPOSER_B, "Composer Name B")
        .artist(COMPOSER_SOLO, "Composer Name Solo")
        .work("1d446150-576e-479f-87a7-40ac7a511fa1", "Work Title A1")
        .composer("1d446150-576e-479f-87a7-40ac7a511fa1", COMPOSER_A)
        .work("6a32dca0-bf5b-4baa-829d-dc2ef531e763", "Work Title A2")
        .composer("6a32dca0-bf5b-4baa-829d-dc2ef531e763", COMPOSER_A)
        .work("735e697c-f2ce-4512-806c-4f872446f6e6", "Work Title B1")
        .composer("735e697c-f2ce-4512-806c-4f872446f6e6", COMPOSER_B)
        .work("d5f30cc0-a35a-4294-851b-ce2d9c172d1c", "Work Title B2")
        .composer("d5f30cc0-a35a-4294-851b-ce2d9c172d1c", COMPOSER_B)
        .work("5dc2446b-5241-46e0-8be4-4325e06f1417", "Work Title Solo")
        .composer("5dc2446b-5241-46e0-8be4-4325e06f1417", COMPOSER_SOLO)
        .write(&test_records(&db))
        .await;

    let sort = [
        BridgeComposerSortCriterion {
            field: BridgeComposerSortField::WorkCount,
            direction: BridgeSortDirection::Descending,
        },
        BridgeComposerSortCriterion {
            field: BridgeComposerSortField::Name,
            direction: BridgeSortDirection::Descending,
        },
    ];
    let page = composer_page(&db, &sort, 0, 10).await;
    let ids: Vec<&str> = page.iter().map(|c| c.person_id.as_str()).collect();

    // composer-a and composer-b tie on work_count (2 each); the secondary
    // Name DESC criterion orders composer-b before composer-a.
    assert_eq!(ids, vec![COMPOSER_B, COMPOSER_A, COMPOSER_SOLO]);
}

#[tokio::test]
async fn composer_page_sorts_names_descending_with_ids_ascending() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let work = "a354b0c2-26c8-4b22-8226-0b9eaebc31be";
    let mut library = RecordsFixture::new().work(work, "Work Title A");
    // Two artists sharing a name, told apart by their MusicBrainz ids.
    for (composer, name) in [
        ("7aba84fe-423d-44f7-94b4-86bb73d0f49c", "Composer Name Shared"),
        ("4a571906-c332-438d-be58-8000905905cc", "Composer Name Shared"),
        ("d2b68adb-3657-460b-9d3b-95457125c403", "Composer Name Later"),
    ] {
        library = library
            .artist(composer, name)
            .catalog_ids(composer, None, Some(&format!("mb-{composer}")))
            .composer(work, composer);
    }
    library.write(&test_records(&db)).await;
    let sort = [BridgeComposerSortCriterion {
        field: BridgeComposerSortField::Name,
        direction: BridgeSortDirection::Descending,
    }];
    let ids = composer_page(&db, &sort, 0, 10)
        .await
        .into_iter()
        .map(|composer| composer.person_id)
        .collect::<Vec<_>>();
    // "Shared" sorts after "Later"; the two sharing it go by id, ascending.
    assert_eq!(
        ids,
        vec![
            "4a571906-c332-438d-be58-8000905905cc",
            "7aba84fe-423d-44f7-94b4-86bb73d0f49c",
            "d2b68adb-3657-460b-9d3b-95457125c403",
        ]
    );
}

/// The composer list's windows each follow their own rows: another device
/// naming a composer moves it in the window holding it, a write to a
/// composer in one window reruns that window and no other, and a composer
/// sorting after the upper window's one row and before the lower window's
/// first reruns the count alone. By name, the second composer ("Second", then
/// renamed) is above the first ("Third").
#[test]
fn composer_windows_follow_the_composers_in_their_ranges() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let db = devices.a();
        let records = test_records(db);
        let other = musicbrainz_artist(SECOND_COMPOSER_MUSICBRAINZ);
        devices.pause().await;
        RecordsFixture::new()
            .artist(COMPOSER_ID, "Composer Name Third")
            .work(COMPOSER_WORK_ID, "Work Title First")
            .composer(COMPOSER_WORK_ID, COMPOSER_ID)
            .at("2026-01-02T00:00:00Z")
            .artist(&other, "Composer Name Second")
            .catalog_ids(&other, None, Some(SECOND_COMPOSER_MUSICBRAINZ))
            .work(OTHER_COMPOSER_WORK_ID, "Work Title Second")
            .composer(OTHER_COMPOSER_WORK_ID, &other)
            .write(&records)
            .await;
        let sort = [BridgeComposerSortCriterion {
            field: BridgeComposerSortField::Name,
            direction: BridgeSortDirection::Ascending,
        }];
        let first_composer = composer_key_at(&db, &sort, 1)
            .await
            .unwrap()
            .expect("the second row is the first composer");
        let above = ListWindow::top(1);
        let below = ListWindow { from: Some(first_composer), limit: 50 };
        let mut above = subscribe_composer_window(&db, &sort, above);
        let mut below = subscribe_composer_window(&db, &sort, below);
        let mut count = subscribe_composer_count(&db);
        let id_of = |window: &WindowRead<BridgeComposerSummary>| window.rows[0].0.person_id.clone();
        let initial_above =
            above.next_inline().await.expect("the query stays open").result.unwrap();
        let initial_below =
            below.next_inline().await.expect("the query stays open").result.unwrap();
        assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 2);
        assert_eq!(id_of(&initial_above), other);
        assert_eq!(id_of(&initial_below), COMPOSER_ID);

        // B, apart, meets the second composer under another name; the later
        // write's name lands on A.
        meet_musicbrainz_artist(
            &test_records(devices.b()),
            SECOND_COMPOSER_MUSICBRAINZ,
            "Composer Name Renamed",
            None,
        )
        .await;
        devices.resume().await;
        let renamed = tokio::time::timeout(HANG_GUARD, async {
            loop {
                let event = above.next_inline().await.expect("the query stays open");
                let shown = event.result.unwrap();
                if shown.rows[0].0.name == "Composer Name Renamed" {
                    return shown;
                }
            }
        })
        .await
        .expect("the other device's name wakes the window holding the composer");
        assert_eq!(id_of(&renamed), other);
        devices
            .settle("both libraries", async |_, db| {
                test_records(db).find_person_by_id(&other).await.unwrap().is_some()
                    && test_records(db).find_person_by_id(COMPOSER_ID).await.unwrap().is_some()
            })
            .await;
        // A's image writes below leave their files on A alone, and their
        // versions name that device (`file@device`) until sync uploads the
        // file, which moves the version again. Stopping sync keeps each
        // version the one its write returned, so the events wait on writes
        // alone.
        devices.pause().await;
        settled(&mut above).await;
        settled(&mut below).await;

        // A work credited on the composer in the lower window counts it
        // there, and the window above stays as it is.
        RecordsFixture::new()
            .work("5f0b8a7e-2d5c-4e0b-9a51-7d1f0c3e2b01", "Work Title Probe")
            .composer("5f0b8a7e-2d5c-4e0b-9a51-7d1f0c3e2b01", COMPOSER_ID)
            .write(&records)
            .await;
        assert!(below.is_marked_for_rerun());
        assert!(!above.is_marked_for_rerun());
        let counted = below.next_inline().await.expect("the query stays open").result.unwrap();
        assert_eq!(counted.rows[0].0.count_line.count, 2);

        // An image on the composer in the upper window reruns that window
        // with the image's version, and not the one below.
        let composer_image = write_person_image(&records, &other, "composer image bytes").await;
        assert!(above.is_marked_for_rerun());
        assert!(!below.is_marked_for_rerun());
        let imaged = above.next_inline().await.expect("the query stays open").result.unwrap();
        assert_eq!(
            imaged.rows[0].0.image.as_ref().map(|image| image.version.as_str()),
            Some(composer_image.as_str())
        );

        // A composer sorting into the upper window reruns it and the count.
        RecordsFixture::new()
            .at("2026-01-03T00:00:00Z")
            .artist(INSERTED_COMPOSER_ID, "Composer Name Aaa Inserted")
            .work(INSERTED_COMPOSER_WORK_ID, "Work Title Inserted")
            .composer(INSERTED_COMPOSER_WORK_ID, INSERTED_COMPOSER_ID)
            .write(&records)
            .await;
        assert!(above.is_marked_for_rerun());
        assert!(!below.is_marked_for_rerun());
        assert!(count.is_marked_for_rerun());
        let inserted = above.next_inline().await.expect("the query stays open").result.unwrap();
        assert_eq!(inserted.rows.len(), 1);
        assert_eq!(inserted.rows[0].0.person_id, INSERTED_COMPOSER_ID);
        assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 3);

        // "Middle" sorts after the upper window's one row and before the
        // lower window's first row, "Third".
        let (middle, middle_work) =
            ("5f0b8a7e-2d5c-4e0b-9a51-7d1f0c3e2b02", "5f0b8a7e-2d5c-4e0b-9a51-7d1f0c3e2b03");
        RecordsFixture::new()
            .artist(middle, "Composer Name Middle")
            .work(middle_work, "Work Title Middle")
            .composer(middle_work, middle)
            .write(&records)
            .await;
        assert!(!above.is_marked_for_rerun(), "the composer sorts after the full window's row");
        assert!(!below.is_marked_for_rerun(), "the composer sorts before the window's start");
        assert!(count.is_marked_for_rerun());
    });
}

/// Read every rerun coven has marked the window for, so the window has no
/// rerun waiting when the next write arrives.
async fn settled(
    window: &mut coven::ReconfigurableLiveQuery<
        ListWindow,
        WindowRead<BridgeComposerSummary>,
        bae_store::DbError,
    >,
) {
    while window.is_marked_for_rerun() {
        tokio::time::timeout(HANG_GUARD, window.next_inline())
            .await
            .expect("a window marked for a rerun delivers it")
            .expect("the query stays open")
            .result
            .unwrap();
    }
}

/// The composer count's next value, which changes with a write.
async fn next_count(count: &mut coven::LiveQuery<u64, bae_store::DbError>) -> u64 {
    tokio::time::timeout(HANG_GUARD, count.next_inline())
        .await
        .expect("a write that moves the count wakes it")
        .expect("the query stays open")
        .unwrap()
}

/// The composer list on B is a local table B's triggers keep from the synced
/// rows: applying A's writes runs them, and B's live query delivers what they
/// wrote. A's work credits list their composers; the merge the two devices'
/// Discogs ids make then lists both works under the survivor alone.
#[test]
fn composer_browse_subscription_delivers_listings_kept_by_applied_writes() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
        let writer = devices.a();
        let reader = devices.b();
        let sort = [BridgeComposerSortCriterion {
            field: BridgeComposerSortField::Name,
            direction: BridgeSortDirection::Ascending,
        }];
        let mut live = subscribe_composer_window(reader, &sort, top_window());
        let mut count = subscribe_composer_count(reader);
        live.next_inline().await.expect("the query stays open").result.unwrap();
        assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 0);
        let listed = async |live: &mut coven::ReconfigurableLiveQuery<
            ListWindow,
            WindowRead<BridgeComposerSummary>,
            bae_store::DbError,
        >,
                            expected: Vec<(&str, u64)>| {
            tokio::time::timeout(HANG_GUARD, async {
                loop {
                    let shown =
                        live.next_inline().await.expect("the query stays open").result.unwrap();
                    let rows = shown
                        .rows
                        .iter()
                        .map(|(row, _key)| (row.person_id.clone(), row.count_line.count))
                        .collect::<Vec<_>>();
                    if rows
                        == expected
                            .iter()
                            .map(|(id, works)| (id.to_string(), *works))
                            .collect::<Vec<_>>()
                    {
                        return shown;
                    }
                }
            })
            .await
            .expect("B's composer window delivers the listing A's write makes")
        };

        RecordsFixture::new()
            .artist(COMPOSER_ID, "Composer Name First")
            .artist(OTHER_COMPOSER_ID, "Composer Name Second")
            .work(COMPOSER_WORK_ID, "Work Title First")
            .composer(COMPOSER_WORK_ID, COMPOSER_ID)
            .work(OTHER_COMPOSER_WORK_ID, "Work Title Second")
            .composer(OTHER_COMPOSER_WORK_ID, OTHER_COMPOSER_ID)
            .write(&test_records(writer))
            .await;
        devices
            .settle("the remote work credits", async |_, db| {
                !composer_page_is_empty(db, OTHER_COMPOSER_ID).await
            })
            .await;
        listed(&mut live, vec![(COMPOSER_ID, 1), (OTHER_COMPOSER_ID, 1)]).await;
        assert_eq!(next_count(&mut count).await, 2);

        merge_apart(devices, ("Composer Name First", "Composer Name Second"), "discogs-browse")
            .await;
        listed(&mut live, vec![(OTHER_COMPOSER_ID, 2)]).await;
        assert_eq!(next_count(&mut count).await, 1);
    });
}
