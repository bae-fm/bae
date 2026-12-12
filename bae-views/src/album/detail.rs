//! The track list of one release. The album page's reads are bae-bridge's.

use super::*;
use bae_store::statement_optional;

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
}
