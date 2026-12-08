//! The artist picker's live search: each window of what its text finds, the
//! count of what it finds and the position of a key in it are live queries
//! of their own; the picker opens new queries for each new text.

use super::*;
use crate::list_sort::{key, key_values};
use bae_records::records::files::PersonImageVersion;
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
    RankedPeople(text: String, pattern: String, excluding: Option<String>) {
        match_rank: i64,
        ranked_name_key: Vec<u8>
    },
    r#"
    SELECT artist.person_id AS ranked_person_id,
           CASE
               WHEN artist.person_id = :text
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
    FROM @bae_records::records::browse_fragments::PersonRecord AS artist
    JOIN @bae_records::records::browse_fragments::ShownPerson AS shown
      ON shown.person_id = artist.person_id AND shown.shown_person_id = artist.person_id
    WHERE (:excluding IS NULL OR artist.person_id <> :excluding)
      AND artist.person_id IN (
              SELECT :text
              UNION ALL
              SELECT discogs.person_id
              FROM @bae_records::records::browse_fragments::PersonRecord AS discogs
              WHERE discogs.discogs_artist_id = :text
              UNION ALL
              SELECT musicbrainz.person_id
              FROM @bae_records::records::browse_fragments::PersonRecord AS musicbrainz
              WHERE musicbrainz.musicbrainz_artist_id = :text
              UNION ALL
              SELECT found.person_id
              FROM @crate::album_search::ArtistsFound(pattern: :pattern) AS found)
"#
);

