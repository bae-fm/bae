//! The albums a library search lists: the first albums it finds, in title
//! order, ties going by id. Library search lists its first albums through
//! [`FoundAlbums`], and a media browser reads the first
//! [`bae_views::SEARCH_RESULT_LIMIT`] of them a page at a time.

use bae_bridge_shared::BridgeImageRef;
use bae_store::list_windows::sql_bound;
use bae_store::{exactly_one, DbError, ListPage, Store};
use bae_util::search_text::search_pattern;
use bae_views::LibrarySearchQuery;

// What a search's list shows of each album: its title and year, the line its
// credits print, and its primary release's cover.
coven::fragment!(
    SearchedAlbumCard { card_album_id: sql, credits: String, primary_release: Option<String>, cover_version: Option<String> }
    record BridgeAlbumSearchResult {
        id,
        title,
        year: Option<i32> = checked year,
        artist_line: bae_bridge_shared::BridgeCreditLine =
            crate::reads::albums::artist_line(credits)?,
        cover: Option<bae_bridge_shared::BridgeImageRef> =
            crate::reads::albums::cover(id, primary_release, cover_version)?,
    },
    r#"
    SELECT summary.summary_album_id AS card_album_id, summary.summary_album_id AS id,
           summary.title, summary.year, summary.credits, summary.primary_release,
           summary.cover_version
    FROM @bae_records::records::fragments::AlbumSummary AS summary
"#
);

/// The line the album's credits print.
fn artist_line(credits: String) -> Result<bae_bridge_shared::BridgeCreditLine, DbError> {
    bae_records::records::read::credit_line_of_json(&credits)
}

/// The cover of the album's primary release. The library lists an album only
/// while it holds a release, so a missing primary release is unreadable.
fn cover(
    album_id: String,
    primary_release: Option<String>,
    version: Option<String>,
) -> Result<Option<BridgeImageRef>, DbError> {
    let release = primary_release.ok_or_else(|| {
        DbError::unreadable(format!("the primary release of album {album_id}"), None::<String>)
    })?;
    Ok(bae_records::cover_ref(&release, version))
}

// A page of the albums a search lists (`SearchedAlbums`): those at the
// places from `offset` on, at most `limit`. The statement reads what an album
// shows only for the albums of the page.
coven::read!(
    SearchAlbums(pattern: Option<String>, cap: i64, offset: i64, limit: i64),
    r#"
    SELECT shown.*
    FROM (SELECT listed.searched_album_id, listed.searched_title_key
          FROM @bae_views::album::search_albums::SearchedAlbums(pattern: :pattern, cap: :cap) AS listed
          ORDER BY listed.searched_title_key, listed.searched_album_id
          LIMIT :limit OFFSET :offset) AS picked
    CROSS JOIN @crate::reads::albums::SearchedAlbumCard AS shown
            ON shown.card_album_id = picked.searched_album_id
    ORDER BY picked.searched_title_key, picked.searched_album_id
"#
);

// The first `limit` albums a search lists (`SearchedAlbums`), each with its
// place in their order, from 1, how many albums these are, and what a list
// shows of it.
coven::fragment!(
    FoundAlbums(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (
               ORDER BY picked.searched_title_key, picked.searched_album_id) AS place,
           COUNT(*) OVER () AS listed, card.*
    FROM @bae_views::album::search_albums::SearchedAlbums(pattern: :pattern, cap: :limit) AS picked
    CROSS JOIN @crate::reads::albums::SearchedAlbumCard AS card
            ON card.card_album_id = picked.searched_album_id
"#
);

// How many albums a search for `pattern` lists: those that hold it, counting
// at most `cap`. The count needs no order, so it sorts nothing.
coven::read!(
    SearchAlbumCount(pattern: Option<String>, cap: i64) { albums: u64 },
    r#"
    SELECT COUNT(*) AS albums
    FROM (SELECT entry.album_id
          FROM @bae_views::fragments::AlbumListing AS entry
          WHERE entry.album_id IN (
              SELECT found.album_id
              FROM @bae_views::album_search::AlbumsFound(pattern: :pattern) AS found)
          LIMIT :cap) AS counted
"#
);

/// How many albums a media browser's search lists.
const LISTED: u64 = bae_views::SEARCH_RESULT_LIMIT as u64;

/// Follow one page of the albums a search for `query` lists: the albums at
/// the page's places as each write leaves them. No query (`None`) lists none;
/// its page answers with no rows.
pub fn subscribe_search_album_page(
    store: &Store,
    query: Option<LibrarySearchQuery>,
    page: ListPage,
) -> coven::LiveQuery<Vec<BridgeAlbumSearchResult>, DbError> {
    let pattern = query.map(|query| search_pattern(query.as_str()));
    let read = coven::Maybe::new(pattern, |pattern| SearchAlbumsParams {
        pattern: Some(pattern.clone()),
        cap: sql_bound(LISTED),
        offset: sql_bound(page.offset),
        limit: sql_bound(page.limit),
    });
    store.subscribe(read).process(|rows| {
        rows.map(|(_, rows)| rows)
            .unwrap_or_default()
            .into_iter()
            .map(|row| Ok(row.shown.record()?))
            .collect()
    })
}

/// Follow how many albums a search for `query` lists: the albums it finds, up
/// to [`bae_views::SEARCH_RESULT_LIMIT`]. The count runs as a separate query
/// from the pages' rows. No query (`None`) lists none.
pub fn subscribe_search_album_count(
    store: &Store,
    query: Option<LibrarySearchQuery>,
) -> coven::LiveQuery<u64, DbError> {
    let pattern = query.map(|query| search_pattern(query.as_str()));
    let read = coven::Maybe::new(pattern, |pattern| SearchAlbumCountParams {
        pattern: Some(pattern.clone()),
        cap: sql_bound(LISTED),
    });
    store.subscribe(read).process(|rows| match rows {
        Some((_, rows)) => Ok(exactly_one::<SearchAlbumCountParams, _>(rows)?.albums),
        None => Ok(0),
    })
}

#[cfg(test)]
#[path = "albums_tests.rs"]
mod tests;
