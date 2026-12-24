use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::BridgeTrackList;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::OwedAnswers;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    held_requests::HeldRequests,
    ui_store::{
        AlbumReveal, LibraryBrowserMode, LibraryPage, MainSection, SheetRequest, SidePaneTab,
        UiStore,
    },
};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

fn new_store(cx: &mut TestAppContext) -> Entity<UiStore> {
    let alert = cx.new(AppErrorAlert::new);
    cx.new(|cx| UiStore::new(alert, cx))
}

#[gpui::test]
fn duplicate_requests_share_one_presentation(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        assert!(!ui.is_import_folder_picker_presented());
        ui.set_import_folder_picker_presented(true, cx);
        ui.set_import_folder_picker_presented(true, cx);
        assert!(ui.is_import_folder_picker_presented());
        ui.set_import_folder_picker_presented(false, cx);
        ui.set_import_folder_picker_presented(true, cx);
        assert!(ui.is_import_folder_picker_presented());
    });
}

#[gpui::test]
fn set_mode_is_absolute_and_idempotent(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        assert_eq!(ui.library_browser_mode(), LibraryBrowserMode::Albums);
        for mode in [
            LibraryBrowserMode::Composers,
            LibraryBrowserMode::Composers,
            LibraryBrowserMode::Artists,
            LibraryBrowserMode::Albums,
        ] {
            ui.set_library_browser_mode(mode, cx);
            assert_eq!(ui.library_browser_mode(), mode);
        }
    });
}

#[gpui::test]
fn open_person_keeps_the_view(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.set_library_browser_mode(LibraryBrowserMode::Artists, cx);
        ui.switch_section(MainSection::Importing, cx);
        ui.open_person("artist-1".into(), cx);
        assert_eq!(ui.library_pages(), &[LibraryPage::Person("artist-1".into())]);
        assert_eq!(ui.library_browser_mode(), LibraryBrowserMode::Artists);
        assert_eq!(ui.active_section(), MainSection::Library);
    });
}

#[gpui::test]
fn open_work_keeps_the_view(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_work("work-1".into(), cx);
        assert_eq!(ui.library_pages(), &[LibraryPage::Work("work-1".into())]);
        assert_eq!(ui.library_browser_mode(), LibraryBrowserMode::Albums);
    });
}

#[gpui::test]
fn pages_stack(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        let person = LibraryPage::Person("artist-1".into());
        let work = LibraryPage::Work("work-1".into());
        ui.open_person("artist-1".into(), cx);
        ui.open_work("work-1".into(), cx);
        ui.open_work("work-1".into(), cx);
        assert_eq!(ui.library_pages(), &[person.clone(), work.clone()]);
        ui.close_library_page(&person, cx);
        assert_eq!(ui.library_pages(), &[person.clone(), work.clone()]);
        ui.close_library_page(&work, cx);
        assert_eq!(ui.library_pages(), &[person]);
    });
}

#[gpui::test]
fn switching_sections_keeps_the_stack(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_person("artist-1".into(), cx);
        ui.switch_section(MainSection::Importing, cx);
        ui.switch_section(MainSection::Library, cx);
        assert_eq!(ui.library_pages(), &[LibraryPage::Person("artist-1".into())]);
    });
}

#[gpui::test]
fn album_and_views_leave_the_pages(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_person("artist-1".into(), cx);
        ui.navigate_to_album("album-1".into(), None, None, cx);
        assert!(ui.library_pages().is_empty());
        ui.open_person("artist-1".into(), cx);
        ui.set_library_browser_mode(LibraryBrowserMode::Composers, cx);
        assert!(ui.library_pages().is_empty());
    });
}

#[gpui::test]
fn navigate_to_library_root_preserves_mode(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.set_library_browser_mode(LibraryBrowserMode::Composers, cx);
        ui.switch_section(MainSection::Importing, cx);
        ui.navigate_to_library_root(cx);
        assert_eq!(ui.library_browser_mode(), LibraryBrowserMode::Composers);
        assert_eq!(ui.active_section(), MainSection::Library);
    });
}

#[gpui::test]
fn navigate_to_album_switches_to_albums_mode(cx: &mut TestAppContext) {
    navigate_to_album(LibraryBrowserMode::Composers, cx);
}

