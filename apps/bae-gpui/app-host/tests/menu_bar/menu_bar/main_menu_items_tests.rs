//! The menus the bar lists: their order, each one's commands, and the keys of bae's commands.

use bae_gpui_bae_kit::BridgePlaybackPauseReason::Manual;
use bae_gpui_bae_kit::BridgePlaybackValueState;
use bae_gpui_fake_core::{fake_current_track, FakeBridgeHost, FakeLibrary, RecordedCall};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{handlers, library, open_menu_bar, Handled, MenuWindow};
use crate::FakeApp;

/// The lines of each menu that is open, a submenu's after the menu that opened it.
fn open_menus(menu: &mut MenuWindow) -> Vec<Vec<String>> {
    let nodes = menu.input.read_in_order();
    let menus = nodes.iter().filter(|node| node["aria"]["role"] == "Menu");
    menus.map(|node| menu.input.menu_lines_below(node)).collect()
}

/// The app with a menu window that a screen reader reads.
async fn opened() -> (FakeApp, MenuWindow) {
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library())).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    menu.input.activate_accessibility();
    app.settle().unwrap();
    (app, menu)
}

fn open(app: &mut FakeApp, menu: &mut MenuWindow, title: &'static str) {
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| menu.input.click(title));
}

/// The menu at `title` lists `lines`.
async fn lists(title: &'static str, lines: &[&str]) {
    let (mut app, mut menu) = opened().await;
    open(&mut app, &mut menu, title);
    assert_eq!(open_menus(&mut menu), [lines]);
    app.finish();
}

/// The submenu that the line starting with `words` of the menu at `title` opens lists `lines`.
async fn submenu_lists(title: &'static str, words: &str, lines: &[&str]) {
    let (mut app, mut menu) = opened().await;
    open(&mut app, &mut menu, title);
    menu.input.type_text(words);
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Open a submenu"), |_| menu.input.shortcut("right"));
    assert_eq!(open_menus(&mut menu)[1], lines);
    app.finish();
}

#[gpui::test]
async fn standard_menus(_cx: &mut TestAppContext) {
    let (mut app, mut menu) = opened().await;
    let titles: Vec<_> = menu
        .input
        .read_aria()
        .into_iter()
        .filter(|aria| aria["role"] == "MenuItem")
        .map(|aria| aria["label"].as_str().expect("a title has a name").to_owned())
        .collect();
    assert_eq!(titles, ["bae", "File", "Edit", "View", "Playback", "Window", "Help"]);
    // *Window* lists the app's open windows.
    open(&mut app, &mut menu, "menu-title-5");
    assert_eq!(open_menus(&mut menu), [["Minimize", "Maximize", "bae", "Menu"]]);
    app.finish();
}

mod menu_actions {
    use super::*;

    #[gpui::test]
    async fn bae(_cx: &mut TestAppContext) {
        lists("menu-title-0", &["Check for updates…", "Settings…", "Quit bae"]).await;
    }

    #[gpui::test]
    async fn file(_cx: &mut TestAppContext) {
        let lines = [
            "New library…",
            "Scan code…",
            "Enter code…",
            "Open library",
            "Import folder…",
            "Rename library…",
            "Sync now",
            "Open library folder",
            "Copy library ID",
            "Close library",
            "Close",
        ];
        lists("menu-title-1", &lines).await;
    }

    #[gpui::test]
    async fn open_library(_cx: &mut TestAppContext) {
        let lines = ["Library", "Previous library", "Next library"];
        submenu_lists("menu-title-1", "open", &lines).await;
    }

    #[gpui::test]
    async fn edit(_cx: &mut TestAppContext) {
        let lines = [
            "Undo",
            "Redo",
            "Cut",
            "Copy",
            "Paste",
            "Paste and match style",
            "Delete",
            "Select all",
        ];
        lists("menu-title-2", &lines).await;
    }

