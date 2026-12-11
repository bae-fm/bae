//! What crosses the views: an album's credits are one ordered list
//! (`album_people` from position 0) that every reader of an album's artists
//! reads whole, and the paged lists' windows read from a row beside them. The
//! list-window helpers here serve every list's tests.

use crate::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::query_plan::PlanStep;
use bae_store::test_fixtures::temp_db;

const PERSON_A: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a01";
const PERSON_B: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a02";
const PERSON_C: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a03";
const ARTIST_VARIOUS: &str = "3d0f8a52-6c1e-4b8e-9a51-0f6f1e2c7a04";
const ALBUM_A: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f01";
const ALBUM_AB: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f02";
const ALBUM_AC: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f03";
const ALBUM_VARIOUS: &str = "5a7c2e10-91b3-4f6d-8e2a-1c0b9d8e7f04";

/// Artists A, B, C and Various Artists, and four albums: "Third" credited to
/// A alone, "First" to A then B, "Second" to A then C (titles that do not
/// sort the albums the way their credits do), and a compilation credited to
/// Various Artists whose one track carries its own credit, C, and whose other
/// track has none. Each album holds one release.
async fn credited_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = temp_db(crate::TEST_SCHEMA).await;
    let compilation_release = "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e04";
    let track_credited = "d4b6f8a0-1c3e-4a5c-9e1a-3c5e7a9c1e01";
    RecordsFixture::new()
        .artist(PERSON_A, "Artist A")
        .artist(PERSON_B, "Artist B")
        .artist(PERSON_C, "Artist C")
        .artist(ARTIST_VARIOUS, "Various Artists")
        .album(ALBUM_A, "Third", None, &[PERSON_A])
        .album(ALBUM_AB, "First", None, &[PERSON_A, PERSON_B])
        .album(ALBUM_AC, "Second", None, &[PERSON_A, PERSON_C])
        .album(ALBUM_VARIOUS, "Compilation", None, &[ARTIST_VARIOUS])
        .compilation(ALBUM_VARIOUS)
        .release(ALBUM_A, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e01")
        .release(ALBUM_AB, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e02")
        .release(ALBUM_AC, "9e2d4c6b-8a0f-4e1d-b3c5-7a9b1d3f5e03")
        .release(ALBUM_VARIOUS, compilation_release)
        .tracks(
            compilation_release,
            &[
                (track_credited, "Track Credited"),
                ("d4b6f8a0-1c3e-4a5c-9e1a-3c5e7a9c1e02", "Track Uncredited"),
            ],
        )
        .track_credits(track_credited, &[PERSON_C])
        .write(&test_records(&db))
        .await;
    (db, dir)
}

#[tokio::test]
async fn an_album_is_found_by_any_of_its_credits() {
    let (db, _dir) = credited_library().await;

    let results = LibraryViews::new(db.clone()).search_rows("Artist B", 10).await.unwrap();

    let albums: Vec<(&str, String)> = results
        .albums
        .iter()
        .map(|album| (album.id.as_str(), album.artist_line.plain_text()))
        .collect();
    assert_eq!(albums, [(ALBUM_AB, "Artist A, Artist B".to_string())]);
}

#[tokio::test]
async fn a_track_search_row_names_its_own_credits_else_its_albums() {
    let (db, _dir) = credited_library().await;

    let results = LibraryViews::new(db.clone()).search_rows("Track", 10).await.unwrap();

    let tracks: Vec<(&str, String)> = results
        .tracks
        .iter()
        .map(|track| (track.display.title.as_str(), track.display.artist_line.plain_text()))
        .collect();
    assert_eq!(
        tracks,
        [
            ("Track Credited", "Artist C".to_string()),
            ("Track Uncredited", "Various Artists".to_string()),
        ]
    );
}

/// "A" sorts before "A & B", which sorts before "A & C", whatever the titles
/// say, in the storage table and in the album grid alike.
#[tokio::test]
async fn sorting_by_artist_compares_every_credit_in_order() {
    let (db, _dir) = credited_library().await;

    let storage = LibraryViews::new(db.clone())
        .get_storage_page(
            &StorageSortCriterion {
                field: StorageSortField::ArtistNames,
                direction: SortDirection::Ascending,
            },
            StorageFilter::All,
            0,
            10,
        )
        .await
        .unwrap();
    let grid = LibraryViews::new(db.clone())
        .get_album_page(
            &[AlbumSortCriterion {
                field: AlbumSortField::Artist,
                direction: SortDirection::Ascending,
            }],
            0,
            10,
        )
        .await
        .unwrap();

    let expected = [ALBUM_A, ALBUM_AB, ALBUM_AC, ALBUM_VARIOUS];
    assert_eq!(storage.rows.iter().map(|row| row.album.id.as_str()).collect::<Vec<_>>(), expected);
    assert_eq!(grid.iter().map(|album| album.id.as_str()).collect::<Vec<_>>(), expected);
}

/// Whether `step` sorts rows for an ORDER BY.
fn sorts_for_order_by(step: &PlanStep) -> bool {
    step.detail.starts_with("USE TEMP B-TREE FOR") && step.detail.ends_with("ORDER BY")
}

/// Whether `steps` sort for an ORDER BY at any level of the statement,
/// subqueries included.
pub(super) fn sorts_at_any_level(steps: &[PlanStep]) -> bool {
    steps.iter().any(sorts_for_order_by)
}

/// A library of 300 albums, each with an artist, a release, files and a
/// work, every release queued to download and every track in the lane.
pub(super) async fn library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    window_cost::seed(&db, &tmp.path().join("originals"), 0, 300).await;
    (db, tmp)
}

