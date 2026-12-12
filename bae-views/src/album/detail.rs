//! The album page's head, and the track list of one release. The page's
//! other reads are bae-bridge's.

use super::*;
use crate::album_detail::{AlbumHead, AlbumRating, AlbumSummary};
use bae_store::{at_most_one, statement_optional};

// The album `album` as its page's head shows it: the album a list shows, and
// the library's rating system for albums with the ratings it shows; no row for
// an album the library does not hold or that has no releases.
coven::read!(
    AlbumHeadOf(album: String),
    r#"
    SELECT summary.*, ratings.*
    FROM @bae_records::records::fragments::AlbumSummary AS summary
    JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS held
      ON held.primary_of_album_id = summary.summary_album_id
    JOIN @bae_members::profiles::fragments::AlbumRatingsShown(album: :album) AS ratings ON 1
    WHERE summary.summary_album_id = :album
"#
);

// The tracks, by side, of the release `release`, each with the rating it shows,
// beside its album's compilation flag; no row for a release the library does not hold.
coven::read!(
    ReleaseTrackListOf(release: String),
    r#"
    SELECT list.*, facts.*
    FROM @bae_records::records::release_detail::ReleaseTrackList(
        given: @bae_members::profiles::fragments::OwnTrackRatings) AS list
    JOIN @bae_records::records::fragments::ReleaseAlbum AS filed
      ON filed.release_id = list.track_list_release_id
    JOIN @bae_records::records::release_detail::ReleaseAlbumFacts AS facts
      ON facts.album_id = filed.album_id
    WHERE list.track_list_release_id = :release
"#
);

/// The album's head as its row reads; `None` for no row.
fn head_of(row: Option<AlbumHeadOfRow>) -> Result<Option<AlbumHead>, DbError> {
    row.map(|row| {
        let summary = row.summary.into_row()?;
        // The page links each credit's name, which a list's line does not.
        let credits = summary.credits()?;
        let artist_line = bae_records::credits::linked_library_line(&credits);
        let mut album = summary.process_with(&credits)?;
        album.artist_line = artist_line;
        let (system, ratings) = row.ratings.into_ratings()?;
        Ok(AlbumHead {
            album: AlbumSummary::from_raw(album),
            rating: AlbumRating::of(system, ratings),
        })
    })
    .transpose()
}

/// The track list of one release as its row reads.
fn release_track_list(
    list: bae_records::records::release_detail::ReleaseTrackList,
    facts: bae_records::records::release_detail::ReleaseAlbumFacts,
) -> Result<crate::album_detail::AlbumTrackList, DbError> {
    let is_compilation = facts.is_compilation();
    let track_groups = list
        .track_groups()?
        .into_iter()
        .map(|group| crate::album_detail::TrackGroup::from_raw(group, is_compilation))
        .collect();
    Ok(crate::album_detail::AlbumTrackList { track_groups })
}

impl LibraryViews {
    /// The head of the album `album_id`'s page, read once. `None` for an
    /// unknown album, or one with no releases.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_album_head(&self, album_id: &str) -> Result<Option<AlbumHead>, DbError> {
        let statement = AlbumHeadOfParams { album: album_id.to_string() };
        self.store.read(move |sql| statement_optional(&sql, &statement)).process(head_of).await
    }

    /// The tracks, by side, of the release `release_id`, read once. `None`
    /// for a release the library does not hold.
    pub async fn find_release_track_list(
        &self,
        release_id: &str,
    ) -> Result<Option<crate::album_detail::AlbumTrackList>, DbError> {
        let statement = ReleaseTrackListOfParams { release: release_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row| row.map(|row| release_track_list(row.list, row.facts)).transpose())
            .await
    }

    /// The credits of the album's artist line, as the records read them, for
    /// tests that check what an import wrote; `None` for an album the library
    /// does not hold.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_db_album_credits(
        &self,
        album_id: &str,
    ) -> Result<Option<Vec<bae_records::credits::LibraryCredit>>, DbError> {
        let statement = AlbumHeadOfParams { album: album_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row: Option<AlbumHeadOfRow>| {
                row.map(|row| row.summary.into_row()?.credits()).transpose()
            })
            .await
    }

    /// The tracks, by side, of the release `release_id` as the library holds
    /// them, unresolved; `None` for a release the library does not hold.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_db_release_track_groups(
        &self,
        release_id: &str,
    ) -> Result<Option<Vec<bae_records::DbTrackGroup>>, DbError> {
        let statement = ReleaseTrackListOfParams { release: release_id.to_string() };
        self.store
            .read(move |sql| statement_optional(&sql, &statement))
            .process(|row| row.map(|row| row.list.track_groups()).transpose())
            .await
    }

    /// Follow the head of the page of the album `initial` names, or none. The
    /// page moves to another album through the request handle, not another
    /// query.
    pub fn subscribe_album_head(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<AlbumHead>, bae_store::DbError> {
        self.store
            .subscribe_reconfigurable(initial, |album_id| {
                Ok(coven::Maybe::new(album_id.clone(), |album| AlbumHeadOfParams {
                    album: album.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<AlbumHeadOfParams, _>(rows))
                    .transpose()?
                    .flatten();
                head_of(row)
            })
    }
}
