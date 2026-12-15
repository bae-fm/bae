//! The tracks an action names, and the order the action puts them in.

use bae_store::{statement_rows, DbError};
use std::collections::BTreeSet;

// The tracks of the JSON array `tracks` that the library holds, each with its
// `place` in the order a given list puts them: the array's.
coven::fragment!(
    GivenTracks complete(tracks: String) { place: i64 },
    r#"
    SELECT track.id AS track_id, row_number() OVER (ORDER BY given.key) AS place
    FROM json_each(:tracks) AS given
    JOIN tracks AS track ON track.id = given.value
"#
);

// [`GivenTracks`] in the order a picked list puts them: the order their
// releases list them, by release, then stored position.
coven::fragment!(
    PickedTracks complete(tracks: String) { place: i64 },
    r#"
    SELECT track.id AS track_id,
           row_number() OVER (ORDER BY track.release_id, track.position, track.id) AS place
    FROM json_each(:tracks) AS picked
    JOIN tracks AS track ON track.id = picked.value
"#
);

// The tracks of the list `ordered`, which numbers its rows from 1 in the order
// a screen shows them (a track can be in two rows), from the first row of
// `anchor` to the first row of `target`, both included, whichever comes first,
// each track once at its first row in the range, with that row's `place`. With
// no row of `anchor`, the target alone; with no row of `target`, none.
coven::fragment!(
    TrackRangeIn complete(anchor: String, target: String)
        with ordered(track_id TEXT, place INTEGER) { track_id: String, place: i64 },
    r#"
    SELECT shown.track_id, MIN(shown.place) AS place
    FROM ordered AS shown
    JOIN (SELECT (SELECT MIN(from_row.place) FROM ordered AS from_row
                  WHERE from_row.track_id = :anchor) AS anchor_place,
                 (SELECT MIN(to_row.place) FROM ordered AS to_row
                  WHERE to_row.track_id = :target) AS target_place) AS bounds
    WHERE bounds.target_place IS NOT NULL
      AND CASE WHEN bounds.anchor_place IS NULL
               THEN shown.track_id = :target
               ELSE shown.place BETWEEN min(bounds.anchor_place, bounds.target_place)
                                    AND max(bounds.anchor_place, bounds.target_place)
          END
    GROUP BY shown.track_id
"#
);

// Each track of the JSON array `picked` once, with its first row in the list
// `ordered` as `place`: the tracks the list shows first, in its order, then
// the others, which the list lacks, in the order their release lists them
// (by release, then stored position), and a pick the library lacks before
// those, so a write that adds the tracks refuses it as it refuses any track
// the library lacks.
coven::fragment!(
    PickedTracksIn complete(picked: String)
        with ordered(track_id TEXT, place INTEGER) { track_id: String, place: i64 },
    r#"
    SELECT CAST(wanted.value AS TEXT) AS track_id,
           row_number() OVER (ORDER BY MIN(shown.place) IS NULL, MIN(shown.place),
                                       track.release_id, track.position, wanted.value) AS place
    FROM json_each(:picked) AS wanted
    LEFT JOIN ordered AS shown ON shown.track_id = wanted.value
    LEFT JOIN tracks AS track ON track.id = wanted.value
    WHERE wanted.value IS NOT NULL
    GROUP BY wanted.value
"#
);

