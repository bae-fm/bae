//! What a library-sized play costs the playback queue tables: filling,
//! replacing and emptying a context lane of `TRACKS` tracks through bae's
//! own writes, at bae's page cache size, then the same statements in plain
//! SQLite on the same file: the fill in play order, as bae fills, and in
//! track order, with SQLite's default page cache and larger ones, and the
//! emptying, with and without a pre-update hook.
//! Each line it prints is one measurement over `RUNS` runs: the fastest,
//! which other work on the machine slows least, the median and every run.
//! `tests/measure.rs` runs this measurement.

use super::{settle_playback_queue, ContextFill, PlaybackQueueTables};
use bae_records::test_fixtures::{seed_person_album_release, test_records, RELEASE_A};
use bae_store::test_fixtures::temp_db;
use bae_store::Store;
use std::time::Instant;

/// The library's tracks, all on one release.
const TRACKS: i64 = 1_000_000;
const RUNS: usize = 5;

/// The rows a library play (`ContextFill::LibraryShuffled`) fills the lane
/// with: each track, its place in the source's order and in play order.
const LIBRARY_ROWS: &str = "SELECT track_id, ordered, \
            row_number() OVER (ORDER BY random()) AS shuffled \
     FROM (SELECT t.id AS track_id, \
                  row_number() OVER (ORDER BY t.release_id, t.position, t.id) AS ordered \
           FROM tracks t)";

/// The statement a library play fills the lane with, into `{table}`: the
/// entries numbered and inserted in play order, so the table and its
/// shuffled index grow at their end and the ordered index and the track
/// index take their rows out of order.
const LIBRARY_FILL: &str = "INSERT INTO {table} (entry, ordered, shuffled, track_id) \
     SELECT shuffled, ordered, shuffled, track_id FROM ({rows}) ORDER BY shuffled";

/// The same rows numbered and inserted in track order instead, so the table
/// and its track index grow at their end and the two place indexes take
/// their rows out of order.
const LIBRARY_FILL_IN_TRACK_ORDER: &str =
    "INSERT INTO {table} (entry, ordered, shuffled, track_id) \
     SELECT row_number() OVER (ORDER BY track_id), ordered, shuffled, track_id \
     FROM ({rows}) ORDER BY track_id";

/// `fill` with its rows and table named.
fn fill_into(fill: &str, table: &str) -> String {
    fill.replace("{rows}", LIBRARY_ROWS).replace("{table}", table)
}

/// `playback_context`'s columns without its `track_id` index.
const UNINDEXED_LANE: &str = "CREATE TABLE bench_unindexed_lane \
     (entry INTEGER PRIMARY KEY, ordered INTEGER NOT NULL UNIQUE, \
      shuffled INTEGER NOT NULL UNIQUE, track_id TEXT NOT NULL) STRICT;";

fn report(label: &str, mut times: Vec<f64>) {
    times.sort_by(f64::total_cmp);
    eprintln!(
        "{label}: fastest {:.3} s, median {:.3} s (runs {times:.3?})",
        times[0],
        times[times.len() / 2]
    );
}

fn seconds_since(start: Instant) -> f64 {
    start.elapsed().as_secs_f64()
}

/// `RELEASE_A` holding `TRACKS` tracks with random ids, as a library's are,
/// planted in the store's library outside its writes.
async fn library_db() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(crate::TEST_SCHEMA).await;
    seed_person_album_release(&db).await;
    test_records(&db)
        .insert_release_medium(&bae_records::DbReleaseMedium::new_test(RELEASE_A))
        .await
        .unwrap();
    bae_records::test_fixtures::bulk_tracks::plant_in_library(tmp.path(), RELEASE_A, TRACKS);
    (db, tmp)
}

/// A library of its own for the plain SQLite runs: the same schema and
/// tracks as `library_db`, in a database file the bench makes itself in
/// `folder`, which holds no other library, with a 60 second busy timeout.
fn plain_library(folder: &bae_util::test_files::TestFolder) -> rusqlite::Connection {
    let plain = rusqlite::Connection::open(folder.join("plain-library.db")).unwrap();
    plain.busy_timeout(std::time::Duration::from_secs(60)).unwrap();
    crate::TEST_SCHEMA.open_bare_library(&plain);
    // The tracks name a release and a medium this library lacks.
    plain.pragma_update(None, "foreign_keys", false).unwrap();
    bae_records::test_fixtures::bulk_tracks::plant_in_library(folder.path(), RELEASE_A, TRACKS);
    plain
}

/// A library play through bae's writes: into an empty lane, replacing a full
/// one, and the two writes that empty it.
async fn bae_writes(db: &Store, label: &str) {
    let tables = PlaybackQueueTables::new(db.clone());
    let mut runs: [Vec<f64>; 4] = Default::default();
    for _ in 0..RUNS {
        let start = Instant::now();
        tables.fill(ContextFill::LibraryShuffled).await.unwrap();
        runs[0].push(seconds_since(start));
        let start = Instant::now();
        tables.fill(ContextFill::LibraryShuffled).await.unwrap();
        runs[1].push(seconds_since(start));
        let start = Instant::now();
        assert!(tables.clear_context().await.unwrap());
        runs[2].push(seconds_since(start));
        tables.fill(ContextFill::LibraryShuffled).await.unwrap();
        let start = Instant::now();
        settle_playback_queue(db, false).await.unwrap();
        runs[3].push(seconds_since(start));
    }
    let names = [
        "play into an empty lane",
        "play replacing a full lane",
        "clear playing from",
        "open without resuming",
    ];
    for (name, times) in names.into_iter().zip(runs) {
        report(&format!("bae, {label}: {name}"), times);
    }
}

