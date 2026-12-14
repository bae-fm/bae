//! The tracks and works whose titles library search finds (§2.3), as
//! fragments that read the search tables' indexes, and the ranges and picks of
//! the tracks a search lists.

use super::*;
use crate::track_lists::track_ids;

impl LibraryViews {
    /// The tracks whose title `query` finds from `anchor` to `target` in the
    /// order the search lists them, title order with ties going by id.
    pub async fn search_track_range(
        &self,
        query: &crate::LibrarySearchQuery,
        anchor: String,
        target: String,
    ) -> Result<Vec<String>, DbError> {
        let statement =
            FoundTrackRangeParams { pattern: Some(search_pattern(query.as_str())), anchor, target };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }

    /// The tracks of `picked` that the search for `query` finds, in the order
    /// it lists them.
    pub async fn search_picked_tracks(
        &self,
        query: &crate::LibrarySearchQuery,
        picked: Vec<String>,
    ) -> Result<Vec<String>, DbError> {
        let picked = serde_json::json!(picked).to_string();
        let statement =
            FoundPickedTracksParams { pattern: Some(search_pattern(query.as_str())), picked };
        Ok(track_ids!(self.store.read_rows(statement).await?))
    }
}

// The search entries of the tracks whose title holds the search pattern
// `pattern`, none for no pattern.
coven::fragment!(
    TracksTitled complete(pattern: Option<String>) { entry: sql },
    r#"
    SELECT titled.rowid AS entry FROM track_search AS titled WHERE titled.title GLOB :pattern
"#
);

// The tracks whose title holds the search pattern `pattern`, none for no
// pattern, each with its title's sort key, which its search entry holds. A read
// that takes them in title order, ties going by id, walks the entries' title
// index, tests each entry against the titles the search finds, and stops at its
// limit, computing no key. `INDEXED BY` holds the walk to that index: left to
// choose, SQLite reads the entries the search finds and sorts them all.
coven::fragment!(
    TracksFoundByTitle complete(pattern: Option<String>),
    r#"
    SELECT entry.track_id, entry.title_sort_key
    FROM track_search_entry AS entry INDEXED BY idx_track_search_entry_title
    WHERE entry.entry IN (
        SELECT titled.entry
        FROM @crate::library_search::TracksTitled(pattern: :pattern) AS titled)
"#
);

// The tracks that hold the search pattern `pattern` numbered from 1 in the order
// the search lists them: title order, ties going by id. Every track the search
// finds, which its results list the first of.
coven::fragment!(
    FoundTracksOrdered(pattern: Option<String>) { track_id: String, place: i64 },
    r#"
    SELECT found.track_id,
           ROW_NUMBER() OVER (ORDER BY found.title_sort_key, found.track_id) AS place
    FROM @crate::library_search::TracksFoundByTitle(pattern: :pattern) AS found
"#
);

// The tracks the search `pattern` finds from `anchor` to `target` in the order its results list them.
coven::read!(
    FoundTrackRange(pattern: Option<String>, anchor: String, target: String),
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::TrackRangeIn(
        anchor: :anchor, target: :target, ordered: (SELECT listed.track_id, listed.place FROM @crate::library_search::FoundTracksOrdered(pattern: :pattern) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The tracks of the JSON array `picked` that the search `pattern` finds, in the order its results list them.
coven::read!(
    FoundPickedTracks(pattern: Option<String>, picked: String) { track_id: String },
    r#"
    SELECT shown.track_id
    FROM @bae_records::records::track_list::PickedTracksIn(
        picked: :picked, ordered: (SELECT listed.track_id, listed.place FROM @crate::library_search::FoundTracksOrdered(pattern: :pattern) AS listed)) AS shown
    ORDER BY shown.place
"#
);

// The search entries of the works whose title holds the search pattern
// `pattern`, none for no pattern.
coven::fragment!(
    WorksTitled complete(pattern: Option<String>) { entry: sql },
    r#"
    SELECT titled.rowid AS entry FROM work_search AS titled WHERE titled.title GLOB :pattern
"#
);

// The works whose title holds the search pattern `pattern`, each with its
// title's sort key. A read that takes them in title order walks the entries'
// title index, as [`TracksFoundByTitle`] does for tracks.
coven::fragment!(
    WorksFoundByTitle complete(pattern: Option<String>),
    r#"
    SELECT entry.work_id, entry.title_sort_key
    FROM work_search_entry AS entry INDEXED BY idx_work_search_entry_title
    WHERE entry.entry IN (
        SELECT titled.entry
        FROM @crate::library_search::WorksTitled(pattern: :pattern) AS titled)
"#
);
