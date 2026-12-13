//! The head of the album page: the album and how its ratings show.

use crate::types::{BridgeAlbum, BridgeAlbumRating};
use bae_members::profiles::fragments::AlbumRatingsShown;
use bae_records::records::fragments::AlbumSummary;
use bae_store::{DbError, Store};

// The album `album` as its page's head shows it: the album a list shows, with
// its credit line linked, and the library's rating system for albums with the
// ratings it shows; no row for an album the library does not hold or that has
// no releases.
coven::read!(
    AlbumHeadOf(album: String)
    record Option<BridgeAlbumHead> {
        album: crate::types::BridgeAlbum = crate::reads::album_head::album(summary)?,
        rating: crate::types::BridgeAlbumRating = crate::reads::album_head::rating(ratings)?,
    },
    r#"
    SELECT summary.*, ratings.*
    FROM @bae_records::records::fragments::AlbumSummary AS summary
    JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS held
      ON held.primary_of_album_id = summary.summary_album_id
    LEFT JOIN @bae_members::profiles::fragments::AlbumRatingsShown(album: :album) AS ratings ON 1
    WHERE summary.summary_album_id = :album
"#
);

/// The album `summary` is of. The page links each credit's name, which a
/// list's line does not.
pub(crate) fn album(summary: AlbumSummary) -> Result<BridgeAlbum, DbError> {
    let summary = summary.into_row()?;
    let credits = summary.credits()?;
    let artist_line = bae_records::credits::linked_library_line(&credits);
    let mut album = summary.process_with(&credits)?;
    album.artist_line = artist_line;
    Ok(bae_bridge_shared::reads::album_card::bridge_album(album))
}

/// The album's ratings as the library's rating system for albums shows them.
pub(crate) fn rating(ratings: Option<AlbumRatingsShown>) -> Result<BridgeAlbumRating, DbError> {
    let ratings = ratings
        .ok_or_else(|| DbError::unreadable("the library's album rating system", "no row"))?;
    let (system, ratings) = ratings.into_ratings()?;
    Ok(BridgeAlbumRating::of(system, ratings))
}

/// Follow the head of the page of the album the request names, from none. The
/// page moves to another album through the request handle.
pub fn subscribe_album_head(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<BridgeAlbumHead>, DbError> {
    store
        .subscribe_reconfigurable(None::<String>, |album_id| {
            Ok(coven::Maybe::new(album_id.clone(), |album: &String| AlbumHeadOfParams {
                album: album.clone(),
            }))
        })
        .process(|_, rows| {
            let head = rows.map(|(_, rows)| AlbumHeadOfRow::records(rows));
            Ok(head.transpose()?.flatten())
        })
}

/// The head of the page of the album `album_id`, read once. `None` for an
/// unknown album, or one with no releases.
#[cfg(test)]
pub async fn find_album_head(
    store: &Store,
    album_id: &str,
) -> Result<Option<BridgeAlbumHead>, DbError> {
    let statement = AlbumHeadOfParams { album: album_id.to_string() };
    store
        .read(move |sql| Ok(sql.reads(&statement)?))
        .process(|rows| Ok(AlbumHeadOfRow::records(rows)?))
        .await
}

#[cfg(test)]
#[path = "album_head_tests.rs"]
mod tests;
