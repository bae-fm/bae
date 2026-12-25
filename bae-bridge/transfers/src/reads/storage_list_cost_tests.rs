//! What the Storage Manager list's reads cost: one window of the list at its
//! top, its middle and its end, at 20,000, 50,000 and 100,000 releases,
//! reached by a jump and by scrolling, and, at 100,000, narrowed by a search
//! that finds nearly every release and by one that finds few. A measurement,
//! not a check: run it in release with
//!
//! ```sh
//! builds bazel test -c opt //bae-bridge/transfers:unit_tests \
//!   --test_arg=storage_list_cost --test_arg=--ignored --test_arg=--nocapture \
//!   --test_arg=--test-threads=1 \
//!   --test_output=all --nocache_test_results --test_timeout=1800
//! ```

use super::order::{StorageList, StorageScope};
use super::*;
use crate::types::BridgeStorageSortField;
use bae_bridge_shared::BridgeSortDirection;
use bae_records::test_fixtures::bulk_library;
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::window_cost::{measure_reads, median, report, SIZES};

/// Bumped when `seed` writes different rows, so the kept seeds are made again.
const SEED_VERSION: u32 = 1;

/// The kept seeds of `SIZES`: each size is a copy of the one before, grown to
/// its size.
static SEEDS: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: SEED_VERSION,
    sizes: &SIZES,
    seed: |store, originals, start, end| Box::pin(seed(store, originals, start, end)),
    seed_name: SEED_NAME,
};

/// The name of [`seed`] in a [`KeptSeeds`].
pub(super) const SEED_NAME: &str = concat!(module_path!(), "::seed");

/// Rows `start..end` of the tables the list reads: the records'
/// [`bulk_library`] rows, then each release's zero to three files, staged on
/// this device only from originals under `originals`, one original for each
/// size, which every file of that size names.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: seeds the kept originals under target/bench-seed, files no library holds"
)]
pub(super) async fn seed(db: &Store, originals: &std::path::Path, start: u64, end: u64) {
    let records = bae_records::test_fixtures::test_records(db);
    db.write(move |sql| {
        bulk_library::insert_on(&sql, start, end)?;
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
                bae_records::NewReleaseFile {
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

/// Time the reads of the Storage Manager list under `sort`, `filter` and
/// `search`, which holds `n` releases.
async fn measure_storage_list(
    db: &Store,
    list: &str,
    name: &str,
    n: u64,
    sort: &BridgeStorageSort,
    filter: BridgeStorageFilter,
    search: &str,
) {
    let order = StorageList::new(sort, filter, search);
    let (jumped, windowed, counted) = (order.clone(), order.clone(), order);
    measure_reads(
        db,
        list,
        name,
        n,
        move |sql, position| storage_key_at_on(sql, &jumped, position),
        move |sql, window| Ok(storage_window_on(sql, &windowed, window)?.rows.len()),
        move |sql, key| storage_rows_before_on(sql, &counted, key),
    )
    .await;
}

async fn measure_storage(db: &Store, n: u64) {
    for filter in [BridgeStorageFilter::All, BridgeStorageFilter::Local] {
        for field in [
            BridgeStorageSortField::AlbumTitle,
            BridgeStorageSortField::ArtistNames,
            BridgeStorageSortField::Media,
            BridgeStorageSortField::FileCount,
            BridgeStorageSortField::TotalSize,
            BridgeStorageSortField::Storage,
            BridgeStorageSortField::DateAdded,
        ] {
            for (field, direction) in storage_both_ways(field) {
                let sort = BridgeStorageSort { field, direction };
                let name = format!("{filter:?}_{field:?}_{direction:?}");
                measure_storage_list(db, "storage", &name, n, &sort, filter, "").await;
            }
        }
    }
}

fn storage_both_ways(
    field: BridgeStorageSortField,
) -> [(BridgeStorageSortField, BridgeSortDirection); 2] {
    [(field, BridgeSortDirection::Ascending), (field, BridgeSortDirection::Descending)]
}

/// What a search narrowing the Storage Manager list costs: counting what it
/// finds, and each read of the narrowed list. `album` is in every title;
/// `album 123` is in about one title in a thousand.
async fn measure_storage_search(db: &Store, n: u64) {
    for (name, text) in [("broad", "album"), ("rare", "album 123")] {
        let scope = StorageScope::new(BridgeStorageFilter::All, text);
        let counted = scope.clone();
        let timing = median(db, move |sql| {
            let (count, _) = storage_counts_on(sql, &counted)?;
            Ok(count as usize)
        })
        .await;
        report("storage_search", name, "count", "all", 0, n, timing);
        let found = db.read(move |sql| Ok(storage_counts_on(&sql, &scope)?.0)).await.unwrap();
        for (field, direction) in [
            (BridgeStorageSortField::AlbumTitle, BridgeSortDirection::Ascending),
            (BridgeStorageSortField::AlbumTitle, BridgeSortDirection::Descending),
            (BridgeStorageSortField::DateAdded, BridgeSortDirection::Descending),
            (BridgeStorageSortField::Storage, BridgeSortDirection::Ascending),
        ] {
            let sort = BridgeStorageSort { field, direction };
            let name = format!("{name}_{field:?}_{direction:?}");
            let filter = BridgeStorageFilter::All;
            measure_storage_list(db, "storage_search", &name, found, &sort, filter, text).await;
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "measurement: run in release with --ignored --nocapture"]
async fn storage_list_cost() {
    for n in SIZES {
        let (db, _copy) = SEEDS.seeded_copy(n).await;
        measure_storage(&db, n).await;
        if n == 100_000 {
            measure_storage_search(&db, n).await;
        }
    }
}
