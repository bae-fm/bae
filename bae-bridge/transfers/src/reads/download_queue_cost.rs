//! What one window of the download queue costs to read, at the top, the
//! middle and the end of a queue of 20,000, 50,000 and 100,000 entries.
//! `tests/measure.rs` runs this measurement.

use super::{download_key_at_on, download_window_of, download_window_read, downloads_before_read};
use bae_records::test_fixtures::bulk_library;
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::window_cost::*;
use bae_store::Store;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;

/// Bumped when `seed` writes different rows, so the kept seeds are made
/// again.
const SEED_VERSION: u32 = 1;

/// Releases `start..end` of the records' [`bulk_library`], a download
/// queued for each.
fn seed<'a>(
    store: &'a Store,
    _originals: &'a Path,
    start: u64,
    end: u64,
) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
    Box::pin(async move {
        store
            .write(move |sql| {
                bulk_library::insert_on(&sql, start, end)?;
                let releases: Vec<String> = (start..end).map(bulk_library::release_id).collect();
                bae_transfers::tables::bulk::queue_downloads_on(&sql, start, &releases)?;
                Ok::<(), bae_records::IdentityWriteError>(())
            })
            .await
            .unwrap();
    })
}

static SEEDS: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: SEED_VERSION,
    sizes: &SIZES,
    seed,
    seed_name: concat!(module_path!(), "::seed"),
};

/// Measures the window of a queue of each of [`SIZES`].
pub async fn window_cost() {
    for n in SIZES {
        let (db, _tmp) = SEEDS.seeded_copy(n).await;
        measure_reads(
            &db,
            "downloads",
            "queued",
            n,
            download_key_at_on,
            |sql, window| {
                let rows = sql.reads(&download_window_read(window)?)?;
                Ok(download_window_of(window, rows)?.rows.len())
            },
            |sql, key| {
                let counted = sql.reads(&downloads_before_read(key)?)?;
                bae_store::exactly_one::<coven::ReadAs<u64>, _>(counted)
            },
        )
        .await;
    }
}
