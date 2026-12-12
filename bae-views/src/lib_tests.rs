//! What crosses the views: an album's credits are one ordered list
//! (`album_people` from position 0) that every reader of an album's artists
//! reads whole, and the paged lists' windows read from a row beside them. The
//! list-window helpers here serve every list's tests.

use crate::*;
use bae_records::test_fixtures::credited_albums::ALBUM_AB;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::query_plan::PlanStep;
use bae_store::test_fixtures::temp_db;

/// The albums of [`bae_records::test_fixtures::credited_albums`] in a library.
async fn credited_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = temp_db(crate::TEST_SCHEMA).await;
    bae_records::test_fixtures::credited_albums::credited_albums().write(&test_records(&db)).await;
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

/// What one window of each paged list costs to read, at the top, the middle
/// and the end of the list, at 20,000, 50,000 and 100,000 rows: reached by a
/// jump, which reads it by its offset, and by scrolling, which reads it from
/// the row beside it: the row after the window at the top,
/// and the row before it lower down. Each window is read by the reads its live
/// query runs, its rows decoded as that query decodes them. A measurement, not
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

    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "measurement: run in release with --ignored --nocapture"]
    async fn window_cost() {
        for n in SIZES {
            let (db, _copy) = seeded_copy(n).await;
            let db = &db;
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