coven::read!(
    HeldGivenTracks(tracks: &'p str),
    r#"
    SELECT held.track_id
    FROM @crate::records::track_list::GivenTracks(tracks: :tracks) AS held
    ORDER BY held.place
"#
);

coven::read!(
    HeldPickedTracks(tracks: &'p str),
    r#"
    SELECT held.track_id
    FROM @crate::records::track_list::PickedTracks(tracks: :tracks) AS held
    ORDER BY held.place
"#
);

// Every id of a picked list in its order, those the library lacks first: they
// have no place.
coven::read!(
    NamedPickedTracks(tracks: &'p str) { track_id: String },
    r#"
    SELECT named.value AS track_id
    FROM json_each(:tracks) AS named
    LEFT JOIN @crate::records::track_list::PickedTracks(tracks: :tracks) AS held
        ON held.track_id = named.value
    WHERE named.value IS NOT NULL
    ORDER BY held.place, named.key
"#
);

/// The tracks an action names, and the order it puts them in: the order a
/// caller gives, or, for tracks a person picked, the order their release
/// lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackList {
    /// In the order given; a track named twice goes in twice.
    Given(Vec<String>),
    /// Tracks a person picked, which have no order of their own: each goes
    /// in once, in the order its release lists it (by release, then stored
    /// position).
    Picked(BTreeSet<String>),
    /// Tracks a person picked in a list that shows them, which the list's own
    /// read already put in the order an action takes them: each once, the
    /// ones the library lacks first.
    PickedInList(Vec<String>),
}

/// Which of a list's tracks a read of it returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackReading {
    /// Every track the list names, in its order. A picked track the library
    /// lacks comes first, so a write that adds the tracks refuses it as it
    /// refuses any track the library lacks.
    Named,
    /// Only the tracks the library holds, in the list's order.
    Held,
}

/// A list in the order given.
impl From<Vec<String>> for TrackList {
    fn from(ids: Vec<String>) -> Self {
        Self::Given(ids)
    }
}

impl TrackList {
    /// How many tracks the list names: a given list counts a track named
    /// twice twice, a picked list each pick once.
    pub fn track_count(&self) -> usize {
        match self {
            Self::Given(ids) => ids.len(),
            Self::Picked(ids) => ids.len(),
            Self::PickedInList(ids) => ids.len(),
        }
    }

    /// The list's ids as a JSON array, for `json_each`.
    pub fn ids_json(&self) -> String {
        match self {
            Self::Given(ids) => serde_json::to_string(ids),
            Self::Picked(ids) => serde_json::to_string(ids),
            Self::PickedInList(ids) => serde_json::to_string(ids),
        }
        .expect("track ids serialize as JSON")
    }

    /// The list's ids in its order, read in `sql`: every one it names, or
    /// only those the library holds, as `reading` says.
    pub fn ordered_on(
        &self,
        sql: &impl bae_store::ReadStatements,
        reading: TrackReading,
    ) -> Result<Vec<String>, DbError> {
        let ids = self.ids_json();
        let tracks = ids.as_str();
        Ok(match (self, reading) {
            (Self::Given(ids) | Self::PickedInList(ids), TrackReading::Named) => ids.clone(),
            (Self::Given(_) | Self::PickedInList(_), TrackReading::Held) => {
                statement_rows(sql, &HeldGivenTracksParams { tracks })?
                    .into_iter()
                    .map(|row| row.track_id)
                    .collect()
            }
            (Self::Picked(_), TrackReading::Named) => {
                statement_rows(sql, &NamedPickedTracksParams { tracks })?
                    .into_iter()
                    .map(|row| row.track_id)
                    .collect()
            }
            (Self::Picked(_), TrackReading::Held) => {
                statement_rows(sql, &HeldPickedTracksParams { tracks })?
                    .into_iter()
                    .map(|row| row.track_id)
                    .collect()
            }
        })
    }

    /// The list's ids in its order for an action that leaves out what the
    /// person picked and the library lacks: a given list's every id, and a
    /// picked list's held ids. Each pick left out goes in a warning, since
    /// the app shows nothing of them.
    pub fn ordered_leaving_out_missing_picks(
        &self,
        sql: &impl bae_store::ReadStatements,
    ) -> Result<Vec<String>, DbError> {
        let reading = match self {
            Self::Given(_) => TrackReading::Named,
            Self::Picked(_) | Self::PickedInList(_) => TrackReading::Held,
        };
        let ordered = self.ordered_on(sql, reading)?;
        let picked: Vec<&String> = match self {
            Self::Given(_) => Vec::new(),
            Self::Picked(picked) => picked.iter().collect(),
            Self::PickedInList(picked) => picked.iter().collect(),
        };
        for id in picked {
            if !ordered.contains(id) {
                tracing::warn!(track_id = %id, "picked track the library lacks left out");
            }
        }
        Ok(ordered)
    }
}

#[cfg(test)]
#[path = "track_list_tests.rs"]
mod tests;