/// Where core places the album `album_id`'s card under `sort`, as the
/// grid's live read of it first answers.
pub(super) async fn place_of(
    views: &LibraryViews,
    sort: &[AlbumSortCriterion],
    album_id: &str,
    group_by_artist: bool,
    section: Option<&str>,
) -> Option<crate::album::AlbumPlace> {
    views
        .subscribe_album_place(sort, album_id, group_by_artist, section)
        .next_inline()
        .await
        .expect("the place's read stays open")
        .unwrap()
}

pub(super) fn both_ways<F: Copy>(field: F) -> [(F, SortDirection); 2] {
    [(field, SortDirection::Ascending), (field, SortDirection::Descending)]
}

#[tokio::test]
async fn album_and_storage_pages_list_credits_in_order_and_allow_none() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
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

    let album_sort =
        [AlbumSortCriterion { field: AlbumSortField::Title, direction: SortDirection::Ascending }];
    let albums =
        crate::LibraryViews::new(db.clone()).get_album_page(&album_sort, 0, 10).await.unwrap();
    assert_eq!(albums.len(), 2);
    assert_eq!(albums[0].artist_line.plain_text(), "");
    assert_eq!(albums[1].artist_line.plain_text(), "Artist Name First, Artist Name Second");

    let storage_sort = StorageSortCriterion {
        field: StorageSortField::AlbumTitle,
        direction: SortDirection::Ascending,
    };
    let rows = crate::LibraryViews::new(db.clone())
        .get_storage_page(&storage_sort, StorageFilter::All, 0, 10)
        .await
        .unwrap()
        .rows;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].album.artist_line.plain_text(), "");
    assert_eq!(rows[1].album.artist_line.plain_text(), "Artist Name First, Artist Name Second");
}

/// What one window of each paged list costs to read, at the top, the middle
/// and the end of the list, at 20,000, 50,000 and 100,000 rows: reached by a
/// jump, which reads it by its offset, and by scrolling, which reads it from
/// the row beside it: the row after the window at the top,
/// and the row before it lower down. Each window is read by the reads its live
/// query runs, its rows decoded as that query decodes them. At 100,000 rows
/// the Storage Manager list is also measured narrowed by a search that finds
/// nearly every release and by one that finds few. A measurement, not
/// a check: run it in release with
///
/// ```sh
/// scripts/cargo.sh test --release -p bae-views --features test-utils --lib -- \
///     window_cost --ignored --nocapture --test-threads 1
/// ```
mod window_cost {
    use bae_records::test_fixtures::bulk_library;
    use bae_store::test_fixtures::kept_store::KeptSeeds;
    use bae_store::test_fixtures::window_cost::*;

    use crate::*;

    /// Bumped when `seed` writes different rows, so the kept seeds are made
    /// again.
    const SEED_VERSION: u32 = 1;

