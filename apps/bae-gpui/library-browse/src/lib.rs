//! The artists and composers lists, and the person and work pages.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeError, BugReporter};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_library_kit::LibraryBrowseSession;
use bae_gpui_page_heading::LibraryPageScrolls;
use bae_gpui_services::{
    ui_store::{show_error, UiStore},
    web_links::OpenPage,
};
use gpui::{App, Entity, WindowId};

mod artist_album_grid;
mod artist_album_tile;
mod browse_list;
mod browse_split;
mod cut_text;
mod library_page;
mod library_people;
mod list_heading;
mod person_page;
mod person_page_reader;
mod person_section_list;

pub use artist_album_grid::GpuiArtistAlbumGrid;
pub use artist_album_tile::GpuiArtistAlbumTile;
pub use library_page::{GpuiLibraryPage, LibraryPagePlace};
pub use library_people::{
    BrowseSummaryDisplay, GpuiLibraryArtists, GpuiLibraryComposers, GpuiLibraryPeople,
    LibraryPeopleHost, LibraryPeopleLook, LibraryPeopleStores,
};
pub use list_heading::{GpuiListHeading, ListHeadingSeeAll};
pub use person_page::{GpuiPersonPage, PersonPageActions, PersonToMerge};
pub use person_page_reader::PersonHeadReader;

/// What a person's or a work's page reads with and acts through, and where its failures show.
pub struct LibraryPageServices<S, H> {
    people: Arc<S>,
    images: ImageStore<H>,
    ui: Entity<UiStore>,
    browse: Entity<LibraryBrowseSession>,
    scrolls: Entity<LibraryPageScrolls>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    reporter: Arc<dyn BugReporter>,
    /// Takes the failure to cancel a live read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    /// Counts the reads and writes that have not answered.
    unanswered: UnansweredCount,
    open_page: OpenPage,
}

impl<S, H> LibraryPageServices<S, H> {
    /// `scrolls` follows the Library's page, `stack` presents the window's menus and alerts,
    /// `cancel_failed` takes the failure to cancel a live read, and `unanswered` counts the reads
    /// and writes that have not answered.
    pub fn new(
        people: Arc<S>,
        images: ImageStore<H>,
        ui: Entity<UiStore>,
        browse: Entity<LibraryBrowseSession>,
        scrolls: Entity<LibraryPageScrolls>,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        reporter: Arc<dyn BugReporter>,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
        unanswered: UnansweredCount,
        open_page: OpenPage,
    ) -> Self {
        Self {
            people,
            images,
            ui,
            browse,
            scrolls,
            stack,
            strings,
            theme,
            reporter,
            cancel_failed,
            unanswered,
            open_page,
        }
    }
}

impl<S, H> Clone for LibraryPageServices<S, H> {
    fn clone(&self) -> Self {
        Self {
            people: self.people.clone(),
            images: self.images.clone(),
            ui: self.ui.clone(),
            browse: self.browse.clone(),
            scrolls: self.scrolls.clone(),
            stack: self.stack.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            reporter: self.reporter.clone(),
            cancel_failed: self.cancel_failed.clone(),
            unanswered: self.unanswered.clone(),
            open_page: self.open_page.clone(),
        }
    }
}

impl<S: 'static, H: 'static> LibraryPageServices<S, H> {
    /// Show a failed call in the window `window`.
    pub(crate) fn show_error(&self, window: WindowId, error: &BridgeError, cx: &mut App) {
        show_error(&self.ui, &self.strings, window, error, None, cx);
    }

    pub(crate) fn cancel_failed(&self) -> impl FnOnce(BridgeError) + 'static {
        let cancel_failed = self.cancel_failed.clone();
        move |error| cancel_failed(error)
    }
}
