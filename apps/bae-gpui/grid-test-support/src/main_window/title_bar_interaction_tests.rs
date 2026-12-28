//! Spec, §2.1 *Browsing* and *The person's menu*, and §6.4 *The Activity button*: what a person
//! does on the title bar and the menu bar of the main window.

use bae_gpui_app_host::FakeApp;
use bae_gpui_bae_kit::{
    BridgeActivityRing, BridgeSyncIndicator, BridgeTransferBatch, BridgeUploadQueueActivity,
};
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_fixtures::settings::sync_page::dropbox_location;
use bae_gpui_work_budgets::{
    add_device_from_person_menu, artists_from_view_menu, companion_opens,
    done_on_add_device_from_person_menu, full_width_from_view_menu, open_activity_from_title_bar,
    open_main_window_menu, playlists_from_person_menu, show_section, shuffle_from_playback_menu,
    storage_manager_opens_from_main_window, toggle_queue_from_view_menu,
};
use gpui::{px, size, Pixels, TestAppContext};

use super::app_stage::{at, cards, choose, click, open, paints, FIRST_ALBUM, PLAYLIST};

/// Clicks `tab`, which shows its section.
fn show(app: &mut FakeApp, tab: &'static str) {
    app.interaction(show_section(), |window| window.click(tab));
}

#[gpui::test]
async fn import_tab_shows_import(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    assert!(paints(&mut app, FIRST_ALBUM));
    show(&mut app, "section-tab-importing");
    assert!(!paints(&mut app, FIRST_ALBUM));
    app.finish();
}

#[gpui::test]
async fn library_tab_shows_the_albums(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    show(&mut app, "section-tab-importing");
    show(&mut app, "section-tab-library");
    assert!(paints(&mut app, FIRST_ALBUM));
    app.finish();
}

#[gpui::test]
async fn playlists_in_the_persons_menu_opens_the_list(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    app.interaction(open_main_window_menu(), |window| window.click("avatar-button"));
    let line = at(&mut app, "Playlists");
    app.interaction(playlists_from_person_menu(), |window| click(window, line));
    assert!(paints(&mut app, PLAYLIST));
    app.finish();
}

#[gpui::test]
async fn done_on_add_device_ends_the_pairing(_cx: &mut TestAppContext) {
    let instruction = "Scan or enter the code on the new device.";
    let mut app = open(|_| {}).await;
    app.host.opened_settings().sync().set_connected(dropbox_location(), None);
    app.settle().unwrap();
    app.interaction(open_main_window_menu(), |window| window.click("avatar-button"));
    let line = at(&mut app, "Add device…");
    app.interaction(add_device_from_person_menu(), |window| click(window, line));
    assert!(paints(&mut app, instruction));

    app.interaction(done_on_add_device_from_person_menu(), |window| {
        window.click("add-device-done");
    });

    assert_eq!(app.host.line.arguments("end_add_device"), ["1"]);
    assert!(!paints(&mut app, instruction));
    app.finish();
}

/// The app's main window while a transfer uploads, which shows the Activity button.
async fn open_uploading() -> FakeApp {
    let app = open(|_| {}).await;
    let sync = app.host.opened_settings().sync();
    sync.indicator.owe(Ok(BridgeSyncIndicator {
        ring: Some(BridgeActivityRing::Turns),
        held: false,
        metadata_waiting: false,
        failure: None,
        full_disk: None,
    }));
    sync.uploading.owe(Ok(Some(BridgeUploadQueueActivity {
        batch: BridgeTransferBatch { done: 1, total: 2 },
        wait: None,
        paused: false,
    })));
    app.settle().unwrap();
    app
}

#[gpui::test]
async fn activity_button_shows_the_transfers(_cx: &mut TestAppContext) {
    let mut app = open_uploading().await;
    app.interaction(open_activity_from_title_bar(), |window| window.click("activity-button"));
    assert!(paints(&mut app, "Uploading"));
    assert!(paints(&mut app, "Open storage manager"));
    app.finish();
}

#[gpui::test]
async fn open_storage_manager_in_activity_opens_its_window(_cx: &mut TestAppContext) {
    let mut app = open_uploading().await;
    app.interaction(open_activity_from_title_bar(), |window| window.click("activity-button"));
    let link = at(&mut app, "Open storage manager");
    let budget = storage_manager_opens_from_main_window("Press Open storage manager");
    app.counted(budget, |app| click(&mut app.window, link));
    assert_eq!(app.cx.windows().len(), 2);
    app.finish();
}

