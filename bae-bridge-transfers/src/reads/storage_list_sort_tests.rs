//! The Storage Manager list's order under each sort, on small libraries whose
//! releases differ in the one thing the sort reads.

use super::tests::{by_title, listed_rows, sort};
use super::*;
use crate::types::BridgeStorageSortField;
use bae_bridge_shared::BridgeSortDirection;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::storage_listing::insert_file;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;

/// A unique, valid id for the number `n` of a kind `kind`, 1 to 9.
fn id(kind: u8, n: u32) -> String {
    format!("5c1d9e3a-7b2f-4a60-8d4c-{kind:02}0000{n:06}")
}

/// The titles of the albums the list shows under `sort`, in order.
async fn titles(db: &Store, sort: &BridgeStorageSort) -> Vec<String> {
    listed_rows(db, sort, BridgeStorageFilter::All, "")
        .await
        .rows
        .into_iter()
        .map(|(row, _key)| row.album.title)
        .collect()
}

/// Albums, one release each, titled `titles`, written in that order.
fn albums(titles: &[&str]) -> RecordsFixture {
    let mut fixture = RecordsFixture::new();
    for (at, title) in titles.iter().enumerate() {
        let at = at as u32;
        fixture = fixture.album(&id(1, at), title, None, &[]).release(&id(1, at), &id(2, at));
    }
    fixture
}

/// Two releases sharing album title and when they were added go on by release
/// id, in pages as in one window.
#[tokio::test]
async fn releases_tied_on_title_and_date_keep_their_order_across_windows() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let (low, high) =
        ("066483e0-f9fc-4636-865d-08c069510b2e", "2153cb27-8335-4523-ae52-be2d6f577ba3");
    let at = time::UtcDateTime::from_unix_timestamp(1_700_000_000).unwrap();
    RecordsFixture::new()
        .album(&id(1, 0), "Same Title", None, &[])
        .release(&id(1, 0), low)
        .release(&id(1, 0), high)
        .edit(|rows| {
            for release in &mut rows.releases {
                release.created_at = at;
            }
        })
        .write(&test_records(&db))
        .await;

    let sort = by_title();
    let all = BridgeStorageFilter::All;
    let mut first = subscribe_storage_window(&db, &sort, all, "", ListWindow::top(1));
    let first = first.next_inline().await.unwrap().result.unwrap();
    assert_eq!(first.rows.len(), 1);
    assert_eq!(first.rows[0].0.release.id, low);
    let next = first.rows[0].1.clone();
    let mut second = subscribe_storage_window(&db, &sort, all, "", ListWindow::top(2));
    let second = second.next_inline().await.unwrap().result.unwrap();
    assert_eq!(second.rows[1].0.release.id, high);
    assert_ne!(next, second.rows[1].1);
}

#[tokio::test]
async fn the_list_sorts_by_album_title_both_ways() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    albums(&["Album 1", "Album 0", "Album 2"]).write(&test_records(&db)).await;
    let by = |direction| sort(BridgeStorageSortField::AlbumTitle, direction);
    assert_eq!(
        titles(&db, &by(BridgeSortDirection::Ascending)).await,
        ["Album 0", "Album 1", "Album 2"]
    );
    assert_eq!(
        titles(&db, &by(BridgeSortDirection::Descending)).await,
        ["Album 2", "Album 1", "Album 0"]
    );
}

#[tokio::test]
async fn the_list_sorts_by_artist_names_both_ways() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let (zulu, alpha) = (id(3, 0), id(3, 1));
    RecordsFixture::new()
        .artist(&zulu, "Zulu")
        .artist(&alpha, "Alpha")
        .album(&id(1, 0), "Album by Zulu", None, &[&zulu])
        .album(&id(1, 1), "Album by Alpha", None, &[&alpha])
        .release(&id(1, 0), &id(2, 0))
        .release(&id(1, 1), &id(2, 1))
        .write(&test_records(&db))
        .await;
    let by = |direction| sort(BridgeStorageSortField::ArtistNames, direction);
    assert_eq!(
        titles(&db, &by(BridgeSortDirection::Ascending)).await,
        ["Album by Alpha", "Album by Zulu"]
    );
    assert_eq!(
        titles(&db, &by(BridgeSortDirection::Descending)).await,
        ["Album by Zulu", "Album by Alpha"]
    );
}

/// A release that states no medium sorts after every medium, both ways.
#[tokio::test]
async fn the_list_sorts_releases_stating_no_medium_last() {
    use bae_types::pressing::{made_of, Medium};
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    albums(&["Album No Media", "Album CD", "Album Vinyl"])
        .edit(|rows| {
            rows.releases[1].pressing.facts = made_of(Medium::Cd, 1);
            rows.releases[2].pressing.facts = made_of(Medium::Vinyl, 1);
        })
        .write(&test_records(&db))
        .await;
    let by = |direction| sort(BridgeStorageSortField::Media, direction);
    assert_eq!(
        titles(&db, &by(BridgeSortDirection::Ascending)).await,
        ["Album CD", "Album Vinyl", "Album No Media"]
    );
    assert_eq!(
        titles(&db, &by(BridgeSortDirection::Descending)).await,
        ["Album Vinyl", "Album CD", "Album No Media"]
    );
}

