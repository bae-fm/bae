//! The app's main window over a fake library of forty albums and two playlists, which the
//! interaction tests drive as a person does.

use std::sync::Arc;

use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    BridgeAlbumsList, BridgeAlbumsListRows, BridgeCanCreatePlaylist, BridgeCountLabel,
    BridgePlayOutcome, BridgePlaylistCard, BridgePlaylistCover, BridgePlaylistListRow,
    BridgeSharing, BridgeStorageSelection,
};
use bae_gpui_fake_core::{FakeAlbumBrowse, FakeBridgeHost, FakeLibrary};
use bae_gpui_work_budgets::{open_main_window_menu, WorkBudget};
use gpui::{px, size, Modifiers, Pixels, Point, Size};

use crate::grid_fixture::Albums;

/// The window's size, which shows the grid, the bar and the side pane beside each other.
const WINDOW_SIZE: Size<Pixels> = size(px(1100.), px(700.));

/// The title of the first album the grid draws, in the order it opens in.
pub(super) const FIRST_ALBUM: &str = "Album 1";

/// The name of the person's own playlist.
pub(super) const PLAYLIST: &str = "Night Drive";

fn playlist(id: &str, name: &str) -> BridgePlaylistCard {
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
    let mut host = FakeBridgeHost::empty_device();
    let mut library = FakeLibrary::new("library-1");
    let (rows, sections) = Albums::flat(40).listed();
    let listed = move |list| match list {
        BridgeAlbumsList::AlbumGrid { .. } => rows(list),
        BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
        BridgeAlbumsList::Composers { .. } => BridgeAlbumsListRows::Composers { rows: Vec::new() },
    };
    library.browse = FakeAlbumBrowse::new(host.line.clone(), listed, sections);
    library.playlists.line = host.line.clone();
    library.playlists.rows =
        vec![BridgePlaylistListRow { playlist: playlist("night-drive", PLAYLIST), yours: true }];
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
    let mut app = FakeApp::open(host).await;
    app.window.resize(WINDOW_SIZE);
    app.window.visual.update(|window, _| window.activate_window());
    app.settle().unwrap();
    app
}

/// The arguments of each call of `name` that the app made.
pub(super) fn called(app: &FakeApp, name: &str) -> Vec<String> {
    let calls = app.host.line.calls().into_iter();
    calls.filter(|call| call.name == name).map(|call| call.arguments).collect()
}

/// Draws the window again, so that the words of its cached views are recorded.
fn redraw(app: &mut FakeApp) {
    app.window.visual.update(|window, _| window.refresh());
    app.settle().unwrap();
}

/// Whether the window paints `words`.
pub(super) fn paints(app: &mut FakeApp, words: &str) -> bool {
    redraw(app);
    app.window.painted_words().iter().any(|painted| painted == words)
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
    redraw(app);
    let painted = app.window.painted_elements();
    let found = painted.iter().rev().find(|(_, said, _)| said == label);
    let said: Vec<_> = painted.iter().map(|(_, said, _)| said).collect();
    found.unwrap_or_else(|| panic!("nothing says {label}: {said:?}")).2.center()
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
