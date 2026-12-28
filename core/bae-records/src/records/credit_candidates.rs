//! The library artists each of a write's credits can name, which the rule
//! (`person_resolution`) decides between: one statement reads them for every
//! credit of the write, before the rule decides the first.

use super::catalog_match::{CatalogColumn, CatalogLibrary};
use super::read::PersonJson;
use crate::DbPerson;
use bae_store::{statement_rows, DbError};

// One row for each credit of `credits`, with the artists it can name, each
// list in id order. The lists by catalog id hold what `PeopleHoldingIds`
// finds. `picked_held` says
// whether the library holds the artist `picked_id`.
coven::fragment!(
    CreditCandidates with credits(
        position INTEGER, picked_id TEXT,
        musicbrainz_artist_id TEXT, discogs_artist_id TEXT,
        various_musicbrainz_artist_id TEXT, various_discogs_artist_id TEXT
    ) {
        position: i64,
        picked_held: bool,
        by_musicbrainz: json<Vec<crate::records::read::PersonJson>>,
        by_discogs: json<Vec<crate::records::read::PersonJson>>,
        by_various_musicbrainz: json<Vec<crate::records::read::PersonJson>>,
        by_various_discogs: json<Vec<crate::records::read::PersonJson>>
    },
    r#"
    WITH asked_id(catalog, catalog_id) AS MATERIALIZED (
        SELECT 'musicbrainz', musicbrainz_artist_id FROM credits
        WHERE musicbrainz_artist_id IS NOT NULL
        UNION SELECT 'musicbrainz', various_musicbrainz_artist_id FROM credits
              WHERE various_musicbrainz_artist_id IS NOT NULL
        UNION SELECT 'discogs', discogs_artist_id FROM credits
              WHERE discogs_artist_id IS NOT NULL
        UNION SELECT 'discogs', various_discogs_artist_id FROM credits
              WHERE various_discogs_artist_id IS NOT NULL
    ),
    found(found_by, lookup_key, person_id) AS (
        SELECT holding.catalog, holding.catalog_id, holding.person_id
        FROM (SELECT held.*
              FROM @crate::records::credit_rule::PeopleHoldingIds(ids: (
                  SELECT catalog, catalog_id FROM asked_id)) AS held) AS holding
    ),
    answered(found_by, lookup_key, artists) AS MATERIALIZED (
        SELECT found.found_by, found.lookup_key,
               json_group_array(json_object(
                   'id', artist.id, 'name', artist.name, 'sort_name', artist.sort_name,
                   'discogs_artist_id', artist.discogs_artist_id,
                   'musicbrainz_artist_id', artist.musicbrainz_artist_id,
                   'created_at', artist.created_at) ORDER BY artist.id)
        FROM found CROSS JOIN people AS artist ON artist.id = found.person_id
        GROUP BY found.found_by, found.lookup_key
    )
    SELECT credit.position,
           EXISTS (SELECT 1 FROM people AS picked WHERE picked.id = credit.picked_id)
               AS picked_held,
           COALESCE(by_mb.artists, '[]') AS by_musicbrainz,
           COALESCE(by_dg.artists, '[]') AS by_discogs,
           COALESCE(various_mb.artists, '[]') AS by_various_musicbrainz,
           COALESCE(various_dg.artists, '[]') AS by_various_discogs
    FROM credits AS credit
    LEFT JOIN answered AS by_mb
        ON by_mb.found_by = 'musicbrainz'
       AND by_mb.lookup_key = credit.musicbrainz_artist_id
    LEFT JOIN answered AS by_dg
        ON by_dg.found_by = 'discogs' AND by_dg.lookup_key = credit.discogs_artist_id
    LEFT JOIN answered AS various_mb
        ON various_mb.found_by = 'musicbrainz'
       AND various_mb.lookup_key = credit.various_musicbrainz_artist_id
    LEFT JOIN answered AS various_dg
        ON various_dg.found_by = 'discogs'
       AND various_dg.lookup_key = credit.various_discogs_artist_id
"#
);

coven::read!(
    CreditCandidatesOfCredits(credits: String),
    r#"
    SELECT candidate.*
    FROM @crate::records::credit_candidates::CreditCandidates(credits: (
        SELECT CAST(j.key AS INTEGER) AS position,
               j.value ->> 'picked_id' AS picked_id,
               j.value ->> 'musicbrainz_artist_id' AS musicbrainz_artist_id,
               j.value ->> 'discogs_artist_id' AS discogs_artist_id,
               j.value ->> 'various_musicbrainz_artist_id' AS various_musicbrainz_artist_id,
               j.value ->> 'various_discogs_artist_id' AS various_discogs_artist_id
        FROM json_each(:credits) AS j)) AS candidate
    ORDER BY candidate.position
"#
);

/// One credit a read looks up.
pub(super) struct LookedUpCredit<'a> {
    pub(super) credit: &'a DbPerson,
    /// Whether a person picked the library artist the credit's id names.
    pub(super) picked: bool,
    /// The credit going by both catalogs' Various Artists ids, where it
    /// names Various Artists by one of them.
    pub(super) various: Option<DbPerson>,
}

