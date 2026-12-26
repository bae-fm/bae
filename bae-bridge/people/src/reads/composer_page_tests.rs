//! A composer's page and a person page's *Works* section: what each row shows,
//! the heading each part of the page opens, and windows that follow writes and
//! read the page's index.

use super::*;
use crate::reads::person_page::tests::{seven_works, FIRST_OF_SEVEN, PERSON};
use bae_catalogs::catalog::Catalog;
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{test_records, write_cover, PERSON_COMPOSER, RELEASE_A};
use bae_store::test_fixtures::live_query::top_window;
use bae_store::test_fixtures::query_plan::{unbound_plan_steps, PlanOf, PlanStep};
use bae_store::test_fixtures::temp_db;
use bae_types::credit_role::{CreditRoleKind, CreditedAs};
use bae_util::test_channels::HANG_GUARD;

const COMPOSER: &str = "1c2f7a4e-0b1d-4c3e-8f5a-6b7c8d9e0a01";
const PARENT: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b01";
/// A part of the parent's.
const MOVEMENT: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b03";
/// A work part of none, with no parts.
const SOLO: &str = "2d3e8b5f-1c2e-4d4f-9a6b-7c8d9e0f1b07";
const ALBUM_CREDITED: &str = "3e4f9c6a-2d3f-4e5a-8b7c-8d9e0f1a2c01";
const ALBUM_TRACKS: &str = "3e4f9c6a-2d3f-4e5a-8b7c-8d9e0f1a2c02";
const RELEASE_CREDITED: &str = "4f5a0d7b-3e4a-4f6b-9c8d-9e0f1a2b3d01";
const RELEASE_TRACKS: &str = "4f5a0d7b-3e4a-4f6b-9c8d-9e0f1a2b3d02";
const TRACK: &str = "5a6b1e8c-4f5b-4a7c-8d9e-0f1a2b3c4e01";

/// A composer credited on a part of a work they aren't credited on and on a
/// lone work, with a release credit on one album and a track credit on
/// another's track, neither linked by a work.
async fn seeded() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    let written_by = (Catalog::Discogs, CreditedAs::of(CreditRoleKind::Writer));
    let composer = (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Composer));
    RecordsFixture::new()
        .artist(COMPOSER, "Composer Name")
        .work(PARENT, "Alpha Parent")
        .work_of_type(MOVEMENT, "Movement", "part")
        .work(SOLO, "Solo Work")
        .part(PARENT, MOVEMENT)
        .composer(MOVEMENT, COMPOSER)
        .composer(SOLO, COMPOSER)
        .album(ALBUM_CREDITED, "Album Credited", None, &[])
        .album(ALBUM_TRACKS, "Album Tracks", None, &[])
        .release(ALBUM_CREDITED, RELEASE_CREDITED)
        .release(ALBUM_TRACKS, RELEASE_TRACKS)
        .tracks(RELEASE_TRACKS, &[(TRACK, "Track Title")])
        .release_role(
            "6b7c2f9d-5a6c-4b8d-9e0f-1a2b3c4d5f01",
            RELEASE_CREDITED,
            COMPOSER,
            written_by,
        )
        .track_role("6b7c2f9d-5a6c-4b8d-9e0f-1a2b3c4d5f03", TRACK, COMPOSER, composer)
        .write(&test_records(&db))
        .await;
    (db, tmp)
}

/// The rows of the composer page of `person_id`, as its window reads them from
/// the top.
async fn page(db: &Store, person_id: &str) -> Vec<BridgeComposerDetailRow> {
    subscribe_composer_page_window(db, person_id, top_window())
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .rows
        .into_iter()
        .map(|(row, _key)| row)
        .collect()
}

