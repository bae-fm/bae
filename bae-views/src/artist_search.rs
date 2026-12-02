//! The artist picker's live search: each window of what its text finds, the
//! count of what it finds and the position of a key in it are live queries
//! of their own; the picker opens new queries for each new text.

use super::*;
use crate::list_sort::{key, key_values};
use bae_records::records::files::ArtistImageVersion;
use bae_store::list_windows::{sql_bound, SortValue};
use bae_store::{exactly_one, statement_optional};

// Each artist the text `text` finds, with what the search orders it by: its
// `match_rank`, 0 for a library or provider id or an exact name or sort-name
// match, 1 for a name or sort name starting with the text and 2 for the rest;
// and `ranked_name_key`, its name's sort key in the device's language. The
// text finds by library or provider id, or as library search finds artists,
// by the search pattern `pattern`. Merged-away artists are never found, nor
// the artist `excluding` names.
coven::fragment!(
    RankedArtists(text: String, pattern: String, excluding: Option<String>) {
        match_rank: i64,
        ranked_name_key: Vec<u8>
    },
    r#"
    SELECT artist.artist_id AS ranked_artist_id,
           CASE
               WHEN artist.artist_id = :text
                 OR artist.discogs_artist_id = :text
                 OR artist.musicbrainz_artist_id = :text
                 OR bae_fold_case(artist.name) = bae_fold_case(:text)
                 OR bae_fold_case(artist.sort_name) = bae_fold_case(:text) THEN 0
               WHEN substr(bae_fold_case(artist.name), 1, length(bae_fold_case(:text)))
                      = bae_fold_case(:text)
                 OR substr(bae_fold_case(artist.sort_name), 1, length(bae_fold_case(:text)))
                      = bae_fold_case(:text) THEN 1
               ELSE 2
           END AS match_rank,
           bae_name_key(artist.name, (
               SELECT sort.language
               FROM @bae_records::records::name_sort::NameSortLanguage AS sort))
               AS ranked_name_key
    FROM @bae_records::records::browse_fragments::ArtistRecord AS artist
    JOIN @bae_records::records::browse_fragments::ShownArtist AS shown
      ON shown.artist_id = artist.artist_id AND shown.shown_artist_id = artist.artist_id
    WHERE (:excluding IS NULL OR artist.artist_id <> :excluding)
      AND artist.artist_id IN (
              SELECT :text
              UNION ALL
              SELECT discogs.artist_id
              FROM @bae_records::records::browse_fragments::ArtistRecord AS discogs
              WHERE discogs.discogs_artist_id = :text
              UNION ALL
              SELECT musicbrainz.artist_id
              FROM @bae_records::records::browse_fragments::ArtistRecord AS musicbrainz
              WHERE musicbrainz.musicbrainz_artist_id = :text
              UNION ALL
              SELECT found.artist_id
              FROM @crate::album_search::ArtistsFound(pattern: :pattern) AS found)
"#
);

