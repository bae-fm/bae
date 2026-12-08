use super::*;

// Each track the library holds among those the JSON array `ids` names.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    HeldTrackIds(ids: String),
    r#"
    SELECT track.id
    FROM tracks AS track
    WHERE track.id IN (SELECT asked.value FROM json_each(:ids) AS asked)
"#
);

// The tracks the JSON array `ids` of album and track ids names, in the
// array's order: an album's are the tracks of its primary release, in playing
// order, and a track's is itself. A row with no `track_id` is for an album
// whose primary release has no track, `album_id` naming it, or for an id of
// no album and no track.
coven::read!(
    NamedTrackIds(ids: String) {
        asked_id: Option<String>,
        track_id: Option<String>,
    },
    r#"
    SELECT asked.value AS asked_id, album.id AS album_id,
           COALESCE(held.id, lone.id) AS track_id
    FROM json_each(:ids) AS asked
    LEFT JOIN albums AS album ON album.id = asked.value
    LEFT JOIN tracks AS held
           ON held.release_id =
              @crate::records::fragments::AlbumPrimaryRelease(parent: album)
    LEFT JOIN tracks AS lone ON lone.id = asked.value AND album.id IS NULL
    ORDER BY asked.key, held.position, held.id
"#
);

/// An id that names no album and no track the library holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownTrackSource(pub String);

// The track `track`; no row when the library holds no such track.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    OneTrack(track: String),
    r#"
    SELECT held.*
    FROM @crate::records::browse_fragments::TrackRecord AS held
    WHERE held.track_id = :track
"#
);

// The ids of the release `release`'s tracks, in its order.
coven::read!(
    TrackIdsOfRelease(release: String),
    r#"
    SELECT track.id
    FROM tracks AS track
    WHERE track.release_id = :release
    ORDER BY track.position, track.id
"#
);

// The tracks from `anchor` to `target`, both included, in their release's
// order; only `target` when `anchor` is no track of its release, and none
// when the library holds no track `target`.
coven::read!(
    TrackIdsBetween(anchor: String, target: String),
    r#"
    SELECT picked.id
    FROM (SELECT t.id, t.position
          FROM tracks AS t
          JOIN tracks AS target ON target.id = :target
          JOIN tracks AS anchor
            ON anchor.id = :anchor AND anchor.release_id = target.release_id
          WHERE t.release_id = target.release_id
            AND ((t.position, t.id) BETWEEN (anchor.position, anchor.id)
                                        AND (target.position, target.id)
              OR (t.position, t.id) BETWEEN (target.position, target.id)
                                        AND (anchor.position, anchor.id))
          UNION ALL
          SELECT alone.id, alone.position
          FROM tracks AS alone
          WHERE alone.id = :target
            AND NOT EXISTS (SELECT 1 FROM tracks AS other
                            WHERE other.id = :anchor
                              AND other.release_id = alone.release_id)) AS picked
    ORDER BY picked.position, picked.id
"#
);

// Every track id in the library, by release, then position and id.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    AllTrackIds,
    r#"
    SELECT track.id
    FROM tracks AS track
    ORDER BY track.release_id, track.position, track.id
"#
);

// The release `release`'s tracks, in its order.
coven::read!(
    TracksOfRelease(release: String),
    r#"
    SELECT held.*
    FROM @crate::records::browse_fragments::TrackRecord AS held
    JOIN tracks AS ordered ON ordered.id = held.track_id
    WHERE ordered.release_id = :release
    ORDER BY ordered.position, ordered.id
"#
);

