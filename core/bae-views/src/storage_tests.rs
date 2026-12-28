//! The Storage Manager's listing: what it costs to write and which writes
//! refresh it, as releases and albums arrive, move and change.

use crate::*;
use bae_records::test_fixtures::album_listing::listed_db;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::library_rows;
use bae_records::test_fixtures::storage_listing::*;
use bae_store::test_fixtures::trigger_order::{first_insert, RefreshCount};
// The listing's albums, not the root fixtures' of the same names.
use bae_records::test_fixtures::storage_listing::{ALBUM_A, ALBUM_B};
use bae_records::test_fixtures::*;

/// How many rows the library's tables, the listings' triggers included,
/// change when `release` is added to Album Title One.
async fn rows_changed_adding_release(db: &Store, release: &str) -> i64 {
    test_records(db)
        .rows_changed_inserting_release_for_test(&DbRelease::new_test(
            bae_records::test_fixtures::album_listing::ALBUM_ONE,
            release,
        ))
        .await
        .unwrap()
}

/// Adding a release to an album lists that release and leaves the album's
/// other releases' listing rows alone: what it costs doesn't grow with the
/// releases the album already holds, as a box set's would.
#[tokio::test]
async fn adding_a_release_rewrites_no_other_release_of_its_album() {
    let (db, _tmp) = listed_db(crate::TEST_SCHEMA).await;
    let second =
        rows_changed_adding_release(&db, &bae_util::test_ids::test_uuid("box-set-1")).await;
    for i in 2..22 {
        rows_changed_adding_release(&db, &bae_util::test_ids::test_uuid(&format!("box-set-{i}")))
            .await;
    }
    let twenty_second =
        rows_changed_adding_release(&db, &bae_util::test_ids::test_uuid("box-set-22")).await;
    assert_eq!(twenty_second, second, "the 22nd release changes as many rows as the second");
}

/// Renaming an album renames every one of its releases' listing rows, so
/// the Storage Manager sorts them by the new title.
#[tokio::test]
async fn renaming_an_album_renames_its_releases_listing_rows() {
    let (db, _tmp) = listed_db(crate::TEST_SCHEMA).await;
    rows_changed_adding_release(&db, &bae_util::test_ids::test_uuid("box-set-1")).await;
    test_records(&db)
        .rename_album_for_test(
            bae_records::test_fixtures::album_listing::ALBUM_ONE,
            "Album Title Renamed",
        )
        .await
        .unwrap();
    let renamed: Vec<bool> = db
        .read_rows(crate::storage::ListingTitleKeyIsParams {
            album: bae_records::test_fixtures::album_listing::ALBUM_ONE.into(),
            title: "Album Title Renamed".into(),
        })
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.current)
        .collect();
    assert_eq!(renamed, vec![true; 2]);
}

/// A release's listing row shows the year of its album, and the release's own
/// once it states one, as each changes.
#[tokio::test]
async fn a_changed_year_changes_the_listing_row_s_year() {
    let (db, _tmp) = bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    album_a_with_early().write(&records).await;
    let shown = async || {
        let listed = crate::storage::ListedYearParams { release: RELEASE_EARLY.into() };
        db.read_row(listed).await.unwrap().shown_year
    };
    assert_eq!(shown().await, None);

    records
        .save_release_metadata_for_test(RELEASE_EARLY, |edit| edit.album.year = Some(2001))
        .await
        .unwrap();
    assert_eq!(shown().await, Some(2001), "the album's");

    records
        .save_release_metadata_for_test(RELEASE_EARLY, |edit| edit.pressing.year = Some(2010))
        .await
        .unwrap();
    assert_eq!(shown().await, Some(2010), "the release's own");
}

/// The trigger that runs first of the two on a release arriving, which
/// SQLite runs in no order it names: the listing's tests hold under each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FirstOnArrival {
    /// `release_added`, which lists the release's album, then the release.
    Listing,
    /// `release_storage_release_added`, which writes the release's storage
    /// row.
    Storage,
}

impl FirstOnArrival {
    const BOTH: [Self; 2] = [Self::Listing, Self::Storage];

    fn trigger(self) -> &'static str {
        match self {
            Self::Listing => "release_added",
            Self::Storage => "release_storage_release_added",
        }
    }

    /// The table the trigger writes first.
    fn writes(self) -> &'static str {
        match self {
            Self::Listing => "album_listing",
            Self::Storage => "release_storage",
        }
    }
}

