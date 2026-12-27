//! What a row of the sidebar opens, and what the sidebar gives the window around it.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{
    BridgeImportListItem, BridgeImportListReveal, BridgeImportedRelease, BridgeTriageImportStatus,
};
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::{
    import_list_add_discogs_key, import_list_add_folder, import_list_focus, import_list_selection,
};
use gpui::{Modifiers, MouseButton, MouseDownEvent, Pixels, Point, TestAppContext};

use super::sidebar_stage::{answered, found_releases, page, release_key, releases, SidebarStage};

#[gpui::test]
async fn a_reveal_selects_its_folder(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let answer = BridgeImportListReveal { request: request(), position: 2 };
    fixtures.reveal.set((request(), release_key(3)), vec![Ok(Some(answer))]);
    let stage = SidebarStage::open(fixtures).await;
    stage.app.cx.update(|cx| {
        stage.ui.update(cx, |ui, cx| ui.navigate_to_import_candidate(release_key(3), cx));
    });
    stage.app.settle().unwrap();
    assert_eq!(stage.selected(), [String::from_utf8(release_key(3)).unwrap()]);
    stage.finish();
}

#[gpui::test]
async fn pressing_it_opens_import_settings(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.show_empty_state();
    stage.counted(import_list_add_discogs_key(), |stage| {
        stage.click_named("Add Discogs key…");
    });
    let page = stage.settings.read_with(&stage.app.cx, |settings, _| settings.selected_page());
    assert_eq!(page, SettingsPage::Import);
    assert_eq!(*stage.asked.borrow(), ["settings"]);
    stage.finish();
}

#[gpui::test]
async fn import_folder_asks_for_a_folder(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.show_empty_state();
    assert_eq!(
        stage.window.painted_words(),
        ["Add a folder to import music from", "Import folder…", "Add Discogs key…"]
    );
    stage.counted(import_list_add_folder(), |stage| {
        stage.click_named("Import folder…");
    });
    assert_eq!(*stage.asked.borrow(), ["file panel"]);
    assert_eq!(stage.error(), None);
    stage.finish();
}

#[gpui::test]
async fn a_folder_picker_that_fails_says_so(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.picker_busy.set(true);
    stage.open_menu();
    stage.counted(import_list_add_folder(), |stage| stage.click("Add a folder…"));
    assert_eq!(*stage.asked.borrow(), ["file panel"]);
    assert_eq!(stage.error().as_deref(), Some("The file picker could not finish."));
    stage.finish();
}

#[gpui::test]
async fn the_sidebar_is_read_in_order_and_reached_by_tab(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.window.activate_accessibility();
    stage.redraw();
    let read: Vec<(String, String)> = stage
        .window
        .read_in_order()
        .iter()
        .filter_map(|node| {
            let role = node["aria"]["role"].as_str()?;
            let label = node["aria"]["label"].as_str()?;
            Some((role.to_owned(), label.split(',').next()?.to_owned()))
        })
        .collect();
    let expected = [
        ("Tab", "Found"),
        ("Tab", "Imported"),
        ("Tab", "Skipped"),
        ("SearchInput", "Filter"),
        ("Button", "Sorting"),
        ("ListItem", "Release 1"),
        ("ListItem", "Release 2"),
        ("ListItem", "Release 3"),
    ];
    assert_eq!(read, expected.map(|(role, name)| (role.to_owned(), name.to_owned())));
    // Nothing has the keyboard yet, so the first stop takes it as the window's first Tab does.
    stage.window.visual.update(|window, cx| window.focus_next(cx));
    stage.app.settle().unwrap();
    for name in ["Found, 3", "Filter", "Sorting, filtering and watched folders"] {
        assert_eq!(stage.window.focused_aria()["label"], name);
        stage.keys("tab");
    }
    stage.finish();
}