#[gpui::test]
fn navigate_to_album_from_artists_switches_to_albums_mode(cx: &mut TestAppContext) {
    navigate_to_album(LibraryBrowserMode::Artists, cx);
}

fn navigate_to_album(mode: LibraryBrowserMode, cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.set_library_browser_mode(mode, cx);
        ui.navigate_to_album("album-1".into(), None, None, cx);
        assert_eq!(ui.library_browser_mode(), LibraryBrowserMode::Albums);
        assert_eq!(ui.active_section(), MainSection::Library);
        assert_eq!(ui.album_request().unwrap().album_id, "album-1");
    });
}

#[gpui::test]
fn navigate_to_album_records_release_override(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.navigate_to_album("album-1".into(), None, Some("release-9".into()), cx);
        assert_eq!(ui.album_request().unwrap().chosen_release_id.as_deref(), Some("release-9"));
    });
}

#[gpui::test]
fn navigate_to_album_records_the_named_track(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.navigate_to_album(
            "album-1".into(),
            Some("track-7".into()),
            Some("release-9".into()),
            cx,
        );
        assert_eq!(ui.album_request().unwrap().track_id.as_deref(), Some("track-7"));
        ui.navigate_to_album("album-1".into(), None, None, cx);
        assert_eq!(ui.album_request().unwrap().track_id, None);
    });
}

#[gpui::test]
fn picked_release_drops_the_navigated_track(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.navigate_to_album(
            "album-1".into(),
            Some("track-7".into()),
            Some("release-9".into()),
            cx,
        );
        ui.select_release("album-1".into(), Some("release-2".into()), cx);
        let request = ui.album_request().unwrap();
        assert_eq!(request.chosen_release_id.as_deref(), Some("release-2"));
        assert_eq!(request.track_id, None);
    });
}

#[gpui::test]
fn navigate_to_album_sends_reveal(cx: &mut TestAppContext) {
    let (settling, work) = work_checks(cx);
    let ui = new_store(cx);
    let log = Rc::new(RefCell::new(Vec::new()));
    let listener = ui.update(cx, |ui, cx| {
        let log = log.clone();
        ui.album_reveals().listen(move |request, _| log.borrow_mut().push(request.clone()), cx)
    });
    ui.update(cx, |ui, cx| {
        ui.navigate_to_album("album-1".into(), Some("track-7".into()), None, cx)
    });
    settle(cx, &settling, &work);
    assert_eq!(
        *log.borrow(),
        [AlbumReveal { album_id: "album-1".into(), track_id: Some("track-7".into()) }]
    );
    drop(listener);
}

#[gpui::test]
fn flash_track_sends_track(cx: &mut TestAppContext) {
    let (settling, work) = work_checks(cx);
    let ui = new_store(cx);
    let log = Rc::new(RefCell::new(Vec::new()));
    let _listener = cx.update(|cx| {
        let log = log.clone();
        cx.subscribe(&ui, move |_, flash: &bae_gpui_services::ui_store::TrackFlash, _| {
            log.borrow_mut().push(flash.0.clone());
        })
    });
    ui.update(cx, |ui, cx| {
        ui.flash_track("track-7".into(), cx);
        ui.flash_track("track-7".into(), cx);
    });
    settle(cx, &settling, &work);
    assert_eq!(*log.borrow(), ["track-7", "track-7"]);
}

fn work_checks(cx: &TestAppContext) -> (Settling, ViewWorkCounter) {
    cx.update(|cx| (Settling::install(cx, OwedAnswers::default()), ViewWorkCounter::install(cx)))
}

fn settle(cx: &TestAppContext, settling: &Settling, work: &ViewWorkCounter) {
    settling.wait(cx, |_| 0).unwrap();
    WorkBudget::discrete("Navigate without a window")
        .allow_draws(0, "The navigation model has no window")
        .check(&work.take())
        .unwrap();
}

#[gpui::test]
fn listener_gets_requests(cx: &mut TestAppContext) {
    let (settling, work) = work_checks(cx);
    let requests = HeldRequests::default();
    let log = Rc::new(RefCell::new(Vec::new()));
    let listening = cx.update(|cx| {
        let log = log.clone();
        let listening = requests.listen(move |value, _| log.borrow_mut().push(*value), cx);
        requests.send(1, cx);
        requests.send(2, cx);
        listening
    });
    settle(cx, &settling, &work);
    assert_eq!(*log.borrow(), [1, 2]);
    drop(listening);
}

