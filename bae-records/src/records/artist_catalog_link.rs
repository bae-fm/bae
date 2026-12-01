//! A person's link to a catalog record (§2.3, "Editing a person"): the id
//! of the artist's record in MusicBrainz or Discogs. A person links at most
//! one record in each catalog, and no write removes one.

use super::artist_edits::{artist_to_edit_on, ArtistEditError, ArtistEditRefusal};
use super::*;

/// A catalog an artist links one record in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtistCatalog {
    MusicBrainz,
    Discogs,
}

impl ArtistCatalog {
    fn name(self) -> &'static str {
        match self {
            Self::MusicBrainz => "musicbrainz",
            Self::Discogs => "discogs",
        }
    }
}

/// A record an artist links in a catalog, with the address of its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedRecord {
    pub catalog: ArtistCatalog,
    pub record_id: String,
    pub url: String,
}

/// The records `artist` links, MusicBrainz first, each at most once.
pub fn linked_records(artist: &DbArtist) -> Vec<LinkedRecord> {
    let record = |catalog, id: &Option<String>, page: &str| {
        id.as_ref().map(|id| LinkedRecord {
            catalog,
            record_id: id.clone(),
            url: format!("{page}{id}"),
        })
    };
    [
        record(
            ArtistCatalog::MusicBrainz,
            &artist.musicbrainz_artist_id,
            "https://musicbrainz.org/artist/",
        ),
        record(
            ArtistCatalog::Discogs,
            &artist.discogs_artist_id,
            "https://www.discogs.com/artist/",
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

// The record the artist `artist` links in each catalog.
coven::read!(
    writer LinkedRecords(artist: String) {
        discogs_artist_id: Option<String>,
        musicbrainz_artist_id: Option<String>,
    },
    r#"
    SELECT artist.discogs_artist_id, artist.musicbrainz_artist_id
    FROM artists AS artist
    WHERE artist.id = :artist
"#
);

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
        catalog: ArtistCatalog,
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
                    &LinkedRecordsParams { artist: artist.clone() },
                )?;
                let (held, others) = match catalog {
                    ArtistCatalog::MusicBrainz => (
                        linked.musicbrainz_artist_id,
                        bae_store::statement_rows(
                            &sql,
                            &MusicBrainzHoldersParams { record: record.clone() },
                        )?
                        .into_iter()
                        .map(|holder| holder.shown_artist_id)
                        .collect::<Vec<_>>(),
                    ),
                    ArtistCatalog::Discogs => (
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
                            catalog: catalog.name(),
                        }));
                    }
                    Some(_) => {}
                    None => {
                        let (discogs, musicbrainz) = match catalog {
                            ArtistCatalog::Discogs => (Some(record.as_str()), None),
                            ArtistCatalog::MusicBrainz => (None, Some(record.as_str())),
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
                for holder in others {
                    if holder == current {
                        continue;
                    }
                    current = merge_into_smaller(&sql, &current, &holder)?;
                }
                Ok(())
            })
            .await
    }
}

/// Merge the artists `a` and `b` into the one with the smaller id, which
/// takes the catalog ids and sort name it lacks, and give that artist's id.
fn merge_into_smaller(conn: &WriteContext<'_>, a: &str, b: &str) -> Result<String, DbError> {
    let (survivor, absorbed) = if a < b { (a, b) } else { (b, a) };
    let ids = bae_store::statement_row(conn, &LinkedRecordsParams { artist: absorbed.to_owned() })?;
    super::identity_merges::merge_artist_on(
        conn,
        &super::identity_merges::ArtistMerge {
            survivor,
            absorbed,
            discogs_artist_id: ids.discogs_artist_id.as_deref(),
            musicbrainz_artist_id: ids.musicbrainz_artist_id.as_deref(),
            sort_name: None,
        },
    )?;
    Ok(survivor.to_owned())
}

#[cfg(test)]
#[path = "artist_catalog_link_tests.rs"]
mod tests;
