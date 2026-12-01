//! Artist domain operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_artist(&self, artist: &DbArtist) -> Result<(), LibraryError> {
        self.records.insert_artist(artist).await?;
        Ok(())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_artists_for_album(
        &self,
        album_id: &str,
    ) -> Result<Vec<bae_records::credits::LibraryCredit>, LibraryError> {
        Ok(self.records.get_artists_for_album(album_id).await?)
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_artist_by_id(
        &self,
        artist_id: &str,
    ) -> Result<Option<DbArtist>, LibraryError> {
        Ok(self.records.find_artist_by_id(artist_id).await?)
    }

    /// Give an artist another printed name, which credits can then print for
    /// it. A name it already goes by adds nothing.
    pub async fn add_artist_credit_name(
        &self,
        artist_id: &str,
        name: &str,
    ) -> Result<(), LibraryError> {
        let name = credit_name(name)?;
        Ok(self.records.add_artist_credit_name(artist_id, &name).await?)
    }

    /// Rename one of an artist's other printed names; every credit printing
    /// it prints the new name.
    pub async fn rename_artist_credit_name(
        &self,
        artist_id: &str,
        key: &str,
        name: &str,
    ) -> Result<(), LibraryError> {
        let name = credit_name(name)?;
        Ok(self.records.rename_artist_credit_name(artist_id, key, &name).await?)
    }

    /// Rename the artist `artist_id` to `name` and change its picture as
    /// `picture` says, in one write. A new picture is downscaled to the JPEG
    /// bae stores for artist pictures first.
    pub async fn edit_artist(
        &self,
        artist_id: &str,
        name: &str,
        picture: ArtistPictureChange,
    ) -> Result<(), LibraryError> {
        let name = credit_name(name)?;
        let picture = match picture {
            ArtistPictureChange::Keep => bae_records::ArtistPictureEdit::Keep,
            ArtistPictureChange::Remove => bae_records::ArtistPictureEdit::Remove,
            ArtistPictureChange::Replace(bytes) => {
                // Decoding and re-encoding the image is CPU work.
                let jpeg = self
                    .diagnostics
                    .blocking("resize an artist picture", move || {
                        bae_util::stored_image::stored_jpeg(&bytes)
                    })
                    .await?
                    .map_err(|detail| LibraryError::PictureImage { detail })?;
                bae_records::ArtistPictureEdit::Replace(jpeg)
            }
        };
        Ok(self.records.edit_artist(artist_id, &name, picture).await?)
    }

    /// Change the person `artist_id` as `edit` says, in one write: their
    /// name, other names and the bio and links of each language it changes.
    pub async fn edit_person(
        &self,
        artist_id: &str,
        edit: bae_records::PersonEdit,
    ) -> Result<(), LibraryError> {
        Ok(self.records.edit_person(artist_id, edit).await?)
    }

    /// Link the artist `artist_id` to the record `record_id` in `catalog`.
    pub async fn link_artist_catalog_record(
        &self,
        artist_id: &str,
        catalog: bae_catalogs::catalog::LookupCatalog,
        record_id: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.records.link_artist_catalog_record(artist_id, catalog, record_id).await?)
    }

    /// Keep a picture for the artist `artist_id`: the image in `bytes`, in any
    /// format bae reads, downscaled to the JPEG bae stores. `origin_url` is
    /// the address of the source picture a Keep copied, `None` for a picked
    /// file. Returns the picture's id.
    pub async fn keep_artist_picture(
        &self,
        artist_id: &str,
        bytes: Vec<u8>,
        origin_url: Option<String>,
    ) -> Result<String, LibraryError> {
        // Decoding and re-encoding the image is CPU work.
        let jpeg = self
            .diagnostics
            .blocking("resize an artist picture", move || {
                bae_util::stored_image::stored_jpeg(&bytes)
            })
            .await?
            .map_err(|detail| LibraryError::PictureImage { detail })?;
        Ok(self.records.keep_artist_picture(artist_id, jpeg, origin_url).await?)
    }

    /// Make the kept picture `picture_id` the main picture of `artist_id`.
    pub async fn set_main_artist_picture(
        &self,
        artist_id: &str,
        picture_id: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.records.set_main_artist_picture(artist_id, picture_id).await?)
    }

    /// Remove the kept picture `picture_id` of `artist_id`.
    pub async fn remove_artist_picture(
        &self,
        artist_id: &str,
        picture_id: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.records.remove_artist_picture(artist_id, picture_id).await?)
    }

    /// Merge the artists `artist_id` and `other_id`, which the person says
    /// are one, under the name `kept` names.
    pub async fn merge_artists(
        &self,
        artist_id: &str,
        other_id: &str,
        kept: bae_records::KeptName,
    ) -> Result<(), LibraryError> {
        Ok(self.records.merge_artists(artist_id, other_id, kept).await?)
    }

    /// Resolve `artists` as credits and write the new and filled-in rows, in
    /// one transaction, returning the artist each resolved to. The artist rule
    /// every import and edit commits by, for tests that need library artists
    /// without writing a release.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_or_create_artists(
        &self,
        artists: &[DbArtist],
    ) -> Result<Vec<String>, LibraryError> {
        Ok(self.records.find_or_create_artists(artists).await?)
    }
}

/// What an artist's edit does to its picture.
#[derive(Debug, Clone)]
pub enum ArtistPictureChange {
    /// The picture stays as it is.
    Keep,
    /// The picture becomes the image in these bytes, in any format bae reads.
    Replace(Vec<u8>),
    /// The artist has no picture.
    Remove,
}

/// A credit name a person entered, refused when blank.
pub fn credit_name(name: &str) -> Result<bae_store::EnteredName, LibraryError> {
    bae_store::EnteredName::parse(name).map_err(|bae_store::BlankName| {
        LibraryError::Edit(bae_types::edit_validation::EditValidationError::EmptyArtistName)
    })
}

#[cfg(test)]
#[path = "artist_tests.rs"]
mod tests;
