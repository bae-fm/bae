//! The Sync page of a library that a computer keeps (spec §6.5), on that computer and on another.

use bae_gpui_bae_kit::{
    BridgeCloudHome, BridgeComputerRoute, BridgeDiscovery, BridgeError, BridgeErrorCategory,
    BridgeFirewallBlock, BridgeKeptHere, BridgeKeptLibrary, BridgeMemberAccess, BridgeNotServing,
    BridgeRecordedStorage, BridgeStorageLocation, BridgeSyncStatusSnapshot,
};
use bae_gpui_fake_core::{FakeLibrary, RecordedCall};
use bae_gpui_fixtures::settings::kept_library as fixture;
use bae_gpui_services::windows_security::WindowsSecurityNotOpened;
use bae_gpui_work_budgets::{person_press, WorkBudget};
use gpui::{Modifiers, TestAppContext};

use super::Settings;

const PORT: &str = "sync-kept-here-port";
const ADDRESS: &str = "sync-kept-here-address";
const NETWORK: &str = "sync-kept-here-network";

/// The Sync page of `library`.
async fn open(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    settings.show_page("settings-pane-1");
    settings.show_page("library-sync");
    settings.read_aloud();
    settings
}

/// The Sync page on the computer that keeps the library, as `kept` says.
async fn open_kept(kept: BridgeKeptHere) -> Settings {
    let library = fixture::library(None);
    library.kept.publish(BridgeKeptLibrary::Here { kept });
    open(library).await
}

fn says(settings: &mut Settings, words: &str) -> bool {
    settings.texts().iter().any(|painted| painted == words)
}

/// Clicks the first place that paints `words` and holds the window to `budget`. The calls of core
/// that the click made.
fn press(settings: &mut Settings, budget: WorkBudget, words: &str) -> Vec<RecordedCall> {
    let painted = settings.window.painted_texts();
    let found = painted.iter().find(|(painted, _)| painted == words);
    let center = found.unwrap_or_else(|| panic!("nothing says {words}: {painted:?}")).1.center();
    settings.calls_of(budget, |window| window.visual.simulate_click(center, Modifiers::none()))
}

/// Types `text` over what the field `id` has.
fn fill(settings: &mut Settings, id: &'static str, text: &str) {
    settings.window.click(id);
    settings.window.shortcut("ctrl-a");
    if text.is_empty() {
        settings.window.shortcut("backspace");
    } else {
        settings.window.type_text(text);
    }
    settings.app.settle().expect("the field takes the text");
}

