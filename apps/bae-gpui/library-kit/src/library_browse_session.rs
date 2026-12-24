use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui_album_grid::{AlbumGridList, AlbumGridListSlot};
use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeArtistSortField, BridgeArtistSummary, BridgeComposerSortField,
    BridgeComposerSummary, BridgeError, BridgeLibraryBrowseSection, BridgePersonSectionKind,
    BridgeSortField,
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGrouping, KeyedDetailQuery, KeyedDetailReader, Library, LibraryCalls,
    LibrarySessionHandle, ListReadFailed, PaginatedList,
};
use bae_gpui_bae_kit_store::{Delivery, SubscriptionEnd, UnansweredCount};
use bae_gpui_services::{
    album_grid_selection::AlbumGridSelection,
    browse_list_slot::BrowseListSlot,
    kept_scroll::KeptScroll,
    sort_criterion_representable::{SortCriteria, SortCriterionField},
    ui_store::{LibraryBrowserMode, LibraryPage, UiStore},
    user_defaults_codable::BrowseSortPreferences,
};
use gpui::{App, AppContext, Context, Entity, Subscription};

/// The slot that keeps the artists list and its sort.
pub type ArtistListSlot =
    BrowseListSlot<BridgeArtistSortField, BridgeArtistSummary, (), Vec<BridgeLibraryBrowseSection>>;
/// The slot that keeps the composers list and its sort.
pub type ComposerListSlot = BrowseListSlot<
    BridgeComposerSortField,
    BridgeComposerSummary,
    (),
    Vec<BridgeLibraryBrowseSection>,
>;

/// The artists or composers list: one row for each person.
pub type PersonList<Row> =
    PaginatedList<Row, String, (), Vec<BridgeLibraryBrowseSection>, AlbumCard>;

/// A section of a person's page opened to its whole list in the page's place.
#[derive(Clone)]
pub struct PersonSeeAll {
    pub person_id: String,
    pub section: BridgePersonSectionKind,
}

/// What the Library's Back goes back to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryBackTarget {
    Album(String),
    /// A person's or a work's page.
    Page(LibraryPage),
    /// The view the Library shows, by its name.
    View(LibraryBrowserMode),
}

/// The one step of Back, taken from what the Library showed when the button drew: the step names
/// its page, so a Back that drew before the Library changed closes that page or none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryBackStep {
    /// Close the whole list a section of the person's page shows.
    EndSeeAll,
    /// Close the page that fills the Library.
    Close(LibraryPage),
    /// Clear the person picked beside the artists list.
    ClearArtistPick,
    /// Clear the composer picked beside the composers list.
    ClearComposerPick,
}

