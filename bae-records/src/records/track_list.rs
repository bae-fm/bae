//! The tracks an action names, and the order the action puts them in.

use bae_store::{statement_rows, DbError};
use std::collections::BTreeSet;

// The tracks of the JSON array `tracks` that the library holds, each with its
// `place` in the order a given list puts them: the array's.
coven::fragment!(
    GivenTracks(tracks: String) { place: i64 },
    r#"
    SELECT track.id AS track_id, row_number() OVER (ORDER BY given.key) AS place
    FROM json_each(:tracks) AS given
    JOIN tracks AS track ON track.id = given.value
"#
);

// [`GivenTracks`] in the order a picked list puts them: the tracks of the JSON
// array `listed` first, in its order, then the others in the order their
// releases list them, by release, then stored position.
coven::fragment!(
    PickedTracks(tracks: String, listed: String) { place: i64 },
    r#"
    SELECT track.id AS track_id,
           row_number() OVER (ORDER BY shown.key IS NULL, shown.key,
                                       track.release_id, track.position, track.id) AS place
    FROM json_each(:tracks) AS picked
    JOIN tracks AS track ON track.id = picked.value
    LEFT JOIN json_each(:listed) AS shown ON shown.value = track.id
"#
);

coven::read!(
    writer HeldGivenTracks(tracks: &'p str),
    r#"
    SELECT held.track_id
    FROM @crate::records::track_list::GivenTracks(tracks: :tracks) AS held
    ORDER BY held.place
"#
);

coven::read!(
    writer HeldPickedTracks(tracks: &'p str, listed: &'p str),
    r#"
    SELECT held.track_id
    FROM @crate::records::track_list::PickedTracks(tracks: :tracks, listed: :listed) AS held
    ORDER BY held.place
"#
);

// Every id of a picked list in its order, those the library lacks first: they
// have no place.
coven::read!(
    writer NamedPickedTracks(tracks: &'p str, listed: &'p str) { track_id: String },
    r#"
    SELECT named.value AS track_id
    FROM json_each(:tracks) AS named
    LEFT JOIN @crate::records::track_list::PickedTracks(tracks: :tracks, listed: :listed) AS held
        ON held.track_id = named.value
    WHERE named.value IS NOT NULL
    ORDER BY held.place, named.key
"#
);

/// The tracks an action names, and the order it puts them in: the order a
/// caller gives, or, for tracks a person picked, the order of the list they
/// picked them in, or their releases' order when that list has none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackList {
    /// In the order given; a track named twice goes in twice.
    Given(Vec<String>),
    /// Tracks a person picked, which have no order of their own: each goes
    /// in once. `listed` is the picked tracks a list shows, each once, in the
    /// list's order, and they go first in that order; the others go in the
    /// order their release lists them (by release, then stored position).
    Picked { ids: BTreeSet<String>, listed: Vec<String> },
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
    /// Tracks picked in a list that has no order of its own, which go in the
    /// order their releases list them.
    pub fn picked(ids: impl IntoIterator<Item = String>) -> Self {
        Self::Picked { ids: ids.into_iter().collect(), listed: Vec::new() }
    }

    /// Tracks picked in a list that shows `listed`, the picked tracks it
    /// has, each once, in its order.
    pub fn picked_in_list(ids: impl IntoIterator<Item = String>, listed: Vec<String>) -> Self {
        Self::Picked { ids: ids.into_iter().collect(), listed }
    }

    /// How many tracks the list names: a given list counts a track named
    /// twice twice, a picked list each pick once.
    pub fn track_count(&self) -> usize {
        match self {
            Self::Given(ids) => ids.len(),
            Self::Picked { ids, .. } => ids.len(),
        }
    }

    /// The list's ids as a JSON array, for `json_each`.
    pub fn ids_json(&self) -> String {
        match self {
            Self::Given(ids) => serde_json::to_string(ids),
            Self::Picked { ids, .. } => serde_json::to_string(ids),
        }
        .expect("track ids serialize as JSON")
    }

    /// The tracks a list put first, as a JSON array: none for a given list.
    pub fn listed_json(&self) -> String {
        match self {
            Self::Given(_) => Ok("[]".to_string()),
            Self::Picked { listed, .. } => serde_json::to_string(listed),
        }
        .expect("track ids serialize as JSON")
    }

    /// The list's ids in its order, read in `sql`: every one it names, or
    /// only those the library holds, as `reading` says.
    pub fn ordered_on(
        &self,
        sql: &impl bae_store::WriterRead,
        reading: TrackReading,
    ) -> Result<Vec<String>, DbError> {
        let ids = self.ids_json();
        let tracks = ids.as_str();
        let listed = self.listed_json();
        let listed = listed.as_str();
        Ok(match (self, reading) {
            (Self::Given(ids), TrackReading::Named) => ids.clone(),
            (Self::Given(_), TrackReading::Held) => {
                statement_rows(sql, &HeldGivenTracksParams { tracks })?
                    .into_iter()
                    .map(|row| row.track_id)
                    .collect()
            }
            (Self::Picked { .. }, TrackReading::Named) => {
                statement_rows(sql, &NamedPickedTracksParams { tracks, listed })?
                    .into_iter()
                    .map(|row| row.track_id)
                    .collect()
            }
            (Self::Picked { .. }, TrackReading::Held) => {
                statement_rows(sql, &HeldPickedTracksParams { tracks, listed })?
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
        sql: &impl bae_store::WriterRead,
    ) -> Result<Vec<String>, DbError> {
        let reading = match self {
            Self::Given(_) => TrackReading::Named,
            Self::Picked { .. } => TrackReading::Held,
        };
        let ordered = self.ordered_on(sql, reading)?;
        if let Self::Picked { ids, .. } = self {
            for id in ids {
                if !ordered.contains(id) {
                    tracing::warn!(track_id = %id, "picked track the library lacks left out");
                }
            }
        }
        Ok(ordered)
    }
}

#[cfg(test)]
#[path = "track_list_tests.rs"]
mod tests;
