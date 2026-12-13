//! The calls and reads the people area makes on the open library.

mod answer_watch;
mod catalog_people;
#[cfg(all(test, desktop))]
mod catalog_tests;
mod detail_reads;
mod list_reads;
mod person_catalogs;
mod person_source_menus;

pub(crate) use answer_watch::{AnswerWatch, AnswerWatchError};
pub(crate) use catalog_people::CatalogPeopleWatch;
pub(crate) use person_catalogs::{
    CatalogSearchWatch, PersonCatalogError, PersonSourceMenusWatch, PersonSourcePicturesWatch,
};
pub(crate) use person_source_menus::{
    FieldMenu, MenuState, PicturesState, SourceMenus, SourcePictureSections,
};

#[derive(Clone)]
pub struct PeopleServices {
    library: bae_app_base::OpenLibrary,
}

impl PeopleServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        Self { library }
    }

    pub(crate) async fn edit_person(
        &self,
        person_id: &str,
        edit: bae_records::PersonEdit,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().edit_person(person_id, edit).await?)
    }

    pub(crate) async fn set_main_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().set_main_person_picture(person_id, picture_id).await?)
    }

    pub(crate) async fn remove_person_picture(
        &self,
        person_id: &str,
        picture_id: &str,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().remove_person_picture(person_id, picture_id).await?)
    }

    pub(crate) async fn merge_people(
        &self,
        person_id: &str,
        other_id: &str,
        kept: bae_records::KeptName,
    ) -> Result<(), bae_app_base::LibraryError> {
        Ok(self.library.records().merge_people(person_id, other_id, kept).await?)
    }

    /// Keep a picture for the artist `person_id`: the image in `bytes`, in any
    /// format bae reads, downscaled to the JPEG bae stores. `origin_url` is
    /// the address of the source picture a Keep copied, `None` for a picked
    /// file. Returns the picture's id.
    pub(crate) async fn keep_person_picture(
        &self,
        person_id: &str,
        bytes: Vec<u8>,
        origin_url: Option<String>,
    ) -> Result<String, bae_app_base::LibraryError> {
        Ok(self
            .library
            .records()
            .keep_person_image(self.library.diagnostics(), person_id, bytes, origin_url)
            .await?)
    }
    /// The work `work_id` as a media browser's item shows it, read once;
    /// `None` for a work the library does not hold.
    pub(crate) async fn find_work_item(
        &self,
        work_id: &str,
    ) -> Result<Option<crate::types::BridgeWorkSummary>, bae_app_base::LibraryError> {
        Ok(crate::reads::work_rows::find_work_item(self.library.store(), work_id).await?)
    }
}

/// A credit name a person entered, refused when blank.
pub(crate) fn credit_name(
    name: &str,
) -> Result<bae_store::EnteredName, bae_app_base::LibraryError> {
    bae_store::EnteredName::parse(name).map_err(|bae_store::BlankName| {
        bae_app_base::LibraryError::Edit(
            bae_types::edit_validation::EditValidationError::EmptyPersonName,
        )
    })
}