    /// The kept seeds of `SIZES`: each size is a copy of the one before,
    /// grown to its size, so the 100,000 seed holds the rows of the 20,000
    /// and 50,000 ones.
    const SEEDS: KeptSeeds = KeptSeeds {
        schema: TEST_SCHEMA,
        version: SEED_VERSION,
        sizes: &SIZES,
        seed: |store, originals, start, end| Box::pin(seed(store, originals, start, end)),
    };

    async fn seeded_copy(n: u64) -> (Store, bae_util::test_files::TestFolder) {
        SEEDS.seeded_copy(n).await
    }

    async fn measure_albums(db: &Store, n: u64) {
        let mut sorts: Vec<(String, Vec<AlbumSortCriterion>)> =
            vec![("default".into(), Vec::new())];
        for field in [
            AlbumSortField::Title,
            AlbumSortField::Artist,
            AlbumSortField::Year,
            AlbumSortField::DateAdded,
        ] {
            for (field, direction) in both_ways(field) {
                sorts.push((
                    format!("{field:?}_{direction:?}"),
                    vec![AlbumSortCriterion { field, direction }],
                ));
            }
        }
        // Every field stacked behind one that many albums tie on.
        sorts.push((
            "Year_stacked".into(),
            [
                (AlbumSortField::Year, SortDirection::Ascending),
                (AlbumSortField::Artist, SortDirection::Descending),
                (AlbumSortField::Title, SortDirection::Ascending),
                (AlbumSortField::DateAdded, SortDirection::Descending),
            ]
            .map(|(field, direction)| AlbumSortCriterion { field, direction })
            .into(),
        ));
        for (group_by_artist, list) in [(false, "albums"), (true, "albums_by_artist")] {
            for (name, sort) in &sorts {
                let order = crate::album::AlbumOrder::new(sort, group_by_artist);
                measure_reads(
                    db,
                    list,
                    name,
                    n,
                    move |sql, position| crate::album::album_key_at_on(sql, &order, position),
                    move |sql, window| {
                        Ok(sql.reads(&crate::album::album_window_read(&order, window)?)?.len())
                    },
                    move |sql, key| crate::album::albums_before_on(sql, &order, key),
                )
                .await;
            }
        }
    }

    async fn measure_storage_list(
        db: &Store,
        list: &str,
        name: &str,
        n: u64,
        sort: &StorageSortCriterion,
        filter: StorageFilter,
        search: &str,
    ) {
        let order = crate::storage::StorageList::new(sort, filter, search);
        let (jumped, windowed, counted) = (order.clone(), order.clone(), order);
        measure_reads(
            db,
            list,
            name,
            n,
            move |sql, position| crate::storage::storage_key_at_on(sql, &jumped, position),
            move |sql, window| {
                Ok(crate::storage::storage_window_on(sql, &windowed, window)?.rows.len())
            },
            move |sql, key| crate::storage::storage_rows_before_on(sql, &counted, key),
        )
        .await;
    }

    async fn measure_storage(db: &Store, n: u64) {
        for filter in [StorageFilter::All, StorageFilter::Local] {
            for field in [
                StorageSortField::AlbumTitle,
                StorageSortField::ArtistNames,
                StorageSortField::Media,
                StorageSortField::FileCount,
                StorageSortField::TotalSize,
                StorageSortField::Storage,
                StorageSortField::DateAdded,
            ] {
                for (field, direction) in both_ways(field) {
                    let sort = StorageSortCriterion { field, direction };
                    let name = format!("{filter:?}_{field:?}_{direction:?}");
                    measure_storage_list(db, "storage", &name, n, &sort, filter, "").await;
                }
            }
        }
    }

