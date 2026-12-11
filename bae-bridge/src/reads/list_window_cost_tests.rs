//! What one window of the artist and composer lists costs to read, at the
//! top, the middle and the end of the list, at 20,000, 50,000 and 100,000
//! rows. A measurement, not a check.

use crate::reads::artist_list::list::{
    artist_key_at_on, artist_sort, artist_window_on, artists_before_on,
};
use crate::reads::composer_list::list::{
    composer_key_at_on, composer_sort, composer_window_on, composers_before_on,
};
use crate::types::{
    BridgeArtistSortCriterion, BridgeArtistSortField, BridgeComposerSortCriterion,
    BridgeComposerSortField, BridgeSortDirection,
};
use bae_records::test_fixtures::bulk_library;
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::window_cost::*;
use bae_store::Store;

/// Bumped when `seed` writes different rows, so the kept seeds are made again.
const SEED_VERSION: u32 = 1;

/// The kept seeds of `SIZES`, each a copy of the one before grown to its size.
const SEEDS: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: SEED_VERSION,
    sizes: &SIZES,
    seed: |store, _originals, start, end| {
        Box::pin(async move {
            store.write(move |sql| bulk_library::insert_on(&sql, start, end)).await.unwrap()
        })
    },
};

/// Every sort of the artist list by one criterion, and one stacking both.
fn artist_sorts() -> Vec<(String, Vec<BridgeArtistSortCriterion>)> {
    let mut sorts = vec![("default".to_string(), Vec::new())];
    for field in [BridgeArtistSortField::Name, BridgeArtistSortField::AlbumCount] {
        for (field, direction) in both_ways(field) {
            sorts.push((
                format!("{field:?}_{direction:?}"),
                vec![BridgeArtistSortCriterion {
                    field,
                    direction: BridgeSortDirection::from_core(direction),
                }],
            ));
        }
    }
    let stacked = [BridgeArtistSortField::AlbumCount, BridgeArtistSortField::Name].map(|field| {
        BridgeArtistSortCriterion { field, direction: BridgeSortDirection::Descending }
    });
    sorts.push(("stacked".to_string(), stacked.to_vec()));
    sorts
}

/// Every sort of the composer list by one criterion, and one stacking all
/// three.
fn composer_sorts() -> Vec<(String, Vec<BridgeComposerSortCriterion>)> {
    let fields = [
        BridgeComposerSortField::WorkCount,
        BridgeComposerSortField::LinkedReleaseCount,
        BridgeComposerSortField::Name,
    ];
    let mut sorts = vec![("default".to_string(), Vec::new())];
    for field in fields {
        for (field, direction) in both_ways(field) {
            sorts.push((
                format!("{field:?}_{direction:?}"),
                vec![BridgeComposerSortCriterion {
                    field,
                    direction: BridgeSortDirection::from_core(direction),
                }],
            ));
        }
    }
    let stacked = fields.map(|field| BridgeComposerSortCriterion {
        field,
        direction: BridgeSortDirection::Descending,
    });
    sorts.push(("stacked".to_string(), stacked.to_vec()));
    sorts
}

async fn measure_artists(db: &Store, n: u64) {
    for (name, sort) in artist_sorts() {
        let sort = artist_sort(&sort);
        measure_reads(
            db,
            "artists",
            &name,
            n,
            move |sql, position| artist_key_at_on(sql, &sort, position),
            move |sql, window| Ok(artist_window_on(sql, &sort, window)?.rows.len()),
            move |sql, key| artists_before_on(sql, &sort, key),
        )
        .await;
    }
}

async fn measure_composers(db: &Store, n: u64) {
    for (name, sort) in composer_sorts() {
        let sort = composer_sort(&sort);
        measure_reads(
            db,
            "composers",
            &name,
            n,
            move |sql, position| composer_key_at_on(sql, &sort, position),
            move |sql, window| Ok(composer_window_on(sql, &sort, window)?.rows.len()),
            move |sql, key| composers_before_on(sql, &sort, key),
        )
        .await;
    }
}

/// Time the reads of the Storage Manager list under `sort`, `filter` and
/// `search`, which holds `n` releases.

#[tokio::test(flavor = "multi_thread")]
#[ignore = "a measurement, not a check"]
async fn window_cost() {
    for n in SIZES {
        let (db, _folder) = SEEDS.seeded_copy(n).await;
        measure_artists(&db, n).await;
        measure_composers(&db, n).await;
    }
}
