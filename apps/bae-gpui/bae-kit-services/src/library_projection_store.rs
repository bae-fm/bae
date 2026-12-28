use std::{future::Future, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, diagnostics::BugReports, strings::Strings,
    BridgeCanCreatePlaylist, BridgeError, BridgeLibrarySearchSnapshot, BridgePlaylistCard,
    BridgePlaylistEntryRow, BridgePlaylistHead, BridgePlaylistListRow,
};
use bae_gpui_bae_kit_store::{
    Delivery, PulledValues, ScreenSubscription, SearchResults, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, Context, Entity, EventEmitter, Task};

use crate::{
    command_answer::send_page_delete, DetailReader, KeyedDetailQuery, Library, LibraryCalls,
    LibraryProjectionState, LibrarySessionHandle, PlaylistReads, WorkPageReader, WorkPageReads,
    WorkPageValue, WorkReadFailed,
};

pub struct LibrarySearch {
    pub set_query: Box<dyn Fn(Option<String>) -> Result<u64, BridgeError>>,
    pub values: Arc<PulledValues<BridgeLibrarySearchSnapshot>>,
}

struct Search {
    active: Option<ActiveSearch>,
    read: ScreenSubscription,
}

impl Search {
    fn idle() -> Self {
        Self { active: None, read: ScreenSubscription::default() }
    }
}

/// What the store keeps from the first text typed into the search field until the search is
/// deactivated.
struct ActiveSearch {
    live: LibrarySearch,
    /// The field's text, none while the field is clear.
    query: Option<String>,
    /// The text last asked of `live`, with core's revision of that request.
    target: Option<(Option<String>, u64)>,
    state: LibraryProjectionState<SearchResults>,
    visible: bool,
    debounce: Option<Task<()>>,
}

impl ActiveSearch {
    fn new(live: LibrarySearch, query: Option<String>) -> Self {
        Self {
            live,
            query,
            target: None,
            state: LibraryProjectionState::default(),
            visible: false,
            debounce: None,
        }
    }

    /// Whether the last answer's results answer the field's text.
    fn answers_text(&self) -> bool {
        self.visible
            && self.state.error().is_none()
            && self
                .state
                .answer()
                .flatten()
                .is_some_and(|results| Some(&results.query) == self.query.as_ref())
    }
}

struct Playlists {
    active: bool,
    reads: [ScreenSubscription; 5],
    list: LibraryProjectionState<Vec<BridgePlaylistListRow>>,
    targets: LibraryProjectionState<Vec<BridgePlaylistCard>>,
    list_empty: LibraryProjectionState<bool>,
    targets_empty: LibraryProjectionState<bool>,
    permission: LibraryProjectionState<BridgeCanCreatePlaylist>,
    shown: Option<String>,
    head_read: DetailReader<BridgePlaylistHead>,
    entries_read: DetailReader<Vec<BridgePlaylistEntryRow>>,
    page: PlaylistPage,
    /// The playlists whose delete has not answered, one entry for each delete.
    deleting: Vec<String>,
    /// What the page's reads answered that the page does not show while its playlist's delete
    /// is unanswered.
    held: PlaylistPage,
}

/// What a playlist page's two reads answered.
#[derive(Default)]
struct PlaylistPage {
    head: LibraryProjectionState<BridgePlaylistHead>,
    entries: LibraryProjectionState<Vec<BridgePlaylistEntryRow>>,
}

impl PlaylistPage {
    /// Take what the reads answered into `held` while this page stayed as it was.
    fn catch_up(&mut self, held: Self) {
        self.head.catch_up(held.head);
        self.entries.catch_up(held.entries);
    }
}

impl Playlists {
    fn unopened() -> Self {
        Self {
            active: false,
            reads: std::array::from_fn(|_| ScreenSubscription::default()),
            list: LibraryProjectionState::default(),
            targets: LibraryProjectionState::default(),
            list_empty: LibraryProjectionState::default(),
            targets_empty: LibraryProjectionState::default(),
            permission: LibraryProjectionState::default(),
            shown: None,
            head_read: DetailReader::default(),
            entries_read: DetailReader::default(),
            page: PlaylistPage::default(),
            deleting: Vec::new(),
            held: PlaylistPage::default(),
        }
    }
}

/// The work, search and playlist reads for one open library.
pub struct LibraryProjectionStore {
    count: UnansweredCount,
    strings: Rc<Strings>,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    work: Entity<WorkPageReader>,
    search: Search,
    playlists: Playlists,
}

impl EventEmitter<WorkReadFailed> for LibraryProjectionStore {}