/// An album and a release that tell which trigger runs first as a release
/// arrives, apart from the tests' own.
const PROBE_ALBUM: &str = "6d1f3a2b-4c5e-4f60-8a7b-9c0d1e2f3a01";
const PROBE_RELEASE: &str = "6d1f3a2b-4c5e-4f60-8a7b-9c0d1e2f3a02";

/// A library on which `first`'s trigger runs first as a release arrives,
/// with the count of every release whose listing row a write asks to
/// refresh.
async fn counting_refreshes(
    first: FirstOnArrival,
) -> (Store, bae_util::test_files::TestFolder, RefreshCount) {
    let schema =
        crate::TEST_SCHEMA.trigger_first(first.trigger()).followed_by(crate::REFRESH_COUNTS);
    let (db, tmp) = bae_store::test_fixtures::temp_db(schema).await;
    RecordsFixture::new()
        .album(PROBE_ALBUM, "Album Title Probe", None, &[])
        .release(PROBE_ALBUM, PROBE_RELEASE)
        .write(&test_records(&db))
        .await;
    assert_eq!(first_insert(&db).await.as_deref(), Some(first.writes()));
    (db, tmp, RefreshCount::of_view("release_listing_refresh"))
}

/// The album `release`'s listing row names, None while it has none.
async fn listed_album(db: &Store, release: &str) -> Option<String> {
    db.read_row(crate::storage::ListedAlbumParams { release: release.into() })
        .await
        .unwrap()
        .album_id
}

/// Album A, holding the early release.
fn album_a_with_early() -> RecordsFixture {
    RecordsFixture::new().album(ALBUM_A, "Album Title A", None, &[]).release(ALBUM_A, RELEASE_EARLY)
}

/// The late release, after album A's early one.
fn late_on_album_a() -> DbRelease {
    DbRelease::new_test(ALBUM_A, RELEASE_LATE)
}

/// A release arriving writes its listing row with one refresh, in the write
/// that adds it: after its album, which lists that album too, and as it
/// joins an album already listed.
#[tokio::test]
async fn a_release_arriving_refreshes_its_listing_once() {
    for first in FirstOnArrival::BOTH {
        let (db, _tmp, refreshes) = counting_refreshes(first).await;
        let records = test_records(&db);

        album_a_with_early().write(&records).await;
        assert_eq!(
            listed_album(&db, RELEASE_EARLY).await.as_deref(),
            Some(ALBUM_A),
            "{first:?} first"
        );
        assert_eq!(refreshes.of(&db, RELEASE_EARLY).await, 1, "{first:?} first");

        records.insert_release(&late_on_album_a()).await.unwrap();
        assert_eq!(
            listed_album(&db, RELEASE_LATE).await.as_deref(),
            Some(ALBUM_A),
            "{first:?} first"
        );
        assert_eq!(refreshes.of(&db, RELEASE_LATE).await, 1, "{first:?} first");
        assert_eq!(refreshes.of(&db, RELEASE_EARLY).await, 1, "{first:?} first");
    }
}

/// `release` moving from album `from` to album `to` as its records file it
/// there, `to` written by the same write when `new_album` says.
async fn move_release(
    records: &bae_records::Records,
    release: &str,
    (from, to): (&str, &str),
    new_album: Option<DbAlbum>,
) {
    records
        .set_records_atomic(bae_records::RecordsChange {
            release_id: release.to_string(),
            records: Vec::new(),
            current_album_id: from.to_string(),
            target_album_id: to.to_string(),
            new_album,
        })
        .await
        .unwrap();
}

