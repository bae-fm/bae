//! The pictures kept for an artist (§2.3): any number, one of them the main
//! picture its page shows. A picture's bytes are a coven file the write
//! stages, and its row names that file.

use super::*;

/// Why a change to an artist's pictures was refused. Nothing of it landed.
#[derive(Debug, thiserror::Error)]
pub enum ArtistPictureRefusal {
    /// The artist is not in the library: it was deleted after the person
    /// opened it.
    #[error("artist {0} is not in the library")]
    ArtistMissing(String),
    /// The artist keeps no such picture: it was removed after the person
    /// opened the page.
    #[error("artist {artist} keeps no picture {picture}")]
    PictureMissing { artist: String, picture: String },
}

/// Why a change to an artist's pictures did not commit.
pub type ArtistPictureError = WriteError<ArtistPictureRefusal>;

// The artist `artist`; no row when the library holds no such artist.
coven::read!(
    writer HeldArtist(artist: String) { id: String },
    r#"
    SELECT artist.id
    FROM artists AS artist
    WHERE artist.id = :artist
"#
);

// The picture `picture` when the artist `artist` keeps it; no row otherwise.
coven::read!(
    writer KeptPictureOfArtist(artist: String, picture: String) { id: String },
    r#"
    SELECT image.id
    FROM artist_images AS image
    WHERE image.id = :picture AND image.artist_id = :artist
"#
);

/// Refuse the write unless the library holds `artist_id`.
fn held_artist_on(conn: &WriteContext<'_>, artist_id: &str) -> Result<(), ArtistPictureError> {
    match bae_store::statement_optional(conn, &HeldArtistParams { artist: artist_id.to_owned() })? {
        Some(_) => Ok(()),
        None => Err(WriteError::Refused(ArtistPictureRefusal::ArtistMissing(artist_id.to_owned()))),
    }
}

/// Refuse the write unless `artist_id` keeps `picture_id`.
fn kept_picture_on(
    conn: &WriteContext<'_>,
    artist_id: &str,
    picture_id: &str,
) -> Result<(), ArtistPictureError> {
    let statement =
        KeptPictureOfArtistParams { artist: artist_id.to_owned(), picture: picture_id.to_owned() };
    match bae_store::statement_optional(conn, &statement)? {
        Some(_) => Ok(()),
        None => Err(WriteError::Refused(ArtistPictureRefusal::PictureMissing {
            artist: artist_id.to_owned(),
            picture: picture_id.to_owned(),
        })),
    }
}

// Each picture kept for an artist, with its file's version and whether it is
// the artist's main picture.
coven::fragment!(
    KeptArtistPicture { picture_version: Option<String>, picture_is_main: bool },
    r#"
    SELECT image.id AS picture_id, image.artist_id AS picture_artist,
           image.origin_url AS picture_origin_url, image.position AS picture_position,
           (SELECT stored.version
            FROM @bae_store::file_version::StoredFileVersion AS stored
            WHERE stored.file = image.file) AS picture_version,
           EXISTS (SELECT 1 FROM artist_main_pictures AS main
                   WHERE main.picture_id = image.id) AS picture_is_main
    FROM artist_images AS image
"#
);

/// A kept picture as a page shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptPicture {
    pub picture_id: String,
    /// The picture's bytes by version; `None` while its file has no version.
    pub image: Option<ImageRef>,
    /// Whether the artist's page shows it.
    pub is_main: bool,
    /// The address of the source picture it copies; `None` for a picture
    /// added from a file.
    pub origin_url: Option<String>,
}

impl KeptArtistPicture {
    /// The picture as a page shows it.
    pub fn into_picture(self) -> KeptPicture {
        KeptPicture {
            image: artist_picture_ref(&self.picture_id, self.picture_version),
            picture_id: self.picture_id,
            is_main: self.picture_is_main,
            origin_url: self.picture_origin_url,
        }
    }
}

impl Records {
    /// Keep the picture `jpeg`, a JPEG [`bae_util::stored_image::stored_jpeg`]
    /// made, for the artist `artist_id`; `origin_url` is the address of the
    /// source picture it copies, `None` for a picked file. It is the artist's
    /// main picture when the artist had none. Returns the picture's id.
    pub async fn keep_artist_picture(
        &self,
        artist_id: &str,
        jpeg: Vec<u8>,
        origin_url: Option<String>,
    ) -> Result<String, ArtistPictureError> {
        let artist = artist_id.to_owned();
        self.store
            .write_staged(
                move |batch| {
                    Ok(batch.put_file(
                        crate::synced::ARTIST_IMAGES_NAMESPACE,
                        jpeg,
                        coven::Place::Cloud,
                    ))
                },
                move |sql, file| {
                    held_artist_on(&sql, &artist)?;
                    Ok(super::image_writes::keep_artist_picture_row(
                        &sql,
                        &DbArtistImage::stored_jpeg(&artist),
                        &file,
                        origin_url.as_deref(),
                    )?)
                },
            )
            .await
    }

    /// Make the picture `picture_id` the main picture of `artist_id`.
    pub async fn set_main_artist_picture(
        &self,
        artist_id: &str,
        picture_id: &str,
    ) -> Result<(), ArtistPictureError> {
        let (artist, picture) = (artist_id.to_owned(), picture_id.to_owned());
        self.store
            .write(move |sql| {
                kept_picture_on(&sql, &artist, &picture)?;
                Ok(super::image_writes::set_main_picture_row(&sql, &artist, &picture)?)
            })
            .await
    }

    /// Remove the picture `picture_id` from the pictures `artist_id` keeps.
    /// When it was the main picture, the earliest picture left is.
    pub async fn remove_artist_picture(
        &self,
        artist_id: &str,
        picture_id: &str,
    ) -> Result<(), ArtistPictureError> {
        let (artist, picture) = (artist_id.to_owned(), picture_id.to_owned());
        self.store
            .write(move |sql| {
                kept_picture_on(&sql, &artist, &picture)?;
                Ok(super::image_writes::delete_artist_picture_row(&sql, &artist, &picture)?)
            })
            .await
    }
}

#[cfg(test)]
// Each picture an artist keeps and whether it is main, in the order kept.
coven::read!(
    writer PicturesOf(artist: String) { is_main: bool },
    r#"
    SELECT image.id,
           EXISTS (SELECT 1 FROM artist_main_pictures AS main
                   WHERE main.picture_id = image.id) AS is_main
    FROM artist_images AS image
    WHERE image.artist_id = :artist
    ORDER BY image.position, image.id
"#
);

#[cfg(test)]
#[path = "artist_pictures_tests.rs"]
mod tests;
