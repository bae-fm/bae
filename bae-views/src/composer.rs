//! The composer views: the composers library search finds, and the tracks
//! that perform a work. A composer's own page is `composer_detail`.
//!
//! Its tables and the triggers keeping them are `composer.sql`.

use super::*;
use crate::track_lists::track_ids;
use bae_records::records::browse_fragments::WorkSummary;
use bae_records::records::files::CoverVersion;
use bae_records::records::files::PersonImageVersion;

impl LibraryViews {
    /// The tracks that perform the work `work_id` from `anchor` to `target` in
    /// the order its page lists them.
    pub async fn work_track_range(
        &self,
        work_id: String,
        anchor: String,
        target: String,
    ) -> Result<Vec<String>, DbError> {
        let statement = WorkTrackRangeParams { work: work_id, anchor, target };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    /// The tracks of `picked` that perform the work `work_id`, in the order its
    /// page lists them.
    pub async fn work_picked_tracks(
        &self,
        work_id: String,
        picked: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        let picked = serde_json::json!(picked).to_string();
        Ok(track_ids!(
            self.store.read_rows(WorkPickedTracksParams { work: work_id, picked }).await?
        ))
    }
}

// Each artist the composer list shows (`composer_listing`), with how many
// works it is credited on, and its image's version.
coven::fragment!(
    ListedComposer { listed_id: sql },
    r#"
    SELECT listing.person_id AS listed_id, listing.work_count, artist.*, image.*
    FROM composer_listing AS listing
    JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
      ON artist.person_id = listing.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
"#
);

impl ListedComposer {
    /// The composer as its row shows it.
    pub(crate) fn into_summary(self) -> Result<DbComposerSummary, DbError> {
        let artist = self.artist.into_person()?;
        let version = self.image.and_then(PersonImageVersion::into_version);
        Ok(DbComposerSummary {
            image: bae_records::person_image_ref(&artist.id, version),
            artist,
            work_count: self.work_count,
        })
    }
}

// Each artist the composer list shows, in name order, ties going by id, with
// the counts of works and releases the list sorts by.
#[cfg(test)]
coven::read!(
    ComposerSortCounts { person_id: String, work_count: i64, linked_release_count: i64 },
    r#"
    SELECT listing.person_id, listing.work_count, listing.linked_release_count
    FROM composer_listing AS listing
    ORDER BY listing.name_sort_key, listing.person_id
"#
);

// The first `limit` composers library search finds for `pattern`, in name
// order, ties going by id, each with its place in that order, from 1, how many
// composers these are, and the composer as the composer list shows it.
coven::fragment!(
    FoundComposers(pattern: Option<String>, limit: i64) { place: sql, listed: i64 },
    r#"
    SELECT ROW_NUMBER() OVER (ORDER BY picked.name_sort_key, picked.person_id) AS place,
           COUNT(*) OVER () AS listed, shown.*
    FROM (SELECT listing.person_id, listing.name_sort_key
          FROM composer_listing AS listing
          WHERE listing.person_id IN (
              SELECT matched.person_id
              FROM @crate::album_search::ArtistsFound(pattern: :pattern) AS matched)
          ORDER BY listing.name_sort_key, listing.person_id
          LIMIT :limit) AS picked
    CROSS JOIN @crate::composer::ListedComposer AS shown ON shown.listed_id = picked.person_id
"#
);

// Each track that performs a work, with its place in its work's page, numbered
// from 1.
coven::fragment!(
    WorkPerformedTrack { performed_work_id: sql, page_place: sql, track_id: sql },
    r#"
    SELECT shown.work_id AS performed_work_id,
           ROW_NUMBER() OVER (PARTITION BY shown.work_id
                              ORDER BY shown.title_key, shown.album_id, shown.album_order,
                                       shown.release_id, link.track_position, link.position) AS page_place,
           link.track_id
    FROM @bae_records::records::browse_fragments::WorkPerformances AS shown
    JOIN @bae_records::records::browse_fragments::TrackWorkLink AS link
      ON link.link_id = shown.link_id
"#
);

// The tracks that perform the work `work` numbered from 1 in the order its page
// lists them.
coven::fragment!(
    WorkTracksOrdered(work: String) { track_id: sql, place: sql },
    r#"
    SELECT performed.track_id, performed.page_place AS place
    FROM @crate::composer::WorkPerformedTrack AS performed
    WHERE performed.performed_work_id = :work
"#
);

// The tracks that perform the work `work` from `anchor` to `target` in the order its page lists them.
coven::read!(
    WorkTrackRange(work: String, anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::composer::WorkTracksOrdered(work: :work) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that perform the work `work`, in the order its page lists them.
coven::read!(
    WorkPickedTracks(work: String, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::composer::WorkTracksOrdered(work: :work) AS listed)) AS shown
    ORDER BY shown.place
"#
);

/// A work as its rows show it, with the cover [`CoverVersion`] read for the
/// release whose cover it shows.
pub(crate) fn work_summary(
    work: WorkSummary,
    cover: Option<CoverVersion>,
) -> Result<DbWorkSummary, DbError> {
    let summarized = work.into_summarized()?;
    let representative_cover = match &summarized.representative_release_id {
        Some(id) => bae_records::cover_ref(id, cover.and_then(CoverVersion::into_version)),
        None => None,
    };
    Ok(DbWorkSummary {
        work: summarized.work,
        representative_cover,
        composer_names: summarized.composer_names,
    })
}

#[cfg(test)]
#[path = "composer_tests.rs"]
mod tests;
