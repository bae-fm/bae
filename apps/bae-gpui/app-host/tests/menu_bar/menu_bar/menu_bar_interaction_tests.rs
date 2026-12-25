//! F10 opens the bar, the arrows move across its menus and Escape gives the keys back.

use bae_gpui::{MenuCommand, MenuHandlers};
use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, TestAppContext};

use super::{handlers, open_menu_bar, Handled, MenuWindow};
use crate::FakeApp;

fn shows(menu: &mut MenuWindow, words: &str) -> bool {
    menu.input.painted_words().iter().any(|painted| painted == words)
}

#[gpui::test]
async fn menu_bar_keys_move_across_the_menus(_cx: &mut TestAppContext) {
    let handled = Handled::default();
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&handled)).await;
    menu.focus_field(&mut app);
    app.settle().unwrap();

    app.counted(WorkBudget::discrete("Open the menu bar"), |_| menu.input.shortcut("f10"));
    assert!(shows(&mut menu, "Quit bae"));
    app.counted(WorkBudget::discrete("Move to the next menu"), |_| menu.input.shortcut("right"));
    assert!(shows(&mut menu, "New library…"));
    assert!(!shows(&mut menu, "Quit bae"));
    app.counted(WorkBudget::discrete("Move to the previous menu"), |_| menu.input.shortcut("left"));
    app.counted(WorkBudget::discrete("Move to the previous menu"), |_| menu.input.shortcut("left"));
    assert!(shows(&mut menu, "About bae"), "the arrows wrap at the ends");
    app.counted(WorkBudget::discrete("Close a menu of the bar"), |_| menu.input.shortcut("escape"));
    assert!(!shows(&mut menu, "About bae"));
    // The keys are back in the field.
    menu.input.type_text("Low Tide");
    app.settle().unwrap();
    assert_eq!(menu.field_text(&mut app), "Low Tide");

    menu.input.activate_accessibility();
    menu.input.shortcut("f10");
    app.settle().unwrap();
    let tree = menu.input.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let bar = nodes
        .values()
        .find(|node| node["aria"]["role"] == "MenuBar")
        .unwrap_or_else(|| panic!("the window has a menu bar: {tree}"));
    let titles: Vec<_> = bar["children"]
        .as_array()
        .expect("the bar has titles")
        .iter()
        .map(|child| &nodes[child.as_str().expect("a node's id")]["aria"])
        .map(|aria| (aria["role"].as_str(), aria["label"].as_str(), aria["expanded"].as_bool()))
        .collect();
    let expected = ["bae", "File", "Edit", "View", "Playback", "Window", "Help"]
        .map(|title| (Some("MenuItem"), Some(title), Some(title == "bae")));
    assert_eq!(titles, expected);
    // F10 highlights the menu's first line.
    let settings = menu.input.accessible_node("MenuItemRadio", "Settings…");
    assert_eq!(settings["aria"]["selected"].as_bool(), Some(true), "{settings}");
    menu.input.shortcut("escape");
    app.settle().unwrap();
    app.finish();
}

#[gpui::test]
async fn check_for_updates_is_off_without_an_update_check(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let menu = open_menu_bar(&mut app, MenuHandlers::default()).await;

    assert!(!menu.state(&mut app, MenuCommand::CheckForUpdates).enabled);
    app.finish();
}

#[gpui::test]
async fn check_for_updates_runs_by_press_and_keyboard(_cx: &mut TestAppContext) {
    let handled = Handled::default();
    let recorded = handled.clone();
    let handlers = MenuHandlers::default().on(MenuCommand::CheckForUpdates, move |_, _| {
        recorded.borrow_mut().push("check".to_owned())
    });
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers).await;

    // F10 highlights the menu's first line.
    app.counted(WorkBudget::discrete("Open the menu bar"), |_| menu.input.shortcut("f10"));
    app.counted(WorkBudget::discrete("Choose Check for updates"), |_| menu.input.shortcut("enter"));
    assert_eq!(*handled.borrow(), ["check"]);

    app.counted(WorkBudget::discrete("Open the menu bar"), |_| menu.input.click("menu-title-0"));
    let line =
        menu.input.painted_texts().into_iter().find(|(words, _)| words == "Check for updates…");
    let line = line.expect("the menu names the command").1.center();
    app.counted(WorkBudget::discrete("Press Check for updates"), |_| {
        menu.input.visual.simulate_click(line, Modifiers::none())
    });
    assert_eq!(*handled.borrow(), ["check", "check"]);
    app.finish();
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_a_menu_of_the_bar(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, MenuHandlers::default()).await;

    screen_reader_opens_and_closes(&mut app, &mut menu.input, ("menu-title", 1usize));
    app.finish();
}

#[gpui::test]
async fn two_presses_of_a_menu_title_before_a_redraw_leave_it_open(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, MenuHandlers::default()).await;

    app.counted(WorkBudget::discrete("Press a menu title twice"), |_| {
        menu.input.click_twice_before_a_redraw("menu-title-0");
    });
    assert!(shows(&mut menu, "Quit bae"));
    app.finish();
}