async fn length(db: &Store, person_id: &str, parts: PageParts) -> PageLength {
    subscribe_composer_page_length(db, person_id, parts)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

#[tokio::test]
async fn each_part_of_the_page_opens_its_heading_and_each_row_shows_its_item() {
    let (db, _tmp) = seeded().await;

    let rows = page(&db, COMPOSER).await;

    let offset_page = subscribe_composer_page(&db, COMPOSER, ListPage { offset: 2, limit: 3 })
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    assert_eq!(offset_page, rows[2..5]);

    let headings: Vec<_> =
        rows.iter().enumerate().filter_map(|(at, row)| Some((at, row.heading?))).collect();
    assert!(matches!(
        headings[..],
        [
            (0, BridgeComposerHeading::Works),
            (3, BridgeComposerHeading::Credits),
            (4, BridgeComposerHeading::Recordings),
        ]
    ));
    let shown: Vec<_> = rows
        .iter()
        .map(|row| match &row.item {
            BridgeComposerDetailItem::Work { work, part } => {
                (work.work_id.as_str(), if *part { "part" } else { "work" })
            }
            BridgeComposerDetailItem::ReleaseCredit { credit } => {
                (credit.release_id.as_str(), credit.album_title.as_str())
            }
            BridgeComposerDetailItem::TrackCredit { credit } => {
                (credit.track.track_id.as_str(), credit.person_name.as_str())
            }
        })
        .collect();
    assert_eq!(
        shown,
        [
            (PARENT, "work"),
            (MOVEMENT, "part"),
            (SOLO, "work"),
            (RELEASE_CREDITED, "Album Credited"),
            (TRACK, "Composer Name"),
        ]
    );
    assert_eq!(length(&db, COMPOSER, PageParts::Whole).await, PageLength { rows: 5, works: 2 });
}

#[tokio::test]
async fn a_part_is_listed_under_its_parent_with_its_representative_release() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;
    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;

    let works: Vec<_> = page(&db, PERSON_COMPOSER)
        .await
        .into_iter()
        .map(|row| match row.item {
            BridgeComposerDetailItem::Work { work, part } => {
                (work.work_id, part, work.representative_cover.map(|cover| cover.id))
            }
            other => panic!("the composer holds no credits: {other:?}"),
        })
        .collect();

    assert_eq!(
        works,
        [
            (WORK_PARENT_A.to_string(), false, None),
            (WORK_CHILD_A.to_string(), true, Some(RELEASE_A.to_string())),
        ]
    );
}

#[tokio::test]
async fn the_works_window_lists_each_work_with_its_parts_beneath() {
    let (db, _tmp) = seeded().await;

    let works = |window| {
        let db = &db;
        async move {
            subscribe_person_works_window(db, COMPOSER, window)
                .next_inline()
                .await
                .expect("the query stays open")
                .result
                .unwrap()
                .read
                .rows
                .into_iter()
                .map(|(row, _key)| (row.work.work_id, row.part, row.page_work_id))
                .collect::<Vec<_>>()
        }
    };
    let under = |work: &str, part, page: &str| (work.to_string(), part, page.to_string());
    let rows =
        [under(PARENT, false, PARENT), under(MOVEMENT, true, PARENT), under(SOLO, false, SOLO)];
    assert_eq!(works(top_window()).await, rows);
    // With fewer than five works, the page shows every row of the section.
    assert_eq!(works_window(&db, COMPOSER).await.shown, 3);
    let from = composer_page_key_at(&db, COMPOSER, PageParts::WorksOnly, 1)
        .await
        .unwrap()
        .expect("the part's key");
    assert_eq!(works(ListWindow { from: Some(from), limit: 1 }).await, rows[1..2]);

    // The list's items are the works, not the parts beneath them.
    assert_eq!(length(&db, COMPOSER, PageParts::WorksOnly).await, PageLength { rows: 3, works: 2 });
}

/// The *Works* window of `person_id`'s page from its top, as it reads now.
async fn works_window(db: &Store, person_id: &str) -> PersonWorksWindow {
    subscribe_person_works_window(db, person_id, top_window())
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
}

