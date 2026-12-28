//! The changes a person makes to an artist from its page: its name and
//! picture, and a merge with another artist they say is the same one.

use super::person_download_queue::queue_people_on;
use super::*;
use crate::credits::OtherName;
use bae_diagnostics::kind_only_error;
use bae_store::WriteStatements as _;

/// Why a person's change to an artist was refused. Nothing of it landed.
#[derive(Debug, thiserror::Error)]
pub enum PersonEditRefusal {
    /// The artist is not in the library as an artist of its own: it was
    /// deleted, or merged into another, after the person opened it.
    #[error("artist {0} is not in the library")]
    PersonMissing(String),
    /// A merge named one artist twice.
    #[error("artist {0} cannot merge with itself")]
    SamePerson(String),
    /// The artist keeps no such picture: it was removed after the person
    /// opened the page.
    #[error("artist {artist} keeps no picture {picture}")]
    PictureMissing { artist: String, picture: String },
    /// An edit named a link that is no web address.
    #[error("{0:?} is not a web address")]
    InvalidLink(String),
    /// The artist already links a different record in the catalog, and a
    /// person links at most one in each.
    #[error("artist {artist} already links a record in {catalog}")]
    CatalogRecordTaken { artist: String, catalog: &'static str },
    /// A link named a record with a blank id.
    #[error("a catalog record's id is blank")]
    BlankCatalogRecord,
    /// An edit named a tag that is no language, or one language twice.
    #[error("{0:?} is not a language the edit names once")]
    InvalidLanguage(String),
    /// An edit renamed or removed a printed name the artist no longer holds:
    /// it was renamed or removed after the person opened the editor.
    #[error("artist {artist} has no other name {key:?}")]
    OtherNameMissing { artist: String, key: String },
    /// An edit gave a bio in a language the artist keeps none in, and picked
    /// no source for it: every bio comes from a source.
    #[error("the bio in {0:?} comes from no source")]
    BioWithoutSource(String),
}

kind_only_error!(PersonEditRefusal {
    PersonMissing,
    SamePerson,
    PictureMissing,
    InvalidLink,
    CatalogRecordTaken,
    BlankCatalogRecord,
    InvalidLanguage,
    OtherNameMissing,
    BioWithoutSource,
});

/// Why a person's change to an artist did not commit.
pub type PersonEditError = WriteError<PersonEditRefusal>;

/// Which artist's name a merge keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptName {
    /// The name of the artist the person merges from.
    This,
    /// The name of the artist they picked to merge with.
    Other,
}

// The artist `artist` as a person's change to it reads it: its name with the
// name's key, sort name and source, and the artist it shows as; no row when the
// library holds no such artist.
coven::read!(
    PersonToEdit(artist: String) {
        id: String,
        name: String,
        name_key: String,
        sort_name: Option<String>,
        name_source: Option<String>,
        shown_person_id: String,
    },
    r#"
    SELECT artist.id, artist.name, artist.name_key, artist.sort_name, artist.name_source,
           shown.shown_person_id
    FROM people AS artist
    JOIN person_shown_as AS shown ON shown.person_id = artist.id
    WHERE artist.id = :artist
"#
);

/// The artist `person_id` as a change reads it, refused when the library
/// doesn't hold it as an artist of its own.
pub(super) fn person_to_edit_on(
    conn: &WriteContext<'_>,
    person_id: &str,
) -> Result<PersonToEditRow, PersonEditError> {
    let statement = PersonToEditParams { artist: person_id.to_owned() };
    match bae_store::statement_optional(conn, &statement)? {
        Some(row) if row.shown_person_id == row.id => Ok(row),
        _ => Err(WriteError::Refused(PersonEditRefusal::PersonMissing(person_id.to_owned()))),
    }
}

coven::write!(
    NamePerson(
        id: &'p str,
        name: &'p str,
        name_key: &'p str,
        sort_name: Option<&'p str>,
        name_source: Option<&'p str>,
    ),
    r#"
    UPDATE people
    SET name = :name, name_key = :name_key, sort_name = :sort_name, name_source = :name_source
    WHERE id = :id
"#
);

/// Give the artist `artist` the name `name`, sorted as `sort_name` and picked
/// from `name_source`. A printed
/// name of it, or of an artist merged into it, that folds to the new name is
/// no other name any more: its credits print the artist's own name.
pub(super) fn name_person_on(
    conn: &WriteContext<'_>,
    artist: &str,
    name: &OtherName,
    sort_name: Option<&str>,
    name_source: Option<&str>,
) -> Result<(), DbError> {
    conn.run(&NamePersonParams {
        id: artist,
        name: &name.name,
        name_key: &name.key,
        sort_name,
        name_source,
    })?;
    super::person_names::drop_other_names_of_own_name(conn, artist, &name.key)
}

