mod delete_confirmation_tests;
mod library_back_tests;
mod library_empty_state_tests;
mod library_page_scrolls_tests;
mod library_row_tests;
mod library_subscription_ownership_tests;
mod listed_track_tests;
mod mac_playlists_add_to_playlist_tests;
mod mac_sort_pill_layout_tests;
mod person_page_back_tests;
mod picture_gallery_tests;
mod rate_menu_tests;

use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    BridgeAlbum, BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeCreditLine,
    BridgeError, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{AlbumCard, Library, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{
    FakeAlbumListing, FakeAppHandle, FakeBridgeHost, FakeLibrary, OwedAnswers, RecordedCall,
};
use bae_gpui_library_kit::{BrowseLists, LibraryBrowseSession};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, ui_store::UiStore, user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_test_support::Settling;
use gpui::{App, AppContext, Entity, TestAppContext};

fn album(id: &str) -> BridgeAlbumAppearance {
    BridgeAlbumAppearance {
        album: BridgeAlbum {
            id: id.into(),
            title: format!("Title of {id}"),
            year: None,
            is_compilation: false,
            artist_line: BridgeCreditLine { names: Vec::new() },
            primary_release_id: format!("release-of-{id}"),
            cover: None,
        },
        primary_release_unplayable: false,
        display_artist_line: None,
    }
}

/// The album grid's rows are `ids`, and the other lists are empty.
fn rows(ids: &[&str]) -> impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync {
    let albums: Vec<_> = ids.iter().map(|id| album(id)).collect();
    move |list| match list {
        BridgeAlbumsList::AlbumGrid { .. } => BridgeAlbumsListRows::Albums { rows: albums.clone() },
        BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
        BridgeAlbumsList::Composers { .. } => BridgeAlbumsListRows::Composers { rows: Vec::new() },
    }
}

/// An open library's browse session over a fake library that holds `albums`.
pub(crate) struct Browse {
    pub(crate) line: OwedAnswers,
    listing: FakeAlbumListing,
    pub(crate) ui: Entity<UiStore>,
    /// The errors the windows' alerts show.
    pub(crate) alert: Entity<AppErrorAlert>,
    session: Option<Entity<LibraryBrowseSession>>,
    handle: Arc<FakeAppHandle>,
    pub(crate) library: Rc<Library<FakeAppHandle>>,
    pub(crate) settling: Settling,
    pub(crate) count: UnansweredCount,
    /// The operations whose failures the session showed and no test has taken.
    pub(crate) reports: Rc<RefCell<Vec<&'static str>>>,
    /// The operations whose failures the session only logged and no test has taken.
    logged: Rc<RefCell<Vec<&'static str>>>,
    _settings: tempfile::TempDir,
}

impl Browse {
    fn new(albums: &[&str], cx: &mut TestAppContext) -> Self {
        Self::configured(albums, |_| {}, cx)
    }

    pub(crate) fn configured(
        albums: &[&str],
        configure: impl FnOnce(&mut FakeLibrary),
        cx: &mut TestAppContext,
    ) -> Self {
        let host = FakeBridgeHost::empty_device();
        let line = host.line.clone();
        let mut fake = FakeLibrary::new("library-1");
        fake.browse.listing.change(rows(albums), Vec::new());
        fake.browse.selection = albums.iter().map(|id| id.to_string()).collect::<BTreeSet<_>>();
        let listing = fake.browse.listing.clone();
        configure(&mut fake);
        let handle = host.prepared(Arc::new(fake)).open(false).unwrap();
        let library =
            Rc::new(Library::new(handle.clone(), Arc::new(RecordingBugReporter::default())));
        let count = UnansweredCount::default();
        let settings = crate::settings_directory();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let reports = Rc::new(RefCell::new(Vec::new()));
        let shown = reports.clone();
        let logged = Rc::new(RefCell::new(Vec::new()));
        let written = logged.clone();
        let read = library.clone();
        let (ui, alert, session) = cx.update(|cx| {
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
            let report =
                move |operation, _: &BridgeError, _: &mut App| shown.borrow_mut().push(operation);
            let cancel_failed = |operation, error: &BridgeError| panic!("{operation}: {error}");
            let log = move |operation: &'static str, error: &BridgeError| {
                assert!(!operation.starts_with("Cancel"), "{operation}: {error}");
                written.borrow_mut().push(operation)
            };
            let lists = BrowseLists::new(
                read.clone(),
                BrowseSortPreferences::new(settings.path()),
                &count,
                report.clone(),
                cancel_failed,
                cx,
            );
            let session =
                LibraryBrowseSession::new(read, lists, ui.clone(), count.clone(), report, log, cx);
            (ui, alert, session)
        });
        let session = Some(session);
        Self {
            line,
            listing,
            ui,
            alert,
            session,
            handle,
            library,
            settling,
            count,
            reports,
            logged,
            _settings: settings,
        }
    }

    pub(crate) fn session(&self) -> &Entity<LibraryBrowseSession> {
        self.session.as_ref().expect("the session is open")
    }

    pub(crate) fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn select(&self, album_id: &str, selected: bool, cx: &mut TestAppContext) {
        let card = AlbumCard { album_id: album_id.into(), section_id: None };
        self.session().update(cx, |session, cx| {
            session.album_selection().update(cx, |selection, cx| selection.set(card, selected, cx));
        });
        self.settle(cx);
    }

    fn selection(&self, cx: &TestAppContext) -> Vec<String> {
        self.session().read_with(cx, |session, cx| {
            session.album_selection().read(cx).ids().iter().cloned().collect()
        })
    }

    fn calls(&self, name: &str) -> Vec<String> {
        self.line
            .calls()
            .into_iter()
            .filter(|call: &RecordedCall| call.name == name)
            .map(|call| call.arguments)
            .collect()
    }
}

/// A test takes the failures it causes, so any left is one it did not expect.
impl Drop for Browse {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            assert_eq!(*self.reports.borrow(), Vec::<&str>::new());
        }
    }
}
