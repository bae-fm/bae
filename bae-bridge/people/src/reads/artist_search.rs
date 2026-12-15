//! The artist picker's live search and a merge's finder over everyone bae
//! knows: each window of what its text finds, the count of what it finds and
//! the position of a key in it are live queries of their own; the picker opens
//! new queries for each new text. The finder's rows show the sections a
//! person's page has, in page order, and never a count.

use crate::types::BridgePersonSectionKind;
use crate::types::{BridgeCatalogSays, BridgeMergeCandidate};
use bae_bridge_shared::BridgeExistingPerson;
use bae_records::records::browse_fragments::PersonDescriptionRecord;
use bae_store::list_windows::{key, key_values, sql_bound, OrderKey, SortValue};
use bae_store::{exactly_one, statement_optional, DbError, ListWindow, Store, WindowRead};
use bae_util::search_text::search_pattern;
use bae_views::person_page::SectionEntry;

/// What an artist picker searches for: its text, and the one artist it
/// never offers, as a merge's picker never offers the artist it merges.
#[derive(Debug, Clone, PartialEq)]
pub struct ArtistSearchRequest {
    pub query: bae_views::LibrarySearchQuery,
    pub excluding: Option<String>,
}

impl ArtistSearchRequest {
    /// A search for `query` that leaves no artist out.
    pub fn finding(query: bae_views::LibrarySearchQuery) -> Self {
        Self { query, excluding: None }
    }

    fn text(&self) -> String {
        self.query.as_str().to_string()
    }

    fn pattern(&self) -> String {
        search_pattern(self.query.as_str())
    }
}

// Each artist the text `text` finds, with what the search orders it by: its
// `match_rank`, 0 for a library or provider id or an exact name or sort-name
// match, 1 for a name or sort name starting with the text and 2 for the rest;
// and `ranked_name_key`, its name's sort key in the device's language. The
// text finds by library or provider id, or as library search finds artists,
// by the search pattern `pattern`. Merged-away artists are never found, nor
// the artist `excluding` names.
coven::fragment!(
    RankedPeople complete(text: String, pattern: String, excluding: Option<String>) {
        match_rank: sql,
        ranked_name_key: sql,
        ranked_person_id: sql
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
              FROM @bae_views::album_search::ArtistsFound(pattern: :pattern) AS found)
"#
);

// An artist as a picker offers it, every stored identity field among them so
// that artists sharing a name stay apart, with its image's version, what
// MusicBrainz says of it and the first of its other names that the search
// pattern `pattern` matches, if one does.
coven::fragment!(
    FoundPerson(pattern: Option<String>) {
        version: Option<String>,
        matched_other_name: Option<String>,
    }
    record BridgeArtistSearchResult {
        artist: bae_bridge_shared::BridgeExistingPerson = crate::reads::artist_search::identity(
            person_id, name, sort_name, discogs_artist_id, musicbrainz_artist_id
        ),
        image: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(person_id, version),
        matched_other_name,
        says: Option<crate::types::BridgeCatalogSays> =
            crate::reads::artist_search::says(description),
    },
    r#"
    SELECT artist.person_id, artist.name, artist.sort_name, artist.discogs_artist_id,
           artist.musicbrainz_artist_id, image.version,
           matched.matched_name AS matched_other_name, description.*
    FROM @bae_records::records::browse_fragments::PersonRecord AS artist
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = artist.person_id
    LEFT JOIN @bae_records::records::browse_fragments::PersonDescriptionRecord AS description
           ON description.id = artist.person_id
    LEFT JOIN @bae_views::album_search::MatchedOtherName(pattern: :pattern) AS matched
           ON matched.matched_person_id = artist.person_id
"#
);

/// Who a found artist is.
pub(crate) fn identity(
    person_id: String,
    name: String,
    sort_name: Option<String>,
    discogs_artist_id: Option<String>,
    musicbrainz_artist_id: Option<String>,
) -> BridgeExistingPerson {
    BridgeExistingPerson { person_id, name, sort_name, musicbrainz_artist_id, discogs_artist_id }
}

