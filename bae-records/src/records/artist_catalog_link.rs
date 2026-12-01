//! A person's link to a catalog record (§2.3, "Editing a person"): the id
//! of the artist's record in MusicBrainz or Discogs. A person links at most
//! one record in each catalog, and no write removes one.

use super::artist_edits::{
    artist_to_edit_on, merge_pair_on, ArtistEditError, ArtistEditRefusal, CatalogIdsOfArtistParams,
};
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
pub fn linked_records(artist: &DbArtist) -> Vec<LinkedRecord> {
    let record = |catalog: LookupCatalog, id: &Option<String>| {
        id.as_ref().map(|id| LinkedRecord {
            catalog,
            record_id: id.clone(),
            url: catalog.artist_address(id),
        })
    };
    [
        record(LookupCatalog::MusicBrainz, &artist.musicbrainz_artist_id),
        record(LookupCatalog::Discogs, &artist.discogs_artist_id),
    ]
    .into_iter()
    .flatten()
    .collect()
}

// The artists, each as it shows, that link the record `record` in MusicBrainz.
coven::read!(
    writer MusicBrainzHolders(record: String) { shown_artist_id: String },
    r#"
    SELECT DISTINCT shown.shown_artist_id
    FROM artists AS artist
    JOIN artist_shown_as AS shown ON shown.artist_id = artist.id
    WHERE artist.musicbrainz_artist_id = :record
"#
);

// The artists, each as it shows, that link the record `record` in Discogs.
coven::read!(
    writer DiscogsHolders(record: String) { shown_artist_id: String },
    r#"
    SELECT DISTINCT shown.shown_artist_id
    FROM artists AS artist
    JOIN artist_shown_as AS shown ON shown.artist_id = artist.id
    WHERE artist.discogs_artist_id = :record
"#
);

impl Records {
    /// Link the artist `artist_id` to the record `record_id` in `catalog`. An
    /// artist with no record there takes it, and the artists that already
    /// link the same record are merged with it, into the one with the
    /// smallest id (one id is one artist). The artist linking that record
    /// again changes nothing, and one linking a different record in the
    /// catalog is refused. An artist the library no longer holds as one of
    /// its own is refused.
    pub async fn link_artist_catalog_record(
        &self,
        artist_id: &str,
        catalog: LookupCatalog,
        record_id: &str,
    ) -> Result<(), ArtistEditError> {
        let record = record_id.trim().to_owned();
        if record.is_empty() {
            return Err(WriteError::Refused(ArtistEditRefusal::BlankCatalogRecord));
        }
        let artist = artist_id.to_owned();
        self.store
            .write(move |sql| {
                artist_to_edit_on(&sql, &artist)?;
                let linked = bae_store::statement_row(
                    &sql,
                    &CatalogIdsOfArtistParams { artist: artist.clone() },
                )?;
                let (held, holders) = match catalog {
                    LookupCatalog::MusicBrainz => (
                        linked.musicbrainz_artist_id,
                        bae_store::statement_rows(
                            &sql,
                            &MusicBrainzHoldersParams { record: record.clone() },
                        )?
                        .into_iter()
                        .map(|holder| holder.shown_artist_id)
                        .collect::<Vec<_>>(),
                    ),
                    LookupCatalog::Discogs => (
                        linked.discogs_artist_id,
                        bae_store::statement_rows(
                            &sql,
                            &DiscogsHoldersParams { record: record.clone() },
                        )?
                        .into_iter()
                        .map(|holder| holder.shown_artist_id)
                        .collect::<Vec<_>>(),
                    ),
                };
                match held.as_deref() {
                    Some(held) if held != record => {
                        return Err(WriteError::Refused(ArtistEditRefusal::CatalogRecordTaken {
                            artist: artist.clone(),
                            catalog: catalog.as_str(),
                        }));
                    }
                    Some(_) => {}
                    None => {
                        let (discogs, musicbrainz) = match catalog {
                            LookupCatalog::Discogs => (Some(record.as_str()), None),
                            LookupCatalog::MusicBrainz => (None, Some(record.as_str())),
                        };
                        super::write::update_artist_external_ids_row(
                            &sql,
                            &artist,
                            discogs,
                            musicbrainz,
                            None,
                        )?;
                    }
                }
                let mut current = artist.clone();
                for holder in holders {
                    if holder == current {
                        continue;
                    }
                    let this = artist_to_edit_on(&sql, &current)?;
                    let other = artist_to_edit_on(&sql, &holder)?;
                    current = merge_pair_on(&sql, &this, &other)?;
                }
                Ok(())
            })
            .await
    }
}

#[cfg(test)]
#[path = "artist_catalog_link_tests.rs"]
mod tests;
