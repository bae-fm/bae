//! Library-search policy: what counts as a searchable query, and how many
//! results a search returns. Both are domain decisions; they live here once so no
//! surface (the desktop title bar, the mobile search fields, the MCP tool) decides
//! them differently — or, as the MCP tool did, not at all.
//!
//! Its tables and the triggers keeping them are `search.sql`.

/// A non-blank library search query. [`parse`](Self::parse) is the single
/// definition of "what counts as a searchable query": it trims surrounding
/// whitespace and rejects an empty or all-whitespace string. A blank query is
/// therefore never turned into a pattern that matches — and returns — every
/// row; it is simply not a search.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibrarySearchQuery(String);

impl LibrarySearchQuery {
    /// Trim `raw` and return the query, or `None` when nothing is left — the one
    /// place surfaces route a raw input through, instead of each applying their own
    /// trim/blank rule (or none).
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(Self(trimmed.to_string()))
        }
    }

    /// The trimmed, non-blank query text, for the pattern the DB builds.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// How many results a library search returns. The one place this is decided —
/// surfaces take no limit of their own.
pub const SEARCH_RESULT_LIMIT: usize = 50;

// The ids of the tracks whose title holds the search pattern `pattern`, in
// title order, ties going by id.
#[cfg(test)]
coven::read!(
    TracksFoundInOrder(pattern: Option<String>) { track_id: String },
    r#"
    SELECT found.track_id
    FROM @crate::library_search::TracksFoundByTitle(pattern: :pattern) AS found
    ORDER BY found.title_sort_key, found.track_id
"#
);

// The ids of the works whose title holds the search pattern `pattern`, in
// title order, ties going by id.
#[cfg(test)]
coven::read!(
    WorksFoundInOrder(pattern: Option<String>) { work_id: String },
    r#"
    SELECT found.work_id
    FROM @crate::library_search::WorksFoundByTitle(pattern: :pattern) AS found
    ORDER BY found.title_sort_key, found.work_id
"#
);

// The title of the work `work`.
#[cfg(test)]
coven::read!(
    WorkTitle(work: String),
    r#"
    SELECT work.title
    FROM @bae_records::records::browse_fragments::WorkSummary AS work
    WHERE work.work_id = :work
"#
);

// How many track and work search entries hold a title key other than their
// title's in the language this device orders names in, and how many entries
// there are of each.
#[cfg(test)]
coven::read!(
    StaleSearchKeys { stale_tracks: i64, tracks: i64, stale_works: i64, works: i64 },
    r#"
    SELECT (SELECT COUNT(*) FROM track_search_entry AS entry
            JOIN @bae_records::records::spread_fragments::TrackRow AS track
                ON track.track_id = entry.track_id
            JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
            WHERE entry.title_sort_key IS NOT bae_name_key(track.title, sort.language))
               AS stale_tracks,
           (SELECT COUNT(*) FROM track_search_entry AS entry) AS tracks,
           (SELECT COUNT(*) FROM work_search_entry AS entry
            JOIN @bae_records::records::browse_fragments::WorkSummary AS work
                ON work.work_id = entry.work_id
            JOIN @bae_records::records::name_sort::NameSortLanguage AS sort ON 1
            WHERE entry.title_sort_key IS NOT bae_name_key(work.title, sort.language))
               AS stale_works,
           (SELECT COUNT(*) FROM work_search_entry AS entry) AS works
"#
);

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
