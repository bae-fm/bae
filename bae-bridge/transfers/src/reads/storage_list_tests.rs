//! The Storage Manager list: its counts, sizes and sorts as release files
//! change, its search, and every storage sort read from an index.

use super::order::{StorageList, StorageScope};
use super::*;
use crate::types::BridgeStorageSortField;
use bae_bridge_shared::{bridge_media_terms, BridgeMediaCount, BridgeMedium, BridgeSortDirection};
use bae_records::test_fixtures::aggregate_ordering::aggregate_db;
use bae_records::test_fixtures::bulk_library;
use bae_records::test_fixtures::credited_albums::{
    ALBUM_A as CREDITED_A, ALBUM_AB, ALBUM_AC, ALBUM_VARIOUS,
};
use bae_records::test_fixtures::storage_listing::*;
use bae_records::test_fixtures::test_records;
use bae_records::test_fixtures::{delete_release, RELEASE_Z};
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::query_plan::{
    sql_of, unbound_plan, unbound_plan_steps, PlanOf, PlanStep,
};
use bae_store::test_fixtures::temp_db;
use bae_types::pressing::{MediaCount, Medium};

type Fields = BridgeStorageSortField;
type Direction = BridgeSortDirection;

pub(super) fn sort(field: Fields, direction: Direction) -> BridgeStorageSort {
    BridgeStorageSort { field, direction }
}

pub(super) fn by_title() -> BridgeStorageSort {
    sort(Fields::AlbumTitle, Direction::Ascending)
}

const FIELDS: [Fields; 7] = [
    Fields::AlbumTitle,
    Fields::ArtistNames,
    Fields::Media,
    Fields::FileCount,
    Fields::TotalSize,
    Fields::Storage,
    Fields::DateAdded,
];

fn both_ways(field: Fields) -> [(Fields, Direction); 2] {
    [(field, Direction::Ascending), (field, Direction::Descending)]
}

/// Libraries of 6 and of 300 releases, each release with an album, an artist
/// and zero to three files, made once and copied by each test.
pub(super) static LIBRARY: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: 2,
    sizes: &[6, 300],
    seed: |store, originals, start, end| Box::pin(super::cost::seed(store, originals, start, end)),
    seed_name: super::cost::SEED_NAME,
};

/// A copy of [`LIBRARY`].
async fn library() -> (Store, bae_util::test_files::TestFolder) {
    LIBRARY.seeded_copy(300).await
}

/// The rows of the list under `sort`, `filter` and `search`, read as one
/// window from its top.
pub(super) async fn listed_rows(
    db: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
) -> WindowRead<BridgeStorageRow> {
    let mut window = subscribe_storage_window(db, sort, filter, search, ListWindow::top(1_000));
    window.next_inline().await.expect("the query stays open").result.unwrap()
}

/// The ids of the list's rows, as `listed_rows` reads them.
async fn listed(
    db: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
) -> Vec<String> {
    ids_of(&listed_rows(db, sort, filter, search).await)
}

fn ids_of(read: &WindowRead<BridgeStorageRow>) -> Vec<String> {
    read.rows.iter().map(|(row, _key)| row.release.id.clone()).collect()
}

/// The Storage Manager list's release ids in `field` order, ascending.
async fn page(db: &Store, field: Fields) -> Vec<String> {
    listed(db, &sort(field, Direction::Ascending), BridgeStorageFilter::All, "").await
}

async fn count(db: &Store, filter: BridgeStorageFilter, search: &str) -> StorageCounts {
    subscribe_storage_count(db, filter, search)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

#[tokio::test]
async fn a_release_with_no_media_has_no_media_terms() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = test_records(&db);
    write_library(&records).await;
    let written = records.change_release_pressing_facts(RELEASE_EARLY, |facts| {
        facts.media =
            [Medium::Cd, Medium::Vinyl].map(|medium| MediaCount { medium, count: 1 }).to_vec();
    });
    assert!(written.await.unwrap());

    let read = listed_rows(&db, &by_title(), BridgeStorageFilter::All, "").await;
    let terms: Vec<_> = read
        .rows
        .iter()
        .map(|(row, _key)| (row.release.id.as_str(), row.release.media_terms.clone()))
        .collect();

    let two =
        [BridgeMedium::Cd, BridgeMedium::Vinyl].map(|medium| BridgeMediaCount { medium, count: 1 });
    assert_eq!(
        terms,
        [(RELEASE_EARLY, Some(bridge_media_terms(two.to_vec()))), (RELEASE_LATE, None)]
    );
}

