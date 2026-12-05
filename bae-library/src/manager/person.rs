//! Artist domain operations for [`LibraryManager`].

use super::*;

impl LibraryManager {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_person(&self, artist: &DbPerson) -> Result<(), LibraryError> {
        self.records.insert_person(artist).await?;
        Ok(())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_people_for_album(
        &self,
        album_id: &str,
    ) -> Result<Vec<bae_records::credits::LibraryCredit>, LibraryError> {
        Ok(self.records.get_people_for_album(album_id).await?)
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn get_person_by_id(
        &self,
        person_id: &str,
    ) -> Result<Option<DbPerson>, LibraryError> {
        Ok(self.records.find_person_by_id(person_id).await?)
    }

    /// Give an artist another printed name, which credits can then print for
    /// it. A name it already goes by adds nothing.
    pub async fn add_person_credit_name(
        &self,
        person_id: &str,
        name: &str,
    ) -> Result<(), LibraryError> {
        let name = credit_name(name)?;
        Ok(self.records.add_person_credit_name(person_id, &name).await?)
    }

    /// Rename one of an artist's other printed names; every credit printing
    /// it prints the new name.
    pub async fn rename_person_credit_name(
        &self,
        person_id: &str,
        key: &str,
        name: &str,
    ) -> Result<(), LibraryError> {
        let name = credit_name(name)?;
        Ok(self.records.rename_person_credit_name(person_id, key, &name).await?)
    }

    /// Change the person `person_id` as `edit` says, in one write: their
    /// name, other names and the bio and links of each language it changes.
    pub async fn edit_person(
        &self,
        person_id: &str,
        edit: bae_records::PersonEdit,
    ) -> Result<(), LibraryError> {
        Ok(self.records.edit_person(person_id, edit).await?)
    }

    /// Link the artist `person_id` to the record `record_id` in `catalog`.
    /// An artist that takes the record first has what its sources give
    /// fetched, asking the catalogs through `session`, and stores it in the
    /// same write.
    pub async fn link_person_catalog_record(
        &self,
        person_id: &str,
        catalog: bae_catalogs::catalog::LookupCatalog,
        record_id: &str,
        session: bae_catalogs::providers::CatalogSession,
    ) -> Result<(), LibraryError> {
        let fill = match self.records.linked_person_to_fill(person_id, catalog, record_id).await? {
            Some(target) => Some(self.fetch_people_fills(session, vec![target]).await?),
            None => None,
        };
        Ok(self.records.link_person_catalog_record(person_id, catalog, record_id, fill).await?)
    }

    /// Keep a picture for the artist `person_id`: the image in `bytes`, in any
    /// format bae reads, downscaled to the JPEG bae stores. `origin_url` is
    /// the address of the source picture a Keep copied, `None` for a picked
    /// file. Returns the picture's id.
    pub async fn keep_person_picture(
        &self,
        person_id: &str,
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
        Ok(self.records.keep_person_picture(person_id, jpeg, origin_url).await?)
    }

    /// Make the kept picture `picture_id` the main picture of `person_id`.
    pub async fn set_main_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.records.set_main_person_picture(person_id, picture_id).await?)
    }

    /// Remove the kept picture `picture_id` of `person_id`.
    pub async fn remove_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> Result<(), LibraryError> {
        Ok(self.records.remove_person_picture(person_id, picture_id).await?)
    }

    /// Merge the artists `person_id` and `other_id`, which the person says
    /// are one, under the name `kept` names.
    pub async fn merge_people(
        &self,
        person_id: &str,
        other_id: &str,
        kept: bae_records::KeptName,
    ) -> Result<(), LibraryError> {
        Ok(self.records.merge_people(person_id, other_id, kept).await?)
    }

    /// Resolve `people` as credits and write the new and filled-in rows, in
    /// one transaction, returning the artist each resolved to. The artist rule
    /// every import and edit commits by, for tests that need library artists
    /// without writing a release.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_or_create_people(
        &self,
        artists: &[DbPerson],
    ) -> Result<Vec<String>, LibraryError> {
        Ok(self.records.find_or_create_people(artists).await?)
    }
}

/// A credit name a person entered, refused when blank.
pub fn credit_name(name: &str) -> Result<bae_store::EnteredName, LibraryError> {
    bae_store::EnteredName::parse(name).map_err(|bae_store::BlankName| {
        LibraryError::Edit(bae_types::edit_validation::EditValidationError::EmptyPersonName)
    })
}

#[cfg(test)]
#[path = "person_tests.rs"]
mod tests;
