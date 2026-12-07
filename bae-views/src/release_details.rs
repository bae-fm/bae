//! An album's Details and a track's Credits, each one live read: the lists
//! of credits and works come from records' fragments, each name with the page
//! the library has for it, which this crate's artist and composer lists decide.

use super::*;
use crate::album_detail::{ReleaseDetails, TrackCredits};
use crate::release::ReleaseDetailRows;

// The page each name the lists show opens: the artist's page for an artist the
// artist list shows, else the composer's for one the composer list shows. A
// name in neither list opens the artist's page.
coven::fragment!(
    PersonPages { person_id: String, page: String, picture: Option<String> },
    r#"
    SELECT listing.person_id AS person_id, 'artist' AS page, image.version AS picture
    FROM artist_listing AS listing
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
    UNION ALL
    SELECT composer.person_id, 'composer', image.version
    FROM composer_listing AS composer
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = composer.person_id
    WHERE composer.person_id NOT IN (SELECT person_id FROM artist_listing)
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
        release: :release,
        pages: (SELECT page.person_id, page.page, page.picture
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
        pages: (SELECT page.person_id, page.page, page.picture
                FROM @crate::release_details::PersonPages AS page)) AS sections
    WHERE sections.sections_track_id = :track
"#
);

impl LibraryViews {
    /// Follow the Details of the release `initial` names, or none.
    pub fn subscribe_release_details(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<ReleaseDetails>, bae_store::DbError>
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
                        Ok::<_, DbError>(ReleaseDetails::of(
                            detail,
                            row.album.into_album()?,
                            &row.detailed.into_credits()?,
                            credits,
                            works,
                        ))
                    })
                    .transpose()?;
                Ok(details)
            })
    }

    /// Follow the Credits of the track `initial` names, or none.
    pub fn subscribe_track_credits(
        &self,
        initial: Option<String>,
    ) -> coven::ReconfigurableLiveQuery<Option<String>, Option<TrackCredits>, bae_store::DbError>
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
                let credits = row
                    .map(|row| {
                        let rows = row.sections.decoded()?;
                        Ok::<_, DbError>(TrackCredits::of(
                            rows.track_id,
                            rows.title,
                            rows.position_text,
                            rows.works,
                            rows.credits,
                        ))
                    })
                    .transpose()?;
                Ok(credits)
            })
    }
}

#[cfg(test)]
#[path = "release_details_tests.rs"]
mod tests;