#[tokio::test]
async fn the_storage_list_counts_and_sorts_by_files_as_they_change() {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = test_records(&db);
    write_library(&records).await;
    // The first release has two files, of 10 and 20 bytes; the second none.
    for file in [
        ("d3edb846-9b0b-4a64-b0f6-3f117b686bc0", RELEASE_EARLY, "cover.jpg", 10),
        ("161dd6f3-3bdd-4312-b5d3-8b9d83b53694", RELEASE_EARLY, "back.jpg", 20),
    ] {
        insert_file(&db, &tmp, file).await;
    }
    let ids = |ids: &[&str]| ids.iter().map(|id| id.to_string()).collect::<Vec<_>>();

    assert_eq!(count(&db, BridgeStorageFilter::All, "").await.rows, 2);
    assert_eq!(count(&db, BridgeStorageFilter::Local, "").await.rows, 2);
    assert_eq!(count(&db, BridgeStorageFilter::Remote, "").await.rows, 0);
    assert_eq!(count(&db, BridgeStorageFilter::All, "").await.total_size, 30);
    assert_eq!(page(&db, Fields::FileCount).await, ids(&[RELEASE_LATE, RELEASE_EARLY]));

    // The second release's import stages three files, of 1, 2 and 3 bytes.
    for file in [
        ("f5008044-8ffe-4227-bdc3-238f85a6a4a6", RELEASE_LATE, "one.jpg", 1),
        ("cda4c2ec-c6fa-422c-a224-d4f56ca5f3f3", RELEASE_LATE, "two.jpg", 2),
        ("4b6e1f0a-3c2d-4e5f-8a9b-0c1d2e3f4a5b", RELEASE_LATE, "three.jpg", 3),
    ] {
        insert_file(&db, &tmp, file).await;
    }
    assert_eq!(count(&db, BridgeStorageFilter::All, "").await.total_size, 36);
    assert_eq!(page(&db, Fields::FileCount).await, ids(&[RELEASE_EARLY, RELEASE_LATE]));
    assert_eq!(page(&db, Fields::TotalSize).await, ids(&[RELEASE_LATE, RELEASE_EARLY]));

    // Retitling the first album sorts its release after the second.
    records.rename_album_for_test(ALBUM_A, "Album Title C").await.unwrap();
    assert_eq!(page(&db, Fields::AlbumTitle).await, ids(&[RELEASE_LATE, RELEASE_EARLY]));

    delete_release(&records, RELEASE_EARLY).await;
    assert_eq!(count(&db, BridgeStorageFilter::All, "").await.rows, 1);
    assert_eq!(count(&db, BridgeStorageFilter::All, "").await.total_size, 6);
}

