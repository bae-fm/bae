//! A person's link to a catalog record (§2.3, "Editing a person"): the id
//! of the artist's record in MusicBrainz or Discogs. A person links at most
//! one record in each catalog, and no write removes one.

use super::person_edits::{
    merge_pair_on, person_to_edit_on, ArtistRecordsParams, PersonEditError, PersonEditRefusal,
};
use super::person_fill::{FillRefusal, PeopleFillsWrite};
use super::*;
use bae_catalogs::catalog::LookupCatalog;

/// A record an artist links in a catalog, with the address of its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedRecord {
    pub catalog: LookupCatalog,
    pub record_id: String,
    pub url: String,
}

/// The records `artist` links, MusicBrainz first, each at most once.
pub fn linked_records(artist: &DbPerson) -> Vec<LinkedRecord> {
    linked_records_of(artist.musicbrainz_artist_id.as_deref(), artist.discogs_artist_id.as_deref())
}

/// The records of an artist who links the MusicBrainz artist `musicbrainz` and
/// the Discogs artist `discogs`, MusicBrainz first.
pub fn linked_records_of(musicbrainz: Option<&str>, discogs: Option<&str>) -> Vec<LinkedRecord> {
    let record = |catalog: LookupCatalog, id: Option<&str>| {
        id.map(|id| LinkedRecord {
            catalog,
            record_id: id.to_string(),
            url: catalog.artist_address(id),
        })
    };
    [record(LookupCatalog::MusicBrainz, musicbrainz), record(LookupCatalog::Discogs, discogs)]
        .into_iter()
        .flatten()
        .collect()
}

// The artists, each as it shows, that link the record `record` in MusicBrainz.
coven::read!(
    MusicBrainzHolders(record: String) { shown_person_id: String },
    r#"
    SELECT DISTINCT shown.shown_person_id
    FROM people AS artist
    JOIN person_shown_as AS shown ON shown.person_id = artist.id
    WHERE artist.musicbrainz_artist_id = :record
"#
);

// The artists, each as it shows, that link the record `record` in Discogs.
coven::read!(
    DiscogsHolders(record: String) { shown_person_id: String },
    r#"
    SELECT DISTINCT shown.shown_person_id
    FROM people AS artist
    JOIN person_shown_as AS shown ON shown.person_id = artist.id
    WHERE artist.discogs_artist_id = :record
"#
);

impl Records {
    /// Link the artist `person_id` to the record `record_id` in `catalog`. An
    /// artist with no record there takes it, and the artists that already
    /// link the same record are merged with it, into the one with the
    /// smallest id (one id is one artist). The artist linking that record
    /// again changes nothing, and one linking a different record in the
    /// catalog is refused. An artist the library no longer holds as one of
    /// its own is refused.
    ///
    /// An artist that takes the record stores `fill`, what was fetched for
    /// them as linking it ([`Records::linked_person_to_fill`]), on the artist
    /// they end up as; one that already links it stores nothing. Refused as
    /// [`PersonEditRefusal::PeopleChanged`] when the artist takes the record
    /// and nothing was fetched for them.
    pub async fn link_person_catalog_record(
        &self,
        person_id: &str,
        catalog: LookupCatalog,
        record_id: &str,
        fill: Option<PeopleFillsWrite>,
    ) -> Result<(), PersonEditError> {
        let record = record_id.trim().to_owned();
        if record.is_empty() {
            return Err(WriteError::Refused(PersonEditRefusal::BlankCatalogRecord));
        }
        let artist = person_id.to_owned();
        let mut fill = fill;
        let pictures = fill.as_mut().map(PeopleFillsWrite::take_pictures);
        self.store
            .write_staged(
                move |batch| Ok(pictures.map(|pictures| pictures.stage_on(batch))),
                move |sql, staged| {
                    person_to_edit_on(&sql, &artist)?;
                    let linked = bae_store::statement_row(
                        &sql,
                        &ArtistRecordsParams { artist: artist.clone() },
                    )?;
                    let (held, holders) = match catalog {
                        LookupCatalog::MusicBrainz => (
                            linked.musicbrainz_artist_id,
                            bae_store::statement_rows(
                                &sql,
                                &MusicBrainzHoldersParams { record: record.clone() },
                            )?
                            .into_iter()
                            .map(|holder| holder.shown_person_id)
                            .collect::<Vec<_>>(),
                        ),
                        LookupCatalog::Discogs => (
                            linked.discogs_artist_id,
                            bae_store::statement_rows(
                                &sql,
                                &DiscogsHoldersParams { record: record.clone() },
                            )?
                            .into_iter()
                            .map(|holder| holder.shown_person_id)
                            .collect::<Vec<_>>(),
                        ),
                    };
                    let takes = match held.as_deref() {
                        Some(held) if held != record => {
                            return Err(WriteError::Refused(
                                PersonEditRefusal::CatalogRecordTaken {
                                    artist: artist.clone(),
                                    catalog: catalog.as_str(),
                                },
                            ));
                        }
                        Some(_) => false,
                        None => {
                            let (discogs, musicbrainz) = match catalog {
                                LookupCatalog::Discogs => (Some(record.as_str()), None),
                                LookupCatalog::MusicBrainz => (None, Some(record.as_str())),
                            };
                            super::write::update_person_external_ids_row(
                                &sql,
                                &artist,
                                discogs,
                                musicbrainz,
                                None,
                            )?;
                            true
                        }
                    };
                    let mut current = artist.clone();
                    for holder in holders {
                        if holder == current {
                            continue;
                        }
                        current = merge_pair_on(&sql, &current, &holder)?;
                    }
                    if takes {
                        let (Some(fill), Some(staged)) = (&fill, &staged) else {
                            return Err(WriteError::Refused(PersonEditRefusal::PeopleChanged));
                        };
                        fill.write_for_person_on(&sql, staged, &current).map_err(|error| {
                            error.map_refusal(|refusal| match refusal {
                                FillRefusal::PeopleChanged => PersonEditRefusal::PeopleChanged,
                                FillRefusal::Identity(IdentityRefusal::PersonGone(id)) => {
                                    PersonEditRefusal::PersonMissing(id)
                                }
                            })
                        })?;
                    }
                    Ok(())
                },
            )
            .await
    }
}

#[cfg(test)]
#[path = "person_catalog_link_tests.rs"]
mod tests;
