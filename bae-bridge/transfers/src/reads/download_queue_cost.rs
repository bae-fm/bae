//! What one window of the download queue costs to read, at the top, the
//! middle and the end of a queue of 20,000, 50,000 and 100,000 entries.
//! `tests/measure.rs` runs this measurement.

use super::{
    download_key_at, download_key_at_on, download_window_of, download_window_read,
    downloads_before_read, subscribe_download_window,
};
use crate::types::BridgeDownloadState;
use bae_app_base::test_libraries::insert_local_release_with_files;
use bae_records::test_fixtures::{bulk_library, test_records};
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::window_cost::*;
use bae_store::{ListWindow, Store};
use bae_util::test_files::TestFolder;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;

/// Bumped when `seed` writes different rows, so the kept seeds are made
/// again.
const SEED_VERSION: u32 = 4;

/// Releases `start..end` of the records' [`bulk_library`], a download
/// that failed for each: of one file that each part of the seed puts in the
/// library, as the bulk library's releases have no files. The library has no
/// storage set up, so coven fails each download as it reaches it, in order, and
/// then leaves them all alone.
fn seed<'a>(
    store: &'a Store,
    _originals: &'a Path,
    start: u64,
    end: u64,
) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
    Box::pin(async move {
        let records = test_records(store);
        let files: [(&str, &[u8]); 1] = [("a.flac", b"a")];
        let folder = TestFolder::new();
        let stored =
            insert_local_release_with_files(&records, &folder, "stored", "Album Title", &files)
                .await;
        let file = records.get_files_for_release(&stored.id).await.unwrap()[0].file;
        store
            .write(move |sql| {
                bulk_library::insert_on(&sql, start, end)?;
                let releases: Vec<String> = (start..end).map(bulk_library::release_id).collect();
                bae_transfers::queue_pins_of_file_on(&sql, &releases, file)?;
                Ok::<(), bae_records::IdentityWriteError>(())
            })
            .await
            .unwrap();
        let last = download_key_at(store, end - 1).await.unwrap();
        let mut last = subscribe_download_window(store, ListWindow { from: last, limit: 1 });
        loop {
            let read = last.next_inline().await.expect("the query stays open").result.unwrap();
            if matches!(read.rows[0].0.state, BridgeDownloadState::Failed { .. }) {
                break;
            }
        }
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
            "failed",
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