/// Whatever the list sorts by, whole or filtered, its window from a key or
/// from the top reads the index of that sort in order: the statement sorts
/// nothing. By storage, the releases whose originals this computer can't read
/// join the ones from the index, and the statement sorts only those and the
/// rows that it shows.
#[tokio::test]
async fn every_storage_sort_seeks_its_window_through_its_index() {
    use super::kept_window_reads::*;
    use super::top_reads::*;
    use super::window_reads::*;
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let windows: &[(PlanOf, &str)] = &[
        (AllWindowTitle::SQL, "title"),
        (AllWindowTitleBack::SQL, "title_back"),
        (AllWindowArtist::SQL, "artist"),
        (AllWindowArtistBack::SQL, "artist_back"),
        (AllWindowMedia::SQL, "media"),
        (AllWindowMediaBack::SQL, "media_back"),
        (AllWindowFiles::SQL, "files"),
        (AllWindowFilesBack::SQL, "files_back"),
        (AllWindowSize::SQL, "size"),
        (AllWindowSizeBack::SQL, "size_back"),
        (AllWindowStorage::SQL, "storage"),
        (AllWindowStorageBack::SQL, "storage_back"),
        (AllWindowAdded::SQL, "added"),
        (AllWindowAddedBack::SQL, "added_back"),
        (KeptWindowTitle::SQL, "stored_title"),
        (KeptWindowTitleBack::SQL, "stored_title_back"),
        (KeptWindowArtist::SQL, "stored_artist"),
        (KeptWindowArtistBack::SQL, "stored_artist_back"),
        (KeptWindowMedia::SQL, "stored_media"),
        (KeptWindowMediaBack::SQL, "stored_media_back"),
        (KeptWindowFiles::SQL, "stored_files"),
        (KeptWindowFilesBack::SQL, "stored_files_back"),
        (KeptWindowSize::SQL, "stored_size"),
        (KeptWindowSizeBack::SQL, "stored_size_back"),
        (KeptWindowStorage::SQL, "stored_storage"),
        (KeptWindowStorageBack::SQL, "stored_storage_back"),
        (KeptWindowAdded::SQL, "stored_added"),
        (KeptWindowAddedBack::SQL, "stored_added_back"),
        (AllTopTitle::SQL, "title"),
        (AllTopTitleBack::SQL, "title_back"),
        (AllTopArtist::SQL, "artist"),
        (AllTopArtistBack::SQL, "artist_back"),
        (AllTopMedia::SQL, "media"),
        (AllTopMediaBack::SQL, "media_back"),
        (AllTopFiles::SQL, "files"),
        (AllTopFilesBack::SQL, "files_back"),
        (AllTopSize::SQL, "size"),
        (AllTopSizeBack::SQL, "size_back"),
        (AllTopStorage::SQL, "storage"),
        (AllTopStorageBack::SQL, "storage_back"),
        (AllTopAdded::SQL, "added"),
        (AllTopAddedBack::SQL, "added_back"),
        (KeptTopTitle::SQL, "stored_title"),
        (KeptTopTitleBack::SQL, "stored_title_back"),
        (KeptTopArtist::SQL, "stored_artist"),
        (KeptTopArtistBack::SQL, "stored_artist_back"),
        (KeptTopMedia::SQL, "stored_media"),
        (KeptTopMediaBack::SQL, "stored_media_back"),
        (KeptTopFiles::SQL, "stored_files"),
        (KeptTopFilesBack::SQL, "stored_files_back"),
        (KeptTopSize::SQL, "stored_size"),
        (KeptTopSizeBack::SQL, "stored_size_back"),
        (KeptTopStorage::SQL, "stored_storage"),
        (KeptTopStorageBack::SQL, "stored_storage_back"),
        (KeptTopAdded::SQL, "stored_added"),
        (KeptTopAddedBack::SQL, "stored_added_back"),
    ];
    for &(plan_of, name) in windows {
        let steps = unbound_plan_steps(&db, plan_of).await;
        let index = format!("INDEX idx_release_listing_{name}");
        let reads_index = |step: &&PlanStep| {
            let read = &step.detail;
            read.strip_suffix(&index).is_some_and(|read| read.starts_with("SCAN listing USING "))
                || (read.starts_with("SEARCH listing USING ")
                    && read.contains(&format!("{index} (")))
        };
        let first = if name.contains("storage") {
            steps.iter().find(reads_index)
        } else {
            steps.iter().find(|step| step.own()).filter(reads_index)
        };
        let first = first.unwrap_or_else(|| panic!("{name}: {steps:?}"));
        let beside = steps.iter().filter(|step| step.parent == first.parent);
        assert!(
            !beside.into_iter().any(|step| step.detail.starts_with("USE TEMP B-TREE")),
            "{name}: {steps:?}"
        );
    }
}