/// What a found artist's MusicBrainz record says of it.
pub(crate) fn says(description: Option<PersonDescriptionRecord>) -> Option<BridgeCatalogSays> {
    description.map(|description| BridgeCatalogSays::of_musicbrainz(description.into_says()))
}

// The window of what the text finds: the artists from the window's first key
// on, by rank, name and id, each with its key, image, what MusicBrainz says of
// it and the other name the text matched, if it matched one.
// The subquery picks the window's artists, so only their rows are read.
coven::read!(
    ArtistSearchWindow(
        text: String,
        pattern: String,
        excluding: Option<String>,
        limit: i64,
        key_rank: SortValue,
        key_name: SortValue,
        key_id: String,
    ) {
        order_rank: i64,
        order_name: Vec<u8>,
        order_id: String,
        sections: json<Vec<bae_views::person_page::SectionEntry>>
    },
    r#"
    SELECT picked.match_rank AS order_rank, picked.ranked_name_key AS order_name,
           picked.ranked_person_id AS order_id,
           (SELECT json_group_array(json_object('kind', section.section_kind,
                                                'role', section.section_role,
                                                'role_words', section.section_role_words,
                                                'entries', section.section_entries)
                                    ORDER BY section.section_rank, section.section_role,
                                             section.section_role_words)
            FROM @bae_views::person_page::PersonSectionRow AS section
            WHERE section.section_holder = picked.ranked_person_id) AS sections,
           found.*
    FROM (SELECT ranked.ranked_person_id, ranked.match_rank, ranked.ranked_name_key
          FROM @crate::reads::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
          WHERE (ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id)
                >= (:key_rank, :key_name, :key_id)
          ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
          LIMIT :limit) AS picked
    CROSS JOIN @crate::reads::artist_search::FoundPerson(pattern: :pattern) AS found
            ON found.person_id = picked.ranked_person_id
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
        sections: json<Vec<bae_views::person_page::SectionEntry>>
    },
    r#"
    SELECT picked.match_rank AS order_rank, picked.ranked_name_key AS order_name,
           picked.ranked_person_id AS order_id,
           (SELECT json_group_array(json_object('kind', section.section_kind,
                                                'role', section.section_role,
                                                'role_words', section.section_role_words,
                                                'entries', section.section_entries)
                                    ORDER BY section.section_rank, section.section_role,
                                             section.section_role_words)
            FROM @bae_views::person_page::PersonSectionRow AS section
            WHERE section.section_holder = picked.ranked_person_id) AS sections,
           found.*
    FROM (SELECT ranked.ranked_person_id, ranked.match_rank, ranked.ranked_name_key
          FROM @crate::reads::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
          ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
          LIMIT :limit) AS picked
    CROSS JOIN @crate::reads::artist_search::FoundPerson(pattern: :pattern) AS found
            ON found.person_id = picked.ranked_person_id
    ORDER BY picked.match_rank, picked.ranked_name_key, picked.ranked_person_id
"#
);

// How many of the artists the text finds come before the row at a key.
coven::read!(
    ArtistSearchBefore(
        text: String,
        pattern: String,
        excluding: Option<String>,
        key_rank: SortValue,
        key_name: SortValue,
        key_id: String,
    ) { people_before: u64 },
    r#"
    SELECT COUNT(*) AS people_before
    FROM @crate::reads::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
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
    FROM @crate::reads::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
    ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
    LIMIT 1 OFFSET min(:position, (
        SELECT COUNT(*)
        FROM @crate::reads::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS counted) - 1)
"#
);

// How many artists the text finds.
coven::read!(
    ArtistSearchCount(text: String, pattern: String, excluding: Option<String>) {
        artists: u64
    },
    r#"
    SELECT COUNT(*) AS artists
    FROM @crate::reads::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
"#
);

/// Follow one window of what the search finds: the artists from a key of the
/// search's order on, each with the sections of its page. No request (a blank
/// text) finds nothing; its window answers with no rows.
pub(crate) fn subscribe_artist_search_window(
    store: &Store,
    request: Option<ArtistSearchRequest>,
    initial: ListWindow,
) -> coven::ReconfigurableLiveQuery<ListWindow, WindowRead<BridgeMergeCandidate>, DbError> {
    store
        .subscribe_reconfigurable(initial, move |window| {
            coven::Maybe::try_new(request.clone(), |request| {
                artist_search_window_read(request, window)
            })
        })
        .process(|window, rows| {
            artist_search_window_of(window, rows.map(|(_, rows)| rows).unwrap_or_default())
        })
}

