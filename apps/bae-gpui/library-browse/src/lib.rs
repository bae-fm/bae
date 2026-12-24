//! The artists and composers lists, the person and work pages, and the merge of two people.

use bae_gpui_bae_kit_services::{PersonEditorReads, PersonReads, PersonSources, PersonWrites};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_library_kit::LibraryBrowseSession;
use bae_gpui_page_heading::LibraryPageScrolls;
use bae_gpui_picture_gallery::{PictureDialog, PictureServices};
use bae_gpui_services::web_links::OpenPage;
use gpui::Entity;

mod artist_album_grid;
mod artist_album_tile;
mod browse_list;
mod browse_split;
mod cut_text;
mod edit_form;
mod edit_section;
mod kept_pictures;
mod library_page;
mod library_people;
mod list_heading;
mod merge_preview;
mod other_names;
mod page_parts;
mod person_edit;
mod person_merge;
mod person_page;
mod person_page_reader;
mod person_section_list;
mod source_field;
mod source_field_menu;
mod work_detail;
mod work_page;

pub use artist_album_grid::GpuiArtistAlbumGrid;
pub use artist_album_tile::GpuiArtistAlbumTile;
pub use edit_form::GpuiEditForm;
pub use edit_section::{EditSectionOpening, GpuiEditSection};
pub use kept_pictures::GpuiKeptPictures;
pub use library_page::{GpuiLibraryPage, LibraryPagePlace};
pub use library_people::{
    BrowseSummaryDisplay, GpuiLibraryPeople, LibraryPeopleHost, LibraryPeopleLook,
    LibraryPeopleStores,
};
pub use list_heading::{GpuiListHeading, ListHeadingSeeAll};
pub use merge_preview::MergePreview;
pub use other_names::GpuiOtherNames;
pub use person_merge::GpuiLibraryPersonMerge;
pub use person_page::{GpuiPersonPage, PersonPageActions, PersonToMerge};
pub use person_page_reader::PersonHeadReader;
pub use source_field::{source_menu_lines, GpuiSourceField, PersonField, PickSource};
pub use work_page::GpuiWorkPage;

/// What a person's page and the sheets opened from it read and write with.
pub trait PersonPageCore: PersonReads + PersonEditorReads + PersonSources + PersonWrites {}

impl<S: PersonReads + PersonEditorReads + PersonSources + PersonWrites> PersonPageCore for S {}

/// What a person's or a work's page reads with and acts through, and where its failures show.
pub struct LibraryPageServices<S, H> {
    /// What the page reads with, which an editor opened from it reads and writes with too.
    pictures: PictureServices<S, H>,
    browse: Entity<LibraryBrowseSession>,
    scrolls: Entity<LibraryPageScrolls>,
    stack: Entity<Presentations>,
    open_page: OpenPage,
    /// Opens the picture dialog, which the person editor adds a picture with.
    picture_dialog: PictureDialog,
}

impl<S, H> LibraryPageServices<S, H> {
    /// `scrolls` follows the Library's page, `stack` presents the window's menus, sheets and
    /// alerts, and `picture_dialog` asks the desktop for a picture file.
    pub fn new(
        pictures: PictureServices<S, H>,
        browse: Entity<LibraryBrowseSession>,
        scrolls: Entity<LibraryPageScrolls>,
        stack: Entity<Presentations>,
        open_page: OpenPage,
        picture_dialog: PictureDialog,
    ) -> Self {
        Self { pictures, browse, scrolls, stack, open_page, picture_dialog }
    }
}

impl<S, H> Clone for LibraryPageServices<S, H> {
    fn clone(&self) -> Self {
        Self {
            pictures: self.pictures.clone(),
            browse: self.browse.clone(),
            scrolls: self.scrolls.clone(),
            stack: self.stack.clone(),
            open_page: self.open_page.clone(),
            picture_dialog: self.picture_dialog.clone(),
        }
    }
}