/// A searched window, from a key or the top, count of rows before a key and
/// jump never scan the listing under any sort: they reach it by the albums the
/// search finds.
#[tokio::test]
async fn a_searched_storage_read_never_scans_the_listing() {
    use super::found_reads::*;
    use super::found_storage_reads::*;
    use bae_store::list_windows::SortValue;
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    for field in FIELDS {
        for (field, direction) in both_ways(field) {
            let sort =
                StorageList::new(&self::sort(field, direction), BridgeStorageFilter::All, "").lead;
            let key = || SortValue::Integer(0);
            let search = || Some("%".to_string());
            macro_rules! reads {
                ($window:ident, $top:ident, $before:ident, $key_at:ident) => {
                    [
                        sql_of(&$window {
                            sort,
                            search: search(),
                            stored: None,
                            limit: 5,
                            key_0: key(),
                            key_1: key(),
                            key_2: key(),
                            key_3: key(),
                        }),
                        sql_of(&$top { sort, search: search(), stored: None, limit: 5 }),
                        sql_of(&$before {
                            sort,
                            search: search(),
                            stored: None,
                            key_0: key(),
                            key_1: key(),
                            key_2: key(),
                            key_3: key(),
                        }),
                        sql_of(&$key_at { sort, search: search(), stored: None, position: 0 }),
                        FoundTotals::SQL,
                    ]
                };
            }
            let found = if sort.is_storage() {
                reads!(
                    FoundStorageWindowParams,
                    FoundStorageTopParams,
                    FoundStorageBeforeParams,
                    FoundStorageKeyAtParams
                )
            } else {
                reads!(FoundWindowParams, FoundTopParams, FoundBeforeParams, FoundKeyAtParams)
            };
            for plan_of in found {
                let steps = unbound_plan_steps(&db, plan_of).await;
                assert!(
                    steps.iter().any(|step| step.detail.starts_with("SEARCH listing "))
                        && !steps.iter().any(|step| {
                            step.detail == "SCAN listing"
                                || step.detail.starts_with("SCAN listing ")
                        }),
                    "{sort:?}: {steps:?}"
                );
            }
        }
    }
}

/// The count and size with no search read the stored totals alone: one row
/// by its key under Local or Remote, the table's two rows under All, and no
/// release's storage row.
#[tokio::test]
async fn the_totals_read_the_stored_totals_alone() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    assert_eq!(unbound_plan(&db, AllStorageTotals::SQL).await, vec!["SCAN held".to_string()]);
    assert_eq!(
        unbound_plan(&db, KeptStorageTotals::SQL).await,
        vec!["SEARCH held USING INTEGER PRIMARY KEY (rowid=?)".to_string()]
    );
}

/// A window of five rows that starts at `from`.
fn window_of_five_from(from: bae_store::list_windows::OrderKey) -> ListWindow {
    ListWindow { from: Some(from), limit: 5 }
}

/// For each sort, the statement compiled for it and the searched list's,
/// which take the sort as a choice, show the releases in one order, and
/// the rows before a key, the jump, a window from a key, a range and the
/// positions agree with it, whole, filtered and searched.
mod every_storage_read_agrees {
    use super::*;

    macro_rules! by {
        ($($name:ident: $field:ident $direction:ident),+ $(,)?) => {$(
            #[tokio::test]
            async fn $name() {
                let (db, _tmp) = library().await;
                agreed_order(&db, Fields::$field, Direction::$direction, &[150]).await;
            }
        )+};
    }

    by!(
        title: AlbumTitle Ascending,
        title_back: AlbumTitle Descending,
        artist: ArtistNames Ascending,
        artist_back: ArtistNames Descending,
        media: Media Ascending,
        media_back: Media Descending,
        files: FileCount Ascending,
        files_back: FileCount Descending,
        size: TotalSize Ascending,
        size_back: TotalSize Descending,
        storage: Storage Ascending,
        storage_back: Storage Descending,
        added: DateAdded Ascending,
        added_back: DateAdded Descending,
    );
}

#[tokio::test]
async fn a_list_with_no_release_has_no_key() {
    let (db, _tmp) = library().await;
    for (filter, search) in
        [(BridgeStorageFilter::Remote, ""), (BridgeStorageFilter::All, "nothing holds this")]
    {
        assert!(listed(&db, &by_title(), filter, search).await.is_empty());
        assert_eq!(storage_key_at(&db, &by_title(), filter, search, 0).await.unwrap(), None);
    }
}

