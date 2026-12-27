//! Which of the people a catalog found the library does not hold.

use super::*;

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
    /// Follow which of the people a catalog found, the request, no library
    /// artist links the record of, so the artist picker offers no catalog
    /// person the library has. It starts asking about none; the caller moves
    /// it to others through the request handle.
    pub fn subscribe_unheld_catalog_people(
        &self,
    ) -> coven::ReconfigurableLiveQuery<
        Vec<bae_catalogs::artist_search::CatalogPerson>,
        bae_catalogs::artist_search::ShownCatalogPeople,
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
                let people = rows
                    .into_iter()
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
                    .collect::<Result<Vec<bae_catalogs::artist_search::CatalogPerson>, DbError>>(
                    )?;
                let from_discogs = people
                    .iter()
                    .any(|person| person.catalog == bae_catalogs::catalog::LookupCatalog::Discogs);
                Ok(bae_catalogs::artist_search::ShownCatalogPeople { people, from_discogs })
            })
    }
}

#[cfg(test)]
#[path = "artist_search_tests.rs"]
mod tests;