/// Presses Return in the field that has the keys. The calls of core that it made.
fn submit(settings: &mut Settings, interaction: &'static str) -> Vec<RecordedCall> {
    let budget = WorkBudget::discrete(interaction)
        .allow_draws(3, "the key, what core stored and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.calls_of(budget, |window| window.shortcut("enter"))
}

fn field(settings: &mut Settings, label: &str) -> String {
    settings.node("TextInput", label)["aria"]["value"].as_str().unwrap_or_default().to_owned()
}

#[gpui::test]
async fn the_keeping_computer_shows_where_devices_connect(_cx: &mut TestAppContext) {
    let mut settings = open_kept(fixture::served()).await;

    for words in ["Kept on this computer", "Devices connect at", "192.168.1.20:4610"] {
        assert!(says(&mut settings, words), "{words}");
    }
    assert!(!says(&mut settings, "Cloud home"));
    assert!(!says(&mut settings, "Transfers"));
    assert!(says(&mut settings, "Library"));
    assert_eq!(settings.app.host.line.arguments("check_firewall").len(), 1);
    settings.finish();
}

#[gpui::test]
async fn a_chosen_network_reaches_core(_cx: &mut TestAppContext) {
    let mut settings = open_kept(fixture::served()).await;
    settings.interaction(person_press("open_the_networks"), |window| window.click(NETWORK));

    let budget = WorkBudget::discrete("a_chosen_network_reaches_core")
        .allow_draws(4, "the press, the release, the new network and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    let calls = press(&mut settings, budget, "Tailscale · 100.64.0.3");

    let chosen = r#"Interface { interface: "tailscale0" }"#;
    assert_eq!(calls, [RecordedCall::new("set_served_network", chosen)]);
    assert_eq!(settings.chosen("Available on"), "Tailscale");
    settings.finish();
}

#[gpui::test]
async fn a_submitted_port_reaches_core(_cx: &mut TestAppContext) {
    let mut settings = open_kept(fixture::served()).await;
    fill(&mut settings, PORT, "4700");

    let calls = submit(&mut settings, "a_submitted_port_reaches_core");

    assert_eq!(calls, [RecordedCall::new("set_serving_port", "4700")]);
    assert_eq!(field(&mut settings, "Port"), "4700");
    settings.finish();
}

#[gpui::test]
async fn a_number_that_is_no_port_says_which_are(_cx: &mut TestAppContext) {
    const RULE: &str = "Use a number from 1 to 65535";
    let mut settings = open_kept(fixture::served()).await;
    fill(&mut settings, PORT, "70000");

    let calls = submit(&mut settings, "a_number_that_is_no_port_says_which_are");
    assert_eq!(calls, []);
    assert!(says(&mut settings, RULE));

    fill(&mut settings, PORT, "4610");
    assert_eq!(submit(&mut settings, "the_stored_port_typed_back"), []);
    assert!(!says(&mut settings, RULE));
    assert!(settings.writes("set_serving_port").is_empty());
    settings.finish();
}

#[gpui::test]
async fn a_port_that_another_app_uses_says_so(_cx: &mut TestAppContext) {
    let mut settings = open_kept(fixture::not_serving(BridgeNotServing::PortTaken)).await;
    assert!(says(&mut settings, "Another app is using this port"));
    assert!(!says(&mut settings, "Devices connect at"));
    settings.finish();
}

#[gpui::test]
async fn a_text_that_is_no_address_says_what_one_looks_like(_cx: &mut TestAppContext) {
    const ADVICE: &str = "Enter an address such as music.example.com or 203.0.113.5:4610.";
    let kept = BridgeKeptHere { external: None, ..fixture::served() };
    let mut settings = open_kept(kept).await;
    fill(&mut settings, ADDRESS, "my house");

    let calls = submit(&mut settings, "a_text_that_is_no_address_says_what_one_looks_like");
    assert_eq!(calls, [RecordedCall::new("set_external_address", "my house")]);
    assert!(says(&mut settings, ADVICE));
    assert_eq!(field(&mut settings, "External address"), "my house");

    // The person puts back what core has: nothing is sent, and nothing is wrong any more.
    fill(&mut settings, ADDRESS, "");
    assert_eq!(submit(&mut settings, "the_stored_address_typed_back"), []);
    assert!(!says(&mut settings, ADVICE));
    assert_eq!(settings.writes("set_external_address"), ["my house"]);
    settings.finish();
}

#[gpui::test]
async fn a_text_that_is_no_address_says_so_once_the_person_leaves_it(_cx: &mut TestAppContext) {
    let kept = BridgeKeptHere { external: None, ..fixture::served() };
    let mut settings = open_kept(kept).await;
    // GPUI tells a field that it lost the keys in the active window alone.
    settings.window.visual.update(|window, _| window.activate_window());
    fill(&mut settings, ADDRESS, "my house");

    let leaving = "a_text_that_is_no_address_says_so_once_the_person_leaves_it";
    press(&mut settings, person_press(leaving), "Show");

    assert_eq!(settings.writes("set_external_address"), ["my house"]);
    assert!(says(&mut settings, "Enter an address such as music.example.com or 203.0.113.5:4610."));
    assert_eq!(field(&mut settings, "External address"), "my house");
    settings.finish();
}

#[gpui::test]
async fn an_address_that_core_saves_stays_in_its_field(_cx: &mut TestAppContext) {
    let kept = BridgeKeptHere { external: None, ..fixture::served() };
    let mut settings = open_kept(kept).await;
    fill(&mut settings, ADDRESS, "music.example.com");

    let calls = submit(&mut settings, "an_address_that_core_saves_stays_in_its_field");

    assert_eq!(calls, [RecordedCall::new("set_external_address", "music.example.com")]);
    assert!(says(&mut settings, "For devices away from home"));
    assert_eq!(field(&mut settings, "External address"), "music.example.com");
    settings.finish();
}

#[gpui::test]
async fn retry_tries_to_listen_again(_cx: &mut TestAppContext) {
    let failed = BridgeNotServing::Failed { detail: "no sockets left".into() };
    let mut settings = open_kept(fixture::not_serving(failed)).await;
    assert!(says(&mut settings, "bae could not start listening for devices"));

    let calls = press(&mut settings, person_press("retry_tries_to_listen_again"), "Retry");

    assert_eq!(calls, [RecordedCall::new("retry_serving", "")]);
    settings.finish();
}

#[gpui::test]
async fn retry_announces_again(_cx: &mut TestAppContext) {
    let discovery = BridgeDiscovery::Failed { detail: "the name is taken".into() };
    let mut settings = open_kept(BridgeKeptHere { discovery, ..fixture::served() }).await;
    assert!(says(&mut settings, "Devices may not find this computer"));
    assert!(says(&mut settings, "192.168.1.20:4610"), "a device that knows it still connects");

    let calls = press(&mut settings, person_press("retry_announces_again"), "Retry");

    assert_eq!(calls, [RecordedCall::new("retry_serving", "")]);
    settings.finish();
}

#[gpui::test]
async fn a_firewall_that_blocks_bae_opens_windows_security(_cx: &mut TestAppContext) {
    const OPEN: &str = "Open Windows Security…";
    let mut settings = open_kept(fixture::blocked(BridgeFirewallBlock::EveryNetwork)).await;
    assert!(says(&mut settings, "Windows Firewall blocks bae"));
    assert!(!says(&mut settings, "Devices connect at"));

    let budget = person_press("a_firewall_that_blocks_bae_opens_windows_security");
    assert_eq!(press(&mut settings, budget, OPEN), []);
    assert_eq!(settings.app.security_openings.get(), 1);
    assert_eq!(settings.window.alert_message(), None);

    settings.app.security_answer.set(Err(WindowsSecurityNotOpened));
    let budget = WorkBudget::discrete("windows_security_did_not_open")
        .allow_draws(5, "the press, the release, and the alert as it opens and takes the keys");
    press(&mut settings, budget, OPEN);
    let said = settings.window.alert_message().expect("the failure shows over the window");
    assert!(said.contains("Windows Security"), "{said}");
    settings.finish();
}

#[gpui::test]
async fn a_firewall_on_one_network_names_it_and_keeps_the_others(_cx: &mut TestAppContext) {
    let mut settings = open_kept(fixture::blocked(fixture::wifi_blocked())).await;
    assert!(says(&mut settings, "Windows Firewall blocks bae on Wi-Fi"));
    assert!(says(&mut settings, "100.64.0.3:4610"));
    assert!(!says(&mut settings, "192.168.1.20:4610"));
    settings.finish();
}

#[gpui::test]
async fn a_firewall_on_two_networks_names_both(_cx: &mut TestAppContext) {
    // bae listens on a third network too, where devices connect.
    let interfaces = vec!["wlan0".into(), "tailscale0".into()];
    let block = BridgeFirewallBlock::SomeNetworks { interfaces };
    let mut settings = open_kept(fixture::blocked(block)).await;
    assert!(says(&mut settings, "Windows Firewall blocks bae on Wi-Fi and Tailscale"));
    settings.finish();
}

#[gpui::test]
async fn the_chosen_network_stays_when_the_networks_cannot_be_read(_cx: &mut TestAppContext) {
    let failed = BridgeNotServing::Failed { detail: "no interfaces".into() };
    let kept = BridgeKeptHere {
        networks: None,
        network: fixture::wifi_gone().network,
        ..fixture::not_serving(failed)
    };
    let mut settings = open_kept(kept).await;
    assert_eq!(settings.chosen("Available on"), "Wi-Fi");
    settings.finish();
}

/// Core reads again when the library changes or opens, so the notice offers no Retry.
#[gpui::test]
async fn an_unreadable_place_says_that_bae_does_not_listen(_cx: &mut TestAppContext) {
    let library = fixture::library(None);
    library.kept.publish(BridgeKeptLibrary::Unknown { detail: "the read broke".into() });
    let mut settings = open(library).await;
    assert!(says(&mut settings, "bae could not start listening for devices"));
    assert!(says(&mut settings, "Details"));
    assert!(!says(&mut settings, "Retry"));
    assert!(!says(&mut settings, "Kept on this computer"));
    settings.finish();
}

/// `library`, which this computer does not keep, shows no notice of listening.
async fn has_no_notice_of_listening(library: FakeLibrary) {
    library.kept.publish(BridgeKeptLibrary::Unknown { detail: "the read broke".into() });
    let mut settings = open(library).await;
    assert!(!says(&mut settings, "bae could not start listening for devices"));
    settings.finish();
}

#[gpui::test]
async fn a_cloud_library_has_no_notice_of_listening(_cx: &mut TestAppContext) {
    has_no_notice_of_listening(FakeLibrary::new("library-1")).await;
}

#[gpui::test]
async fn a_library_kept_on_another_computer_has_no_notice_of_listening(_cx: &mut TestAppContext) {
    has_no_notice_of_listening(fixture::library(Some(fixture::COMPUTER))).await;
}

#[gpui::test]
async fn keeping_the_library_here_closes_transfers(_cx: &mut TestAppContext) {
    let mut settings = Settings::open(FakeLibrary::new("library-1")).await;
    settings.show_page("settings-pane-3");
    assert!(says(&mut settings, "Transfers"));

    settings.app.host.opened_settings().publish_recorded_storage(BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::OwnComputer { computer: None }),
        access: Some(BridgeMemberAccess::KeepingComputer),
    });
    settings.app.settle().expect("the sidebar changes");

    assert!(!says(&mut settings, "Transfers"));
    assert!(settings.window.visual.debug_bounds("library-sync").is_some(), "the Library pane");
    settings.finish();
}