/// The releases with an original that can't be read come first under the
/// Storage column, last when it descends, and each read of the list agrees on
/// that order, where the two lists meet too.
#[tokio::test]
async fn every_storage_read_puts_an_unread_original_with_the_failures() {
    let (db, _tmp) = library().await;
    let records = test_records(&db);
    let mut unread = Vec::new();
    for release in [41, 151, 262].map(bulk_library::release_id) {
        let files = records.get_files_for_release(&release).await.unwrap();
        unread.push(coven::UnavailableOriginal {
            path: release.clone().into(),
            problem: coven::OriginalProblem::Missing,
            files: vec![files.first().expect("the release has files").file],
        });
    }
    bae_records::UnavailableOriginalRows::new(db.clone()).record(&unread).await.unwrap();
    let mut lost: Vec<String> =
        unread.iter().map(|original| original.path.display().to_string()).collect();
    lost.sort();

    let first = agreed_order(&db, Fields::Storage, Direction::Ascending, &[1, 2, 3, 150]).await;
    let mut top = first[..3].to_vec();
    top.sort();
    assert_eq!(top, lost);
    let last =
        agreed_order(&db, Fields::Storage, Direction::Descending, &[150, 296, 297, 298]).await;
    let mut end = last[297..].to_vec();
    end.sort();
    assert_eq!(end, lost);
}

/// The order of the 300 releases of `db` by `field` in `direction`, once each
/// read of the list agrees on it, whole, filtered and searched, at each row of
/// `middles`.
async fn agreed_order(
    db: &Store,
    field: Fields,
    direction: Direction,
    middles: &[usize],
) -> Vec<String> {
    let sort = sort(field, direction);
    let all = listed(db, &sort, BridgeStorageFilter::All, "").await;
    assert_eq!(all.len(), 300, "{field:?} {direction:?}");
    // Every release of the library is local, and every title holds "album".
    for (filter, search) in [(BridgeStorageFilter::Local, ""), (BridgeStorageFilter::All, "album")]
    {
        let what = format!("{field:?} {direction:?} {filter:?} {search:?}");
        assert_eq!(listed(db, &sort, filter, search).await, all, "{what}");
    }
    for (filter, search) in [
        (BridgeStorageFilter::All, ""),
        (BridgeStorageFilter::Local, ""),
        (BridgeStorageFilter::All, "album"),
    ] {
        for &middle in middles {
            let what = format!("{field:?} {direction:?} {filter:?} {search:?} {middle}");
            let key = storage_key_at(db, &sort, filter, search, middle as u64)
                .await
                .unwrap()
                .expect("the list holds rows");
            let mut window =
                subscribe_storage_window(db, &sort, filter, search, window_of_five_from(key));
            let read = window.next_inline().await.unwrap().result.unwrap();
            assert_eq!(read.before.row, middle as u64, "{what}");
            assert_eq!(ids_of(&read), all[middle..(middle + 5).min(300)], "{what}");
            let (from, to) = (middle - 1, (middle + 20).min(299));
            let between =
                storage_ids_between(db, &sort, filter, search, &all[to], &all[from]).await.unwrap();
            assert_eq!(between, all[from..=to], "{what}");
            arrow_keys_agree(db, &sort, filter, search, &all, middle).await;
            let shown =
                storage_release_position(db, &sort, filter, search, &all[middle]).await.unwrap();
            assert_eq!(shown, Some(middle as u64), "{what}");
        }
        let what = format!("{field:?} {direction:?} {filter:?} {search:?}");
        let last = storage_key_at(db, &sort, filter, search, 10_000).await.unwrap();
        assert_eq!(last, storage_key_at(db, &sort, filter, search, 299).await.unwrap(), "{what}");
    }
    all
}