#[gpui::test]
async fn settings_in_the_persons_menu_opens_the_settings_window(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    app.interaction(open_main_window_menu(), |window| window.click("avatar-button"));
    let line = at(&mut app, "Settings…");
    app.counted(companion_opens("Choose Settings in the person's menu"), |app| {
        click(&mut app.window, line)
    });
    assert_eq!(app.cx.windows().len(), 2);
    app.finish();
}

#[gpui::test]
async fn toggle_queue_opens_the_queue(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    choose(&mut app, "View", "Toggle queue", toggle_queue_from_view_menu());
    assert!(paints(&mut app, "No tracks in the queue"));
    app.finish();
}

/// Where the last card of the grid's first row ends.
fn first_row_end(app: &mut FakeApp) -> Pixels {
    let cards = cards(app);
    let top = cards.iter().map(|card| card.top()).min().expect("the grid draws cards");
    let first_row = cards.iter().filter(|card| card.top() == top);
    first_row.map(|card| card.right()).max().expect("the first row has cards")
}

#[gpui::test]
async fn full_width_library_widens_the_albums(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    app.window.resize(size(px(1900.), px(900.)));
    app.settle().unwrap();
    let capped = at(&mut app, FIRST_ALBUM).x;
    let row_end = first_row_end(&mut app);
    choose(&mut app, "View", "Full-width library", full_width_from_view_menu());
    assert_eq!(app.host.line.arguments("set_library_full_width"), ["true"]);
    assert!(at(&mut app, FIRST_ALBUM).x < capped);
    assert!(first_row_end(&mut app) > row_end);

    // The line now has its mark, and choosing it again clears the mark.
    app.window.activate_accessibility();
    app.settle().unwrap();
    let view = at(&mut app, "View");
    let open_view = || {
        open_main_window_menu()
            .allow_draws(3, "GPUI draws the press, the release and the accessibility tree")
    };
    app.interaction(open_view(), |window| click(window, view));
    assert!(full_width_line_is_marked(&mut app));
    let line = at(&mut app, "Full-width library");
    let calls = app.host.line.calls().len();
    app.interaction(full_width_from_view_menu(), |window| click(window, line));
    // The narrower grid reports the cards it shows, and the config read pulls its next
    // answer once the write's has arrived.
    assert_eq!(
        app.host.line.calls().split_off(calls),
        [
            RecordedCall::new("set_library_full_width", "false"),
            RecordedCall::new("albums_list_view.set_visible", "0, 9"),
            RecordedCall::new("subscribe_config.next", ""),
        ]
    );
    assert_eq!(at(&mut app, FIRST_ALBUM).x, capped);
    assert_eq!(first_row_end(&mut app), row_end);

    app.interaction(open_view(), |window| click(window, view));
    assert!(!full_width_line_is_marked(&mut app));
    app.finish();
}

/// Whether a screen reader hears the open View menu's *Full-width library* as marked.
fn full_width_line_is_marked(app: &mut FakeApp) -> bool {
    let line = app.window.accessible_node("MenuItemRadio", "Full-width library");
    match line["aria"]["toggled"].as_str() {
        Some("True") => true,
        Some("False") => false,
        _ => panic!("the line has no mark: {line}"),
    }
}

#[gpui::test]
async fn artists_in_the_view_menu_shows_them(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    choose(&mut app, "View", "Artists", artists_from_view_menu());
    assert!(!paints(&mut app, FIRST_ALBUM));
    // The fake library credits no artist, which is what its artists view says.
    assert!(paints(&mut app, "No artist credits in your library"));
    app.finish();
}

#[gpui::test]
async fn shuffle_library_plays_shuffled(_cx: &mut TestAppContext) {
    let mut app = open(|_| {}).await;
    let before = app.window.painted_words();
    let calls = app.host.line.calls().len();
    choose(&mut app, "Playback", "Shuffle library", shuffle_from_playback_menu());
    assert_eq!(
        app.host.line.calls().split_off(calls),
        [RecordedCall::new("play_library_shuffled", "")]
    );
    assert_eq!(
        app.window.painted_words(),
        before,
        "the menu closes and leaves the window as it was"
    );
    app.finish();
}