// The window of what the text finds: the artists from the window's first key
// on, by rank, name and id, each with its key, image and the other printed
// name the text matched, if it matched one.
// The subquery picks the window's artists, so only their rows are read.
coven::read!(
    writer ArtistSearchWindow(
        text: String,
        pattern: String,
        excluding: Option<String>,
        limit: i64,
        key_rank: bae_store::list_windows::SortValue,
        key_name: bae_store::list_windows::SortValue,
        key_id: String,
    ) {
        order_rank: i64,
        order_name: Vec<u8>,
        order_id: String,
        album_count: i64,
        sections: json<Vec<crate::person_page::SectionEntry>>,
        matched_credit_name: Option<String>
    },
    r#"
    SELECT picked.match_rank AS order_rank, picked.ranked_name_key AS order_name,
           picked.ranked_artist_id AS order_id,
           COALESCE(listing.album_count, 0) AS album_count,
           (SELECT json_group_array(json_object('kind', section.section_kind,
                                                'role', section.section_role,
                                                'role_words', section.section_role_words,
                                                'entries', section.section_entries)
                                    ORDER BY section.section_rank, section.section_role,
                                             section.section_role_words)
            FROM @crate::person_page::PersonSectionRow AS section
            WHERE section.section_holder = picked.ranked_artist_id) AS sections,
           artist.*, image.*, matched.matched_name AS matched_credit_name
    FROM (SELECT ranked.ranked_artist_id, ranked.match_rank, ranked.ranked_name_key
          FROM @crate::artist_search::RankedArtists(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
          WHERE (ranked.match_rank, ranked.ranked_name_key, ranked.ranked_artist_id)
                >= (:key_rank, :key_name, :key_id)
          ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_artist_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
            ON artist.artist_id = picked.ranked_artist_id
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = picked.ranked_artist_id
    LEFT JOIN @crate::album_search::MatchedOtherName(pattern: :pattern) AS matched
           ON matched.matched_artist_id = picked.ranked_artist_id
    LEFT JOIN artist_listing AS listing ON listing.artist_id = picked.ranked_artist_id
    ORDER BY picked.match_rank, picked.ranked_name_key, picked.ranked_artist_id
"#
);

// [`ArtistSearchWindow`] from the top of what the text finds.
coven::read!(
    writer ArtistSearchTop(
        text: String,
        pattern: String,
        excluding: Option<String>,
        limit: i64
    ) {
        order_rank: i64,
        order_name: Vec<u8>,
        order_id: String,
        album_count: i64,
        sections: json<Vec<crate::person_page::SectionEntry>>,
        matched_credit_name: Option<String>
    },
    r#"
    SELECT picked.match_rank AS order_rank, picked.ranked_name_key AS order_name,
           picked.ranked_artist_id AS order_id,
           COALESCE(listing.album_count, 0) AS album_count,
           (SELECT json_group_array(json_object('kind', section.section_kind,
                                                'role', section.section_role,
                                                'role_words', section.section_role_words,
                                                'entries', section.section_entries)
                                    ORDER BY section.section_rank, section.section_role,
                                             section.section_role_words)
            FROM @crate::person_page::PersonSectionRow AS section
            WHERE section.section_holder = picked.ranked_artist_id) AS sections,
           artist.*, image.*, matched.matched_name AS matched_credit_name
    FROM (SELECT ranked.ranked_artist_id, ranked.match_rank, ranked.ranked_name_key
          FROM @crate::artist_search::RankedArtists(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
          ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_artist_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
            ON artist.artist_id = picked.ranked_artist_id
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = picked.ranked_artist_id
    LEFT JOIN @crate::album_search::MatchedOtherName(pattern: :pattern) AS matched
           ON matched.matched_artist_id = picked.ranked_artist_id
    LEFT JOIN artist_listing AS listing ON listing.artist_id = picked.ranked_artist_id
    ORDER BY picked.match_rank, picked.ranked_name_key, picked.ranked_artist_id
"#
);

// How many of the artists the text finds come before the row at a key.
coven::read!(
    writer ArtistSearchBefore(
        text: String,
        pattern: String,
        excluding: Option<String>,
        key_rank: bae_store::list_windows::SortValue,
        key_name: bae_store::list_windows::SortValue,
        key_id: String,
    ) { artists_before: u64 },
    r#"
    SELECT COUNT(*) AS artists_before
    FROM @crate::artist_search::RankedArtists(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
    WHERE (ranked.match_rank, ranked.ranked_name_key, ranked.ranked_artist_id)
          < (:key_rank, :key_name, :key_id)
"#
);

// The key of the artist at a position of what the text finds, or of the last
// one when it finds fewer; no row when it finds none, since SQLite reads its
// offset of -1 as 0.
coven::read!(
    writer ArtistSearchKeyAt(
        text: String,
        pattern: String,
        excluding: Option<String>,
        position: i64
    ) {
        order_rank: i64,
        order_name: Vec<u8>,
        order_id: String
    },
    r#"
    SELECT ranked.match_rank AS order_rank, ranked.ranked_name_key AS order_name,
           ranked.ranked_artist_id AS order_id
    FROM @crate::artist_search::RankedArtists(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
    ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_artist_id
    LIMIT 1 OFFSET min(:position, (
        SELECT COUNT(*)
        FROM @crate::artist_search::RankedArtists(text: :text, pattern: :pattern, excluding: :excluding) AS counted) - 1)
"#
);

// How many artists the text finds.
coven::read!(
    writer ArtistSearchCount(text: String, pattern: String, excluding: Option<String>) {
        artists: u64
    },
    r#"
    SELECT COUNT(*) AS artists
    FROM @crate::artist_search::RankedArtists(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
"#
);

/// What an artist picker searches for: its text, and the one artist it
/// never offers, as a merge's picker never offers the artist it merges.
#[derive(Debug, Clone, PartialEq)]
pub struct ArtistSearchRequest {
    pub query: crate::LibrarySearchQuery,
    pub excluding: Option<String>,
}

impl ArtistSearchRequest {
    /// A search for `query` that leaves no artist out.
    pub fn finding(query: crate::LibrarySearchQuery) -> Self {
        Self { query, excluding: None }
    }

    fn text(&self) -> String {
        self.query.as_str().to_string()
    }

    fn pattern(&self) -> String {
        search_pattern(self.query.as_str())
    }
}

/// One artist an artist search found, with its image's version, the other
/// printed name the search matched and how many albums credit it, read in the
/// artist's own row.
#[derive(Debug, Clone, PartialEq)]
pub struct DbArtistSearchRow {
    pub artist: DbArtist,
    pub image_version: Option<String>,
    /// The artist's other printed name that the search text matched, which
    /// explains why the picker found the artist; none when it found the artist
    /// by anything else.
    pub matched_credit_name: Option<String>,
    pub album_count: i64,
    /// The sections the artist's page has, in page order.
    pub sections: Vec<crate::person_page::PersonSectionKind>,
}

impl DbArtistSearchRow {
    /// The row as a picker shows it, and the sections of the artist's page.
    pub fn into_result(
        self,
    ) -> (crate::album_detail::ArtistSearchResult, Vec<crate::person_page::PersonSectionKind>) {
        let result = crate::album_detail::ArtistSearchResult {
            image: bae_records::artist_image_ref(&self.artist.id, self.image_version),
            matched_credit_name: self.matched_credit_name,
            artist: self.artist,
        };
        (result, self.sections)
    }
}

impl LibraryViews {
    /// Search every stored artist, including artists without an album link,
    /// reading the first `limit` of what `query` finds.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn search_artists(
        &self,
        query: &crate::LibrarySearchQuery,
        limit: u64,
    ) -> Result<Vec<DbArtist>, DbError> {
        let request = ArtistSearchRequest::finding(query.clone());
        self.store
            .read(move |sql| {
                Ok(artist_search_window_on(&sql, &request, &ListWindow::top(limit))?
                    .rows
                    .into_iter()
                    .map(|(row, _)| row.artist)
                    .collect())
            })
            .await
    }

    /// Follow one window of what the artist picker's search finds: the
    /// artists from a key of the search's order on. No request (a blank
    /// text) finds nothing; its window answers with no rows.
    pub fn subscribe_artist_search_window(
        &self,
        request: Option<ArtistSearchRequest>,
        initial: ListWindow,
    ) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<DbArtistSearchRow>, bae_store::DbError>
    {
        self.store
            .subscribe_reconfigurable(initial, move |window| {
                coven::Maybe::try_new(request.clone(), |request| {
                    artist_search_window_read(request, window)
                })
            })
            .process(|window, rows| {
                artist_search_window_of(window, rows.map(|(_, rows)| rows).unwrap_or_default())
            })
    }

    /// Follow how many artists the search finds. The count runs as a
    /// separate query from the windows' rows.
    pub fn subscribe_artist_search_count(
        &self,
        request: Option<ArtistSearchRequest>,
    ) -> coven::LiveQuery<u64, bae_store::DbError> {
        let count = coven::Maybe::new(request, |request| ArtistSearchCountParams {
            text: request.text(),
            pattern: request.pattern(),
            excluding: request.excluding.clone(),
        });
        self.store.subscribe(count).process(|rows| match rows {
            Some((_, rows)) => Ok(exactly_one::<ArtistSearchCountParams, _>(rows)?.artists),
            None => Ok(0),
        })
    }

    /// Follow how many of the artists the search finds come before the row
    /// at a key. The caller can change the key without opening a new live
    /// query.
    pub fn subscribe_artist_search_position(
        &self,
        request: Option<ArtistSearchRequest>,
        initial: OrderKey,
    ) -> coven::ReconfigurableLiveQuery<OrderKey, u64, bae_store::DbError> {
        self.store
            .subscribe_reconfigurable(initial, move |key| {
                coven::Maybe::try_new(request.clone(), |request| {
                    artist_search_rows_before_read(request, key)
                })
            })
            .process(|_, rows| match rows {
                Some((_, rows)) => {
                    Ok(exactly_one::<ArtistSearchBeforeParams, _>(rows)?.artists_before)
                }
                None => Ok(0),
            })
    }

    /// The key of the artist at `position` of what the search finds, or of
    /// the last one when the list ends before it; `None` when it finds none.
    pub async fn artist_search_key_at(
        &self,
        request: Option<ArtistSearchRequest>,
        position: u64,
    ) -> Result<Option<OrderKey>, DbError> {
        let Some(request) = request else {
            return Ok(None);
        };
        self.store.read(move |sql| artist_search_key_at_on(&sql, &request, position)).await
    }
}

/// One delivery of an artist search window: the artists it holds, each
/// beside its image and its other printed names.
pub fn resolve_artist_search_window(read: WindowRead<DbArtistSearchRow>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, |rows| {
        crate::ListRows::ArtistSearch(rows.into_iter().map(|row| row.into_result().0).collect())
    })
}

/// One delivery of a merge picker's search window: the artists it holds as
/// the artist list shows them, each with its image and how many albums
/// credit it.
pub fn resolve_artist_merge_window(read: WindowRead<DbArtistSearchRow>) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, |rows| {
        crate::ListRows::Artists(
            rows.into_iter()
                .map(|row| DbArtistSummary::of(row.artist, row.image_version, row.album_count))
                .collect(),
        )
    })
}

/// The key of the artist ranked `rank` with the name key `name` and the id
/// `id`.
fn artist_search_key(rank: i64, name: Vec<u8>, id: String) -> OrderKey {
    key([SortValue::Integer(rank)], name, id)
}

/// The artists `request` finds that `window` holds, each with its key.
#[cfg(any(test, feature = "test-utils"))]
fn artist_search_window_on(
    sql: &ReadContext<'_>,
    request: &ArtistSearchRequest,
    window: &ListWindow,
) -> Result<WindowRead<DbArtistSearchRow>, DbError> {
    artist_search_window_of(window, sql.reads(&artist_search_window_read(request, window)?)?)
}

/// An artist the search finds, as a window's read returns it: the artist, its
/// image's version, its other names and its album count, with its key.
type FoundArtist = (
    bae_records::records::browse_fragments::ArtistRecord,
    Option<ArtistImageVersion>,
    Option<String>,
    i64,
    Vec<crate::person_page::SectionEntry>,
    OrderKey,
);

/// The read of the artists `request` finds that `window` holds: from the top
/// of what it finds with a statement of its own, else from the window's key.
fn artist_search_window_read(
    request: &ArtistSearchRequest,
    window: &ListWindow,
) -> Result<coven::ReadAs<FoundArtist>, DbError> {
    let (text, pattern, excluding) = (request.text(), request.pattern(), request.excluding.clone());
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key = artist_search_key(row.order_rank, row.order_name, row.order_id);
                (row.artist, row.image, row.matched_credit_name, row.album_count, row.sections, key)
            })
        };
    }
    Ok(match &window.from {
        None => rows!(ArtistSearchTopParams { text, pattern, excluding, limit }),
        Some(from) => {
            let ([key_rank], key_name, key_id) = key_values(from)?;
            rows!(ArtistSearchWindowParams {
                text,
                pattern,
                excluding,
                limit,
                key_rank,
                key_name,
                key_id
            })
        }
    })
}