/// The arrow keys, alone and with Shift, move from the release at `middle` of
/// `all`, the order of the list, to the releases beside it.
async fn arrow_keys_agree(
    db: &Store,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
    all: &[String],
    middle: usize,
) {
    let what = format!("{sort:?} {filter:?} {search:?} {middle}");
    let (from, to) = (middle - 1, (middle + 20).min(299));
    let held = [all[middle].clone()];
    let several = [all[middle].clone(), all[from].clone()];
    // What the key moves from, the top of the window, whether it goes up, and
    // where it gets to.
    let presses: [(&[String], usize, bool, usize); 4] = [
        (&held, 0, false, middle + 1),
        (&held, 0, true, from),
        (&several, 0, false, middle + 1),
        (&[], middle, false, middle),
    ];
    for (releases, top, upward, next) in presses {
        let found = storage_release_beside(db, sort, filter, search, releases, top as u64, upward)
            .await
            .unwrap()
            .expect("the list shows a release there");
        assert_eq!(
            (&found.release_id, found.position),
            (&all[next], next as u64),
            "{what}: from {releases:?}, top {top}, upward {upward}"
        );
    }
    // Each Shift press starts its range at the release before the middle one.
    for (start, upward, next, left) in
        [(middle, false, middle + 1, None), (to, true, to - 1, Some(&all[to]))]
    {
        let press = format!("{what}: Shift from row {start}, anchor row {from}, upward {upward}");
        let releases = std::slice::from_ref(&all[start]);
        let anchor = Some(all[from].as_str());
        let found = storage_extend_beside(db, sort, filter, search, releases, anchor, 0, upward)
            .await
            .unwrap()
            .expect("the list shows a release there");
        assert_eq!(
            (&found.release.release_id, found.release.position),
            (&all[next], next as u64),
            "{press}"
        );
        assert_eq!(found.range, all[from..=next], "{press}");
        assert_eq!(found.left.as_ref(), left, "{press}");
    }
}

/// The count, the size and the list of a search under a filter agree: the
/// count is how many releases the list holds, the size is their files', for
/// a search found in titles, in the names the credits show, in a name a
/// credit prints, in titles and names at once, and in no text.
#[tokio::test]
async fn a_searched_count_and_list_find_the_same_releases() {
    let (db, _tmp) = library().await;
    // The first album's credit prints a name of its own.
    test_records(&db)
        .save_release_metadata_for_test(&bulk_library::release_id(0), |rows| {
            rows.album_people[0].credit = Some(bae_records::credits::OtherName::of("Printed Name"));
        })
        .await
        .unwrap();
    for text in ["album 1", "artist 0", "printed", "1", "nothing holds this"] {
        for filter in [BridgeStorageFilter::All, BridgeStorageFilter::Local] {
            let counted = count(&db, filter, text).await;
            let read = listed_rows(&db, &by_title(), filter, text).await;
            assert_eq!(counted.rows as usize, read.rows.len(), "{text:?} {filter:?}: count");
            assert_eq!(
                counted.total_size,
                read.rows.iter().map(|(row, _)| row.release.total_size).sum::<u64>(),
                "{text:?} {filter:?}: size"
            );
            assert_eq!(
                read.rows.is_empty(),
                text == "nothing holds this",
                "{text:?} {filter:?} finds {}",
                read.rows.len()
            );
        }
    }
}

