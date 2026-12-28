use std::{
    borrow::Cow,
    collections::{BTreeSet, HashMap},
    future::Future,
    rc::Rc,
};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, DisplayName, LocalizedFailure},
    strings::Strings,
    text, BridgeAlbumDetailRequest, BridgeError, BridgePendingFilter, BridgePersonLink,
    BridgeSharing, BridgeTrackList, BridgeTriageTab, BridgeWorkPage,
};
use bae_gpui_bae_kit_services::DeviceCutOffStep;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, AppContext, Context, Entity, EventEmitter, Task, WindowId};

use crate::{
    app_error_alert::{AlertPress, AppErrorAlert},
    held_requests::HeldRequests,
    picked_tracks::PickedTracks,
    web_links::{OpenPage, OpenWebPage, WebLinkError},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainSection {
    Library,
    Importing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryBrowserMode {
    Albums,
    Artists,
    Composers,
}

impl DisplayName for LibraryBrowserMode {
    fn display_name(&self, strings: &Strings) -> Cow<'_, str> {
        match self {
            Self::Albums => text!(strings, Localizable, "Albums"),
            Self::Artists => text!(strings, Localizable, "Artists"),
            Self::Composers => text!(strings, Localizable, "Composers"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidePaneTab {
    Queue,
    Playlists,
    History,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LibraryPage {
    Person(String),
    Work(String),
    /// The page of an album the library lacks, by the id its lists give it.
    LackedAlbum(String),
    /// The page of a work the library lacks, by its MusicBrainz id.
    LackedWork(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlbumReveal {
    pub album_id: String,
    pub track_id: Option<String>,
}

pub struct TrackFlash(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetRequest {
    /// A playlist of the `tracks` picked in `list`, or an empty one when `tracks` is.
    NewPlaylist { list: BridgeTrackList, tracks: Vec<String> },
    /// A change to the playlist's `name` and `sharing`, which are the ones saved.
    EditPlaylist { playlist_id: String, name: String, sharing: BridgeSharing },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresentationId(u64);

pub struct PresentedSheet {
    pub id: PresentationId,
    pub request: SheetRequest,
}

/// A document of a release or a folder, such as a rip log, that the viewer shows over the window
/// and its sheets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenDocument {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportFilters {
    pub tab: BridgeTriageTab,
    pub text: String,
    pub pending: BridgePendingFilter,
}

impl Default for ImportFilters {
    fn default() -> Self {
        Self {
            tab: BridgeTriageTab::Pending,
            text: String::new(),
            pending: BridgePendingFilter::All,
        }
    }
}

struct SidePane {
    visible: bool,
    tab: SidePaneTab,
    playlist: Option<String>,
    history_person: Option<String>,
}

/// The album whose detail is to show, or why none is.
#[derive(PartialEq)]
enum AlbumSlot {
    Closed,
    Open(String),
    /// The library no longer has the album that the detail showed.
    Gone,
}

/// The open library's navigation and presentation state, shared by its panes.
pub struct UiStore {
    section: MainSection,
    mode: LibraryBrowserMode,
    pages: Vec<LibraryPage>,
    album: AlbumSlot,
    releases: HashMap<String, String>,
    revealed_tracks: HashMap<String, String>,
    picked_tracks: Entity<PickedTracks>,
    side_pane: SidePane,
    album_reveals: HeldRequests<AlbumReveal>,
    import_candidate_reveals: HeldRequests<Vec<u8>>,
    import_filters: ImportFilters,
    refreshing: BTreeSet<Vec<u8>>,
    import_folder_picker: bool,
    discogs_notice_dismissed: bool,
    sheets: Vec<PresentedSheet>,
    document: Option<OpenDocument>,
    /// The read of the document asked for last. Replacing it ends the read it held.
    document_read: Task<()>,
    alert: Entity<AppErrorAlert>,
    next_presentation: u64,
}

impl EventEmitter<TrackFlash> for UiStore {}

impl UiStore {
    pub fn new(alert: Entity<AppErrorAlert>, cx: &mut Context<Self>) -> Self {
        let picked_tracks = cx.new(|_| PickedTracks::default());
        cx.observe(&picked_tracks, |_, _, cx| cx.notify()).detach();
        Self {
            section: MainSection::Library,
            mode: LibraryBrowserMode::Albums,
            pages: Vec::new(),
            album: AlbumSlot::Closed,
            releases: HashMap::new(),
            revealed_tracks: HashMap::new(),
            picked_tracks,
            // A library opens with the side pane hidden, on the queue.
            side_pane: SidePane {
                visible: false,
                tab: SidePaneTab::Queue,
                playlist: None,
                history_person: None,
            },
            album_reveals: HeldRequests::default(),
            import_candidate_reveals: HeldRequests::default(),
            import_filters: ImportFilters::default(),
            refreshing: BTreeSet::new(),
            import_folder_picker: false,
            discogs_notice_dismissed: false,
            sheets: Vec::new(),
            document: None,
            document_read: Task::ready(()),
            alert,
            next_presentation: 0,
        }
    }

    pub fn active_section(&self) -> MainSection {
        self.section
    }

    pub fn library_browser_mode(&self) -> LibraryBrowserMode {
        self.mode
    }

    pub fn library_pages(&self) -> &[LibraryPage] {
        &self.pages
    }

    pub fn picked_tracks<'a>(&self, cx: &'a App) -> &'a BTreeSet<String> {
        self.picked_tracks.read(cx).ids()
    }

    /// The tracks an action on the row of `pointed` runs on: every picked
    /// track when it is one of them, else it alone.
    pub fn track_targets(&self, pointed: &str, cx: &App) -> Vec<String> {
        self.picked_tracks.read(cx).targets(pointed)
    }

    pub fn set_track_picked(&self, track: String, selected: bool, cx: &mut Context<Self>) {
        self.picked_tracks.update(cx, |picked, cx| picked.set(track, selected, cx));
    }

    pub fn extend_track_picks<F: Future<Output = Result<Vec<String>, BridgeError>> + 'static>(
        &self,
        track: String,
        read: impl FnOnce(String, String) -> F,
        count: &UnansweredCount,
        on_error: impl FnOnce(BridgeError, &mut Context<PickedTracks>) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.picked_tracks.update(cx, |picked, cx| {
            picked.extend(track, read, count, on_error, cx);
        });
    }

    pub fn clear_track_picks(&self, cx: &mut Context<Self>) {
        self.picked_tracks.update(cx, PickedTracks::clear);
    }

    pub fn album_request(&self) -> Option<BridgeAlbumDetailRequest> {
        let album = self.open_album()?;
        Some(BridgeAlbumDetailRequest {
            album_id: album.to_owned(),
            chosen_release_id: self.releases.get(album).cloned(),
            track_id: self.revealed_tracks.get(album).cloned(),
        })
    }

    fn open_album(&self) -> Option<&str> {
        match &self.album {
            AlbumSlot::Open(album) => Some(album),
            AlbumSlot::Closed | AlbumSlot::Gone => None,
        }
    }

    /// Whether no detail shows because the library no longer has the album of the last one.
    pub fn open_album_gone(&self) -> bool {
        self.album == AlbumSlot::Gone
    }

    pub fn switch_section(&mut self, section: MainSection, cx: &mut Context<Self>) {
        set(&mut self.section, section, cx);
    }

    pub fn navigate_to_library_root(&mut self, cx: &mut Context<Self>) {
        self.switch_section(MainSection::Library, cx);
    }

    pub fn set_library_browser_mode(&mut self, mode: LibraryBrowserMode, cx: &mut Context<Self>) {
        if !self.pages.is_empty() {
            self.pages.clear();
            cx.notify();
        }
        set(&mut self.mode, mode, cx);
    }

    pub fn open_person(&mut self, id: String, cx: &mut Context<Self>) {
        self.open_page(LibraryPage::Person(id), cx);
    }

    pub fn open_work(&mut self, id: String, cx: &mut Context<Self>) {
        self.open_page(LibraryPage::Work(id), cx);
    }

    pub fn open_lacked_album(&mut self, id: String, cx: &mut Context<Self>) {
        self.open_page(LibraryPage::LackedAlbum(id), cx);
    }

    pub fn open_lacked_work(&mut self, id: String, cx: &mut Context<Self>) {
        self.open_page(LibraryPage::LackedWork(id), cx);
    }

    /// Open the page a work's row names.
    pub fn open_work_page(&mut self, page: BridgeWorkPage, cx: &mut Context<Self>) {
        match page {
            BridgeWorkPage::Held { work_id } => self.open_work(work_id, cx),
            BridgeWorkPage::Lacked { work_key } => self.open_lacked_work(work_key, cx),
        }
    }

    /// Open the page a name links to: one page shows any person, whichever list
    /// they are in.
    pub fn open_link(&mut self, link: BridgePersonLink, cx: &mut Context<Self>) {
        match link {
            BridgePersonLink::Artist { id } | BridgePersonLink::Composer { id } => {
                self.open_person(id, cx)
            }
        }
    }

    fn open_page(&mut self, page: LibraryPage, cx: &mut Context<Self>) {
        self.navigate_to_library_root(cx);
        if self.pages.last() != Some(&page) {
            self.pages.push(page);
            cx.notify();
        }
    }

    pub fn close_library_page(&mut self, page: &LibraryPage, cx: &mut Context<Self>) {
        if self.pages.last() == Some(page) {
            self.pages.pop();
            cx.notify();
        }
    }

    pub fn select_album(&mut self, album: Option<String>, cx: &mut Context<Self>) {
        if self.open_album() != album.as_deref() {
            self.fill_album_slot(album.map_or(AlbumSlot::Closed, AlbumSlot::Open), cx);
        }
    }

    fn fill_album_slot(&mut self, slot: AlbumSlot, cx: &mut Context<Self>) {
        self.clear_track_picks(cx);
        set(&mut self.album, slot, cx);
    }

    /// Close the page of `album` while it is the open one.
    pub fn close_album_detail_if_selected(&mut self, album: &str, cx: &mut Context<Self>) {
        if self.open_album() == Some(album) {
            self.select_album(None, cx);
        }
    }

    /// Close the page of `album`, which the library no longer has, while it is the open one.
    pub fn close_gone_album_detail(&mut self, album: &str, cx: &mut Context<Self>) {
        if self.open_album() == Some(album) {
            self.fill_album_slot(AlbumSlot::Gone, cx);
        }
    }

    pub fn select_release(
        &mut self,
        album: String,
        release: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let changed = self.releases.get(&album) != release.as_ref();
        if changed {
            if let Some(release) = release {
                self.releases.insert(album.clone(), release);
            } else {
                self.releases.remove(&album);
            }
        }
        let had_track = self.revealed_tracks.remove(&album).is_some();
        if changed || had_track {
            self.clear_track_picks(cx);
            cx.notify();
        }
    }

    pub fn navigate_to_album(
        &mut self,
        album: String,
        track: Option<String>,
        release: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.navigate_to_library_root(cx);
        self.set_library_browser_mode(LibraryBrowserMode::Albums, cx);
        self.select_album(Some(album.clone()), cx);
        if release.is_some() {
            self.select_release(album.clone(), release, cx);
        }
        if self.revealed_tracks.get(&album) != track.as_ref() {
            if let Some(track) = &track {
                self.revealed_tracks.insert(album.clone(), track.clone());
            } else {
                self.revealed_tracks.remove(&album);
            }
            self.clear_track_picks(cx);
            cx.notify();
        }
        self.album_reveals.send(AlbumReveal { album_id: album, track_id: track }, cx);
    }

    pub fn album_reveals(&self) -> &HeldRequests<AlbumReveal> {
        &self.album_reveals
    }

    pub fn flash_track(&self, track: String, cx: &mut Context<Self>) {
        cx.emit(TrackFlash(track));
    }

    pub fn side_pane(&self) -> (bool, SidePaneTab) {
        (self.side_pane.visible, self.side_pane.tab)
    }

    /// Show the side pane, or hide it when it shows.
    pub fn toggle_side_pane(&mut self, cx: &mut Context<Self>) {
        self.set_side_pane_presented(!self.side_pane.visible, cx);
    }

    pub fn set_side_pane_presented(&mut self, visible: bool, cx: &mut Context<Self>) {
        set(&mut self.side_pane.visible, visible, cx);
    }

    pub fn select_side_pane_tab(&mut self, tab: SidePaneTab, cx: &mut Context<Self>) {
        set(&mut self.side_pane.tab, tab, cx);
    }

    pub fn open_side_pane(&mut self, tab: SidePaneTab, cx: &mut Context<Self>) {
        self.select_side_pane_tab(tab, cx);
        self.set_side_pane_presented(true, cx);
    }

    pub fn open_playlist_id(&self) -> Option<&str> {
        self.side_pane.playlist.as_deref()
    }

    pub fn open_playlist(&mut self, playlist: String, cx: &mut Context<Self>) {
        self.set_open_playlist(Some(playlist), cx);
        self.open_side_pane(SidePaneTab::Playlists, cx);
    }

    pub fn close_playlist(&mut self, cx: &mut Context<Self>) {
        self.set_open_playlist(None, cx);
    }

    /// Show the page of `playlist`, or the list when none. The sheet that edits the playlist
    /// whose page this replaces goes with the page.
    fn set_open_playlist(&mut self, playlist: Option<String>, cx: &mut Context<Self>) {
        if self.side_pane.playlist == playlist {
            return;
        }
        if let Some(replaced) = std::mem::replace(&mut self.side_pane.playlist, playlist) {
            self.sheets.retain(|sheet| {
                !matches!(&sheet.request,
                    SheetRequest::EditPlaylist { playlist_id, .. } if *playlist_id == replaced)
            });
        }
        cx.notify();
    }

    pub fn playlist_deleted(&mut self, playlist: &str, cx: &mut Context<Self>) {
        if self.open_playlist_id() == Some(playlist) {
            self.close_playlist(cx);
        }
    }

    pub fn history_person(&self) -> Option<&str> {
        self.side_pane.history_person.as_deref()
    }

    pub fn show_history(&mut self, person: Option<String>, cx: &mut Context<Self>) {
        set(&mut self.side_pane.history_person, person, cx);
    }

    pub fn import_filters(&self) -> &ImportFilters {
        &self.import_filters
    }

    pub fn set_import_filters(&mut self, filters: ImportFilters, cx: &mut Context<Self>) {
        set(&mut self.import_filters, filters, cx);
    }

    /// The candidates the import list is asked to select and scroll to, by key.
    pub fn import_candidate_reveals(&self) -> &HeldRequests<Vec<u8>> {
        &self.import_candidate_reveals
    }

    /// Go to Import with the candidate at `key` selected alone, scrolled to wherever the list
    /// places it.
    pub fn navigate_to_import_candidate(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        self.switch_section(MainSection::Importing, cx);
        self.import_candidate_reveals.send(key, cx);
    }

    /// [`Self::navigate_to_import_candidate`] while Import shows. A command that selects what it
    /// made calls this as it ends, so a person who left Import stays where they are.
    pub fn reveal_import_candidate_if_importing(&mut self, key: Vec<u8>, cx: &mut Context<Self>) {
        if self.section == MainSection::Importing {
            self.navigate_to_import_candidate(key, cx);
        }
    }

    pub fn is_watched_folder_refreshing(&self, path: &[u8]) -> bool {
        self.refreshing.contains(path)
    }

    pub fn set_watched_folder_refreshing(
        &mut self,
        path: Vec<u8>,
        refreshing: bool,
        cx: &mut Context<Self>,
    ) {
        let changed =
            if refreshing { self.refreshing.insert(path) } else { self.refreshing.remove(&path) };
        if changed {
            cx.notify();
        }
    }

    pub fn is_import_folder_picker_presented(&self) -> bool {
        self.import_folder_picker
    }

    /// Whether the person put away the notice that Discogs can't be asked.
    pub fn discogs_notice_dismissed(&self) -> bool {
        self.discogs_notice_dismissed
    }

    /// Keep the notice away until the library closes.
    pub fn dismiss_discogs_notice(&mut self, cx: &mut Context<Self>) {
        set(&mut self.discogs_notice_dismissed, true, cx);
    }

    pub fn set_import_folder_picker_presented(&mut self, visible: bool, cx: &mut Context<Self>) {
        set(&mut self.import_folder_picker, visible, cx);
    }

    fn next_presentation(&mut self) -> PresentationId {
        self.next_presentation += 1;
        PresentationId(self.next_presentation)
    }

    pub fn sheets(&self) -> &[PresentedSheet] {
        &self.sheets
    }

    pub fn present_sheet(
        &mut self,
        request: SheetRequest,
        cx: &mut Context<Self>,
    ) -> PresentationId {
        if let Some(top) = self.sheets.last().filter(|sheet| sheet.request == request) {
            return top.id;
        }
        let id = self.next_presentation();
        self.sheets.push(PresentedSheet { id, request });
        cx.notify();
        id
    }

    pub fn dismiss_sheet(&mut self, id: PresentationId, cx: &mut Context<Self>) {
        if let Some(level) = self.sheets.iter().position(|sheet| sheet.id == id) {
            self.sheets.truncate(level);
            cx.notify();
        }
    }

    pub fn document(&self) -> Option<&OpenDocument> {
        self.document.as_ref()
    }

    /// Reads the document `name` with `read` and shows it. A later call replaces the read, so the
    /// document asked for last is the one that shows. A failed read shows in `window`, naming the
    /// file.
    pub fn open_document(
        &mut self,
        window: WindowId,
        name: String,
        read: impl Future<Output = Result<String, BridgeError>> + 'static,
        unanswered: &UnansweredCount,
        strings: Entity<Strings>,
        cx: &mut Context<Self>,
    ) {
        let mut command = unanswered.command();
        self.document_read = cx.spawn(async move |ui, cx| {
            let answer = command.run(read).await;
            let shown = ui.update(cx, |ui, cx| match answer {
                Ok(text) => {
                    ui.document = Some(OpenDocument { name, text });
                    cx.notify();
                }
                Err(error) => {
                    let strings = strings.read(cx);
                    let failure = error.display_error(strings).map(|failure| {
                        failure.rewording(|line| {
                            let name = name.as_str();
                            text!(strings, Localizable, "Could not read %@: %@", name, line)
                                .into_owned()
                        })
                    });
                    if let Some(failure) = failure {
                        ui.show_error(window, failure, None, cx);
                    }
                }
            });
            if shown.is_err() {
                tracing::debug!("The library closed before a document read ended");
            }
            drop(command);
        });
    }

    pub fn dismiss_document(&mut self, cx: &mut Context<Self>) {
        self.document = None;
        cx.notify();
    }

    pub fn show_error(
        &mut self,
        window: WindowId,
        error: DisplayError,
        title: Option<String>,
        cx: &mut Context<Self>,
    ) {
        self.alert.update(cx, |alert, cx| alert.report(window, error, title, cx));
    }

    /// Asks about a removed device's `step` in `window`'s alert, which runs `confirm` when the
    /// person says they cut the device off, or tries that again.
    pub fn ask_about_cut_off(
        &mut self,
        window: WindowId,
        step: DeviceCutOffStep,
        confirm: AlertPress,
        cx: &mut Context<Self>,
    ) {
        self.alert.update(cx, |alert, cx| alert.ask_about_cut_off(window, step, confirm, cx));
    }
}

/// Shows a failed call's error in `window`, under `title`. An error that has no line, such as a
/// cancellation, shows nothing.
pub fn show_error(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    error: &BridgeError,
    title: Option<String>,
    cx: &mut App,
) {
    show_reworded_error(ui, strings, window, error, title, |_, line| line.to_owned(), cx);
}

/// Says in `window`'s alert that a web page did not open.
pub fn show_link_failure(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    failure: WebLinkError,
    cx: &mut App,
) {
    let line = failure.message(strings.read(cx)).into_owned();
    ui.update(cx, |ui, cx| ui.show_error(window, DisplayError::new(line), None, cx));
}

/// What opens a web page from a window, which shows in its alert a page that does not open.
pub fn web_page_opener(
    open_page: OpenPage,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
) -> OpenWebPage {
    Rc::new(move |url, window, cx| {
        let opened = open_page(url, window, cx);
        let (ui, strings) = (ui.clone(), strings.clone());
        let window = window.window_handle().window_id();
        // Detached: the task is the launch, which closing what asked for it must not stop.
        cx.spawn(async move |cx| {
            let Err(failure) = opened.await else { return };
            cx.update(|cx| show_link_failure(&ui, &strings, window, failure, cx));
        })
        .detach();
    })
}

/// [show_error], with the error's line worded by `reword`.
pub fn show_reworded_error(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    error: &BridgeError,
    title: Option<String>,
    reword: impl FnOnce(&Strings, &str) -> String,
    cx: &mut App,
) {
    let strings = strings.read(cx);
    let Some(error) = error.display_error(strings) else { return };
    let error = error.rewording(|line| reword(strings, line));
    ui.update(cx, |ui, cx| ui.show_error(window, error, title, cx));
}

/// Runs a call the person asked for, counted until it ends. `done` takes what it answers, and a
/// failure shows in `window`. The call ends early when the caller drops the task.
pub fn run_command<T: 'static>(
    unanswered: &UnansweredCount,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    call: impl Future<Output = Result<T, BridgeError>> + 'static,
    cx: &mut App,
    done: impl FnOnce(T, &mut App) + 'static,
) -> Task<()> {
    let mut command = unanswered.command();
    let ui = ui.clone();
    let strings = strings.clone();
    cx.spawn(async move |cx| {
        let answer = command.run(call).await;
        cx.update(|cx| match answer {
            Ok(value) => done(value, cx),
            Err(error) => show_error(&ui, &strings, window, &error, None, cx),
        });
        drop(command);
    })
}

fn set<T: PartialEq>(value: &mut T, next: T, cx: &mut Context<UiStore>) {
    if *value != next {
        *value = next;
        cx.notify();
    }
}
