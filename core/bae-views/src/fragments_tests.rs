//! The library views' fragments give each listing table's rows as the
//! triggers keep them, and order by the table's sort columns.

use super::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::test_records;
use bae_store::test_fixtures::temp_db;
use bae_store::Store;

/// The test id named `name`.
fn id(name: &str) -> String {
    bae_util::test_ids::test_uuid(&format!("views-fragments-{name}"))
}

/// Artist A credits "Album Title B" (1999) alone and "Album Title A" (2005)
/// with artist B, who sorts as "Artist Name 0"; "Album Title C" has no year
/// and no credits. Each album holds one release.
async fn listed_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, temp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    let (person_a, person_b) = (id("artist-a"), id("artist-b"));
    RecordsFixture::new()
        .artist(&person_a, "Artist Name A")
        .sorted_person(&person_b, "Artist Name B", "Artist Name 0")
        .album(&id("album-b"), "Album Title B", Some(1999), &[&person_a])
        .album(&id("album-a"), "Album Title A", Some(2005), &[&person_a, &person_b])
        .album(&id("album-c"), "Album Title C", None, &[])
        .release(&id("album-b"), &id("release-b"))
        .release(&id("album-a"), &id("release-a"))
        .release(&id("album-c"), &id("release-c"))
        .write(&records)
        .await;
    (db, temp)
}

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| id(name)).collect()
}

/// Each album's row gives its year and the ids of its credits' artists, and
/// the sort columns run by title both ways, by artist with no credits first,
/// and by year with an unknown year last.
#[tokio::test]
async fn album_listing_gives_each_albums_values_and_sort_columns() {
    let (db, _temp) = listed_library().await;

    let rows: Vec<AlbumListing> = db
        .read_rows(EveryAlbumListingParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.listed)
        .collect();
    let back: Vec<String> = db
        .read_rows(EveryAlbumListingBackParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.listed.album_id)
        .collect();

    let album_ids: Vec<String> = rows.iter().map(|row| row.album_id.clone()).collect();
    assert_eq!(album_ids, ids(&["album-a", "album-b", "album-c"]));
    assert_eq!(back, ids(&["album-c", "album-b", "album-a"]));
    let years: Vec<_> =
        rows.iter().map(|row| (row.year, row.sort_year, row.sort_year_back)).collect();
    assert_eq!(
        years,
        [(Some(2005), 2005, -2005), (Some(1999), 1999, -1999), (None, 4294967296, -4294967296)]
    );
    let credited: Vec<_> = rows
        .iter()
        .map(|row| {
            (
                row.credit_person_ids.clone(),
                row.credit_sort_key.is_some(),
                row.sort_artist.is_empty(),
            )
        })
        .collect();
    let both = format!("{}\u{1f}{}", id("artist-a"), id("artist-b"));
    assert_eq!(
        credited,
        [(Some(both), true, false), (Some(id("artist-a")), true, false), (None, false, true)]
    );
}

/// An album has one link for each artist its credits show, and an artist's
/// links run in its page's order, by year.
#[tokio::test]
async fn album_person_link_gives_each_artists_albums_in_its_pages_order() {
    let (db, _temp) = listed_library().await;

    let rows = db.read_rows(EveryAlbumPersonLinkParams {}).await.unwrap();

    let mut links: Vec<(String, String)> =
        rows.into_iter().map(|row| (row.linked.person_id, row.linked.album_id)).collect();
    links.retain(|(person, _album)| *person == id("artist-a"));
    let albums: Vec<String> = links.into_iter().map(|(_person, album)| album).collect();
    assert_eq!(albums, ids(&["album-b", "album-a"]));
}

/// Each artist's row counts the albums that credit it, runs by name, and
/// gives its sort name's key, by which artist B sorts first.
#[tokio::test]
async fn artist_listing_gives_each_artists_count_and_sort_keys() {
    let (db, _temp) = listed_library().await;

    let rows: Vec<ArtistListing> = db
        .read_rows(EveryArtistListingParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.listed)
        .collect();

    let counted: Vec<_> = rows
        .iter()
        .map(|row| {
            (row.person_id.clone(), row.name.as_str(), row.album_count, row.sort_albums_back)
        })
        .collect();
    assert_eq!(
        counted,
        [(id("artist-a"), "Artist Name A", 2, -2), (id("artist-b"), "Artist Name B", 1, -1)]
    );
    assert!(rows[1].sort_name_sort_key < rows[0].sort_name_sort_key);
}

/// Each track's entry gives its title's sort key, and the entries run by
/// title.
#[tokio::test]
async fn track_title_entries_run_by_title() {
    let (db, _temp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    RecordsFixture::new()
        .album(&id("album"), "Album Title", None, &[])
        .release(&id("album"), &id("release"))
        .tracks(
            &id("release"),
            &[(&id("track-b"), "Track Title B"), (&id("track-a"), "Track Title A")],
        )
        .write(&records)
        .await;

    let tracks: Vec<String> = db
        .read_rows(EveryTrackTitleEntryParams {})
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.entry.track_id)
        .collect();

    assert_eq!(tracks, ids(&["track-a", "track-b"]));
}