/// Files in `counts` of the albums `titles` each, one of `sizes[i]` bytes for
/// the `i`th file of an album.
async fn with_files(
    titles: &[&str],
    files: &[Vec<u64>],
) -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    albums(titles).write(&test_records(&db)).await;
    for (at, sizes) in files.iter().enumerate() {
        for (number, size) in sizes.iter().enumerate() {
            let file = id(4, (at * 10 + number) as u32);
            insert_file(&db, &tmp, (&file, &id(2, at as u32), &format!("{number}.jpg"), *size))
                .await;
        }
    }
    (db, tmp)
}

#[tokio::test]
async fn the_list_sorts_by_file_count() {
    let (db, _tmp) =
        with_files(&["Album A", "Album B", "Album C"], &[vec![1000], vec![1000; 3], vec![1000; 2]])
            .await;
    let descending = sort(BridgeStorageSortField::FileCount, BridgeSortDirection::Descending);
    assert_eq!(titles(&db, &descending).await, ["Album B", "Album C", "Album A"]);
}

#[tokio::test]
async fn the_list_sorts_by_total_size() {
    let (db, _tmp) =
        with_files(&["Small", "Big", "Medium"], &[vec![100], vec![10_000], vec![1_000]]).await;
    let ascending = sort(BridgeStorageSortField::TotalSize, BridgeSortDirection::Ascending);
    assert_eq!(titles(&db, &ascending).await, ["Small", "Medium", "Big"]);
}

/// Sorting by date added puts the releases in the order they were added,
/// newest first descending; releases added at the same moment go by album
/// title either way. Each row carries when its release was added.
#[tokio::test]
async fn the_list_sorts_by_date_added_with_ties_by_title() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let at =
        |seconds: i64| time::UtcDateTime::from_unix_timestamp(1_700_000_000 + seconds).unwrap();
    let added = [at(0), at(20), at(10), at(10)];
    albums(&["Album First", "Album Last", "Album Tied B", "Album Tied A"])
        .edit(|rows| {
            for (release, added) in rows.releases.iter_mut().zip(added) {
                release.created_at = added;
            }
        })
        .write(&test_records(&db))
        .await;
    let page = |direction| {
        let db = &db;
        async move {
            let by = sort(BridgeStorageSortField::DateAdded, direction);
            listed_rows(db, &by, BridgeStorageFilter::All, "")
                .await
                .rows
                .into_iter()
                .map(|(row, _key)| (row.album.title, row.date_added))
                .collect::<Vec<_>>()
        }
    };
    let system = |time: time::UtcDateTime| std::time::SystemTime::from(time);
    assert_eq!(
        page(BridgeSortDirection::Ascending).await,
        vec![
            ("Album First".to_string(), system(at(0))),
            ("Album Tied A".to_string(), system(at(10))),
            ("Album Tied B".to_string(), system(at(10))),
            ("Album Last".to_string(), system(at(20))),
        ]
    );
    assert_eq!(
        page(BridgeSortDirection::Descending).await,
        vec![
            ("Album Last".to_string(), system(at(20))),
            ("Album Tied A".to_string(), system(at(10))),
            ("Album Tied B".to_string(), system(at(10))),
            ("Album First".to_string(), system(at(0))),
        ]
    );
}

/// Each row carries its own release's cover reference, not the album's
/// primary-release cover. Two releases of one album, each with its own cover,
/// resolve to their own ids; a non-primary release's row resolves to its own
/// cover rather than the album's primary.
#[tokio::test]
async fn each_row_carries_its_own_releases_cover() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let records = test_records(&db);
    let (album, first, second) = (id(1, 0), id(2, 0), id(2, 1));
    RecordsFixture::new()
        .album(&album, "Album Title", None, &[])
        .release(&album, &first)
        .release(&album, &second)
        .write(&records)
        .await;
    // The first release is the album's primary, so its cover is the album's.
    records.set_album_primary_release(&album, &first).await.unwrap();
    for release in [&first, &second] {
        records
            .write_cover(bae_records::test_fixtures::test_cover(release, b"cover"))
            .await
            .unwrap();
    }

    let rows = listed_rows(&db, &by_title(), BridgeStorageFilter::All, "").await.rows;
    let row_of = |release: &str| {
        &rows.iter().find(|(row, _key)| row.release.id == release).expect("the release is listed").0
    };
    let (row1, row2) = (row_of(&first), row_of(&second));

    // Each release row resolves to that release's own cover.
    assert_eq!(row1.release.cover.as_ref().unwrap().id, first);
    assert_eq!(row2.release.cover.as_ref().unwrap().id, second);

    // The album carries the primary release's cover; the non-primary release's
    // row carries its own, distinct from the album's.
    assert_eq!(row2.album.cover.as_ref().unwrap().id, first);
    assert_ne!(row2.release.cover.as_ref().unwrap().id, row2.album.cover.as_ref().unwrap().id);
}