/// Where a *Works* window's value places its first row, how many rows it has,
/// and how many rows from the list's top the page shows.
fn extent(window: PersonWorksWindow) -> (u64, usize, u64) {
    (window.read.before.row, window.read.rows.len(), window.shown)
}

/// Write a third part under the first of the [`seven_works`], and give back
/// the extent of `live`'s next value.
async fn after_a_part_under_the_first_work(
    db: &Store,
    live: &mut coven::ReconfigurableLiveQuery<ListWindow, PersonWorksWindow, DbError>,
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
    let mut live = subscribe_person_works_window(&db, PERSON, top_window());
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(extent(first), (0, 21, 15));

    assert_eq!(after_a_part_under_the_first_work(&db, &mut live).await, (0, 22, 16));
}

#[tokio::test]
async fn a_works_window_from_a_key_says_the_same_end_of_the_rows() {
    let (db, _tmp) = seven_works().await;
    let from = composer_page_key_at(&db, PERSON, PageParts::WorksOnly, 10)
        .await
        .unwrap()
        .expect("a row at 10");
    let mut live =
        subscribe_person_works_window(&db, PERSON, ListWindow { from: Some(from), limit: 50 });
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(extent(first), (10, 11, 15));

    // The part is above the window's rows, which move down the list.
    assert_eq!(after_a_part_under_the_first_work(&db, &mut live).await, (11, 11, 16));
}

#[tokio::test]
async fn the_page_rows_follow_writes_in_their_windows() {
    let (db, _tmp) = seeded().await;
    let from = composer_page_key_at(&db, COMPOSER, PageParts::Whole, 3)
        .await
        .unwrap()
        .expect("a row at 3");
    let mut live =
        subscribe_composer_page_window(&db, COMPOSER, ListWindow { from: Some(from), limit: 50 });
    let mut count = subscribe_composer_page_length(&db, COMPOSER, PageParts::Whole);
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap().rows, 5);
    assert_eq!(first.rows.len(), 2);

    // An edit applying a catalog that credits nobody on the first release.
    test_records(&db)
        .apply_release_links_for_test(RELEASE_CREDITED, RecordsFixture::new().rows())
        .await
        .unwrap();
    let after = tokio::time::timeout(HANG_GUARD, live.next_inline())
        .await
        .expect("a credit leaving the page wakes its rows")
        .expect("the query stays open")
        .result
        .unwrap();
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap().rows, 4);
    assert_eq!(after.rows.len(), 1);
    assert!(after.rows[0].0.heading.is_some());
}

/// The page's window, from a key or from its top, searches the page's index
/// and sorts nothing there, and reads each row's work or credit by its key, so
/// a window costs its own rows however long the page is.
#[tokio::test]
async fn a_composer_page_window_seeks_the_pages_index_and_builds_no_whole_table() {
    let (db, _tmp) = seeded().await;
    let reads: [PlanOf; 2] = [ComposerPageWindow::SQL, ComposerPageTop::SQL];
    for plan_of in reads {
        let steps = unbound_plan_steps(&db, plan_of).await;
        assert_reads_the_page_index(&steps);
    }
}

/// Asserts that `steps` search the page's index, build no whole table and sort
/// nothing in the statement's own SELECT.
fn assert_reads_the_page_index(steps: &[PlanStep]) {
    let seeks = steps.iter().any(|step| {
        step.detail.starts_with("SEARCH listing USING")
            && step.detail.contains("idx_composer_detail_row_order")
    });
    assert!(seeks, "{steps:?}");
    assert!(
        !steps.iter().any(|step| step.detail.starts_with("MATERIALIZE")
            || (step.own() && step.detail.contains("TEMP B-TREE"))
            || step.detail.starts_with("SCAN work")
            // The links of the works' performances, which a work's cover
            // finds through its work.
            || step.detail.starts_with("SCAN performed")),
        "{steps:?}"
    );
}