    /// What a search narrowing the Storage Manager list costs: counting what it
    /// finds, and each read of the narrowed list. `album` is in every title;
    /// `album 123` is in about one title in a thousand.
    async fn measure_storage_search(db: &Store, n: u64) {
        for (name, text) in [("broad", "album"), ("rare", "album 123")] {
            let scope = crate::storage::StorageScope::new(StorageFilter::All, text);
            let counted = scope.clone();
            let timing = median(db, move |sql| {
                let (count, _) = crate::storage::storage_counts_on(sql, &counted)?;
                Ok(count as usize)
            })
            .await;
            report("storage_search", name, "count", "all", 0, n, timing);
            let found = db
                .read(move |sql| Ok(crate::storage::storage_counts_on(&sql, &scope)?.0))
                .await
                .unwrap();
            for (field, direction) in [
                (StorageSortField::AlbumTitle, SortDirection::Ascending),
                (StorageSortField::AlbumTitle, SortDirection::Descending),
                (StorageSortField::DateAdded, SortDirection::Descending),
                (StorageSortField::Storage, SortDirection::Ascending),
            ] {
                let sort = StorageSortCriterion { field, direction };
                let name = format!("{name}_{field:?}_{direction:?}");
                let filter = StorageFilter::All;
                measure_storage_list(db, "storage_search", &name, found, &sort, filter, text).await;
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "measurement: run in release with --ignored --nocapture"]
    async fn window_cost() {
        for n in SIZES {
            let (db, _copy) = seeded_copy(n).await;
            let db = &db;
            measure_albums(db, n).await;
            measure_storage(db, n).await;
            if n == 100_000 {
                measure_storage_search(db, n).await;
            }
            measure_downloads(db, n).await;
            bae_playback::tables::window_cost::measure_playback_queue(db, n).await;
        }
    }

    /// Rows `start..end` of every table the lists read: the records'
    /// [`bulk_library`] rows, a download queued for each release and each track
    /// in the context lane, then each release's zero to three files, staged on
    /// this device only from originals under `originals`, one original for
    /// each size, which every file of that size names.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: seeds the kept originals under target/bench-seed, files no library holds"
    )]
    pub(crate) async fn seed(db: &Store, originals: &std::path::Path, start: u64, end: u64) {
        let records = bae_records::test_fixtures::test_records(db);
        db.write(move |sql| {
            bulk_library::insert_on(&sql, start, end)?;
            let releases: Vec<String> = (start..end).map(bulk_library::release_id).collect();
            bae_transfers::tables::bulk::queue_downloads_on(&sql, start, &releases)?;
            let tracks: Vec<String> = (start..end).map(bulk_library::track_id).collect();
            bae_playback::tables::fill_context_lane_on(&sql, start, &tracks)?;
            Ok::<(), bae_records::IdentityWriteError>(())
        })
        .await
        .unwrap();
        std::fs::create_dir_all(originals).unwrap();
        let mut files = Vec::new();
        for i in start..end {
            let created = bulk_library::created_at(i);
            for j in 0..i % 4 {
                let size = 1000 + (i * 7 + j) % 50_000;
                let original = originals.join(format!("{size}.bin"));
                if !original.exists() {
                    std::fs::File::create_new(&original).unwrap().set_len(size).unwrap();
                }
                files.push((
                    NewReleaseFile {
                        id: bulk_library::file_id(i, j),
                        release_id: bulk_library::release_id(i),
                        original_filename: format!("{j:02}.flac"),
                        content_type: bae_util::content_type::ContentType::Flac,
                        role: bae_records::ReleaseFileRole::Other,
                        source_audio: None,
                        created_at: created,
                    },
                    original,
                ));
            }
        }
        records.insert_files_for_test(files).await.unwrap();
    }

    /// What the downloads list's reads cost.
    async fn measure_downloads(db: &Store, n: u64) {
        measure_reads(
            db,
            "downloads",
            "queued",
            n,
            bae_transfers::download_list::download_key_at_on,
            |sql, window| {
                Ok(bae_transfers::download_list::download_window_on(sql, window)?.rows.len())
            },
            bae_transfers::download_list::downloads_before_on,
        )
        .await;
    }
}

/// Coven applies a write's rows parents first, so a row is never there before
/// a row it references and no trigger of the views waits for a parent: none
/// gives an arriving artist the listing row or the album refresh that links
/// to it made earlier, or an arriving track the rewrite of a release whose
/// links came first.
#[tokio::test]
async fn no_trigger_of_the_views_waits_for_a_parent_row() {
    let waiting: Vec<String> =
        bae_store::test_fixtures::schema_checks::tables_and_triggers(crate::TEST_SCHEMA)
            .into_iter()
            .filter(|name| {
                ["artist_listing_added", "album_credit_shown_added", "track_added"]
                    .contains(&name.as_str())
            })
            .collect();
    assert!(waiting.is_empty(), "triggers waiting for a parent: {waiting:?}");
}