    #[gpui::test]
    async fn view(_cx: &mut TestAppContext) {
        let lines = [
            "Library",
            "Import",
            "Storage manager",
            "Albums",
            "Artists",
            "Composers",
            "Full-width library",
            "Search",
            "Go to Now Playing",
            "Toggle queue",
            "Enter full screen",
        ];
        lists("menu-title-3", &lines).await;
    }

    #[gpui::test]
    async fn playback(_cx: &mut TestAppContext) {
        let lines = [
            "Play / pause",
            "Next track",
            "Previous track",
            "Mute",
            "Cycle repeat mode",
            "Repeat",
            "Pause between sides and discs",
            "Restore on launch",
            "Shuffle library",
        ];
        lists("menu-title-4", &lines).await;
    }

    #[gpui::test]
    async fn repeat(_cx: &mut TestAppContext) {
        submenu_lists("menu-title-4", "repeat", &["Off", "All", "One"]).await;
    }

    #[gpui::test]
    async fn help(_cx: &mut TestAppContext) {
        lists("menu-title-6", &["About bae"]).await;
    }
}

/// The app over `library` after the menu at `title` showed a line with `keys` and closed.
async fn keys_shown(
    library: FakeLibrary,
    handled: &Handled,
    title: &'static str,
    keys: &str,
) -> (FakeApp, MenuWindow) {
    let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(handled)).await;
    open(&mut app, &mut menu, title);
    assert!(menu.input.painted_words().iter().any(|words| words == keys), "{keys}");
    menu.input.shortcut("escape");
    app.settle().unwrap();
    (app, menu)
}

mod key_equivalents {
    use super::*;

    #[gpui::test]
    async fn play_pause(_cx: &mut TestAppContext) {
        let mut library = library();
        let track = fake_current_track("track-1");
        library.playback = BridgePlaybackValueState::Paused { track, reason: Manual };
        let handled = Handled::default();
        let (mut app, mut menu) = keys_shown(library, &handled, "menu-title-4", "Space").await;
        let before = app.host.line.calls().len();
        app.counted(WorkBudget::discrete("Press Space"), |_| menu.input.shortcut("space"));
        assert_eq!(app.host.line.calls().split_off(before), [RecordedCall::new("resume", "")]);
        app.finish();
    }

    #[gpui::test]
    async fn search(_cx: &mut TestAppContext) {
        let handled = Handled::default();
        let (mut app, mut menu) = keys_shown(library(), &handled, "menu-title-3", "/").await;
        app.counted(WorkBudget::discrete("Press slash"), |_| menu.input.shortcut("/"));
        assert_eq!(*handled.borrow(), ["Search"]);
        app.finish();
    }

    #[gpui::test]
    async fn close_library(_cx: &mut TestAppContext) {
        let handled = Handled::default();
        let shown = keys_shown(library(), &handled, "menu-title-1", "Ctrl+Shift+W");
        let (mut app, mut menu) = shown.await;
        app.counted(WorkBudget::discrete("Press Ctrl+Shift+W"), |_| {
            menu.input.shortcut("ctrl-shift-w")
        });
        assert_eq!(*handled.borrow(), ["CloseLibrary"]);
        app.finish();
    }

    /// Select All goes to the field that has the keys.
    #[gpui::test]
    async fn select_all(_cx: &mut TestAppContext) {
        let handled = Handled::default();
        let (mut app, mut menu) = keys_shown(library(), &handled, "menu-title-2", "Ctrl+A").await;
        menu.focus_field(&mut app);
        menu.input.type_text("Low Tide");
        app.settle().unwrap();
        app.counted(WorkBudget::discrete("Press Ctrl+A"), |_| menu.input.shortcut("ctrl-a"));
        menu.input.type_text("Slack Water");
        app.settle().unwrap();
        assert_eq!(menu.field_text(&mut app), "Slack Water");
        app.finish();
    }
}
