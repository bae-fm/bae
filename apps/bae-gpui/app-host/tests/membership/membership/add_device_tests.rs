use bae_gpui_bae_kit::{
    BridgeAddDeviceEnd, BridgeAddDeviceRequest, BridgeAddDeviceStatus, BridgeError,
};
use bae_gpui_bae_kit_services::LibrarySessionHandle;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::settings::people;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{settings_people::SettingsPeople, Page};

/// The status of a pairing that a new device named Tablet has asked to join.
fn waiting_for_tablet() -> BridgeAddDeviceStatus {
    let request = BridgeAddDeviceRequest::for_test("Tablet", 412_778);
    BridgeAddDeviceStatus::Waiting { request: Some(request) }
}

/// The sheet with the request of a new device that calls itself Tablet.
async fn with_a_request() -> Page {
    let mut page = Page::open().await;
    page.window.click("devices-add");
    page.settle();
    let pairing = page.open.handle.settings().personal.pairing.clone();
    pairing.deliver(waiting_for_tablet());
    page.settle();
    page
}

#[gpui::test]
async fn a_request_takes_the_place_of_the_code(_cx: &mut TestAppContext) {
    let mut page = with_a_request().await;

    let texts = page.texts();
    assert!(texts.contains(&"Tablet wants to join".to_string()), "{texts:?}");
    assert!(texts.contains(&"412 778".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Add a device".to_string()), "{texts:?}");
    page.read_aloud();
    assert_eq!(page.window.focused_aria()["label"], "Add");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn add_approves_the_device(_cx: &mut TestAppContext) {
    let mut page = with_a_request().await;

    let budget = WorkBudget::discrete("add_approves_the_device")
        .allow_draws(4, "the press, the release, the answer and the approved status");
    page.interaction(budget, |window| window.click("add-device-add"));

    assert_eq!(page.calls("approve_add_device"), ["Tablet"]);
    let texts = page.texts();
    assert!(texts.contains(&"Adding Tablet…".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn failed_read_takes_the_requests_place(_cx: &mut TestAppContext) {
    let mut page = with_a_request().await;
    let pairing = page.open.handle.settings().personal.pairing.clone();

    pairing.fail_status(BridgeError::internal("The status could not be read"));
    page.settle();

    let texts = page.texts();
    assert!(!texts.contains(&"Tablet wants to join".to_string()), "{texts:?}");
    assert!(texts.contains(&"Add a device".to_string()), "{texts:?}");
    assert!(texts.contains(&"Something went wrong.".to_string()), "{texts:?}");
    page.read_aloud();
    assert_eq!(page.window.focused_aria()["label"], "Done");

    // The status reads again.
    pairing.deliver(waiting_for_tablet());
    page.settle();

    let texts = page.texts();
    assert!(texts.contains(&"Tablet wants to join".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Something went wrong.".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn failed_read_takes_the_adding_steps_place(_cx: &mut TestAppContext) {
    let mut page = with_a_request().await;
    let pairing = page.open.handle.settings().personal.pairing.clone();
    page.window.click("add-device-add");
    page.settle();

    pairing.fail_status(BridgeError::internal("The status could not be read"));
    page.settle();

    let texts = page.texts();
    assert!(!texts.contains(&"Adding Tablet…".to_string()), "{texts:?}");
    assert!(texts.contains(&"Something went wrong.".to_string()), "{texts:?}");

    let added = BridgeAddDeviceEnd::Added { name: "Tablet".to_string() };
    pairing.deliver(BridgeAddDeviceStatus::Ended { end: added });
    page.settle();

    let texts = page.texts();
    assert!(texts.contains(&"You added Tablet".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Something went wrong.".to_string()), "{texts:?}");

    // The last step stays through a failed read.
    pairing.fail_status(BridgeError::internal("The status could not be read"));
    page.settle();

    let texts = page.texts();
    assert!(texts.contains(&"You added Tablet".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Something went wrong.".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_pairing_takes_the_codes_place(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.window.click("devices-add");
    page.settle();
    let instruction = "Scan or enter the code on the new device.".to_string();
    let texts = page.texts();
    assert!(texts.contains(&instruction), "{texts:?}");
    let pairing = page.open.handle.settings().personal.pairing.clone();

    pairing.fail_status(BridgeError::internal("The status could not be read"));
    page.settle();

    let texts = page.texts();
    assert!(!texts.contains(&instruction), "{texts:?}");
    // The sheet says why, and the page behind it shows no failure of its own.
    let failures = texts.iter().filter(|text| *text == "Something went wrong.").count();
    assert_eq!(failures, 1, "{texts:?}");
    page.read_aloud();
    assert_eq!(page.window.focused_aria()["label"], "Done");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_decline_closes_the_sheet(_cx: &mut TestAppContext) {
    let mut page = with_a_request().await;

    let budget = WorkBudget::discrete("a_decline_closes_the_sheet")
        .allow_draws(5, "the press, the release, the answer, the end and the closed sheet");
    page.interaction(budget, |window| window.click("add-device-decline"));

    assert_eq!(page.calls("decline_add_device"), ["Tablet"]);
    assert_eq!(page.calls("end_add_device"), ["1"]);
    let texts = page.texts();
    assert!(!texts.contains(&"Tablet wants to join".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn a_decline_while_an_approval_runs_sends_nothing(_cx: &mut TestAppContext) {
    let mut page = with_a_request().await;
    page.app.host.line.hold("approve_add_device");
    page.window.click("add-device-add");
    page.app.cx.run_until_parked();

    page.window.click("add-device-decline");
    page.app.cx.run_until_parked();
    page.app.host.line.release("approve_add_device");
    page.settle();

    assert_eq!(page.calls("approve_add_device"), ["Tablet"]);
    assert!(page.calls("decline_add_device").is_empty());
    let texts = page.texts();
    assert!(texts.contains(&"Adding Tablet…".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn done_ends_the_pairing(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.window.click("devices-add");
    page.settle();
    let pairing = page.open.handle.settings().personal.pairing.clone();
    pairing.fail_status(BridgeError::internal("The status could not be read"));
    page.settle();
    let texts = page.texts();
    assert!(texts.contains(&"Something went wrong.".to_string()), "{texts:?}");

    let budget = WorkBudget::discrete("done_ends_the_pairing")
        .allow_draws(4, "the press, the release, the closed sheet and the ended pairing");
    page.interaction(budget, |window| window.click("add-device-done"));

    assert_eq!(page.calls("end_add_device"), ["1"]);
    let texts = page.texts();
    assert!(!texts.contains(&"Add a device".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn escape_ends_the_pairing(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.window.click("devices-add");
    page.settle();

    let budget = WorkBudget::discrete("escape_ends_the_pairing")
        .allow_draws(3, "the key, the closed sheet and the ended pairing");
    page.interaction(budget, |window| window.shortcut("escape"));

    assert_eq!(page.calls("end_add_device"), ["1"]);
    let texts = page.texts();
    assert!(!texts.contains(&"Add a device".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn closing_the_window_ends_the_pairing(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.window.click("devices-add");
    page.settle();

    page.close_window();

    assert_eq!(page.calls("end_add_device"), ["1"]);
    page.finish();
}

#[gpui::test]
async fn a_closing_library_closes_add_a_device(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(people::library());
    // The app's own Settings window follows the open library.
    let mut settings = SettingsPeople::open_following(host).await;
    settings.click("you-devices");
    settings.click("devices-add");
    let title = "Add a device".to_string();
    let texts = settings.texts();
    assert!(texts.contains(&title), "{texts:?}");

    let app = &mut settings.app;
    app.root.update(&mut app.cx, |root, _, cx| root.close_library(cx)).unwrap();
    settings.settle();

    assert_eq!(settings.calls("end_add_device"), ["1"]);
    let texts = settings.texts();
    assert!(!texts.contains(&title), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn the_next_sheet_starts_with_the_code(_cx: &mut TestAppContext) {
    let mut page = Page::open().await;
    page.window.click("devices-add");
    page.settle();
    let pairing = page.open.handle.settings().personal.pairing.clone();
    pairing.deliver(BridgeAddDeviceStatus::Ended { end: BridgeAddDeviceEnd::Expired });
    page.settle();
    let texts = page.texts();
    assert!(texts.contains(&"This code has ended".to_string()), "{texts:?}");
    page.window.click("add-device-done");
    page.settle();

    page.window.click("devices-add");
    page.settle();

    let texts = page.texts();
    assert!(!texts.contains(&"This code has ended".to_string()), "{texts:?}");
    assert!(texts.contains(&"Copy code".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}