/// A live Storage Manager search window that starts at a key holds what a
/// fresh read from that key holds. An album's new credit name brings the
/// album into the search above the window. The window still holds the same
/// rows, because it starts at the same key.
#[tokio::test]
async fn a_search_window_from_a_key_holds_its_rows_across_a_printed_name() {
    let (db, _tmp) = library().await;
    let records = test_records(&db);
    // The first artist's albums sort by its sort name from now on, filled in
    // by an edit of its release that credits it, picked, with one, so the name
    // its album's credit prints below changes only what the search finds.
    records
        .save_release_metadata_for_test(&bulk_library::release_id(0), |rows| {
            rows.credits[0].sort_name = Some("Artist 000000".to_string());
        })
        .await
        .unwrap();
    let sort = by_title();
    let all = BridgeStorageFilter::All;
    let from = storage_key_at(&db, &sort, all, "album 1", 10)
        .await
        .unwrap()
        .expect("the search finds more than ten releases");
    let fresh = |from: bae_store::list_windows::OrderKey| {
        let (db, sort) = (&db, &sort);
        async move {
            let mut query =
                subscribe_storage_window(db, sort, all, "album 1", window_of_five_from(from));
            ids_of(&query.next_inline().await.unwrap().result.unwrap())
        }
    };
    let mut live =
        subscribe_storage_window(&db, &sort, all, "album 1", window_of_five_from(from.clone()));
    let mut counted = subscribe_storage_count(&db, all, "album 1");
    let before = ids_of(&live.next_inline().await.unwrap().result.unwrap());
    let found = counted.next_inline().await.unwrap().unwrap();
    assert!(found.rows > 20, "the search finds {} releases", found.rows);
    assert_eq!(before.len(), 5);
    assert_eq!(before, fresh(from.clone()).await);

    records
        .save_release_metadata_for_test(&bulk_library::release_id(0), |rows| {
            rows.album_people[0].credit =
                Some(bae_records::credits::OtherName::of("Album 1 Artist"));
        })
        .await
        .unwrap();
    let counted = loop {
        let counted = counted.next_inline().await.unwrap().unwrap();
        if counted.rows != found.rows {
            break counted;
        }
    };
    assert_eq!(counted.rows, found.rows + 1, "the album printing the new name joins the list");
    // The window starts at the same key, so the rows it holds are the ones it
    // held, whichever position that key has now.
    assert_eq!(fresh(from).await, before);
}

#[tokio::test]
async fn storage_page_orders_album_aggregate_columns_inside_aggregates() {
    let (db, _tmp) = aggregate_db(bae_app_base::SCHEMA).await;
    let rows = listed_rows(&db, &by_title(), BridgeStorageFilter::All, "").await.rows;
    let (row, _key) = rows.first().expect("storage row");

    assert_eq!(
        row.album.artist_line.plain_text(),
        "Artist Name Primary, Artist Name First, Artist Name Second"
    );
    assert_eq!(row.album.primary_release_id, RELEASE_Z);
}

/// "A" sorts before "A & B", which sorts before "A & C", whatever the titles
/// say, in the storage table.
#[tokio::test]
async fn sorting_by_artist_compares_every_credit_in_order() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    bae_records::test_fixtures::credited_albums::credited_albums().write(&test_records(&db)).await;
    let rows = listed_rows(
        &db,
        &sort(Fields::ArtistNames, Direction::Ascending),
        BridgeStorageFilter::All,
        "",
    )
    .await
    .rows;
    let albums: Vec<&str> = rows.iter().map(|(row, _key)| row.album.id.as_str()).collect();
    assert_eq!(albums, [CREDITED_A, ALBUM_AB, ALBUM_AC, ALBUM_VARIOUS]);
}

/// A list shows an album's credits in order, and an album with none shows
/// an empty line.
#[tokio::test]
async fn the_storage_list_shows_credits_in_order_and_allows_none() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    bae_records::test_fixtures::credited_albums::albums_with_and_without_credits()
        .write(&test_records(&db))
        .await;
    let rows = listed_rows(&db, &by_title(), BridgeStorageFilter::All, "").await.rows;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].0.album.artist_line.plain_text(), "");
    assert_eq!(rows[1].0.album.artist_line.plain_text(), "Artist Name First, Artist Name Second");
}

/// A range selected with Shift and Select All take their releases from SQL:
/// every release the list shows from one release to another, both included,
/// in the list's order whichever end comes first, the one it holds when it
/// holds only one end, and every release it shows.
#[tokio::test]
async fn the_storage_list_answers_the_releases_between_two_and_all_of_them() {
    let (db, _tmp) = LIBRARY.seeded_copy(6).await;
    let all = page(&db, Fields::AlbumTitle).await;
    assert_eq!(all.len(), 6);
    let sort = by_title();
    let between = |from: &str, to: &str| {
        let (db, sort, from, to) = (db.clone(), sort, from.to_string(), to.to_string());
        async move {
            storage_ids_between(&db, &sort, BridgeStorageFilter::All, "", &from, &to).await.unwrap()
        }
    };
    assert_eq!(between(&all[1], &all[4]).await, all[1..=4]);
    assert_eq!(between(&all[4], &all[1]).await, all[1..=4]);
    assert_eq!(between(&all[2], "no-such-release").await, all[2..=2]);
    assert!(between("no-such-release", "nor-this-one").await.is_empty());

    let mut every = storage_ids(&db, BridgeStorageFilter::All, "").await.unwrap();
    every.sort();
    let mut shown = all.clone();
    shown.sort();
    assert_eq!(every, shown);
}