/// Follow how many artists the search finds. The count runs as a separate
/// query from the windows' rows.
pub(crate) fn subscribe_artist_search_count(
    store: &Store,
    request: Option<ArtistSearchRequest>,
) -> coven::LiveQuery<u64, DbError> {
    let count = coven::Maybe::new(request, |request| ArtistSearchCountParams {
        text: request.text(),
        pattern: request.pattern(),
        excluding: request.excluding.clone(),
    });
    store.subscribe(count).process(|rows| match rows {
        Some((_, rows)) => Ok(exactly_one::<ArtistSearchCountParams, _>(rows)?.artists),
        None => Ok(0),
    })
}

/// Follow how many of the artists the search finds come before the row at a
/// key. The caller can change the key without opening a new live query.
pub(crate) fn subscribe_artist_search_position(
    store: &Store,
    request: Option<ArtistSearchRequest>,
    initial: OrderKey,
) -> coven::ReconfigurableLiveQuery<OrderKey, u64, DbError> {
    store
        .subscribe_reconfigurable(initial, move |key| {
            coven::Maybe::try_new(request.clone(), |request| {
                artist_search_rows_before_read(request, key)
            })
        })
        .process(|_, rows| match rows {
            Some((_, rows)) => Ok(exactly_one::<ArtistSearchBeforeParams, _>(rows)?.people_before),
            None => Ok(0),
        })
}

/// The key of the artist at `position` of what the search finds, or of the
/// last one when the list ends before it; `None` when it finds none.
pub(crate) async fn artist_search_key_at(
    store: &Store,
    request: Option<ArtistSearchRequest>,
    position: u64,
) -> Result<Option<OrderKey>, DbError> {
    let Some(request) = request else {
        return Ok(None);
    };
    let statement = ArtistSearchKeyAtParams {
        text: request.text(),
        pattern: request.pattern(),
        excluding: request.excluding,
        position: sql_bound(position),
    };
    store
        .read(move |sql| {
            Ok(statement_optional(&sql, &statement)?
                .map(|row| artist_search_key(row.order_rank, row.order_name, row.order_id)))
        })
        .await
}

/// The key of the artist ranked `rank` with the name key `name` and the id
/// `id`.
fn artist_search_key(rank: i64, name: Vec<u8>, id: String) -> OrderKey {
    key([SortValue::Integer(rank)], name, id)
}

/// A found artist, as a window's read returns it, with the sections of its
/// page and its key.
type Found = (FoundPerson, Vec<SectionEntry>, OrderKey);

/// The read of the artists `request` finds that `window` holds: from the top
/// of what it finds with a statement of its own, else from the window's key.
fn artist_search_window_read(
    request: &ArtistSearchRequest,
    window: &ListWindow,
) -> Result<coven::ReadAs<Found>, DbError> {
    let (text, pattern, excluding) = (request.text(), request.pattern(), request.excluding.clone());
    let limit = sql_bound(window.limit);
    macro_rules! rows {
        ($statement:expr) => {
            coven::ReadAs::new($statement, |row| {
                let key = artist_search_key(row.order_rank, row.order_name, row.order_id);
                (row.found, row.sections, key)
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
    rows: Vec<Found>,
) -> Result<WindowRead<BridgeMergeCandidate>, DbError> {
    let rows = rows
        .into_iter()
        .map(|(found, sections, key)| {
            let sections = sections.iter().map(section).collect::<Result<_, _>>()?;
            Ok((BridgeMergeCandidate { found: found.record()?, sections }, key))
        })
        .collect::<Result<_, DbError>>()?;
    Ok(WindowRead { window: window.clone(), rows })
}

/// A section of a found artist's page, as its row lists it.
fn section(entry: &SectionEntry) -> Result<BridgePersonSectionKind, DbError> {
    crate::reads::person_page::section_kind(
        entry.kind.clone(),
        entry.role.clone(),
        entry.role_words.clone(),
    )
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

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