#[gpui::test]
async fn another_computer_says_how_it_connects(_cx: &mut TestAppContext) {
    let mut settings = open(fixture::library(Some(fixture::COMPUTER))).await;
    let connected = [
        (Some(BridgeComputerRoute::LocalNetwork), "On your local network"),
        (Some(BridgeComputerRoute::Internet), "Over the internet"),
        (None, ""),
    ];
    for (route, words) in connected {
        let answers = route.is_some();
        let cloud_home = BridgeCloudHome::KeptOn { computer: fixture::COMPUTER.into(), route };
        let status =
            BridgeSyncStatusSnapshot { cloud_home, ..fixture::synced(Some(fixture::COMPUTER)) };
        settings.app.host.opened_settings().sync().set_status(status);
        settings.app.settle().expect("the page shows the connection");
        assert_eq!(says(&mut settings, "Kept on Ana’s Mac"), answers);
        assert!(!answers || says(&mut settings, words), "{words}");
    }
    assert!(!says(&mut settings, "Connection"));
    settings.finish();
}

/// A change that core refuses leaves the setting as it was and says so over the window.
#[gpui::test]
async fn a_refused_change_shows_its_error(_cx: &mut TestAppContext) {
    let mut settings = open_kept(fixture::served()).await;
    *settings.app.host.libraries[0].kept.save.lock().unwrap() =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Config, "Test write refusal"));
    fill(&mut settings, PORT, "4700");
    let budget = WorkBudget::discrete("a_refused_change_shows_its_error")
        .allow_draws(6, "the key, the refusal, and the alert as it opens and takes the keys");
    let calls = settings.calls_of(budget, |window| window.shortcut("enter"));
    assert_eq!(calls, [RecordedCall::new("set_serving_port", "4700")]);
    assert!(settings.window.alert_message().is_some());
    assert!(says(&mut settings, "192.168.1.20:4610"), "core still serves the port it had");
    settings.finish();
}
