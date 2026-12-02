//! The changes a person makes to an artist from its page: its name and
//! picture, and a merge with another artist they say is the same one.

use super::*;
use crate::credits::CreditName;
use bae_store::WriteStatements as _;

/// Why a person's change to an artist was refused. Nothing of it landed.
#[derive(Debug, thiserror::Error)]
pub enum ArtistEditRefusal {
    /// The artist is not in the library as an artist of its own: it was
    /// deleted, or merged into another, after the person opened it.
    #[error("artist {0} is not in the library")]
    ArtistMissing(String),
    /// A merge named one artist twice.
    #[error("artist {0} cannot merge with itself")]
    SameArtist(String),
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

/// Why a person's change to an artist did not commit.
pub type ArtistEditError = WriteError<ArtistEditRefusal>;

/// What an edit does to the artist's picture.
#[derive(Debug, Clone)]
pub enum ArtistPictureEdit {
    /// The picture stays as it is.
    Keep,
    /// The picture becomes these bytes, a JPEG
    /// [`bae_util::stored_image::stored_jpeg`] made.
    Replace(Vec<u8>),
    /// The artist has no picture.
    Remove,
}

/// [`ArtistPictureEdit`] once its write staged a new picture's file.
enum StagedPicture {
    Keep,
    Replace(coven::FileId),
    Remove,
}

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
    writer ArtistToEdit(artist: String) {
        id: String,
        name: String,
        name_key: String,
        sort_name: Option<String>,
        name_source: Option<String>,
        shown_artist_id: String,
    },
    r#"
    SELECT artist.id, artist.name, artist.name_key, artist.sort_name, artist.name_source,
           shown.shown_artist_id
    FROM artists AS artist
    JOIN artist_shown_as AS shown ON shown.artist_id = artist.id
    WHERE artist.id = :artist
"#
);

/// The artist `artist_id` as a change reads it, refused when the library
/// doesn't hold it as an artist of its own.
pub(super) fn artist_to_edit_on(
    conn: &WriteContext<'_>,
    artist_id: &str,
) -> Result<ArtistToEditRow, ArtistEditError> {
    let statement = ArtistToEditParams { artist: artist_id.to_owned() };
    match bae_store::statement_optional(conn, &statement)? {
        Some(row) if row.shown_artist_id == row.id => Ok(row),
        _ => Err(WriteError::Refused(ArtistEditRefusal::ArtistMissing(artist_id.to_owned()))),
    }
}

coven::write!(
    NameArtist(
        id: &'p str,
        name: &'p str,
        name_key: &'p str,
        sort_name: Option<&'p str>,
        name_source: Option<&'p str>,
    ),
    r#"
    UPDATE artists
    SET name = :name, name_key = :name_key, sort_name = :sort_name, name_source = :name_source
    WHERE id = :id
"#
);

/// Give the artist `artist` the name `name`, sorted as `sort_name` and picked
/// from `name_source`. A printed
/// name of it, or of an artist merged into it, that folds to the new name is
/// no other name any more: its credits print the artist's own name.
pub(super) fn name_artist_on(
    conn: &WriteContext<'_>,
    artist: &str,
    name: &CreditName,
    sort_name: Option<&str>,
    name_source: Option<&str>,
) -> Result<(), DbError> {
    conn.run(&NameArtistParams {
        id: artist,
        name: &name.name,
        name_key: &name.key,
        sort_name,
        name_source,
    })?;
    super::artist_credit_names::drop_credit_names_of_own_name(conn, artist, &name.key)
}

/// Rename the artist `held` to `name`, as a person's edit does: the new name
/// keeps the sort name only when it folds to the old one, since a sort name
/// sorts the name it was given for, and the source only when the name is the
/// same.
pub(super) fn rename_artist_on(
    conn: &WriteContext<'_>,
    held: &ArtistToEditRow,
    name: &CreditName,
) -> Result<(), DbError> {
    let sort_name = held.sort_name.as_deref().filter(|_| held.name_key == name.key);
    // A name left as it is keeps its source; a new name has none.
    let name_source = held.name_source.as_deref().filter(|_| held.name == name.name);
    name_artist_on(conn, &held.id, name, sort_name, name_source)
}

/// The one of two artists that survives their merge: the one with the smaller
/// id.
pub fn merge_survivor<'a>(this: &'a str, other: &'a str) -> &'a str {
    this.min(other)
}