impl LibraryProjectionStore {
    pub fn new(
        count: UnansweredCount,
        strings: Rc<Strings>,
        reporter: BugReports,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let on_cancel_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_cancel_error);
        let on_work_error = on_cancel_error.clone();
        let work = cx.new(|_| {
            WorkPageReader::new(count.clone(), strings.clone(), reporter, move |error| {
                on_work_error(error)
            })
        });
        cx.observe(&work, |_, _, cx| cx.notify()).detach();
        cx.subscribe(&work, |_, _, failure: &WorkReadFailed, cx| cx.emit(failure.clone())).detach();
        Self {
            count,
            strings,
            on_cancel_error,
            work,
            search: Search::idle(),
            playlists: Playlists::unopened(),
        }
    }

    pub fn install_strings(&mut self, strings: Rc<Strings>, cx: &mut Context<Self>) {
        self.work.update(cx, |work, _| work.install_strings(strings.clone()));
        self.strings = strings;
    }

    pub fn work<'a>(&self, cx: &'a App) -> &'a LibraryProjectionState<WorkPageValue> {
        self.work.read(cx).state()
    }

    pub fn retry_work(&mut self, reads: &impl WorkPageReads, cx: &mut Context<Self>) {
        self.work.update(cx, |work, cx| work.retry(reads, cx));
    }

    pub fn deactivate_work(&mut self, cx: &mut Context<Self>) -> [SubscriptionEnd; 5] {
        self.work.update(cx, |work, _| work.close())
    }

    pub fn show_work(&mut self, reads: &impl WorkPageReads, id: String, cx: &mut Context<Self>) {
        self.work.update(cx, |work, cx| work.show(reads, id, cx));
    }

    /// The search's last answer or failure while the field has text. As the text changes, the
    /// answer stays until core answers the new text.
    pub fn search(&self) -> Option<&LibraryProjectionState<SearchResults>> {
        self.search.active.as_ref().filter(|search| search.visible).map(|search| &search.state)
    }

    /// The results `search` has, unless it failed.
    pub fn search_results(&self) -> Option<&SearchResults> {
        self.search()
            .filter(|search| search.error().is_none())
            .and_then(|search| search.answer().flatten())
    }

    /// Whether `search_results` answers the field's text.
    pub fn search_answers_text(&self) -> bool {
        self.search.active.as_ref().is_some_and(ActiveSearch::answers_text)
    }

    pub fn activate_search<H: LibrarySessionHandle + LibraryCalls>(
        &mut self,
        raw_query: &str,
        library: &Library<H>,
        cx: &mut Context<Self>,
    ) {
        let query = raw_query.trim();
        let query = (!query.is_empty()).then(|| query.to_owned());
        if query.as_ref() == self.search.active.as_ref().and_then(|search| search.query.as_ref()) {
            return;
        }
        let answered_text = self.search_answers_text();
        if let Some(search) = &mut self.search.active {
            search.debounce.take();
            search.query = query.clone();
        }

        let Some(query) = query else {
            if let Some(search) = &mut self.search.active {
                search.state = LibraryProjectionState::default();
                if std::mem::take(&mut search.visible) {
                    cx.notify();
                }
                self.retarget_search(None, cx);
            }
            return;
        };
        // The text can leave what the results answer, or come back to it, with no new answer.
        if self.search_answers_text() != answered_text {
            cx.notify();
        }

        let search = match self.search.active.take() {
            Some(search) if self.search.read.is_running() => search,
            ended => {
                let live = library.library_search();
                let on_error = self.on_cancel_error.clone();
                self.search.read.start_filtered(
                    live.values.clone(),
                    &self.count,
                    cx,
                    Self::receive_search,
                    move |error| on_error(error),
                );
                match ended {
                    // The read ended: what it answered stays while the new one opens.
                    Some(search) => ActiveSearch { live, target: None, ..search },
                    None => ActiveSearch::new(live, Some(query.clone())),
                }
            }
        };
        let search = self.search.active.insert(search);
        let timer = cx.background_executor().timer(Duration::from_millis(300));
        search.debounce = Some(cx.spawn(async move |owner, cx| {
            timer.await;
            owner.update_unless_released(cx, |store, cx| store.retarget_search(Some(query), cx));
        }));
    }

    fn retarget_search(&mut self, query: Option<String>, cx: &mut Context<Self>) {
        let Some(search) = self.search.active.as_mut() else { return };
        match (search.live.set_query)(query.clone()) {
            Ok(revision) => {
                search.visible = query.is_some();
                let target = Some((query, revision));
                // Text can return to the standing request before the debounce ends.
                // Core keeps its revision in that case and the same answer still applies.
                if search.target != target {
                    search.target = target;
                    // A failure was the last request's own, so the next one says its own.
                    if search.state.error().is_some() {
                        search.state = LibraryProjectionState::default();
                        cx.notify();
                    }
                    self.search.read.expect_answer(&self.count);
                }
            }
            Err(error) => {
                tracing::error!(?error, "the library search could not take its text");
                search.target = None;
                // A cleared field has no search to say the failure of.
                if query.is_none() {
                    return;
                }
                search.visible = true;
                search.state = LibraryProjectionState::default();
                if apply(&mut search.state, Err(error), &self.strings) == Delivery::Changed {
                    cx.notify();
                }
            }
        }
    }

    fn receive_search(
        &mut self,
        answer: Result<BridgeLibrarySearchSnapshot, BridgeError>,
    ) -> Delivery {
        if let Err(error) = &answer {
            tracing::error!(?error, "a library search read failed");
        }
        let Some(search) = self.search.active.as_mut() else { return Delivery::Stale };
        let result = match (search.target.as_ref(), answer) {
            (Some(target), Ok(snapshot)) => {
                if target.0 != snapshot.query || target.1 != snapshot.request_revision {
                    return Delivery::Stale;
                }
                let Some(query) = snapshot.query else { return Delivery::Unchanged };
                Ok(Some(SearchResults { query, results: snapshot.results }))
            }
            (Some((Some(_), _)), Err(error)) => Err(error),
            (_, Err(_)) | (None, Ok(_)) => return Delivery::Unchanged,
        };
        let changed = apply(&mut search.state, result, &self.strings);
        if search.visible {
            changed
        } else {
            Delivery::Unchanged
        }
    }

    pub fn deactivate_search(&mut self, cx: &mut Context<Self>) -> SubscriptionEnd {
        if self.search.active.take().is_some_and(|search| search.visible) {
            cx.notify();
        }
        self.search.read.stop()
    }

    pub fn close(&mut self, cx: &mut Context<Self>) -> Vec<SubscriptionEnd> {
        let mut ends = Vec::from(self.deactivate_work(cx));
        ends.push(self.deactivate_search(cx));
        ends.extend(self.dismiss_playlist(cx));
        ends.extend(self.playlists.reads.each_mut().map(ScreenSubscription::stop));
        ends
    }
}

