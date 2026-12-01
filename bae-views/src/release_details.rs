//! An album's Details and a track's Credits, each one live read: the lists
//! of credits and works come from records' fragments, each name with the page
//! the library has for it, which this crate's artist and composer lists decide.

use super::*;
use crate::album_detail::{ReleaseDetails, TrackCredits};
use crate::release::ReleaseDetailRows;
use bae_records::records::details_rows::{DbDetailsCredit, DbDetailsWork};
use bae_records::records::work_fragments::DbTrackSections;

// The page each name with one opens: the artist's page for an artist the
// artist list shows, else the composer's for one the composer list shows.
coven::fragment!(
    PersonPages { artist_id: String, page: String },
    r#"
    SELECT listing.artist_id AS artist_id, 'artist' AS page
    FROM artist_listing AS listing
    UNION ALL
    SELECT composer.artist_id, 'composer'
    FROM composer_listing AS composer
    WHERE composer.artist_id NOT IN (SELECT artist_id FROM artist_listing)
"#
);

// [`ViewedRelease`](crate::release::ViewedRelease) of the release `release`
// beside its album's row and credits and the release's credit and work lists;
// no row for a release the library does not hold.
coven::read!(
    writer ViewedReleaseDetails(release: String),
    r#"
    SELECT viewed.*, album.*, detailed.*, sections.*
    FROM @crate::release::ViewedRelease AS viewed
    JOIN @bae_records::records::fragments::AlbumRow AS album
      ON album.row_album_id = viewed.album_id
    JOIN @bae_records::records::fragments::DetailedAlbum AS detailed
      ON detailed.detailed_album_id = viewed.album_id
    JOIN @bae_records::records::work_fragments::ReleaseSections(
        pages: (SELECT page.artist_id, page.page
                FROM @crate::release_details::PersonPages AS page)) AS sections
      ON sections.sections_release_id = viewed.detail_release_id
    WHERE viewed.detail_release_id = :release
"#
);

// The credit and work lists of the track `track`; no row for a track the
// library does not hold.
coven::read!(
    writer ViewedTrackCredits(track: String),
    r#"
    SELECT sections.*
    FROM @bae_records::records::work_fragments::TrackSections(
        pages: (SELECT page.artist_id, page.page
                FROM @crate::release_details::PersonPages AS page)) AS sections
    WHERE sections.sections_track_id = :track
"#
);

/// One delivery of a release's Details: its detail rows and its lists.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseDetailsProjection {
    details: Option<DetailsRows>,
}

#[derive(Debug, Clone, PartialEq)]
struct DetailsRows {
    detail: bae_records::DbReleaseDetail,
    album: bae_records::DbAlbum,
    artists: Vec<bae_records::credits::LibraryCredit>,
    credits: Vec<DbDetailsCredit>,
    works: Vec<DbDetailsWork>,
}

/// One delivery of a track's Credits.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackCreditsProjection {
    credits: Option<DbTrackSections>,
}

impl LibraryViews {
    /// Follow the Details of the release `initial` names, or none.
    pub fn subscribe_release_details(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, ReleaseDetailsProjection, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |release_id| {
                Ok(coven::Maybe::new(release_id.clone(), |release| ViewedReleaseDetailsParams {
                    release: release.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<ViewedReleaseDetailsParams, _>(rows))
                    .transpose()?
                    .flatten();
                let details = row
                    .map(|row| {
                        let (credits, works) = row.sections.decoded()?;
                        let ReleaseDetailContext { detail, .. } =
                            ReleaseDetailRows(row.viewed).process_context()?;
                        Ok::<_, DbError>(DetailsRows {
                            detail,
                            album: row.album.into_album()?,
                            artists: row.detailed.into_credits()?,
                            credits,
                            works,
                        })
                    })
                    .transpose()?;
                Ok(ReleaseDetailsProjection { details })
            })
    }

    /// Follow the Credits of the track `initial` names, or none.
    pub fn subscribe_track_credits(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, TrackCreditsProjection, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, |track_id| {
                Ok(coven::Maybe::new(track_id.clone(), |track| ViewedTrackCreditsParams {
                    track: track.clone(),
                }))
            })
            .process(|_, rows| {
                let row = rows
                    .map(|(_, rows)| at_most_one::<ViewedTrackCreditsParams, _>(rows))
                    .transpose()?
                    .flatten();
                let credits = row.map(|row| row.sections.decoded()).transpose()?;
                Ok(TrackCreditsProjection { credits })
            })
    }
}

/// The Details `projection` delivers.
pub fn resolve_release_details_projection(
    projection: ReleaseDetailsProjection,
) -> Option<ReleaseDetails> {
    projection.details.map(|rows| {
        ReleaseDetails::of(rows.detail, rows.album, &rows.artists, rows.credits, rows.works)
    })
}

/// The Credits `projection` delivers.
pub fn resolve_track_credits_projection(
    projection: TrackCreditsProjection,
) -> Option<TrackCredits> {
    projection
        .credits
        .map(|rows| TrackCredits::of(rows.track_id, rows.title, rows.works, rows.credits))
}

#[cfg(test)]
#[path = "release_details_tests.rs"]
mod tests;
