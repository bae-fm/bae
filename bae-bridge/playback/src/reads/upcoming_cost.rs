//! What one window of the playback queue's upcoming tracks costs to read, at
//! the top, the middle and the end of lanes of 20,000, 50,000 and 100,000
//! tracks. `tests/measure.rs` runs this measurement.

use super::upcoming_key_at_on;
use bae_records::test_fixtures::bulk_library;
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::window_cost::{median, offsets, report, SIZES};

/// Times a jump to each measured offset of a lane of each of [`SIZES`].
pub async fn window_cost() {
    let seeds = KeptSeeds {
        schema: bae_app_base::SCHEMA,
        version: 2,
        sizes: &SIZES,
        seed: |store, _, start, end| {
            Box::pin(async move {
                store
                    .write(move |sql| {
                        bulk_library::insert_on(&sql, start, end)?;
                        let tracks: Vec<_> = (start..end).map(bulk_library::track_id).collect();
                        bae_playback::tables::fill_context_lane_on(&sql, start, &tracks)?;
                        Ok::<(), bae_records::IdentityWriteError>(())
                    })
                    .await
                    .unwrap()
            })
        },
        seed_name: concat!(module_path!(), "::window_cost"),
    };
    for n in SIZES {
        let (store, _home) = seeds.seeded_copy(n).await;
        for (at, offset) in offsets(n) {
            let timing = median(&store, move |sql| {
                Ok(usize::from(upcoming_key_at_on(sql, false, offset)?.is_some()))
            })
            .await;
            report("queue_upcoming", "lane", "jump", at, offset, n, timing);
        }
    }
}
