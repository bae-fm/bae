use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use bae_gpui_fixtures::settings::{
    devices::{library, library_with_removed_devices, people},
    people as household,
};
use bae_gpui_work_budgets::{retry_first_devices_read, WorkBudget};
use gpui::TestAppContext;

use super::{
    expect_centered_failure,
    settings_people::{SettingsPeople, BEN_ROW},
    Page, FAILED_READ,
};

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

    expect_centered_failure(&mut page.window, "Your devices");
    let texts = page.texts();
    assert!(!texts.contains(&"Add device…".to_string()), "{texts:?}");

    // Retry reads again, and the lists show once that read answers.
    let reads = page.calls("subscribe_members_view").len();
    let library = page.open.library.clone();
    page.interaction(retry_first_devices_read(), |window| {
        window.click("devices-failed-retry");
        window.visual.run_until_parked();
        expect_centered_failure(window, "Your devices");
        library.set_members(Ok(people(&[])));
    });

    assert_eq!(page.calls("subscribe_members_view").len(), reads + 1);
    let texts = page.texts();
    assert!(!texts.contains(&"Retry".to_string()), "{texts:?}");
    assert!(texts.contains(&"Add device…".to_string()), "{texts:?}");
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
    // The filled box over the lists, which stay.
    let texts = page.texts();
    for shown in [&format!("{FAILED_READ}."), "Retry", "Phone"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }

    page.open.library.set_members(Ok(people(&[])));
    page.settle();

    let texts = page.texts();
    assert!(!texts.contains(&"Retry".to_string()), "{texts:?}");
    assert!(texts.contains(&"Phone".to_string()), "{texts:?}");
    page.close_window();
    page.finish();
}

#[gpui::test]
async fn opens_the_page(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(household::library()).await;
    settings.click("settings-back");
    let budget = WorkBudget::discrete("opens_the_page")
        .allow_draws(4, "the press, the release, the page and its people");
    settings.interaction(budget, |window| window.click("library-people"));

    let texts = settings.texts();
    for shown in ["You", "People", "Ana", "Ben", "Member · 1 device"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    settings.read_aloud();
    settings.window.accessible_node("Button", "Invite…");

    settings.click("settings-back");
    let node = settings.window.focused_node();
    let element = node["element_id"].as_str().expect("the row has an ID");
    assert_eq!(element, format!("{:?}", gpui::ElementId::from("library-people")), "{node}");
    settings.finish();
}

#[gpui::test]
async fn invite_opens_the_sheet(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(household::library()).await;

    let budget = WorkBudget::discrete("invite_opens_the_sheet")
        .allow_draws(3, "the press, the release and the sheet opening");
    settings.interaction(budget, |window| window.click("people-invite"));

    settings.read_aloud();
    settings.window.accessible_node("Dialog", "Invite a person");
    settings.window.accessible_node("DefaultButton", "Create invite");
    settings.finish();
}

#[gpui::test]
async fn person_row_opens_their_page(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(household::library()).await;

    let budget = WorkBudget::discrete("person_row_opens_their_page")
        .allow_draws(4, "the press, the release, the page and the person");
    settings.interaction(budget, |window| window.click(BEN_ROW));

    let texts = settings.texts();
    for shown in ["Ben", "Make admin", "Remove from library…", "Tablet"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    settings.finish();
}

#[gpui::test]
async fn devices_row_opens_the_devices(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(household::library()).await;

    let budget = WorkBudget::discrete("devices_row_opens_the_devices")
        .allow_draws(4, "the press, the release, the page and its people");
    settings.interaction(budget, |window| window.click("you-devices"));

    let texts = settings.texts();
    for shown in ["Your devices", "This computer", "Add device…"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    settings.finish();
}

#[gpui::test]
async fn a_closed_request_opens_again_from_its_row(_cx: &mut TestAppContext) {
    let mut settings = SettingsPeople::open(household::library()).await;
    let invite = household::deciding();
    let members = settings.members();
    members.publish_invite(invite.clone()).expect("the invite joins the list");
    members.publish_waiting_request(Vec::new(), Some(invite));
    settings.settle();
    settings.read_aloud();
    settings.window.accessible_node("Dialog", "Dan wants to join");

    settings.click("invite-close");
    // The read that leaves the closed request out answers again, and no sheet opens.
    assert!(settings.window.visual.debug_bounds("invite-close").is_none());

    let budget = WorkBudget::discrete("a_closed_request_opens_again_from_its_row")
        .allow_draws(4, "the press, the release, the sheet and the invite");
    settings
        .interaction(budget, |window| window.click("invite-00000000-0000-4000-8000-000000000011"));

    assert!(settings.window.visual.debug_bounds("invite-close").is_some());
    assert!(settings.calls("approve_join_request").is_empty());
    settings.finish();
}