macro_rules! playlist_states {
    ($( $get:ident, $field:ident, $slot:literal, $read:expr => $value:ty );+ $(;)?) => {
        impl LibraryProjectionStore {
            $(pub fn $get(&self) -> &LibraryProjectionState<$value> {
                &self.playlists.$field
            })+

            /// The playlist list and add menu share these reads until the library closes.
            pub fn activate_playlists(&mut self, reads: &impl PlaylistReads, cx: &mut Context<Self>) {
                if std::mem::replace(&mut self.playlists.active, true) {
                    return;
                }
                let every = self.playlists.reads.each_ref().map(|_| true);
                self.open_playlist_lists(&every, reads, cx);
            }

            /// Open a new read in place of each list read that failed.
            pub fn retry_playlists(&mut self, reads: &impl PlaylistReads, cx: &mut Context<Self>) {
                let failed = [$( self.playlists.$field.error().is_some() ),+];
                self.open_playlist_lists(&failed, reads, cx);
                cx.notify();
            }

            /// Open the list reads that `wanted` names by their slot.
            fn open_playlist_lists(
                &mut self,
                wanted: &[bool],
                reads: &impl PlaylistReads,
                cx: &mut Context<Self>,
            ) {
                $(
                    if wanted[$slot] {
                        drop(self.playlists.reads[$slot].stop());
                        self.playlists.$field = LibraryProjectionState::default();
                        let cancel_error = self.on_cancel_error.clone();
                        self.playlists.reads[$slot].start_filtered(
                            ($read)(reads),
                            &self.count,
                            cx,
                            |store, value| {
                                if let Err(error) = &value {
                                    tracing::error!(?error, "a playlists read failed");
                                }
                                apply(&mut store.playlists.$field, value.map(Some), &store.strings)
                            },
                            move |error| cancel_error(error),
                        );
                    }
                )+
            }
        }
    };
}

playlist_states! {
    playlists, list, 0, PlaylistReads::playlist_rows => Vec<BridgePlaylistListRow>;
    playlist_add_targets, targets, 1, PlaylistReads::playlist_add_targets => Vec<BridgePlaylistCard>;
    playlists_empty, list_empty, 2, |reads| PlaylistReads::playlists_empty(reads, false) => bool;
    playlist_add_targets_empty, targets_empty, 3, |reads| PlaylistReads::playlists_empty(reads, true) => bool;
    can_create_playlist, permission, 4, PlaylistReads::can_create_playlist => BridgeCanCreatePlaylist;
}

impl LibraryProjectionStore {
    pub fn playlist_head(&self) -> &LibraryProjectionState<BridgePlaylistHead> {
        &self.playlists.page.head
    }