impl Records {
    /// The track ids that `ids`, of albums and tracks, name, in their order:
    /// an album's are the tracks of its primary release, none when it has no
    /// release or that release no track. The first id of no album and no
    /// track the library holds is the answer instead.
    pub async fn track_ids_of_albums_and_tracks(
        &self,
        ids: &[String],
    ) -> Result<Result<Vec<String>, UnknownTrackSource>, DbError> {
        let statement = NamedTrackIdsParams { ids: serde_json::json!(ids).to_string() };
        let rows = self.store.read_rows(statement).await?;
        let mut track_ids = Vec::with_capacity(rows.len());
        for row in rows {
            match (row.track_id, row.album_id) {
                (Some(track_id), _) => track_ids.push(track_id),
                (None, Some(_album_without_tracks)) => {}
                (None, None) => {
                    let id = row.asked_id.ok_or_else(|| {
                        DbError::unreadable("a list of ids", "an entry that is NULL")
                    })?;
                    return Ok(Err(UnknownTrackSource(id)));
                }
            }
        }
        Ok(Ok(track_ids))
    }

    /// Write one medium row of a release, for a test that builds a release row
    /// by row.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_release_medium(&self, medium: &DbReleaseMedium) -> Result<(), DbError> {
        let medium = medium.clone();
        self.store.call_sql(move |sql| insert_release_medium_row(&sql, &medium)).await
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_track(&self, track: &DbTrack) -> Result<(), DbError> {
        let track = track.clone();
        self.store.call_sql(move |sql| insert_track_row(&sql, &track)).await
    }

    /// A release's mediums, in order, for a test that reads a release's
    /// rows back.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_release_mediums(
        &self,
        release_id: &str,
    ) -> Result<Vec<DbReleaseMedium>, DbError> {
        let release_id = release_id.to_string();
        self.store.read(move |sql| release_mediums_on(&sql, &release_id)).await
    }

    /// Where each of `track_ids` sits on its release, in their order, leaving
    /// out a track the library does not hold.
    pub async fn track_places(&self, track_ids: &[String]) -> Result<Vec<DbTrackPlace>, DbError> {
        let track_ids = track_ids.to_vec();
        self.store.read(move |sql| super::release_tracks::track_places_on(&sql, &track_ids)).await
    }

    /// Find track by ID. Caller-provided ID — may not exist.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_track_by_id(&self, track_id: &str) -> Result<Option<DbTrack>, DbError> {
        let track_id = track_id.to_string();
        let statement = OneTrackParams { track: track_id };
        let row =
            self.store.read(move |sql| bae_store::statement_optional(&sql, &statement)).await?;
        row.map(|row| row.held.into_track()).transpose()
    }
    /// Ordered track IDs for a release — cheaper than `get_tracks_for_release`
    /// when the caller only needs IDs (queue building, play context).
    pub async fn get_track_ids_for_release(
        &self,
        release_id: &str,
    ) -> Result<Vec<String>, DbError> {
        let release_id = release_id.to_string();
        let statement = TrackIdsOfReleaseParams { release: release_id };
        Ok(self.store.read_rows(statement).await?.into_iter().map(|row| row.id).collect())
    }

    /// The tracks from `anchor_id` to `target_id`, both included, in the
    /// order their release lists them: what a shift-click on `target_id`
    /// picks after a pick of `anchor_id`. The function returns only the
    /// target when the anchor is not a track of the target's release, and an
    /// empty list when the library holds no track `target_id`.
    pub async fn track_ids_between(
        &self,
        anchor_id: String,
        target_id: String,
    ) -> Result<Vec<String>, DbError> {
        let statement = TrackIdsBetweenParams { anchor: anchor_id, target: target_id };
        Ok(self.store.read_rows(statement).await?.into_iter().map(|row| row.id).collect())
    }

    /// The tracks a person picked, each once, in the order their release
    /// lists them (by release, then stored position). A pick the library lacks
    /// comes first, so a write that adds the tracks refuses it.
    pub async fn picked_tracks_in_order(
        &self,
        track_ids: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        let picked = TrackList::Picked(track_ids.into_iter().collect());
        self.store.read(move |sql| picked.ordered_on(&sql, TrackReading::Named)).await
    }

    /// Every track id in the library, in a deterministic base order (the same
    /// order across calls, so a listing pages through a stable list): by
    /// release, then stored position, id — the order the playback queue's
    /// library play unshuffles into.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_all_track_ids(&self) -> Result<Vec<String>, DbError> {
        Ok(self
            .store
            .read_rows(AllTrackIdsParams {})
            .await?
            .into_iter()
            .map(|row| row.id)
            .collect())
    }

    /// The subset of `track_ids` that exist in the tracks table. The returned
    /// order is unspecified; a caller that needs one must re-derive it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn filter_existing_track_ids(
        &self,
        track_ids: &[String],
    ) -> Result<Vec<String>, DbError> {
        let statement = HeldTrackIdsParams { ids: serde_json::json!(track_ids).to_string() };
        Ok(self.store.read_rows(statement).await?.into_iter().map(|row| row.id).collect())
    }

    /// Ordered by the release’s stored track positions.
    pub async fn get_tracks_for_release(&self, release_id: &str) -> Result<Vec<DbTrack>, DbError> {
        let release_id = release_id.to_string();
        let statement = TracksOfReleaseParams { release: release_id };
        self.store
            .read_rows(statement)
            .await?
            .into_iter()
            .map(|row| row.held.into_track())
            .collect()
    }
}