/// Rename the artist `held` to `name`, as a person's edit does: the new name
/// keeps the sort name only when it folds to the old one, since a sort name
/// sorts the name it was given for, and the source only when the name is the
/// same.
pub(super) fn rename_person_on(
    conn: &WriteContext<'_>,
    held: &PersonToEditRow,
    name: &OtherName,
) -> Result<(), DbError> {
    let sort_name = held.sort_name.as_deref().filter(|_| held.name_key == name.key);
    // A name left as it is keeps its source; a new name has none.
    let name_source = held.name_source.as_deref().filter(|_| held.name == name.name);
    name_person_on(conn, &held.id, name, sort_name, name_source)
}

/// The one of two artists that survives their merge: the one with the smaller
/// id.
pub fn merge_survivor<'a>(this: &'a str, other: &'a str) -> &'a str {
    this.min(other)
}

/// Merge the artists `this` and `other` into the one with the smaller id,
/// which takes the catalog ids it lacks, and give its id. The survivor keeps
/// its own name and sort name. A survivor that takes a record is queued at
/// `now`, so that bae downloads what the record's sources give. Every merge
/// points at the smaller id, so every chain ends.
pub(super) fn merge_pair_on(
    conn: &WriteContext<'_>,
    this: &str,
    other: &str,
    now: time::UtcDateTime,
) -> Result<String, DbError> {
    let survivor = merge_survivor(this, other);
    let absorbed = if survivor == this { other } else { this };
    let ids = bae_store::statement_row(conn, &ArtistRecordsParams { artist: absorbed.to_owned() })?;
    let held =
        bae_store::statement_row(conn, &ArtistRecordsParams { artist: survivor.to_owned() })?;
    let takes = (held.discogs_artist_id.is_none() && ids.discogs_artist_id.is_some())
        || (held.musicbrainz_artist_id.is_none() && ids.musicbrainz_artist_id.is_some());
    super::identity_merges::merge_person_on(
        conn,
        &super::identity_merges::PersonMerge {
            survivor,
            absorbed,
            discogs_artist_id: ids.discogs_artist_id.as_deref(),
            musicbrainz_artist_id: ids.musicbrainz_artist_id.as_deref(),
            sort_name: None,
        },
    )?;
    if takes {
        queue_people_on(conn, &[survivor], &[survivor], now)?;
    }
    Ok(survivor.to_owned())
}

impl Records {
    /// Merge the artists `person_id` and `other_id`, which the person says
    /// are one, in one write. The merge is an import's (§2.3): the artist
    /// with the smaller id survives and takes the other's catalog ids and
    /// picture where it lacks them, and every credit of either shows the
    /// survivor. The survivor then goes by
    /// the name `kept` names, with that artist's sort name. Either artist
    /// missing from the library as one of its own is refused.
    pub async fn merge_people(
        &self,
        person_id: &str,
        other_id: &str,
        kept: KeptName,
    ) -> Result<(), PersonEditError> {
        if person_id == other_id {
            return Err(WriteError::Refused(PersonEditRefusal::SamePerson(person_id.to_owned())));
        }
        let (artist, other) = (person_id.to_owned(), other_id.to_owned());
        let now = self.store.now_utc();
        self.store
            .write(move |sql| {
                let this = person_to_edit_on(&sql, &artist)?;
                let other = person_to_edit_on(&sql, &other)?;
                let named = match kept {
                    KeptName::This => &this,
                    KeptName::Other => &other,
                };
                let name = OtherName { key: named.name_key.clone(), name: named.name.clone() };
                let sort_name = named.sort_name.clone();
                let name_source = named.name_source.clone();
                let survivor = merge_pair_on(&sql, &this.id, &other.id, now)?;
                name_person_on(
                    &sql,
                    &survivor,
                    &name,
                    sort_name.as_deref(),
                    name_source.as_deref(),
                )?;
                Ok(())
            })
            .await
    }
}

// The catalog ids the artist `artist` holds.
coven::read!(
    ArtistRecords(artist: String) {
        discogs_artist_id: Option<String>,
        musicbrainz_artist_id: Option<String>,
    },
    r#"
    SELECT artist.discogs_artist_id, artist.musicbrainz_artist_id
    FROM people AS artist
    WHERE artist.id = :artist
"#
);

#[cfg(test)]
#[path = "person_edits_tests.rs"]
mod tests;