    pub fn playlist_entries(&self) -> &LibraryProjectionState<Vec<BridgePlaylistEntryRow>> {
        &self.playlists.page.entries
    }

    pub fn show_playlist(
        &mut self,
        id: String,
        reads: &impl PlaylistReads,
        cx: &mut Context<Self>,
    ) {
        if self.playlists.shown.as_ref() == Some(&id) {
            return;
        }
        self.playlists.shown = Some(id.clone());
        self.clear_playlist_page();
        self.show_playlist_head(id.clone(), |id| reads.playlist_head(id), cx);
        self.show_playlist_entries(id, |id| reads.playlist_entries(id), cx);
        cx.notify();
    }

    /// Open new reads of the playlist's page, after one of them failed.
    pub fn retry_playlist(
        &mut self,
        id: String,
        reads: &impl PlaylistReads,
        cx: &mut Context<Self>,
    ) {
        drop(self.dismiss_playlist(cx));
        self.show_playlist(id, reads, cx);
    }

    pub fn dismiss_playlist(&mut self, cx: &mut Context<Self>) -> [SubscriptionEnd; 2] {
        if self.playlists.shown.take().is_some() {
            self.clear_playlist_page();
            cx.notify();
        }
        [self.playlists.head_read.close(), self.playlists.entries_read.close()]
    }

    fn clear_playlist_page(&mut self) {
        self.playlists.page = PlaylistPage::default();
        self.playlists.held = PlaylistPage::default();
    }

    /// Run `write`, which deletes the playlist `id`, and give `answered` what it returns. Until
    /// then what the playlist's page showed stays, and after it the page shows what its reads
    /// answered meanwhile.
    pub fn delete_playlist(
        &mut self,
        id: String,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        answered: impl FnOnce(Result<(), BridgeError>, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.playlists.deleting.push(id.clone());
        let settle = move |store: &mut Self, _, cx: &mut Context<Self>| {
            store.end_playlist_delete(&id, cx);
        };
        send_page_delete(&self.count, write, cx, settle, answered);
    }

    fn end_playlist_delete(&mut self, id: &str, cx: &mut Context<Self>) {
        let playlists = &mut self.playlists;
        let at = playlists.deleting.iter().position(|deleting| deleting == id);
        playlists.deleting.remove(at.expect("a delete is listed until it answers"));
        let shown = playlists.shown.as_deref() == Some(id);
        if shown && !playlists.deleting.iter().any(|deleting| deleting == id) {
            playlists.page.catch_up(std::mem::take(&mut playlists.held));
            cx.notify();
        }
    }
}

macro_rules! playlist_page_read {
    ($show:ident, $read:ident, $state:ident, $value:ty) => {
        impl LibraryProjectionStore {
            fn $show(
                &mut self,
                id: String,
                open: impl FnOnce(String) -> Result<KeyedDetailQuery<String, $value>, BridgeError>,
                cx: &mut Context<Self>,
            ) {
                let cancel_error = self.on_cancel_error.clone();
                let opened = self.playlists.$read.show_filtered(
                    id,
                    |id| open(id.clone()),
                    &self.count,
                    cx,
                    |store, id, value| {
                        if let Err(error) = &value {
                            tracing::error!(?error, "a playlist page read failed");
                        }
                        let playlists = &mut store.playlists;
                        // A read with no answer on the page yet has nothing to keep.
                        let shown = playlists.page.$state.answer().is_some();
                        if shown && playlists.deleting.contains(&id) {
                            apply(&mut playlists.held.$state, value, &store.strings);
                            return Delivery::Unchanged;
                        }
                        apply(&mut playlists.page.$state, value, &store.strings)
                    },
                    move |error| cancel_error(error),
                );
                if let Err(error) = opened {
                    tracing::error!(?error, "a playlist page read did not open");
                    apply(&mut self.playlists.page.$state, Err(error), &self.strings);
                }
            }
        }
    };
}

playlist_page_read!(show_playlist_head, head_read, head, BridgePlaylistHead);
playlist_page_read!(show_playlist_entries, entries_read, entries, Vec<BridgePlaylistEntryRow>);

fn apply<V: PartialEq>(
    state: &mut LibraryProjectionState<V>,
    answer: Result<Option<V>, BridgeError>,
    strings: &Strings,
) -> Delivery {
    match answer {
        Ok(value) => {
            if state.answer() == Some(value.as_ref()) && state.error().is_none() {
                return Delivery::Unchanged;
            }
            state.apply(Ok(value));
        }
        Err(error) => {
            let Some(error) = error.display_error(strings) else { return Delivery::Unchanged };
            if state.error() == Some(&error) {
                return Delivery::Unchanged;
            }
            state.apply(Err(error));
        }
    }
    Delivery::Changed
}