// Each track with its medium, and each medium.
#[cfg(test)]
coven::read!(
    TracksAndMediums { id: Option<String>, medium_id: Option<String>, medium: Option<String> },
    r#"
    SELECT track.id, track.medium_id, NULL AS medium FROM tracks AS track
    UNION ALL
    SELECT NULL AS id, NULL AS medium_id, medium.id AS medium FROM release_mediums AS medium
"#
);

/// Every track with its medium, and every medium row.
#[cfg(test)]
pub(crate) fn tracks_and_mediums(
) -> bae_store::test_devices::ComparedRead<TracksAndMediumsParams, impl std::fmt::Debug> {
    bae_store::test_devices::ComparedRead::new(TracksAndMediumsParams {}, |row| {
        (row.id, row.medium_id, row.medium)
    })
}

// The tracks that sit on no medium row the library holds.
#[cfg(test)]
coven::read!(
    TracksOnMissingMediums,
    r#"
    SELECT track.id FROM tracks AS track
    LEFT JOIN release_mediums AS medium ON medium.id = track.medium_id
    WHERE medium.id IS NULL
"#
);

// Move every track on the medium `:from` to the medium `:to`, as a layout
// edit that empties a medium does.
#[cfg(test)]
coven::write!(
    MoveTracksBetweenMediums(from: &'p str, to: &'p str),
    "UPDATE tracks SET medium_id = :to WHERE medium_id = :from"
);

// Each track of the release `:release` with its number, in play order.
#[cfg(test)]
coven::read!(
    TrackNumbersOfRelease(release: String) { track_number: u32 },
    r#"
    SELECT track.id, track.track_number FROM tracks AS track
    WHERE track.release_id = :release ORDER BY track.position
"#
);

// A one-sided CD medium of the release `:release_id` at place 1.
#[cfg(test)]
coven::write!(
    PlantMedium(id: &'p str, release_id: &'p str, created_at: &'p str),
    r#"
    INSERT INTO release_mediums (id, release_id, position, medium, side_count, created_at)
    VALUES (:id, :release_id, 1, 'cd', 1, :created_at)
"#
);

// A three-minute track, number 1 on side 1 of the medium `:medium_id`.
#[cfg(test)]
coven::write!(
    PlantTrack(id: &'p str, release_id: &'p str, medium_id: &'p str, created_at: &'p str),
    r#"
    INSERT INTO tracks (id, release_id, title, medium_id, side, track_number, duration_ms, created_at)
    VALUES (:id, :release_id, 'Track Title', :medium_id, 1, 1, 180000, :created_at)
"#
);

#[cfg(test)]
#[path = "track_tests.rs"]
mod tests;