#[gpui::test]
fn waiting_request_goes_to_next_listener_once(cx: &mut TestAppContext) {
    let (settling, work) = work_checks(cx);
    let requests = HeldRequests::default();
    let first_log = Rc::new(RefCell::new(Vec::new()));
    let next_log = Rc::new(RefCell::new(Vec::new()));
    let (first, next) = cx.update(|cx| {
        requests.send(1, cx);
        requests.send(2, cx);
        let first = first_log.clone();
        let next = next_log.clone();
        let first = requests.listen(move |value, _| first.borrow_mut().push(*value), cx);
        let next = requests.listen(move |value, _| next.borrow_mut().push(*value), cx);
        requests.send(1, cx);
        (first, next)
    });
    settle(cx, &settling, &work);
    assert_eq!(*first_log.borrow(), [2, 1]);
    assert_eq!(*next_log.borrow(), [1]);
    drop((first, next));
}

#[gpui::test]
fn request_after_listener_stops_waits(cx: &mut TestAppContext) {
    let (settling, work) = work_checks(cx);
    let requests = HeldRequests::default();
    let log = Rc::new(RefCell::new(Vec::new()));
    let listening = cx.update(|cx| {
        drop(requests.listen(|_, _| panic!("The listener stopped"), cx));
        requests.send(2, cx);
        let log = log.clone();
        requests.listen(move |value, _| log.borrow_mut().push(*value), cx)
    });
    settle(cx, &settling, &work);
    assert_eq!(*log.borrow(), [2]);
    drop(listening);
}

#[gpui::test]
fn refresh_state_is_per_root(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.set_watched_folder_refreshing(b"/music/first".to_vec(), true, cx);
        ui.set_watched_folder_refreshing(b"/music/second".to_vec(), true, cx);
        ui.set_watched_folder_refreshing(b"/music/first".to_vec(), false, cx);
        assert!(!ui.is_watched_folder_refreshing(b"/music/first"));
        assert!(ui.is_watched_folder_refreshing(b"/music/second"));
    });
}

#[gpui::test]
fn opens_with_its_tracks(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        let request = SheetRequest::NewPlaylist {
            source: Some(BridgeTrackList::Release),
            tracks: vec!["track-a".into(), "track-b".into()],
        };
        assert!(ui.sheets().is_empty());
        let id = ui.present_sheet(request.clone(), cx);
        assert_eq!(ui.sheets()[0].request, request);
        ui.dismiss_sheet(id, cx);
        assert!(ui.sheets().is_empty());
    });
}

#[gpui::test]
fn opening_a_playlist_shows_it_in_the_pane(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_playlist("playlist-a".into(), cx);
        assert_eq!(ui.side_pane(), (true, SidePaneTab::Playlists));
        assert_eq!(ui.open_playlist_id(), Some("playlist-a"));
    });
}

#[gpui::test]
fn the_open_playlist_outlives_tabs_and_closing(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_playlist("playlist-a".into(), cx);
        ui.select_side_pane_tab(SidePaneTab::Queue, cx);
        ui.set_side_pane_presented(false, cx);
        ui.open_side_pane(SidePaneTab::Playlists, cx);
        assert_eq!(ui.open_playlist_id(), Some("playlist-a"));
    });
}

#[gpui::test]
fn deleting_the_open_playlist_goes_back_to_the_list(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_playlist("playlist-a".into(), cx);
        ui.playlist_deleted("playlist-b", cx);
        assert_eq!(ui.open_playlist_id(), Some("playlist-a"));
        ui.playlist_deleted("playlist-a", cx);
        assert_eq!(ui.open_playlist_id(), None);
        assert_eq!(ui.side_pane(), (true, SidePaneTab::Playlists));
    });
}

#[gpui::test]
fn history_keeps_its_choice(cx: &mut TestAppContext) {
    let ui = new_store(cx);
    ui.update(cx, |ui, cx| {
        ui.open_side_pane(SidePaneTab::History, cx);
        ui.show_history(Some("person-a".into()), cx);
        ui.select_side_pane_tab(SidePaneTab::Queue, cx);
        ui.select_side_pane_tab(SidePaneTab::History, cx);
        assert_eq!(ui.history_person(), Some("person-a"));
        ui.show_history(None, cx);
        assert_eq!(ui.history_person(), None);
    });
}
