//! The artists and composers lists, the person and work pages, and the merge of two people.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::{self, AppBug},
    BridgeError, BridgeErrorCategory,
};
use bae_gpui_bae_kit_services::{
    ImageCore, PersonEditorReads, PersonReads, PersonSources, PersonWrites,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::OpenWebPage;
use bae_gpui_library_kit::LibraryBrowseSession;
use bae_gpui_page_heading::LibraryPageScrolls;
use bae_gpui_picture_gallery::{CoverLightboxParts, PictureDialog, PictureServices};
use bae_gpui_services::{
    artwork::PictureTextReader,
    ui_store::{show_link_failure, web_page_opener},
    web_links::{OpenPage, WebLinkError},
};
use gpui::{App, Entity, Task, Window, WindowId};
use url::Url;

mod artist_album_grid;
mod artist_album_tile;
mod browse_list;
mod browse_split;
mod catalog_matches;
mod cut_text;
mod edit_form;
mod edit_section;
mod kept_pictures;
mod lacked_work;
mod library_page;
mod library_people;
mod linked_records;
mod list_heading;
mod merge_preview;
mod other_names;
mod page_parts;
mod person_edit;
mod person_link;
mod person_merge;
mod person_page;
mod person_page_reader;
mod person_section_list;
mod sheet_write;
mod source_field;
mod source_field_menu;
mod work_detail;
mod work_page;

pub use artist_album_grid::GpuiArtistAlbumGrid;
pub use artist_album_tile::{AlbumTileFace, GpuiArtistAlbumTile};
pub use browse_split::GpuiBrowseSplit;
pub use catalog_matches::{GpuiCatalogMatches, PickMatch};
pub use edit_form::GpuiEditForm;
pub use edit_section::{EditSectionOpening, GpuiEditSection};
pub use kept_pictures::GpuiKeptPictures;
pub use lacked_work::GpuiLackedWork;
pub use library_page::{GpuiLibraryPage, LibraryPagePlace};
pub use library_people::{
    BrowseSummaryDisplay, GpuiLibraryPeople, LibraryPeopleHost, LibraryPeopleLook,
    LibraryPeopleStores,
};
pub use linked_records::{GpuiLinkedRecords, LinkCatalog, OpenLinkedRecord};
pub use list_heading::{GpuiListHeading, ListHeadingSeeAll};
pub use merge_preview::MergePreview;
pub use other_names::GpuiOtherNames;
pub use person_merge::GpuiLibraryPersonMerge;
pub use person_page::{GpuiPersonPage, PersonPageActions};
pub use person_page_reader::PersonHeadReader;
pub use source_field::{source_menu_lines, GpuiSourceField, PersonField, PickSource};
pub use work_detail::GpuiWorkDetail;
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
    /// Reads the text of the picture the lightbox over a person's page shows.
    text_reader: Arc<dyn PictureTextReader>,
}

impl<S, H> LibraryPageServices<S, H> {
    /// `scrolls` follows the Library's page, `stack` presents the window's menus, sheets and
    /// alerts, `picture_dialog` asks the desktop for a picture file, and `text_reader` reads the
    /// text of a picture the lightbox shows.
    pub fn new(
        pictures: PictureServices<S, H>,
        browse: Entity<LibraryBrowseSession>,
        scrolls: Entity<LibraryPageScrolls>,
        stack: Entity<Presentations>,
        open_page: OpenPage,
        picture_dialog: PictureDialog,
        text_reader: Arc<dyn PictureTextReader>,
    ) -> Self {
        Self { pictures, browse, scrolls, stack, open_page, picture_dialog, text_reader }
    }
}

impl<S, H: ImageCore> LibraryPageServices<S, H> {
    /// Open in the browser the address core gave. One that is no web address is a bug, which is
    /// reported, and opens nothing.
    fn open_address(
        &self,
        operation: &'static str,
        address: &str,
        window: &mut Window,
        cx: &mut App,
    ) -> Task<Result<(), WebLinkError>> {
        match Url::parse(address) {
            Ok(url) => (self.open_page)(url, window, cx),
            Err(error) => {
                let bug = AppBug::with_local_detail(
                    "A link's address is not a web address",
                    format_args!("{address}: {error}"),
                );
                self.pictures.reporter().report(operation, bug);
                Task::ready(Err(WebLinkError::Refused))
            }
        }
    }
}

impl<S, H: ImageCore> LibraryPageServices<S, H> {
    /// The library stopped holding the person between a draw and the action on them: log it, and
    /// say so in `window`'s alert.
    fn person_disappeared(&self, window: WindowId, cx: &mut App) {
        diagnostics::warn_person_gone();
        let error = BridgeError::diagnostic(
            BridgeErrorCategory::ChangedMeanwhile,
            "The person disappeared before the action on them.",
        );
        self.pictures.show_error(window, &error, cx);
    }

    /// What opens the page of a Discogs data notice: one that does not open says so in the
    /// window's alert.
    fn web_page_opener(&self) -> OpenWebPage {
        let (ui, strings) = (self.pictures.ui().clone(), self.pictures.strings().clone());
        web_page_opener(self.open_page.clone(), ui, strings)
    }

    /// What the lightbox over a person's page draws with and reports to.
    fn lightbox_parts(&self) -> CoverLightboxParts<H> {
        let reporter = self.pictures.reporter().clone();
        CoverLightboxParts::new(
            self.pictures.images().clone(),
            self.pictures.strings().clone(),
            self.pictures.theme().clone(),
            self.text_reader.clone(),
            Rc::new(move |bug| reporter.report("show a person's pictures", bug)),
            self.web_page_opener(),
        )
    }

    /// What says in a window's alert that a link did not open.
    fn link_failure_alert(&self) -> impl Fn(WindowId, WebLinkError, &mut App) + 'static {
        let (ui, strings) = (self.pictures.ui().clone(), self.pictures.strings().clone());
        move |window, failure, cx| show_link_failure(&ui, &strings, window, failure, cx)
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
            text_reader: self.text_reader.clone(),
        }
    }
}