/// A release moving writes its listing row with one refresh: to an album the
/// same write adds, which lists that album and its releases, and to an album
/// already listed.
#[tokio::test]
async fn a_release_moving_refreshes_its_listing_once() {
    for first in FirstOnArrival::BOTH {
        let (db, _tmp, refreshes) = counting_refreshes(first).await;
        let records = test_records(&db);
        album_a_with_early().write(&records).await;
        records.insert_release(&late_on_album_a()).await.unwrap();
        refreshes.clear(&db).await;

        let album_b = DbAlbum {
            id: ALBUM_B.to_string(),
            title: "Album Title B".to_string(),
            year: None,
            is_compilation: false,
            created_at: time::UtcDateTime::now(),
        };
        move_release(&records, RELEASE_LATE, (ALBUM_A, ALBUM_B), Some(album_b)).await;
        assert_eq!(
            listed_album(&db, RELEASE_LATE).await.as_deref(),
            Some(ALBUM_B),
            "{first:?} first"
        );
        assert_eq!(refreshes.of(&db, RELEASE_LATE).await, 1, "{first:?} first");

        refreshes.clear(&db).await;
        move_release(&records, RELEASE_LATE, (ALBUM_B, ALBUM_A), None).await;
        assert_eq!(
            listed_album(&db, RELEASE_LATE).await.as_deref(),
            Some(ALBUM_A),
            "{first:?} first"
        );
        assert_eq!(refreshes.of(&db, RELEASE_LATE).await, 1, "{first:?} first");
    }
}

/// `release`'s listing row's media columns.
async fn listed_media(db: &Store, release: &str) -> (bool, Option<String>) {
    let media =
        db.read_row(crate::storage::ListedMediaParams { release: release.into() }).await.unwrap();
    (media.media_empty, media.media_key)
}

/// `count` of `medium`.
fn carriers(medium: bae_types::pressing::Medium, count: u32) -> bae_types::pressing::MediaCount {
    bae_types::pressing::MediaCount { medium, count }
}

/// A release's media arriving, changing and leaving, the last two by a change
/// of what its pressing is, set its listing row's media, in order, without
/// refreshing the rest of the row.
#[tokio::test]
async fn a_release_s_media_rows_set_its_listing_s_media() {
    use bae_types::pressing::Medium;
    for first in FirstOnArrival::BOTH {
        let (db, _tmp, refreshes) = counting_refreshes(first).await;
        let records = test_records(&db);
        RecordsFixture::new()
            .album(ALBUM_A, "Album Title A", None, &[])
            .release(ALBUM_A, RELEASE_LATE)
            .edit(|rows| {
                rows.releases[0].pressing.facts.media =
                    vec![carriers(Medium::Vinyl, 2), carriers(Medium::Cd, 1)];
            })
            .write(&records)
            .await;
        assert_eq!(refreshes.of(&db, RELEASE_LATE).await, 1, "{first:?} first");
        assert_eq!(
            listed_media(&db, RELEASE_LATE).await,
            (false, Some("vinyl:00002,cd:00001".to_string()))
        );

        refreshes.clear(&db).await;
        let changed = records
            .change_release_pressing_facts(RELEASE_LATE, |facts| {
                facts.media = vec![carriers(Medium::Vinyl, 3), carriers(Medium::Cd, 1)];
            })
            .await
            .unwrap();
        assert!(changed, "the library holds the release");
        assert_eq!(
            listed_media(&db, RELEASE_LATE).await,
            (false, Some("vinyl:00003,cd:00001".to_string()))
        );

        let changed = records
            .change_release_pressing_facts(RELEASE_LATE, |facts| facts.media = Vec::new())
            .await
            .unwrap();
        assert!(changed, "the library holds the release");
        assert_eq!(listed_media(&db, RELEASE_LATE).await, (true, None));
        assert_eq!(refreshes.of(&db, RELEASE_LATE).await, 0, "{first:?} first");
    }
}

/// A release's media written on one device sort the release in the Storage
/// Manager's listing on another: the listing's media key follows the rows,
/// in order.
#[test]
fn a_media_edit_from_another_device_sorts_its_release() {
    use bae_types::pressing::Medium;
    bae_store::test_devices::run_two_store_test(crate::TEST_SCHEMA, async |devices| {
        let release = "0252dedb-ee39-4547-8803-438dbeb57a64";
        RecordsFixture::new()
            .album(ALBUM_A, "Album Title A", Some(2026), &[])
            .release(ALBUM_A, release)
            .write(&test_records(devices.a()))
            .await;
        let changed = test_records(devices.a())
            .change_release_pressing_facts(release, |facts| {
                facts.media = vec![carriers(Medium::Vinyl, 2), carriers(Medium::Cd, 1)];
            })
            .await
            .unwrap();
        assert!(changed, "the library holds the release");
        devices.converge_rows(library_rows::every_release_media).await;

        let (_, key) = listed_media(devices.b(), release).await;
        assert_eq!(key.as_deref(), Some("vinyl:00002,cd:00001"));
    });
}