// The window of what the text finds: the artists from the window's first key
// on, by rank, name and id, each with its key, image, what MusicBrainz says of
// it and the other printed name the text matched, if it matched one.
// The subquery picks the window's artists, so only their rows are read.
coven::read!(
    ArtistSearchWindow(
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
           picked.ranked_person_id AS order_id,
           COALESCE(listing.album_count, 0) AS album_count,
           (SELECT json_group_array(json_object('kind', section.section_kind,
                                                'role', section.section_role,
                                                'role_words', section.section_role_words,
                                                'entries', section.section_entries)
                                    ORDER BY section.section_rank, section.section_role,
                                             section.section_role_words)
            FROM @crate::person_page::PersonSectionRow AS section
            WHERE section.section_holder = picked.ranked_person_id) AS sections,
           artist.*, image.*, description.*, matched.matched_name AS matched_credit_name
    FROM (SELECT ranked.ranked_person_id, ranked.match_rank, ranked.ranked_name_key
          FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
          WHERE (ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id)
                >= (:key_rank, :key_name, :key_id)
          ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
            ON artist.person_id = picked.ranked_person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = picked.ranked_person_id
    LEFT JOIN @bae_records::records::browse_fragments::PersonDescriptionRecord AS description
           ON description.id = picked.ranked_person_id
    LEFT JOIN @crate::album_search::MatchedOtherName(pattern: :pattern) AS matched
           ON matched.matched_person_id = picked.ranked_person_id
    LEFT JOIN artist_listing AS listing ON listing.person_id = picked.ranked_person_id
    ORDER BY picked.match_rank, picked.ranked_name_key, picked.ranked_person_id
"#
);

// [`ArtistSearchWindow`] from the top of what the text finds.
coven::read!(
    ArtistSearchTop(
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
           picked.ranked_person_id AS order_id,
           COALESCE(listing.album_count, 0) AS album_count,
           (SELECT json_group_array(json_object('kind', section.section_kind,
                                                'role', section.section_role,
                                                'role_words', section.section_role_words,
                                                'entries', section.section_entries)
                                    ORDER BY section.section_rank, section.section_role,
                                             section.section_role_words)
            FROM @crate::person_page::PersonSectionRow AS section
            WHERE section.section_holder = picked.ranked_person_id) AS sections,
           artist.*, image.*, description.*, matched.matched_name AS matched_credit_name
    FROM (SELECT ranked.ranked_person_id, ranked.match_rank, ranked.ranked_name_key
          FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
          ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
          LIMIT :limit) AS picked
    CROSS JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
            ON artist.person_id = picked.ranked_person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = picked.ranked_person_id
    LEFT JOIN @bae_records::records::browse_fragments::PersonDescriptionRecord AS description
           ON description.id = picked.ranked_person_id
    LEFT JOIN @crate::album_search::MatchedOtherName(pattern: :pattern) AS matched
           ON matched.matched_person_id = picked.ranked_person_id
    LEFT JOIN artist_listing AS listing ON listing.person_id = picked.ranked_person_id
    ORDER BY picked.match_rank, picked.ranked_name_key, picked.ranked_person_id
"#
);

// How many of the artists the text finds come before the row at a key.
coven::read!(
    ArtistSearchBefore(
        text: String,
        pattern: String,
        excluding: Option<String>,
        key_rank: bae_store::list_windows::SortValue,
        key_name: bae_store::list_windows::SortValue,
        key_id: String,
    ) { people_before: u64 },
    r#"
    SELECT COUNT(*) AS people_before
    FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
    WHERE (ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id)
          < (:key_rank, :key_name, :key_id)
"#
);

// The key of the artist at a position of what the text finds, or of the last
// one when it finds fewer; no row when it finds none, since SQLite reads its
// offset of -1 as 0.
coven::read!(
    ArtistSearchKeyAt(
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
           ranked.ranked_person_id AS order_id
    FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
    ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
    LIMIT 1 OFFSET min(:position, (
        SELECT COUNT(*)
        FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS counted) - 1)
"#
);

// How many artists the text finds.
coven::read!(
    ArtistSearchCount(text: String, pattern: String, excluding: Option<String>) {
        artists: u64
    },
    r#"
    SELECT COUNT(*) AS artists
    FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
"#
);

// Of the MusicBrainz and Discogs artist ids `musicbrainz` and `discogs` (JSON
// arrays), each one a library artist holds, with its catalog.
coven::read!(
    HeldCatalogRecords(musicbrainz: String, discogs: String) {
        held_catalog: String,
        held_record: Option<String>
    },
    r#"
    SELECT 'musicbrainz' AS held_catalog, asked.value AS held_record
    FROM json_each(:musicbrainz) AS asked
    WHERE EXISTS (SELECT 1
                  FROM @bae_records::records::browse_fragments::PersonRecord AS person
                  WHERE person.musicbrainz_artist_id = asked.value)
    UNION ALL
    SELECT 'discogs' AS held_catalog, asked.value AS held_record
    FROM json_each(:discogs) AS asked
    WHERE EXISTS (SELECT 1
                  FROM @bae_records::records::browse_fragments::PersonRecord AS person
                  WHERE person.discogs_artist_id = asked.value)
"#
);

/// Catalog artist records, by catalog: what a read of the held ones asks
/// about, and what it answers.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CatalogRecords {
    pub musicbrainz: Vec<String>,
    pub discogs: Vec<String>,
}

impl CatalogRecords {
    /// Whether `record` of `catalog` is one of these.
    pub fn contains(&self, catalog: bae_catalogs::catalog::LookupCatalog, record: &str) -> bool {
        use bae_catalogs::catalog::LookupCatalog;
        let records = match catalog {
            LookupCatalog::MusicBrainz => &self.musicbrainz,
            LookupCatalog::Discogs => &self.discogs,
        };
        records.iter().any(|held| held == record)
    }
}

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
    pub artist: DbPerson,
    pub image_version: Option<String>,
    /// The artist's other printed name that the search text matched, which
    /// explains why the picker found the artist; none when it found the artist
    /// by anything else.
    pub matched_credit_name: Option<String>,
    /// What MusicBrainz says of the artist; none when it says nothing.
    pub says: Option<bae_catalogs::musicbrainz::MbArtistSays>,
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
            image: bae_records::person_image_ref(&self.artist.id, self.image_version),
            matched_credit_name: self.matched_credit_name,
            says: self.says,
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
    ) -> Result<Vec<DbPerson>, DbError> {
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
                    Ok(exactly_one::<ArtistSearchBeforeParams, _>(rows)?.people_before)
                }
                None => Ok(0),
            })
    }

    /// Follow which of the catalog records the request asks about a library
    /// artist holds, so the artist picker offers no catalog person the
    /// library has. It starts asking about none; the caller moves it to
    /// others through the request handle.
    pub fn subscribe_held_catalog_records(
        &self,
    ) -> coven::ReconfigurableLiveQuery<CatalogRecords, CatalogRecords, bae_store::DbError> {
        self.store
            .subscribe_reconfigurable(CatalogRecords::default(), |asked| {
                Ok(HeldCatalogRecordsParams {
                    musicbrainz: serde_json::json!(asked.musicbrainz).to_string(),
                    discogs: serde_json::json!(asked.discogs).to_string(),
                })
            })
            .process(|_, rows| {
                let mut held = CatalogRecords::default();
                // json_each's values carry no type, so a value of SQL null
                // would read as none; the records asked about are texts.
                for row in rows {
                    let Some(record) = row.held_record else { continue };
                    match row.held_catalog.as_str() {
                        "musicbrainz" => held.musicbrainz.push(record),
                        _ => held.discogs.push(record),
                    }
                }
                Ok(held)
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
/// image's version, what MusicBrainz says of it, its other names and its
/// album count, with its key.
type FoundPerson = (
    bae_records::records::browse_fragments::PersonRecord,
    Option<PersonImageVersion>,
    Option<bae_records::records::browse_fragments::PersonDescriptionRecord>,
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
) -> Result<coven::ReadAs<FoundPerson>, DbError> {
    let (text, pattern, excluding) = (request.text(), request.pattern(), request.excluding.clone());
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key = artist_search_key(row.order_rank, row.order_name, row.order_id);
                (
                    row.artist,
                    row.image,
                    row.description,
                    row.matched_credit_name,
                    row.album_count,
                    row.sections,
                    key,
                )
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
    rows: Vec<FoundPerson>,
) -> Result<WindowRead<DbArtistSearchRow>, DbError> {
    let rows = rows
        .into_iter()
        .map(|(artist, image, description, matched_credit_name, album_count, sections, key)| {
            let found = DbArtistSearchRow {
                artist: artist.into_person()?,
                image_version: image.and_then(PersonImageVersion::into_version),
                matched_credit_name,
                says: description.map(|description| description.into_says()),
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