/// The list is one stop after the menu button: Tab reaches the list, or the release the person
/// picked in it, and Shift-Tab goes back from either.
#[gpui::test]
async fn tab_reaches_the_list_and_the_picked_release(_cx: &mut TestAppContext) {
    let menu = "Sorting, filtering and watched folders";
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.window.activate_accessibility();
    stage.redraw();
    stage.window.visual.update(|window, cx| window.focus_next(cx));
    stage.app.settle().unwrap();
    stage.keys("tab");
    stage.keys("tab");
    assert_eq!(stage.window.focused_aria()["label"], menu);

    stage.counted(import_list_focus("tab into the list"), |stage| stage.keys("tab"));
    assert_eq!(stage.window.focused_aria()["role"], "List");

    stage.counted(import_list_selection("pick a release from the list"), |stage| {
        stage.keys("down");
    });
    assert_eq!(stage.highlighted(), ["Release 1"]);
    assert!(focused_name(&mut stage).starts_with("Release 1"));

    stage.counted(import_list_focus("shift-tab out of the list"), |stage| {
        stage.keys("shift-tab");
    });
    assert_eq!(stage.window.focused_aria()["label"], menu);

    stage.counted(import_list_focus("tab back to the picked release"), |stage| {
        stage.keys("tab");
    });
    assert!(focused_name(&mut stage).starts_with("Release 1"));

    stage.counted(import_list_focus("tab past the list"), |stage| stage.keys("tab"));
    assert_eq!(stage.window.focused_aria()["label"], "Found, 3");
    stage.finish();
}

/// The name of what has the keyboard.
fn focused_name(stage: &mut SidebarStage) -> String {
    stage.window.focused_aria()["label"].as_str().expect("the control has a name").to_owned()
}

/// The release at `index`, imported as `album_id`.
fn imported(index: usize, album_id: &str) -> BridgeImportListItem {
    let mut item = releases(&[index]).remove(0);
    let BridgeImportListItem::Candidate { row, .. } = &mut item else {
        unreachable!("a release is a candidate");
    };
    row.import_status = Some(BridgeTriageImportStatus::Complete {
        release: BridgeImportedRelease {
            album_id: album_id.into(),
            release_id: format!("{album_id} pressing"),
        },
    });
    item
}

/// The `click_count`th press in a row of the left button at `position`.
fn press_at(position: Point<Pixels>, click_count: usize) -> MouseDownEvent {
    MouseDownEvent {
        button: MouseButton::Left,
        position,
        modifiers: Modifiers::none(),
        click_count,
        first_mouse: false,
    }
}

fn assert_asks_for_album(stage: &SidebarStage, album_id: &str) {
    let asked = stage.ui.read_with(&stage.app.cx, |ui, _| ui.album_request());
    let asked = asked.expect("the album is asked for");
    assert_eq!(asked.album_id, album_id);
    assert_eq!(asked.chosen_release_id, Some(format!("{album_id} pressing")));
}

/// A settled stage whose list shows one release, imported as `album`, and where it is painted,
/// with the first press of a double press sent.
async fn pressed_imported_release() -> (SidebarStage, Point<Pixels>) {
    let mut fixtures = found_releases();
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(page(vec![imported(1, "album")], (1, 0, 0)))]);
    let mut stage = SidebarStage::open(fixtures).await;
    let position = stage.painted("Release 1").center();
    stage.click("Release 1");
    (stage, position)
}

#[gpui::test]
async fn a_double_press_opens_an_imported_rows_album(_cx: &mut TestAppContext) {
    let (mut stage, position) = pressed_imported_release().await;
    stage.counted(answered("open an imported release's album", 0), |stage| {
        stage.window.visual.simulate_event(press_at(position, 2));
    });
    assert_asks_for_album(&stage, "album");
    stage.finish();
}

/// A release arrives above the pressed one before the second press, and the window has not
/// drawn it yet.
#[gpui::test]
async fn a_double_press_on_a_row_that_moved_opens_the_album_the_person_saw(
    _cx: &mut TestAppContext,
) {
    let (mut stage, position) = pressed_imported_release().await;
    let moved = page(vec![imported(2, "other album"), imported(1, "album")], (2, 0, 0));
    // The delivery's answers are the new count, the new rows and where the release on top sits.
    stage.counted(answered("open a moved row's album", 3), |stage| {
        stage.press_before_drawing(moved, press_at(position, 2));
    });
    assert_asks_for_album(&stage, "album");
    stage.finish();
}

/// A release arrives above a row before the press on it, and the window has not drawn it yet.
#[gpui::test]
async fn a_press_on_a_row_that_moved_selects_the_release_the_person_saw(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    let position = stage.painted("Release 1").center();
    let writes = stage.calls("import_selection.set_selected").len();
    let moved = page(releases(&[4, 1, 2, 3]), (4, 0, 0));
    // The delivery's answers are the new count, the new rows and where the release on top sits,
    // and the pick's is the selection's summary.
    stage.counted(answered("select a moved row", 4), |stage| {
        stage.press_before_drawing(moved, press_at(position, 1));
    });
    assert_eq!(
        stage.calls("import_selection.set_selected")[writes..],
        [format!("{:?}", [release_key(1)])]
    );
    assert_eq!(stage.highlighted(), ["Release 1"]);
    stage.finish();
}
