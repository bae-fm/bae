use std::{collections::HashMap, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeAlbumsListRows, BridgeCanCreatePlaylist, BridgeError, BridgeSearchResults,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{Library, LibraryProjectionStore, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{
    FakeAppHandle, FakeBridgeHost, FakeLibrary, FakePlaylists, OwedAnswers, RecordedCall,
};
use bae_gpui_test_support::{logged, panicking_bug_reports, Settling};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

use super::{rows, Browse};

struct Projection {
    line: OwedAnswers,
    handle: Arc<FakeAppHandle>,
    library: Library<FakeAppHandle>,
    store: Entity<LibraryProjectionStore>,
    settling: Settling,
    work: ViewWorkCounter,
    count: UnansweredCount,
}

impl Projection {
    fn new(cx: &mut TestAppContext) -> Self {
        let host = FakeBridgeHost::empty_device();
        let line = host.line.clone();
        let handle = host.prepared(Arc::new(FakeLibrary::new("library-1"))).open(false).unwrap();
        let library = Library::new(
            handle.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
        );
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let store = cx.new(|cx| {
            let strings = Rc::new(Strings::new(
                LocalePreferences { languages: vec!["en".into()], ..Default::default() }.resolve(),
                MessageBugs::new(|message| panic!("{message}")),
            ));
            let reporter = panicking_bug_reports();
            let cancel_failed = |error| panic!("{error}");
            LibraryProjectionStore::new(count.clone(), strings, reporter, cancel_failed, cx)
        });
        Self { line, handle, library, store, settling, work, count }
    }

    fn type_query(&self, text: &str, cx: &mut TestAppContext) {
        self.store.update(cx, |store, cx| store.activate_search(text, &self.library, cx));
        cx.run_until_parked();
    }

    fn advance(cx: &TestAppContext, milliseconds: u64) {
        cx.executor().advance_clock(Duration::from_millis(milliseconds));
        cx.run_until_parked();
    }

    fn wait(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        WorkBudget::discrete("Read the library without a window")
            .allow_draws(0, "The library projection has no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn shown(&self, cx: &TestAppContext) -> Option<(String, bool)> {
        self.store.read_with(cx, |store, _| {
            let answer = store.search()?.answer().flatten()?;
            Some((answer.query.clone(), answer.results.found))
        })
    }

    /// Whether the search shows a failure.
    fn failed(&self, cx: &TestAppContext) -> bool {
        self.store
            .read_with(cx, |store, _| store.search().is_some_and(|search| search.error().is_some()))
    }

    fn queries(&self) -> Vec<String> {
        self.line.arguments("subscribe_library_search.set_query")
    }

    fn answer(&self, query: &str, revision: u64, found: bool) {
        self.handle.search().answer(
            query,
            revision,
            BridgeSearchResults { found, ..Default::default() },
        );
    }

    fn fail(&self) {
        self.handle.search().fail(BridgeError::internal("The search failed"));
    }
}

mod query_change_keeps_previous_results {
    use super::*;

    #[gpui::test]
    fn until_the_new_query_answers(cx: &mut TestAppContext) {
        let page = Projection::new(cx);
        page.type_query(" first ", cx);
        Projection::advance(cx, 299);
        assert!(page.queries().is_empty());
        Projection::advance(cx, 1);
        assert_eq!(page.queries(), ["first"]);
        page.answer("first", 1, true);
        page.wait(cx);
        assert_eq!(page.shown(cx), Some(("first".into(), true)));

        page.type_query("second", cx);
        assert_eq!(page.shown(cx), Some(("first".into(), true)));
        page.answer("first", 1, false);
        page.wait(cx);
        assert_eq!(page.shown(cx), Some(("first".into(), false)));
        Projection::advance(cx, 300);
        assert_eq!(page.shown(cx), Some(("first".into(), false)));
        page.answer("second", 2, true);
        page.wait(cx);
        assert_eq!(page.shown(cx), Some(("second".into(), true)));
    }

    #[gpui::test]
    fn when_the_new_query_fails(cx: &mut TestAppContext) {
        let page = Projection::new(cx);
        page.type_query("first", cx);
        Projection::advance(cx, 300);
        page.answer("first", 1, true);
        page.wait(cx);

        page.type_query("second", cx);
        Projection::advance(cx, 300);
        page.fail();
        page.wait(cx);

        assert_eq!(page.shown(cx), Some(("first".into(), true)));
        assert!(page.failed(cx));
    }
}

#[gpui::test]
fn failure_stays_with_its_query(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.fail();
    page.wait(cx);
    assert!(page.failed(cx));

    page.type_query("second", cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    assert_eq!(page.queries(), ["first", "first"]);
    assert!(page.failed(cx));

    page.type_query("second", cx);
    Projection::advance(cx, 300);
    assert!(!page.failed(cx));
}

#[gpui::test]
fn typing_again_moves_the_search_once(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.answer("first", 1, true);
    page.wait(cx);

    page.type_query("seco", cx);
    Projection::advance(cx, 299);
    page.type_query("second", cx);
    Projection::advance(cx, 299);
    assert_eq!(page.queries(), ["first"]);
    Projection::advance(cx, 1);
    assert_eq!(page.queries(), ["first", "second"]);
    page.answer("second", 2, true);
    page.wait(cx);

    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.answer("first", 1, false);
    page.answer("first", 3, true);
    page.wait(cx);
    assert_eq!(page.shown(cx), Some(("first".into(), true)));
    assert_eq!(page.line.call_count("subscribe_library_search"), 1);
}

#[gpui::test]
fn a_failure_after_the_field_is_cleared_is_logged(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.answer("first", 1, true);
    page.wait(cx);
    page.type_query("", cx);
    page.wait(cx);

    page.fail();
    let (_, events) = logged(|| page.wait(cx));
    assert!(events.iter().any(|event| event.contains("The search failed")), "{events:?}");
    assert!(!page.failed(cx));
}

#[gpui::test]
fn a_failure_to_clear_the_search_is_logged(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.answer("first", 1, true);
    page.wait(cx);

    page.line.refuse_next(
        "subscribe_library_search.set_query",
        BridgeError::internal("The clear was refused"),
    );
    let (_, events) = logged(|| page.type_query("", cx));
    assert!(events.iter().any(|event| event.contains("The clear was refused")), "{events:?}");
    assert!(!page.failed(cx));
    page.fail();
    page.wait(cx);
    assert!(!page.failed(cx));
}

#[gpui::test]
fn clearing_the_field_is_no_query(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.answer("first", 1, true);
    page.wait(cx);
    page.type_query("second", cx);
    page.type_query(" \n ", cx);
    assert_eq!(page.queries(), ["first", ""]);
    assert_eq!(page.shown(cx), None);
    Projection::advance(cx, 300);
    page.wait(cx);
    assert_eq!(page.queries(), ["first", ""]);
}

#[gpui::test]
fn playlists_are_read_once_and_the_page_moves_one_read(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    let reads = FakePlaylists {
        readers: Default::default(),
        line: page.line.clone(),
        rows: Vec::new(),
        add_targets: Vec::new(),
        add_targets_failure: None,
        can_create: BridgeCanCreatePlaylist { can_create: true },
        pages: Arc::new(HashMap::new()),
    };
    page.store.update(cx, |store, cx| {
        store.activate_playlists(&reads, cx);
        store.activate_playlists(&reads, cx);
        store.show_playlist("first".into(), &reads, cx);
    });
    page.wait(cx);
    let permission = page.store.read_with(cx, |store, _| {
        store.can_create_playlist().answer().flatten().map(|permission| permission.can_create)
    });
    assert_eq!(permission, Some(true));
    page.store.update(cx, |store, cx| {
        store.show_playlist("second".into(), &reads, cx);
        store.show_playlist("second".into(), &reads, cx);
    });
    page.wait(cx);
    page.store.update(cx, |store, cx| drop(store.dismiss_playlist(cx)));
    page.wait(cx);

    for name in [
        "subscribe_playlists",
        "subscribe_playlist_add_targets",
        "subscribe_playlists_empty",
        "subscribe_own_playlists_empty",
        "subscribe_can_create_playlist",
        "subscribe_playlist_head",
        "subscribe_playlist_entries",
    ] {
        assert_eq!(page.line.call_count(name), 1, "{name}");
    }
    for name in ["subscribe_playlist_head", "subscribe_playlist_entries"] {
        let asked = page.line.arguments(&format!("{name}.set_id"));
        assert_eq!(asked, ["first", "second"], "{name}");
    }
    assert_eq!(page.line.snapshot().open_reads.len(), 5);
    page.store.update(cx, |store, cx| drop(store.close(cx)));
    page.wait(cx);
    assert!(page.line.snapshot().open_reads.is_empty());
}

#[gpui::test]
fn restoring_the_standing_query_keeps_its_answer(cx: &mut TestAppContext) {
    let page = Projection::new(cx);
    page.type_query("first", cx);
    Projection::advance(cx, 300);
    page.answer("first", 1, true);
    page.wait(cx);
    page.type_query("second", cx);
    Projection::advance(cx, 299);
    page.type_query("first", cx);
    assert_eq!(page.shown(cx), Some(("first".into(), true)));
    Projection::advance(cx, 300);
    page.wait(cx);
    assert_eq!(page.shown(cx), Some(("first".into(), true)));
}

#[gpui::test]
async fn desktop_session_locale_precedes_library_reads(_cx: &mut TestAppContext) {
    use bae_gpui_fake_core::FakeBridgeHost;

    let app = crate::FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let calls = app.host.line.calls();
    let language = RecordedCall::new("set_sort_language", "en-US");
    let configured = calls.iter().position(|call| *call == language).unwrap();
    let opened = calls.iter().position(|call| call.name == "subscribe_members_view").unwrap();
    assert!(configured < opened);
    assert_eq!(app.host.line.call_count("set_sort_language"), 1);
    app.finish();
}

#[gpui::test]
fn unmounted_list_updates_album_total(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a"], cx);
    assert_eq!(browse.session().read_with(cx, |session, cx| session.album_total(cx)), None);

    browse.session().update(cx, |session, cx| session.start(cx));
    browse.settle(cx);

    assert_eq!(browse.session().read_with(cx, |session, cx| session.album_total(cx)), Some(1));
}

#[gpui::test]
fn page_eviction_keeps_selection(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a", "album-b", "album-c"], cx);
    browse.session().update(cx, |session, cx| session.start(cx));
    browse.settle(cx);
    browse.select("album-a", true, cx);

    // The list's window now holds another album, and core still finds the picked one.
    browse.listing.change(rows(&["album-c"]), Vec::new());
    browse.settle(cx);

    assert_eq!(browse.session().read_with(cx, |session, cx| session.album_total(cx)), Some(1));
    assert_eq!(browse.selection(cx), ["album-a"]);
}

#[gpui::test]
fn remote_deletion_clears_selection(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a", "album-b"], cx);
    browse.select("album-a", true, cx);
    browse.select("album-b", true, cx);
    assert_eq!(browse.selection(cx), ["album-a", "album-b"]);

    browse.selectable.change(&["album-b"]);
    browse.settle(cx);

    assert_eq!(browse.selection(cx), ["album-b"]);
}

#[gpui::test]
fn selection_moves_one_read(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a", "album-b"], cx);
    browse.select("album-b", true, cx);
    browse.select("album-a", true, cx);
    browse.select("album-b", false, cx);

    assert_eq!(browse.calls("subscribe_album_selection").len(), 1);
    assert_eq!(
        browse.calls("album_selection.set_albums"),
        [r#"["album-b"]"#, r#"["album-a", "album-b"]"#, r#"["album-a"]"#],
    );
}

#[gpui::test]
fn session_end_cancels_observation(cx: &mut TestAppContext) {
    let mut browse = Browse::new(&["album-a"], cx);
    browse.select("album-a", true, cx);
    let session = browse.session.take().unwrap().downgrade();
    browse.settle(cx);

    assert!(session.upgrade().is_none());
    assert_eq!(browse.calls("subscribe_album_selection.cancel").len(), 1);
}

#[gpui::test]
fn failed_first_album_list_read_is_logged_and_not_alerted(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a"], cx);
    // Core answers the album list with another list's rows, which the read refuses.
    browse.listing.change(|_| BridgeAlbumsListRows::Artists { rows: Vec::new() }, Vec::new());
    browse.session().update(cx, |session, cx| session.start(cx));
    browse.settle(cx);

    assert_eq!(browse.logged.take(), ["Read the album list"]);
    assert!(browse.reports.take().is_empty());
}

#[gpui::test]
fn failed_album_list_read_is_shown(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a"], cx);
    browse.session().update(cx, |session, cx| session.start(cx));
    browse.settle(cx);

    // Core answers the album list with another list's rows, which the read refuses.
    browse.listing.change(|_| BridgeAlbumsListRows::Artists { rows: Vec::new() }, Vec::new());
    browse.settle(cx);

    // Core refuses the count's read and the window's.
    assert_eq!(browse.reports.take(), ["Read the album list"; 2]);
}

#[gpui::test]
fn album_list_read_that_fails_again_is_shown_again(cx: &mut TestAppContext) {
    let browse = Browse::new(&["album-a"], cx);
    browse.session().update(cx, |session, cx| session.start(cx));
    browse.settle(cx);
    // Core answers the album list with another list's rows, which the read refuses.
    browse.listing.change(|_| BridgeAlbumsListRows::Artists { rows: Vec::new() }, Vec::new());
    browse.settle(cx);
    browse.listing.change(rows(&["album-a"]), Vec::new());
    browse.settle(cx);
    browse.reports.take();

    browse.listing.change(|_| BridgeAlbumsListRows::Artists { rows: Vec::new() }, Vec::new());
    browse.settle(cx);

    // Core refuses the count's read and the window's, as it did the first time.
    assert_eq!(browse.reports.take(), ["Read the album list"; 2]);
}
