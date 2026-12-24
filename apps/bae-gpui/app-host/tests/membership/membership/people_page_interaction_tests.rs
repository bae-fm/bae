use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fixtures::settings::devices::{library, library_with_removed_devices, people};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Page;

#[gpui::test]
async fn removed_devices_opens_the_list(_cx: &mut TestAppContext) {
    let mut page = Page::open_on(library_with_removed_devices()).await;
    let reads = page.app.host.line.calls().len();

    let budget = WorkBudget::discrete("removed_devices_opens_the_list");
    page.interaction(budget, |window| window.click("devices-removed"));

    let texts = page.texts();
    for text in ["Old phone", "Removed", "Old laptop", "Replaced"] {
        assert!(texts.contains(&text.to_string()), "{texts:?}");
    }
    assert_eq!(page.app.host.line.calls().len(), reads);
    page.read_aloud();
    let node = page.window.accessible_node("Button", "Removed devices (2)");
    assert_eq!(node["aria"]["expanded"], true);
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn add_device_shows_the_pairing(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;

    let budget = WorkBudget::discrete("add_device_shows_the_pairing")
        .allow_draws(5, "the press, the release, the sheet, the pairing and its status");
    page.interaction(budget, |window| window.click("devices-add"));

    assert_eq!(page.calls("add_device").len(), 1);
    assert_eq!(page.calls("follow_add_device"), ["1"]);
    let texts = page.texts();
    assert!(texts.contains(&"Add a device".to_string()), "{texts:?}");
    assert!(texts.contains(&"Scan or enter the code on the new device.".to_string()), "{texts:?}");
    page.read_aloud();
    page.window.accessible_node("Dialog", "Add a device");
    page.window.accessible_node("Button", "Copy code");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn this_computer_is_first_and_has_no_removal(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;

    let texts = page.texts();
    let place = |text: &str| texts.iter().position(|painted| painted == text).expect(text);
    assert!(place("Laptop") < place("This computer"), "{texts:?}");
    assert!(place("This computer") < place("Phone"), "{texts:?}");
    assert!(page.window.visual.debug_bounds("device-more-1").is_none());
    page.read_aloud();
    let named: Vec<String> = page
        .window
        .read_aria()
        .iter()
        .filter(|aria| aria["role"] == "Button" || aria["role"] == "MenuButton")
        .filter_map(|aria| aria["label"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(named, ["Back to People and devices", "More", "Add device…"]);
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_failed_read_shows_in_place_of_the_devices(_cx: &mut TestAppContext) {
    let library = library();
    library
        .set_members(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure")));
    let mut page = Page::open_on(library).await;

    let texts = page.texts();
    assert!(texts.contains(&"Retry".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Add device…".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_failed_read_leaves_once_the_people_are_read(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.open
        .library
        .set_members(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "Fixture failure")));
    page.settle();
    let texts = page.texts();
    assert!(texts.contains(&"Retry".to_string()), "{texts:?}");

    page.open.library.set_members(Ok(people(&[])));
    page.settle();

    let texts = page.texts();
    assert!(!texts.contains(&"Retry".to_string()), "{texts:?}");
    assert!(texts.contains(&"Phone".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}
