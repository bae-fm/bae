//! What an artist picker's text finds, ranked, which the apps' interface reads
//! windows of, and which of the people a catalog found the library doesn't
//! hold.

use super::*;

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
              FROM @crate::album_search::ArtistsFound(pattern: :pattern) AS found)
"#
);

// The first `limit` artists the text finds, in the search's order.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    RankedPeopleTop(text: String, pattern: String, excluding: Option<String>, limit: i64),
    r#"
    SELECT artist.*
    FROM @crate::artist_search::RankedPeople(text: :text, pattern: :pattern, excluding: :excluding) AS ranked
    CROSS JOIN @bae_records::records::browse_fragments::PersonRecord AS artist
            ON artist.person_id = ranked.ranked_person_id
    ORDER BY ranked.match_rank, ranked.ranked_name_key, ranked.ranked_person_id
    LIMIT :limit
"#
);

// Of the people a catalog found, `people` (a JSON array of
// `bae_catalogs::artist_search::CatalogPerson`), each whose record no library
// artist links, in the array's order.
coven::read!(
    UnheldCatalogPeople(people: String) { person: Option<String> },
    r#"
    SELECT found.value AS person
    FROM json_each(:people) AS found
    WHERE NOT EXISTS (
              SELECT 1
              FROM @bae_records::records::browse_fragments::PersonRecord AS held
              WHERE (json_extract(found.value, '$.catalog') = 'MusicBrainz'
                     AND held.musicbrainz_artist_id = json_extract(found.value, '$.found.record_id'))
                 OR (json_extract(found.value, '$.catalog') = 'Discogs'
                     AND held.discogs_artist_id = json_extract(found.value, '$.found.record_id')))
    ORDER BY found.key
"#
);

impl LibraryViews {
    /// Search every stored artist, including artists without an album link,
    /// reading the first `limit` of what `query` finds.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn search_artists(
        &self,
        query: &crate::LibrarySearchQuery,
        limit: u64,
    ) -> Result<Vec<DbPerson>, DbError> {
        let statement = RankedPeopleTopParams {
            text: query.as_str().to_string(),
            pattern: search_pattern(query.as_str()),
            excluding: None,
            limit: bae_store::list_windows::sql_bound(limit),
        };
        self.store
            .read_rows(statement)
            .await?
            .into_iter()
            .map(|row| row.artist.into_person())
            .collect()
    }

    /// Follow which of the people a catalog found, the request, no library
    /// artist links the record of, so the artist picker offers no catalog
    /// person the library has. It starts asking about none; the caller moves
    /// it to others through the request handle.
    pub fn subscribe_unheld_catalog_people(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Vec<bae_catalogs::artist_search::CatalogPerson>,
        Vec<bae_catalogs::artist_search::CatalogPerson>,
        bae_store::DbError,
    > {
        self.store
            .subscribe_reconfigurable(Vec::new(), |asked| {
                Ok(UnheldCatalogPeopleParams {
                    people: serde_json::to_string(asked).map_err(|source| DbError::Encode {
                        what: "the people a catalog found".to_string(),
                        source,
                    })?,
                })
            })
            .process(|_, rows| {
                rows.into_iter()
                    .map(|row| {
                        // json_each gives each element of the array the read
                        // was asked with, which the request's encoding wrote.
                        let json = row.person.ok_or_else(|| DbError::Unreadable {
                            what: "a person a catalog found".to_string(),
                            stored: "null".to_string(),
                        })?;
                        serde_json::from_str(&json).map_err(|source| DbError::UnreadableJson {
                            what: "a person a catalog found".to_string(),
                            json,
                            source,
                        })
                    })
                    .collect()
            })
    }
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