/// Time `statement` on `plain`, each run in a transaction rolled back after
/// `setup`, with a pre-update hook that does nothing when `hooked`: the hook
/// alone makes SQLite delete a whole table row by row, as coven's does.
fn plain_statement(
    plain: &mut rusqlite::Connection,
    label: &str,
    setup: &str,
    statement: &str,
    hooked: bool,
) {
    let mut times = Vec::new();
    for _ in 0..RUNS {
        plain.execute_batch("BEGIN").unwrap();
        plain.execute_batch(setup).unwrap();
        if hooked {
            plain
                .preupdate_hook(Some(
                    |_: rusqlite::hooks::Action,
                     _: &str,
                     _: &str,
                     _: &rusqlite::hooks::PreUpdateCase| {},
                ))
                .unwrap();
        }
        let start = Instant::now();
        plain.execute(statement, []).unwrap();
        times.push(seconds_since(start));
        if hooked {
            plain
                .preupdate_hook(
                    None::<
                        fn(
                            rusqlite::hooks::Action,
                            &str,
                            &str,
                            &rusqlite::hooks::PreUpdateCase,
                        ),
                    >,
                )
                .unwrap();
        }
        plain.execute_batch("ROLLBACK").unwrap();
    }
    let hook = if hooked { "with a pre-update hook" } else { "no hook" };
    report(&format!("plain SQLite, {label}, {hook}"), times);
}

/// Time `fill` into the empty lane on `plain` and its commit, as a play's
/// write commits, after `pragmas`; the lane is emptied again after each run
/// and the pragmas set back to SQLite's defaults.
fn plain_fill(plain: &rusqlite::Connection, label: &str, pragmas: &str, fill: &str) {
    plain.execute_batch(pragmas).unwrap();
    let mut times = Vec::new();
    for _ in 0..RUNS {
        let start = Instant::now();
        plain.execute_batch("BEGIN").unwrap();
        plain.execute(fill, []).unwrap();
        plain.execute_batch("COMMIT").unwrap();
        times.push(seconds_since(start));
        plain.execute_batch("DELETE FROM playback_context").unwrap();
    }
    plain.execute_batch("PRAGMA cache_size = -2000; PRAGMA cache_spill = ON").unwrap();
    report(&format!("plain SQLite, {label}, committed"), times);
}

/// Time reading every row `rows` names, as `plain_statement` times a write.
fn plain_query(plain: &rusqlite::Connection, label: &str, rows: &str) {
    let count = format!("SELECT count(*) FROM ({rows})");
    let mut times = Vec::new();
    for _ in 0..RUNS {
        let start = Instant::now();
        let counted: i64 = plain.query_row(&count, [], |row| row.get(0)).unwrap();
        times.push(seconds_since(start));
        assert_eq!(counted, TRACKS);
    }
    report(&format!("plain SQLite, {label}"), times);
}

/// Measures a library play through bae's writes and in plain SQLite, over a
/// library of [`TRACKS`] tracks.
pub async fn library_play() {
    let (db, _tmp) = library_db().await;

    bae_writes(&db, "no live queries").await;

    // The same statements in plain SQLite, the lane empty and then full.
    let plain_folder = bae_util::test_files::TestFolder::new();
    let mut plain = plain_library(&plain_folder);
    let into_lane = fill_into(LIBRARY_FILL, "playback_context");
    let into_unindexed = fill_into(LIBRARY_FILL, "bench_unindexed_lane");
    plain_query(&plain, "the fill's rows alone, read and counted", LIBRARY_ROWS);
    plain_statement(&mut plain, "fill", "", &into_lane, false);
    plain_statement(&mut plain, "fill", "", &into_lane, true);
    let in_track_order = fill_into(LIBRARY_FILL_IN_TRACK_ORDER, "playback_context");
    plain_fill(&plain, "fill", "", &into_lane);
    plain_fill(&plain, "fill in track order", "", &in_track_order);
    // Changed pages past the cache are written out mid-statement, then read
    // back and written again as the fill keeps changing them.
    for (label, fill) in [("fill", &into_lane), ("fill in track order", &in_track_order)] {
        plain_fill(
            &plain,
            &format!("{label}, changed pages kept in memory"),
            "PRAGMA cache_spill = OFF",
            fill,
        );
    }
    // SQLite's default page cache is 2 MiB; a larger one holds more of the
    // indexes a fill writes out of order.
    for mebibytes in [16, 64, 256] {
        let pragma = format!("PRAGMA cache_size = -{}", mebibytes * 1024);
        plain_fill(&plain, &format!("fill, {mebibytes} MiB page cache"), &pragma, &into_lane);
        plain_fill(
            &plain,
            &format!("fill in track order, {mebibytes} MiB page cache"),
            &pragma,
            &in_track_order,
        );
    }
    plain_statement(
        &mut plain,
        "fill without the track_id index",
        UNINDEXED_LANE,
        &into_unindexed,
        false,
    );
    plain.execute(&into_lane, []).unwrap();
    let copy_lane = format!(
        "{UNINDEXED_LANE} INSERT INTO bench_unindexed_lane SELECT entry, ordered, shuffled, track_id FROM playback_context;"
    );
    let empty_lane = "DELETE FROM playback_context";
    let empty_unindexed = "DELETE FROM bench_unindexed_lane";
    plain_statement(&mut plain, "empty", "", empty_lane, false);
    plain_statement(&mut plain, "empty", "", empty_lane, true);
    plain_statement(
        &mut plain,
        "empty without the track_id index",
        &copy_lane,
        empty_unindexed,
        false,
    );
    plain_statement(
        &mut plain,
        "empty without the track_id index",
        &copy_lane,
        empty_unindexed,
        true,
    );
}