/// Logs a failure of the named operation and shows it to the person.
type Report = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;
/// Logs a failure of the named operation.
type Log = Rc<dyn Fn(&'static str, &BridgeError)>;

/// The browser's three lists, each with the slot that keeps its sort. The app builds them for
/// each library it opens and gives them to the session.
pub struct BrowseLists {
    grouped_by_artist: Rc<Cell<bool>>,
    albums: Entity<AlbumGridListSlot>,
    album_list: Entity<AlbumGridList>,
    composers: Entity<ComposerListSlot>,
    composer_list: Entity<PersonList<BridgeComposerSummary>>,
    artists: Entity<ArtistListSlot>,
    artist_list: Entity<PersonList<BridgeArtistSummary>>,
}

impl BrowseLists {
    pub fn new<H: LibrarySessionHandle + LibraryCalls>(
        library: Rc<Library<H>>,
        preferences: BrowseSortPreferences,
        unanswered: &UnansweredCount,
        report: impl Fn(&'static str, &BridgeError, &mut App),
        cancel_failed: impl Fn(&'static str, &BridgeError) + Clone + 'static,
        cx: &mut App,
    ) -> Self {
        let grouped_by_artist = Rc::new(Cell::new(false));
        let (albums, album_list) = BrowseListSlot::new(
            preferences.clone(),
            saved_sort::<BridgeSortField>(&preferences, &report, cx),
            {
                let library = library.clone();
                let grouped = grouped_by_artist.clone();
                move |sort| library.album_list(sort, AlbumGrouping { by_artist: grouped.get() })
            },
            |row: &BridgeAlbumAppearance| row.album.id.clone(),
            unanswered.clone(),
            log_cancel(&cancel_failed, "Cancel an album list read"),
            cx,
        );
        let (composers, composer_list) = BrowseListSlot::new(
            preferences.clone(),
            saved_sort::<BridgeComposerSortField>(&preferences, &report, cx),
            {
                let library = library.clone();
                move |sort| library.composer_list(sort)
            },
            |row: &BridgeComposerSummary| row.person_id.clone(),
            unanswered.clone(),
            log_cancel(&cancel_failed, "Cancel a composer list read"),
            cx,
        );
        let (artists, artist_list) = BrowseListSlot::new(
            preferences.clone(),
            saved_sort::<BridgeArtistSortField>(&preferences, &report, cx),
            move |sort| library.artist_list(sort),
            |row: &BridgeArtistSummary| row.person_id.clone(),
            unanswered.clone(),
            log_cancel(&cancel_failed, "Cancel an artist list read"),
            cx,
        );
        Self {
            grouped_by_artist,
            albums,
            album_list,
            composers,
            composer_list,
            artists,
            artist_list,
        }
    }
}

/// The library browser's state, one for each open library: the album, composer and artist lists
/// with their sorts, the picked albums, the person picked beside a list and the section of that
/// person's page open to its whole list. A view that leaves and returns finds them as it left
/// them.
pub struct LibraryBrowseSession {
    ui: Entity<UiStore>,
    lists: BrowseLists,
    album_selection: Entity<AlbumGridSelection>,
    open_selection: Box<dyn Fn() -> KeyedDetailQuery<Vec<String>, Vec<String>>>,
    /// The picked albums that the library no longer has, read live while any album is picked.
    selection_read: KeyedDetailReader<Vec<String>, Vec<String>>,
    artists_scroll: Rc<RefCell<KeptScroll<String>>>,
    composers_scroll: Rc<RefCell<KeptScroll<String>>>,
    selected_composer_id: Option<String>,
    selected_artist_id: Option<String>,
    see_all: Option<PersonSeeAll>,
    unanswered: UnansweredCount,
    report: Report,
    log: Log,
}

impl LibraryBrowseSession {
    pub fn new<H: LibrarySessionHandle + LibraryCalls>(
        library: Rc<Library<H>>,
        lists: BrowseLists,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        report: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        log: impl Fn(&'static str, &BridgeError) + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx| {
            let album_selection = cx.new(|_| AlbumGridSelection::default());
            cx.observe(&album_selection, Self::selection_changed).detach();
            Self::follow_failures(&lists.album_list, "Read the album list", cx);
            Self::follow_failures(&lists.composer_list, "Read the composer list", cx);
            Self::follow_failures(&lists.artist_list, "Read the artist list", cx);
            Self {
                ui,
                lists,
                album_selection,
                open_selection: Box::new(move || library.album_selection()),
                selection_read: KeyedDetailReader::default(),
                artists_scroll: Rc::default(),
                composers_scroll: Rc::default(),
                selected_composer_id: None,
                selected_artist_id: None,
                see_all: None,
                unanswered,
                report: Rc::new(report),
                log: Rc::new(log),
            }
        })
    }

    /// Starts the album list's reads, which count the library's albums with no grid in view.
    pub fn start(&self, cx: &mut Context<Self>) {
        self.lists.albums.update(cx, BrowseListSlot::show);
    }

    /// Ends the session's reads, whose answers then reach nothing.
    pub fn suspend(&mut self, cx: &mut Context<Self>) -> Vec<SubscriptionEnd> {
        let mut ends = Vec::from(self.lists.albums.update(cx, BrowseListSlot::suspend));
        ends.extend(self.lists.composers.update(cx, BrowseListSlot::suspend));
        ends.extend(self.lists.artists.update(cx, BrowseListSlot::suspend));
        ends.push(self.selection_read.close());
        ends
    }

    /// The album grid's multi-selection.
    pub fn album_selection(&self) -> &Entity<AlbumGridSelection> {
        &self.album_selection
    }

    /// The albums list, and the slot that keeps its sort.
    pub fn albums(&self) -> (&Entity<AlbumGridListSlot>, &Entity<AlbumGridList>) {
        (&self.lists.albums, &self.lists.album_list)
    }

    /// Whether the albums are listed in a group for each artist.
    pub fn albums_grouped_by_artist(&self) -> bool {
        self.lists.grouped_by_artist.get()
    }

    /// The artists list, and the slot that keeps its sort.
    pub fn artists(&self) -> (&Entity<ArtistListSlot>, &Entity<PersonList<BridgeArtistSummary>>) {
        (&self.lists.artists, &self.lists.artist_list)
    }

    /// The composers list, and the slot that keeps its sort.
    pub fn composers(
        &self,
    ) -> (&Entity<ComposerListSlot>, &Entity<PersonList<BridgeComposerSummary>>) {
        (&self.lists.composers, &self.lists.composer_list)
    }

    pub fn artists_scroll(&self) -> &Rc<RefCell<KeptScroll<String>>> {
        &self.artists_scroll
    }

    pub fn composers_scroll(&self) -> &Rc<RefCell<KeptScroll<String>>> {
        &self.composers_scroll
    }

    /// How many albums the library holds, as the album list's query counted them, or `None`
    /// before it has.
    pub fn album_total(&self, cx: &App) -> Option<usize> {
        self.lists.album_list.read(cx).count().map(|count| count.items)
    }

    /// Whether the library has a track to shuffle, none until the albums' count says.
    pub fn can_shuffle(&self, cx: &App) -> Option<bool> {
        self.lists.album_list.read(cx).count().map(|count| count.extra.can_shuffle)
    }

    /// Renders `cx`'s view again after each change of the album list, which `album_total` reads.
    pub fn observe_album_total<V: 'static>(
        session: &Entity<Self>,
        cx: &mut Context<V>,
    ) -> Subscription {
        let albums = session.read(cx).lists.album_list.clone();
        cx.observe(&albums, |_, _, cx| cx.notify())
    }

    pub fn set_group_albums_by_artist(&self, enabled: bool, cx: &mut Context<Self>) {
        if self.lists.grouped_by_artist.replace(enabled) != enabled {
            self.lists.albums.update(cx, BrowseListSlot::reload);
            cx.notify();
        }
    }

    /// The composer the composers list picked, which the detail pane shows.
    pub fn selected_composer_id(&self) -> Option<&str> {
        self.selected_composer_id.as_deref()
    }

    /// The artist the artists list picked, which the detail pane shows.
    pub fn selected_artist_id(&self) -> Option<&str> {
        self.selected_artist_id.as_deref()
    }

    /// The section of the picked or opened person's page that shows its whole list.
    pub fn see_all(&self) -> Option<&PersonSeeAll> {
        self.see_all.as_ref()
    }

    pub fn select_composer(&mut self, person_id: String, cx: &mut Context<Self>) {
        self.see_all = None;
        self.selected_composer_id = Some(person_id);
        cx.notify();
    }

    pub fn select_artist(&mut self, person_id: String, cx: &mut Context<Self>) {
        self.see_all = None;
        self.selected_artist_id = Some(person_id);
        cx.notify();
    }

    /// Open a section of the shown person's page to its whole list.
    pub fn open_see_all(&mut self, see_all: PersonSeeAll, cx: &mut Context<Self>) {
        self.see_all = Some(see_all);
        cx.notify();
    }

    /// The person picked beside the list `mode` shows.
    fn picked_person_id(&self, mode: LibraryBrowserMode) -> Option<&str> {
        match mode {
            LibraryBrowserMode::Albums => None,
            LibraryBrowserMode::Artists => self.selected_artist_id(),
            LibraryBrowserMode::Composers => self.selected_composer_id(),
        }
    }

    /// The section of the shown person's page open to its whole list. The page that fills the
    /// Library shows a person, or else the person picked beside the list `mode` shows does.
    fn shown_see_all(&self, mode: LibraryBrowserMode, cx: &App) -> Option<&PersonSeeAll> {
        let shown = match self.ui.read(cx).library_pages().last() {
            Some(LibraryPage::Person(person_id)) => Some(person_id.as_str()),
            Some(LibraryPage::Work(_)) => None,
            None => self.picked_person_id(mode),
        };
        self.see_all.as_ref().filter(|see_all| shown == Some(see_all.person_id.as_str()))
    }

    /// What Back goes back to from what the Library shows in `mode`, or `None` when there is
    /// nothing to go back to: the person while a section's whole list shows, else what the
    /// Library showed before the page that fills it opened, else the list a picked person was
    /// picked from.
    pub fn back_target(&self, mode: LibraryBrowserMode, cx: &App) -> Option<LibraryBackTarget> {
        if let Some(see_all) = self.shown_see_all(mode, cx) {
            let person = LibraryPage::Person(see_all.person_id.clone());
            return Some(LibraryBackTarget::Page(person));
        }
        let ui = self.ui.read(cx);
        let picked = self.picked_person_id(mode);
        match ui.library_pages() {
            [] => picked.map(|_| LibraryBackTarget::View(mode)),
            [_] => {
                let album = match mode {
                    LibraryBrowserMode::Albums => ui.album_request(),
                    LibraryBrowserMode::Artists | LibraryBrowserMode::Composers => None,
                };
                Some(match (album, picked) {
                    (Some(album), _) => LibraryBackTarget::Album(album.album_id),
                    (None, Some(person_id)) => {
                        LibraryBackTarget::Page(LibraryPage::Person(person_id.to_owned()))
                    }
                    (None, None) => LibraryBackTarget::View(mode),
                })
            }
            [.., before, _] => Some(LibraryBackTarget::Page(before.clone())),
        }
    }

    /// The step Back takes from what the Library shows in `mode`: from a section's whole list to
    /// the person's page, from the page that fills the Library to what it showed before, from a
    /// person picked beside a list to the list. `None` when there is none: the albums view with
    /// no page open.
    pub fn back_step(&self, mode: LibraryBrowserMode, cx: &App) -> Option<LibraryBackStep> {
        if self.shown_see_all(mode, cx).is_some() {
            return Some(LibraryBackStep::EndSeeAll);
        }
        if let Some(page) = self.ui.read(cx).library_pages().last() {
            return Some(LibraryBackStep::Close(page.clone()));
        }
        self.picked_person_id(mode)?;
        match mode {
            LibraryBrowserMode::Albums => None,
            LibraryBrowserMode::Artists => Some(LibraryBackStep::ClearArtistPick),
            LibraryBrowserMode::Composers => Some(LibraryBackStep::ClearComposerPick),
        }
    }

    pub fn go_back(&mut self, step: LibraryBackStep, cx: &mut Context<Self>) {
        match step {
            LibraryBackStep::EndSeeAll => self.see_all = None,
            LibraryBackStep::Close(page) => {
                self.ui.update(cx, |ui, cx| ui.close_library_page(&page, cx));
            }
            LibraryBackStep::ClearArtistPick => self.selected_artist_id = None,
            LibraryBackStep::ClearComposerPick => self.selected_composer_id = None,
        }
        cx.notify();
    }

    /// Logs or shows each new failure of `list`'s reads.
    fn follow_failures<Row: 'static, Extra: 'static, Sections: 'static>(
        list: &Entity<PaginatedList<Row, String, Extra, Sections, AlbumCard>>,
        operation: &'static str,
        cx: &mut Context<Self>,
    ) {
        // A failed first read leaves the list no rows, and the list keeps the error for the
        // view that shows it in their place, so the session only logs it. A later failure
        // also shows in the window's alert.
        let mut logged = None;
        cx.observe(list, move |session, list, cx| {
            let failure = list.read(cx).initial_error().cloned();
            if failure != logged {
                if let Some(error) = &failure {
                    (session.log)(operation, error);
                }
                logged = failure;
            }
        })
        .detach();
        cx.subscribe(list, move |session, _, failure: &ListReadFailed, cx| {
            (session.report)(operation, &failure.0, cx)
        })
        .detach();
    }

    fn selection_changed(&mut self, selection: Entity<AlbumGridSelection>, cx: &mut Context<Self>) {
        let ids: Vec<String> = selection.read(cx).ids().iter().cloned().collect();
        if ids.is_empty() {
            drop(self.selection_read.close());
            return;
        }
        let open = &self.open_selection;
        let log = self.log.clone();
        let shown = self.selection_read.show_with_context(
            ids,
            |ids| open().start_at(ids.clone()),
            &self.unanswered,
            cx,
            Self::selection_answered,
            move |error| log("Cancel the selected albums read", &error),
        );
        if let Err(error) = shown {
            (self.report)("Read the selected albums", &error, cx);
        }
    }

    /// An album the read finds gone leaves the selection, wherever in the grid it is. A failed
    /// read ends the query, and the next selection opens another.
    fn selection_answered(
        &mut self,
        _: Vec<String>,
        answer: Result<Option<Vec<String>>, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Delivery {
        match answer {
            Ok(gone) => {
                if let Some(gone) = gone.filter(|gone| !gone.is_empty()) {
                    self.album_selection
                        .update(cx, |selection, cx| selection.remove_missing(&gone, cx));
                }
            }
            Err(error) => {
                drop(self.selection_read.close());
                (self.report)("Read the selected albums", &error, cx);
            }
        }
        Delivery::Unchanged
    }
}

/// The sort this device saved for a view, or the view's own when the saved one can't be read.
fn saved_sort<F: SortCriterionField>(
    preferences: &BrowseSortPreferences,
    report: &impl Fn(&'static str, &BridgeError, &mut App),
    cx: &mut App,
) -> SortCriteria<F> {
    preferences.read().unwrap_or_else(|error| {
        report("Read a saved sort", &BridgeError::internal(error.to_string()), cx);
        SortCriteria::default()
    })
}

fn log_cancel<F: Fn(&'static str, &BridgeError) + Clone>(
    cancel_failed: &F,
    operation: &'static str,
) -> impl Fn(BridgeError) {
    let cancel_failed = cancel_failed.clone();
    move |error| cancel_failed(operation, &error)
}