/// Merge the artists `this` and `other` into the one with the smaller id,
/// which takes the catalog ids it lacks, and give its id. The survivor keeps
/// its own name and sort name. Every merge points at the smaller id, so every
/// chain ends.
pub(super) fn merge_pair_on(
    conn: &WriteContext<'_>,
    this: &str,
    other: &str,
) -> Result<String, DbError> {
    let survivor = merge_survivor(this, other);
    let absorbed = if survivor == this { other } else { this };
    let ids =
        bae_store::statement_row(conn, &CatalogIdsOfArtistParams { artist: absorbed.to_owned() })?;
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

impl Records {
    /// Rename the artist `artist_id` to `name` and change its picture as
    /// `picture` says, in one write. A new name keeps the artist's sort name
    /// only when it folds to the old one, since a sort name sorts the name it
    /// was given for. An artist the library no longer holds as one of its
    /// own is refused.
    pub async fn edit_artist(
        &self,
        artist_id: &str,
        name: &bae_store::EnteredName,
        picture: ArtistPictureEdit,
    ) -> Result<(), ArtistEditError> {
        let artist = artist_id.to_owned();
        let picture_id = self.ids.new_id().to_string();
        let name = CreditName::of(name.as_str());
        self.store
            .write_staged(
                move |batch| {
                    Ok(match picture {
                        ArtistPictureEdit::Keep => StagedPicture::Keep,
                        ArtistPictureEdit::Replace(bytes) => {
                            StagedPicture::Replace(batch.put_file(
                                crate::synced::ARTIST_IMAGES_NAMESPACE,
                                bytes,
                                coven::Place::Cloud,
                            ))
                        }
                        ArtistPictureEdit::Remove => StagedPicture::Remove,
                    })
                },
                move |sql, picture| {
                    let held = artist_to_edit_on(&sql, &artist)?;
                    rename_artist_on(&sql, &held, &name)?;
                    match picture {
                        StagedPicture::Keep => {}
                        StagedPicture::Replace(file) => {
                            super::image_writes::keep_artist_picture_row(
                                &sql,
                                &picture_id,
                                &DbArtistImage::stored_jpeg(&artist),
                                &file,
                            )?;
                            super::image_writes::set_main_picture_row(&sql, &artist, &picture_id)?;
                        }
                        StagedPicture::Remove => {
                            super::image_writes::remove_main_picture_row(&sql, &artist)?;
                        }
                    }
                    Ok(())
                },
            )
            .await
    }

    /// Merge the artists `artist_id` and `other_id`, which the person says
    /// are one, in one write. The merge is an import's (§2.3): the artist
    /// with the smaller id survives and takes the other's catalog ids and
    /// picture where it lacks them, and every credit of either shows the
    /// survivor. The survivor then goes by
    /// the name `kept` names, with that artist's sort name. Either artist
    /// missing from the library as one of its own is refused.
    pub async fn merge_artists(
        &self,
        artist_id: &str,
        other_id: &str,
        kept: KeptName,
    ) -> Result<(), ArtistEditError> {
        if artist_id == other_id {
            return Err(WriteError::Refused(ArtistEditRefusal::SameArtist(artist_id.to_owned())));
        }
        let (artist, other) = (artist_id.to_owned(), other_id.to_owned());
        self.store
            .write(move |sql| {
                let this = artist_to_edit_on(&sql, &artist)?;
                let other = artist_to_edit_on(&sql, &other)?;
                let named = match kept {
                    KeptName::This => &this,
                    KeptName::Other => &other,
                };
                let name = CreditName { key: named.name_key.clone(), name: named.name.clone() };
                let sort_name = named.sort_name.clone();
                let name_source = named.name_source.clone();
                let survivor = merge_pair_on(&sql, &this.id, &other.id)?;
                name_artist_on(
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
    writer CatalogIdsOfArtist(artist: String) {
        discogs_artist_id: Option<String>,
        musicbrainz_artist_id: Option<String>,
    },
    r#"
    SELECT artist.discogs_artist_id, artist.musicbrainz_artist_id
    FROM artists AS artist
    WHERE artist.id = :artist
"#
);

#[cfg(test)]
#[path = "artist_edits_tests.rs"]
mod tests;
