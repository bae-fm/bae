//! The pictures kept for an artist (§2.3): any number, one of them the main
//! picture its page shows. A picture's bytes are a coven file the write
//! stages, and its row names that file.

use super::person_edits::{person_to_edit_on, PersonEditError, PersonEditRefusal};
use super::*;

// Whether the artist `artist` keeps the picture `picture`.
coven::read!(
    KeptPictureOfPerson(artist: String, picture: String) { kept: bool },
    r#"
    SELECT EXISTS (
        SELECT 1 FROM person_images AS image
        WHERE image.id = :picture AND image.person_id = :artist
    ) AS kept
"#
);

/// Refuse the write unless `person_id` keeps `picture_id`.
fn kept_picture_on(
    conn: &WriteContext<'_>,
    person_id: &str,
    picture_id: &str,
) -> Result<(), PersonEditError> {
    let statement =
        KeptPictureOfPersonParams { artist: person_id.to_owned(), picture: picture_id.to_owned() };
    if bae_store::statement_row(conn, &statement)?.kept {
        return Ok(());
    }
    Err(WriteError::Refused(PersonEditRefusal::PictureMissing {
        artist: person_id.to_owned(),
        picture: picture_id.to_owned(),
    }))
}

// Each picture kept for an artist, with its file's version and whether it is
// the artist's main picture.
coven::fragment!(
    KeptPersonPicture complete { picture_version: Option<String>, picture_is_main: bool },
    r#"
    SELECT image.id AS picture_id, image.person_id AS picture_person,
           image.origin_url AS picture_origin_url, image.position AS picture_position,
           (SELECT stored.version
            FROM @bae_store::file_version::StoredFileVersion AS stored
            WHERE stored.file = image.file) AS picture_version,
           EXISTS (SELECT 1 FROM person_main_pictures AS main
                   WHERE main.picture_id = image.id) AS picture_is_main
    FROM person_images AS image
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

impl KeptPersonPicture {
    /// The picture as a page shows it.
    pub fn into_picture(self) -> KeptPicture {
        KeptPicture {
            image: person_picture_ref(&self.picture_id, self.picture_version),
            picture_id: self.picture_id,
            is_main: self.picture_is_main,
            origin_url: self.picture_origin_url,
        }
    }
}

/// Keeping a picture an artist was given as image bytes failed.
#[derive(Debug, thiserror::Error)]
pub enum KeptImageError {
    /// The image cannot be decoded or resized.
    #[error("the picture failed: {detail}")]
    Image { detail: String },
    /// Resizing ran apart from its caller and gave no result.
    #[error(transparent)]
    Unfinished(#[from] bae_util::task_failure::TaskFailed),
    #[error(transparent)]
    Edit(#[from] PersonEditError),
}

impl Records {
    /// Keep the image in `bytes`, in any format bae reads, downscaled to the
    /// JPEG bae stores, as [`Records::keep_person_picture`] does.
    pub async fn keep_person_image(
        &self,
        diagnostics: &bae_diagnostics::Diagnostics,
        person_id: &str,
        bytes: Vec<u8>,
        origin_url: Option<String>,
    ) -> Result<String, KeptImageError> {
        // Decoding and re-encoding the image is CPU work.
        let jpeg = diagnostics
            .blocking("resize an artist picture", move || {
                bae_util::stored_image::stored_jpeg(&bytes)
            })
            .await?
            .map_err(|detail| KeptImageError::Image { detail })?;
        Ok(self.keep_person_picture(person_id, jpeg, origin_url).await?)
    }

    /// Keep the picture `jpeg`, a JPEG [`bae_util::stored_image::stored_jpeg`]
    /// made, for the artist `person_id`; `origin_url` is the address of the
    /// source picture it copies, `None` for a picked file. It is the artist's
    /// main picture when the artist had none. Returns the picture's id.
    pub async fn keep_person_picture(
        &self,
        person_id: &str,
        jpeg: Vec<u8>,
        origin_url: Option<String>,
    ) -> Result<String, PersonEditError> {
        let artist = person_id.to_owned();
        let picture_id = self.ids.new_id().to_string();
        self.store
            .write_staged(
                move |batch| {
                    Ok(batch.put_file(
                        crate::synced::PERSON_IMAGES_NAMESPACE,
                        jpeg,
                        coven::Place::Cloud,
                    ))
                },
                move |sql, file| {
                    person_to_edit_on(&sql, &artist)?;
                    let image = match &origin_url {
                        Some(url) => DbPersonImage::copied_from(&artist, url),
                        None => DbPersonImage::stored_jpeg(&artist),
                    };
                    super::image_writes::keep_person_picture_row(&sql, &picture_id, &image, &file)?;
                    Ok(picture_id)
                },
            )
            .await
    }

    /// Make the picture `picture_id` the main picture of `person_id`.
    pub async fn set_main_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> Result<(), PersonEditError> {
        let (artist, picture) = (person_id.to_owned(), picture_id.to_owned());
        self.store
            .write(move |sql| {
                kept_picture_on(&sql, &artist, &picture)?;
                Ok(super::image_writes::set_main_picture_row(&sql, &artist, &picture)?)
            })
            .await
    }

    /// Remove the picture `picture_id` from the pictures `person_id` keeps.
    /// When it was the main picture, the earliest picture left is.
    pub async fn remove_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> Result<(), PersonEditError> {
        let (artist, picture) = (person_id.to_owned(), picture_id.to_owned());
        self.store
            .write(move |sql| {
                kept_picture_on(&sql, &artist, &picture)?;
                Ok(super::image_writes::delete_person_picture_row(&sql, &artist, &picture)?)
            })
            .await
    }
}

#[cfg(test)]
// Each picture an artist keeps and whether it is main, in the order kept.
coven::read!(
    PicturesOf(artist: String) { is_main: bool },
    r#"
    SELECT image.id,
           EXISTS (SELECT 1 FROM person_main_pictures AS main
                   WHERE main.picture_id = image.id) AS is_main
    FROM person_images AS image
    WHERE image.person_id = :artist
    ORDER BY image.position, image.id
"#
);

#[cfg(test)]
#[path = "person_pictures_tests.rs"]
mod tests;