/// The library artists one credit can name, as the library held them when
/// they were read.
pub(super) struct Candidates {
    /// Whether the library holds the artist a person picked as the credit;
    /// false for a credit no one picked.
    pub(super) picked_held: bool,
    /// The artists holding the credit's catalog ids.
    pub(super) by_ids: IdHolders,
    /// The credit going by both catalogs' Various Artists ids, where it
    /// names Various Artists by one of them, and the artists holding those.
    pub(super) various: Option<(DbPerson, IdHolders)>,
}

/// The library artists holding each catalog id one credit carries.
pub(super) struct IdHolders {
    musicbrainz: Held,
    discogs: Held,
}

/// The library artists holding the catalog id `id`, in id order; none for a
/// catalog the credit carries no id of.
struct Held {
    id: Option<String>,
    artists: Vec<DbPerson>,
}

impl CatalogLibrary<DbPerson> for IdHolders {
    type Error = DbError;

    /// The catalog-id step asks only for ids of the credit it resolves.
    fn holding(&self, column: CatalogColumn, catalog_id: &str) -> Result<Vec<DbPerson>, DbError> {
        let held = match column {
            CatalogColumn::Discogs => &self.discogs,
            CatalogColumn::MusicBrainz => &self.musicbrainz,
        };
        if held.id.as_deref() != Some(catalog_id) {
            return Err(credit_lookup_bug(format!(
                "asked for {catalog_id:?} after reading candidates for {:?}",
                held.id
            )));
        }
        Ok(held.artists.clone())
    }
}

/// Read the library artists each of `credits` can name, positionally.
pub(super) fn candidates_on<'a>(
    sql: &impl bae_store::ReadStatements,
    credits: Vec<LookedUpCredit<'a>>,
) -> Result<Vec<(&'a DbPerson, Candidates)>, DbError> {
    let request = CreditCandidatesOfCreditsParams {
        credits: serde_json::Value::Array(credits.iter().map(lookup_json).collect()).to_string(),
    };
    let mut rows = statement_rows(sql, &request)?.into_iter();
    let paired = credits
        .into_iter()
        .enumerate()
        .map(|(position, looked_up)| {
            let row = rows
                .next()
                .ok_or_else(|| {
                    credit_lookup_bug(format!("read no candidates for credit {position}"))
                })?
                .candidate;
            if row.position != position as i64 {
                return Err(credit_lookup_bug(format!(
                    "expected candidates for credit {position}, read credit {}",
                    row.position
                )));
            }
            Ok((looked_up.credit, candidates_of_row(row, looked_up)?))
        })
        .collect::<Result<_, _>>()?;
    if let Some(extra) = rows.next() {
        return Err(credit_lookup_bug(format!(
            "read candidates for an extra credit at position {}",
            extra.candidate.position
        )));
    }
    Ok(paired)
}

fn credit_lookup_bug(message: String) -> DbError {
    coven::DbError::Bug(coven::task::Bug::new("read candidates for artist credits", message)).into()
}

fn lookup_json(looked_up: &LookedUpCredit<'_>) -> serde_json::Value {
    let credit = looked_up.credit;
    let various = looked_up.various.as_ref();
    serde_json::json!({
        "picked_id": looked_up.picked.then_some(&credit.id),
        "musicbrainz_artist_id": credit.musicbrainz_artist_id,
        "discogs_artist_id": credit.discogs_artist_id,
        "various_musicbrainz_artist_id":
            various.and_then(|various| various.musicbrainz_artist_id.as_ref()),
        "various_discogs_artist_id":
            various.and_then(|various| various.discogs_artist_id.as_ref()),
    })
}

fn candidates_of_row(
    row: CreditCandidates,
    looked_up: LookedUpCredit<'_>,
) -> Result<Candidates, DbError> {
    let by_ids = id_holders(looked_up.credit, row.by_musicbrainz, row.by_discogs)?;
    let various = match looked_up.various {
        Some(various) => {
            let holders = id_holders(&various, row.by_various_musicbrainz, row.by_various_discogs)?;
            Some((various, holders))
        }
        None => None,
    };
    Ok(Candidates { picked_held: row.picked_held, by_ids, various })
}

/// The artists holding each of `credit`'s catalog ids, from the lists the
/// statement returned for them.
fn id_holders(
    credit: &DbPerson,
    musicbrainz: Vec<PersonJson>,
    discogs: Vec<PersonJson>,
) -> Result<IdHolders, DbError> {
    Ok(IdHolders {
        musicbrainz: Held {
            id: credit.musicbrainz_artist_id.clone(),
            artists: people_of(musicbrainz)?,
        },
        discogs: Held { id: credit.discogs_artist_id.clone(), artists: people_of(discogs)? },
    })
}

fn people_of(artists: Vec<PersonJson>) -> Result<Vec<DbPerson>, DbError> {
    artists.into_iter().map(PersonJson::into_person).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unrequested_catalog_id_returns_an_error() {
        let candidates = IdHolders {
            discogs: Held { id: Some("42".to_string()), artists: Vec::new() },
            musicbrainz: Held { id: None, artists: Vec::new() },
        };
        assert!(candidates.holding(CatalogColumn::Discogs, "43").is_err());
    }
}
