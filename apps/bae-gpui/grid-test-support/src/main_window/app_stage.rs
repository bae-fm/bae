//! The app's main window over a fake library of forty albums and two playlists, which the
//! interaction tests drive as a person does.

use std::sync::Arc;

use bae_gpui_app_host::{release_gallery::RELEASE, FakeApp};
use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeAlbumsList, BridgeAlbumsListRows, BridgeCanCreatePlaylist,
    BridgeCountLabel, BridgeNowPlayingDisplay, BridgeNowPlayingTrack, BridgePlayOutcome,
    BridgePlaybackPauseReason, BridgePlaybackValueState, BridgePlaylistCard, BridgePlaylistCover,
    BridgePlaylistListRow, BridgeSharing, BridgeStorageSelection,
};
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::{fake_current_track, FakeAlbumBrowse, FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::{open_main_window_menu, WorkBudget};
use gpui::{px, size, Bounds, Modifiers, MouseButton, Pixels, Point, Size};

use crate::{
    album_page::stage::{owe_album_page, page},
    grid_fixture::Albums,
};

/// The window's size, which shows the grid, the bar and the side pane beside each other.
const WINDOW_SIZE: Size<Pixels> = size(px(1100.), px(700.));

/// The window's size for an album's page, whose card's row and tracks show together.
pub(super) const PAGE_WINDOW_SIZE: Size<Pixels> = size(px(1100.), px(1400.));

/// How many albums the library has.
pub(super) const ALBUMS: usize = 40;

/// The title of the first album the grid draws, in the order it opens in.
pub(super) const FIRST_ALBUM: &str = "Album 1";

/// The name of the person's own playlist.
pub(super) const PLAYLIST: &str = "Night Drive";

/// The id of the person's own playlist.
pub(super) const PLAYLIST_ID: &str = "night-drive";

pub(super) fn playlist(id: &str, name: &str) -> BridgePlaylistCard {
    BridgePlaylistCard {
        id: id.into(),
        name: name.into(),
        sharing: BridgeSharing::Private,
        track_count: BridgeCountLabel { key: "core.library.track_count".into(), count: 3 },
        cover: BridgePlaylistCover::Single { cover: None },
    }
}

/// The app with its main window showing a library that `script` has filled.
pub(super) async fn open(script: impl FnOnce(&mut FakeLibrary)) -> FakeApp {
    open_beside(Vec::new(), script).await
}

/// [`open`] on a computer that also has `others`, which the person can switch to.
pub(super) async fn open_beside(
    others: Vec<FakeLibrary>,
    script: impl FnOnce(&mut FakeLibrary),
) -> FakeApp {
    open_library("en-US", others, script).await
}

/// [`open`] on a computer whose language is `language`.
pub(super) async fn open_in(
    language: &'static str,
    script: impl FnOnce(&mut FakeLibrary),
) -> FakeApp {
    open_library(language, Vec::new(), script).await
}

async fn open_library(
    language: &'static str,
    others: Vec<FakeLibrary>,
    script: impl FnOnce(&mut FakeLibrary),
) -> FakeApp {
    let mut host = FakeBridgeHost::empty_device();
    let mut library = FakeLibrary::new("library-1");
    let (rows, sections) = Albums::flat(ALBUMS).listed();
    let listed = move |list| match list {
        BridgeAlbumsList::AlbumGrid { .. } => rows(list),
        BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
        BridgeAlbumsList::Composers { .. } => BridgeAlbumsListRows::Composers { rows: Vec::new() },
    };
    library.browse = FakeAlbumBrowse::new(host.line.clone(), listed, sections);
    library.playlists.line = host.line.clone();
    library.playlists.rows =
        vec![BridgePlaylistListRow { playlist: playlist(PLAYLIST_ID, PLAYLIST), yours: true }];
    library.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
    library.play = Some(Ok(BridgePlayOutcome::Playing));
    // The Storage Manager asks what its first, empty selection holds.
    library.storage = Some(Arc::new(|storage| {
        storage.selections =
            Some(Arc::new(|ids| BridgeStorageSelection { asked: ids.to_vec(), held: None }));
    }));
    script(&mut library);
    host.libraries = vec![Arc::new(library)];
    host.libraries.extend(others.into_iter().map(Arc::new));
    let mut app = FakeApp::open_in(host, language).await;
    app.window.resize(WINDOW_SIZE);
    app.window.visual.update(|window, _| window.activate_window());
    app.settle().unwrap();
    app
}

/// How a test waits for the app to take what it asked for.
pub(super) type Wait = fn(&mut FakeApp);

/// Waits for the app to settle.
pub(super) fn settle(app: &mut FakeApp) {
    app.settle().unwrap();
}

/// Runs the app until it waits, handing on each answer but a held call's. A test that holds a
/// call waits this way, as the app does not settle then.
pub(super) fn run_while_held(app: &mut FakeApp) {
    let line = app.host.line.clone();
    line.drawn_at_each_answer(|| app.window.visual.run_until_parked());
}

/// Clicks the control `id` and waits for the app.
pub(super) fn press(app: &mut FakeApp, id: &'static str, wait: Wait) {
    app.window.click(id);
    wait(app);
}

/// Draws the window again, so that the words of its cached views are recorded.
pub(super) fn redraw(app: &mut FakeApp) {
    redraw_waiting(app, settle);
}

fn redraw_waiting(app: &mut FakeApp, wait: Wait) {
    app.window.visual.update(|window, _| window.refresh());
    wait(app);
}

/// How many times the window paints `words`.
pub(super) fn times_painted(app: &mut FakeApp, words: &str) -> usize {
    redraw(app);
    app.window.painted_words().iter().filter(|painted| *painted == words).count()
}

/// Whether the window paints `words`.
pub(super) fn paints(app: &mut FakeApp, words: &str) -> bool {
    times_painted(app, words) > 0
}

/// Whether an element of the window, such as an alert's title, says `label`.
pub(super) fn says(app: &mut FakeApp, label: &str) -> bool {
    redraw(app);
    // An alert keeps the last words of a title together with a no-break space.
    let painted = app.window.painted_elements();
    painted.iter().any(|(_, said, _)| said.replace('\u{a0}', " ") == label)
}

/// Where the topmost element that says `label` stands.
pub(super) fn at(app: &mut FakeApp, label: &str) -> Point<Pixels> {
    bounds_of(app, label).center()
}

/// The bounds of the topmost element that says `label`.
pub(super) fn bounds_of(app: &mut FakeApp, label: &str) -> Bounds<Pixels> {
    bounds_of_waiting(app, label, settle)
}

fn bounds_of_waiting(app: &mut FakeApp, label: &str, wait: Wait) -> Bounds<Pixels> {
    redraw_waiting(app, wait);
    let painted = app.window.painted_elements();
    let found = painted.iter().rev().find(|(_, said, _)| said == label);
    let said: Vec<_> = painted.iter().map(|(_, said, _)| said).collect();
    found.unwrap_or_else(|| panic!("nothing says {label}: {said:?}")).2
}

/// Where the grid draws the card of album `number`, while it draws one.
pub(super) fn card(app: &mut FakeApp, number: usize) -> Option<Bounds<Pixels>> {
    // A selector is a string that lives as long as the test.
    let id = Box::leak(format!("album-card-album-{number}-").into_boxed_str());
    app.window.visual.debug_bounds(id)
}

/// Where each card the grid draws stands.
pub(super) fn cards(app: &mut FakeApp) -> Vec<Bounds<Pixels>> {
    redraw(app);
    (1..=ALBUMS).filter_map(|number| card(app, number)).collect()
}

/// Clicks at `position` as a person does.
pub(super) fn click(app: &mut bae_gpui_app_test_support::HarnessWindow, position: Point<Pixels>) {
    app.visual.simulate_click(position, Modifiers::none());
}

/// Opens the menu that says `menu` in the menu bar and chooses its `line`.
pub(super) fn choose(app: &mut FakeApp, menu: &str, line: &str, budget: WorkBudget) {
    let title = at(app, menu);
    app.interaction(open_main_window_menu(), |window| click(window, title));
    let line = at(app, line);
    app.interaction(budget, |window| click(window, line));
}

/// Clicks at `position` with the right button, which opens the menu of what is there.
pub(super) fn right_click(
    app: &mut bae_gpui_app_test_support::HarnessWindow,
    position: Point<Pixels>,
) {
    app.visual.simulate_mouse_down(position, MouseButton::Right, Modifiers::none());
    app.visual.simulate_mouse_up(position, MouseButton::Right, Modifiers::none());
}

/// Answers the open library's reads of the album page that `request` asks for with `page`.
pub(super) fn answer_album_page(
    app: &mut FakeApp,
    request: &BridgeAlbumDetailRequest,
    page: &AlbumDetail,
) {
    owe_album_page(&app.host.opened_library(), request, page);
    app.settle().unwrap();
}

/// Makes the window tall, opens the page of the grid's first album and answers its reads with
/// `page`. The page opens its reads on the click, and the app settles once they are answered.
pub(super) fn open_first_album(app: &mut FakeApp, page: &AlbumDetail) {
    open_first_album_waiting(app, page, settle);
}

fn open_first_album_waiting(app: &mut FakeApp, page: &AlbumDetail, wait: Wait) {
    app.window.resize(PAGE_WINDOW_SIZE);
    wait(app);
    let card = bounds_of_waiting(app, FIRST_ALBUM, wait).center();
    click(&mut app.window, card);
    let request = BridgeAlbumDetailRequest {
        album_id: "album-1".into(),
        chosen_release_id: None,
        track_id: None,
    };
    owe_album_page(&app.host.opened_library(), &request, page);
    wait(app);
}

/// Opens the release editor from the page of the grid's first album, whose release is
/// [`RELEASE`], the one the fake library's editor opens on.
pub(super) fn open_release_editor(app: &mut FakeApp) {
    open_release_editor_waiting(app, settle);
}

/// [`open_release_editor`] for a test that says how to `wait` for the app.
pub(super) fn open_release_editor_waiting(app: &mut FakeApp, wait: Wait) {
    open_first_album_waiting(app, &page(1, &[RELEASE], RELEASE), wait);
    app.window.click("album-header-options");
    wait(app);
    let edit = bounds_of_waiting(app, "Edit…", wait).center();
    click(&mut app.window, edit);
    wait(app);
}

/// The track `id` titled `title`, of the first album, as core says it plays.
pub(super) fn current_track(id: &str, title: &str) -> BridgeNowPlayingTrack {
    let mut track = fake_current_track(id);
    let BridgeNowPlayingDisplay::Library { track: listed } = &mut track.display else {
        unreachable!("the fake's current track is one of the library's");
    };
    listed.display.title = title.into();
    track
}

/// Core saying that the track `id` titled `title`, of the first album, is paused by the person.
pub(super) fn paused_on(id: &str, title: &str) -> BridgePlaybackValueState {
    let track = current_track(id, title);
    BridgePlaybackValueState::Paused { track, reason: BridgePlaybackPauseReason::Manual }
}
