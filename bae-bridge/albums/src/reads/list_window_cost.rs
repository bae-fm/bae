//! What one window of the album grid and the artist and composer lists costs to read, at the
//! top, the middle and the end of the list, at 20,000, 50,000 and 100,000
//! rows. `tests/measure.rs` runs this measurement.

use crate::reads::album_grid::list::{album_key_at_on, album_window_read, albums_before_on};
use crate::reads::album_grid::order::AlbumOrder;
use crate::reads::artist_list::list::{
    artist_key_at_on, artist_sort, artist_window_on, artists_before_on,
};
use crate::reads::composer_list::list::{
    composer_key_at_on, composer_sort, composer_window_on, composers_before_on,
};
use crate::types::{
    BridgeArtistSortCriterion, BridgeArtistSortField, BridgeComposerSortCriterion,
    BridgeComposerSortField, BridgeSortCriterion, BridgeSortField,
};
use bae_bridge_shared::BridgeSortDirection;
use bae_records::test_fixtures::bulk_library;
use bae_store::test_fixtures::kept_store::KeptSeeds;
use bae_store::test_fixtures::window_cost::*;
use bae_store::Store;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;

/// Bumped when `seed` writes different rows, so the kept seeds are made again.
const SEED_VERSION: u32 = 1;

/// The kept seeds of `SIZES`, each a copy of the one before grown to its size.
static SEEDS: KeptSeeds = KeptSeeds {
    schema: bae_app_base::SCHEMA,
    version: SEED_VERSION,
    sizes: &SIZES,
    seed,
    seed_name: SEED_NAME,
};

/// The name of [`seed`] in a [`KeptSeeds`].
pub(super) const SEED_NAME: &str = concat!(module_path!(), "::seed");

/// Rows `start..end` of the records' [`bulk_library`], as a kept seed's
/// rows: albums, each with an artist, a release and a work.
pub(super) fn seed<'a>(
    store: &'a Store,
    _originals: &'a Path,
    start: u64,
    end: u64,
) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
    Box::pin(async move {
        store.write(move |sql| bulk_library::insert_on(&sql, start, end)).await.unwrap()
    })
}

/// Every sort of the album grid by one criterion, one stacking every field
/// behind one that many albums tie on, and none.
fn album_sorts() -> Vec<(String, Vec<BridgeSortCriterion>)> {
    let mut sorts = vec![("default".to_string(), Vec::new())];
    for field in [
        BridgeSortField::Title,
        BridgeSortField::Artist,
        BridgeSortField::Year,
        BridgeSortField::DateAdded,
    ] {
        for (field, direction) in both_ways(field) {
            sorts.push((
                format!("{field:?}_{direction:?}"),
                vec![BridgeSortCriterion {
                    field,
                    direction: BridgeSortDirection::from_core(direction),
                }],
            ));
        }
    }
    sorts.push((
        "Year_stacked".to_string(),
        [
            (BridgeSortField::Year, BridgeSortDirection::Ascending),
            (BridgeSortField::Artist, BridgeSortDirection::Descending),
            (BridgeSortField::Title, BridgeSortDirection::Ascending),
            (BridgeSortField::DateAdded, BridgeSortDirection::Descending),
        ]
        .map(|(field, direction)| BridgeSortCriterion { field, direction })
        .into(),
    ));
    sorts
}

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

async fn measure_albums(db: &Store, n: u64) {
    for (group_by_artist, list) in [(false, "albums"), (true, "albums_by_artist")] {
        for (name, sort) in album_sorts() {
            let order = AlbumOrder::new(&sort, group_by_artist);
            measure_reads(
                db,
                list,
                &name,
                n,
                move |sql, position| album_key_at_on(sql, &order, position),
                move |sql, window| Ok(sql.reads(&album_window_read(&order, window, &[])?)?.0.len()),
                move |sql, key| albums_before_on(sql, &order, key),
            )
            .await;
        }
    }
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

/// Measures the album grid and both lists at each of [`SIZES`].
pub async fn window_cost() {
    for n in SIZES {
        let (db, _folder) = SEEDS.seeded_copy(n).await;
        measure_albums(&db, n).await;
        measure_artists(&db, n).await;
        measure_composers(&db, n).await;
    }
}