/// A Storage Manager window that holds as many rows as its limit reruns for
/// a release that sorts at or before its last row, and not for one that
/// sorts after it, whether or not a search narrows the list.
#[tokio::test]
async fn a_release_after_a_full_storage_window_reruns_nothing() {
    use bae_records::test_fixtures::library::RecordsFixture;
    for search in ["", "album"] {
        let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
        let album = |at: u32| format!("7c4d2e6a-8b0f-4a2c-9d3e-5f7a9b1c3d{at:02}");
        let release = |at: u32| format!("7c4d2e6a-8b0f-4a2c-9d3e-5f7a9b1c3e{at:02}");
        let mut fixture = RecordsFixture::new();
        for (at, title) in [(0, "Album B"), (1, "Album C"), (2, "Album D")] {
            fixture = fixture.album(&album(at), title, None, &[]).release(&album(at), &release(at));
        }
        fixture.write(&test_records(&db)).await;
        // Album B and Album C.
        let mut live = subscribe_storage_window(
            &db,
            &by_title(),
            BridgeStorageFilter::All,
            search,
            ListWindow::top(2),
        );
        live.next_inline().await.expect("the query stays open").result.unwrap();

        // A second release of Album D, which changes what no search finds.
        RecordsFixture::new().release(&album(2), &release(3)).write(&test_records(&db)).await;
        assert!(!live.is_marked_for_rerun(), "{search:?}: Album D sorts after the last row");

        RecordsFixture::new()
            .album(&album(4), "Album A", None, &[])
            .release(&album(4), &release(4))
            .write(&test_records(&db))
            .await;
        assert!(live.is_marked_for_rerun(), "{search:?}: Album A sorts first");
    }
}

/// A window from the top holds the list's first rows under every sort, whole,
/// filtered and narrowed by a search.
#[tokio::test]
async fn every_storage_sorts_window_from_the_top_holds_its_first_rows() {
    let (db, _tmp) = library().await;
    db.read(|sql| {
        for (field, direction) in FIELDS.into_iter().flat_map(both_ways) {
            let criterion = sort(field, direction);
            for (filter, search) in [
                (BridgeStorageFilter::All, ""),
                (BridgeStorageFilter::Local, ""),
                (BridgeStorageFilter::All, "album"),
            ] {
                let list = StorageList::new(&criterion, filter, search);
                let what = format!("{criterion:?} {filter:?} {search:?}");
                let limit = 20;
                let first = storage_key_at_on(&sql, &list, 0)?
                    .unwrap_or_else(|| panic!("{what}: the list has rows"));
                let top = storage_window_on(&sql, &list, &ListWindow::top(limit))?;
                let from_first =
                    storage_window_on(&sql, &list, &ListWindow { from: Some(first), limit })?;
                let keys = |read: &WindowRead<BridgeStorageRow>| {
                    read.rows.iter().map(|(_, key)| key.clone()).collect::<Vec<_>>()
                };
                assert!(!top.rows.is_empty(), "{what}: the window from the top holds no rows");
                assert_eq!(keys(&top), keys(&from_first), "{what}");
            }
        }
        Ok(())
    })
    .await
    .unwrap();
}

/// The scope of a list that no search narrows keeps releases by `stored` alone.
#[test]
fn a_blank_search_narrows_nothing() {
    assert_eq!(StorageScope::new(BridgeStorageFilter::All, "  "), StorageScope::All);
    assert_eq!(StorageScope::new(BridgeStorageFilter::Local, ""), StorageScope::Kept(0));
    assert_eq!(StorageScope::new(BridgeStorageFilter::Remote, ""), StorageScope::Kept(1));
}