/// The window `window` from the rows its read returned, each with its key.
fn artist_search_window_of(
    window: &ListWindow,
    rows: Vec<FoundArtist>,
) -> Result<WindowRead<DbArtistSearchRow>, DbError> {
    let rows = rows
        .into_iter()
        .map(|(artist, image, matched_credit_name, album_count, sections, key)| {
            let found = DbArtistSearchRow {
                artist: artist.into_artist()?,
                image_version: image.and_then(ArtistImageVersion::into_version),
                matched_credit_name,
                album_count,
                sections: sections
                    .iter()
                    .map(crate::person_page::section_kind_of)
                    .collect::<Result<_, _>>()?,
            };
            Ok((found, key))
        })
        .collect::<Result<_, DbError>>()?;
    Ok(WindowRead { window: window.clone(), rows })
}

/// The read of how many of the artists `request` finds come before the row
/// at `at`.
fn artist_search_rows_before_read(
    request: &ArtistSearchRequest,
    at: &OrderKey,
) -> Result<ArtistSearchBeforeParams, DbError> {
    let ([key_rank], key_name, key_id) = key_values(at)?;
    Ok(ArtistSearchBeforeParams {
        text: request.text(),
        pattern: request.pattern(),
        excluding: request.excluding.clone(),
        key_rank,
        key_name,
        key_id,
    })
}

/// The key of the artist at `position` of what `request` finds, or of the
/// last one when it finds fewer.
fn artist_search_key_at_on(
    sql: &ReadContext<'_>,
    request: &ArtistSearchRequest,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let statement = ArtistSearchKeyAtParams {
        text: request.text(),
        pattern: request.pattern(),
        excluding: request.excluding.clone(),
        position: sql_bound(position),
    };
    Ok(statement_optional(sql, &statement)?
        .map(|row| artist_search_key(row.order_rank, row.order_name, row.order_id)))
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
