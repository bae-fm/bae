//! The calls and reads the people area makes on the open library.

mod answer_watch;
mod catalog_people;
#[cfg(all(test, desktop))]
mod catalog_tests;
mod detail_reads;
mod list_reads;
mod listing;
mod person_catalogs;
mod person_gallery;
mod person_source_menus;

pub(crate) use answer_watch::{AnswerWatch, AnswerWatchError};
pub(crate) use catalog_people::CatalogPeopleWatch;
pub(crate) use person_catalogs::{
    CatalogSearchWatch, PersonCatalogError, PersonGalleryWatch, PersonSourceMenusWatch,
    PersonSourcePicturesWatch,
};
pub(crate) use person_source_menus::{
    AskingSources, FieldMenu, MenuState, PicturesState, SourceMenus, SourcePictureSections,
};

#[derive(Clone)]
pub struct PeopleServices {
    library: bae_app_base::OpenLibrary,
}

impl PeopleServices {
    pub fn new(library: bae_app_base::OpenLibrary) -> Self {
        Self { library }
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
