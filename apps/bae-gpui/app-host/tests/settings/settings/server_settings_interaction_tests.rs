use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeMcpConfig, BridgeServerError, BridgeServerStatus,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, Pixels, Point, TestAppContext};

use super::Settings;

const ADDRESS: &str = "http://127.0.0.1:47777/mcp";

fn running(url: &str) -> BridgeServerStatus {
    BridgeServerStatus::Running { url: url.into() }
}

fn refusal() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::Config,
        detail: "Test configuration refusal".into(),
    }
}

/// A library whose MCP server is on at its default port, running.
fn serving() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    let config = library.config.as_mut().expect("the fake library has a config");
    config.mcp = BridgeMcpConfig { enabled: true, port: 47777 };
    library.servers.publish_mcp_status(running(ADDRESS));
    library
}

/// A library whose MCP server is on and failed to start.
fn failed_to_start() -> FakeLibrary {
    let library = serving();
    library.servers.publish_mcp_status(BridgeServerStatus::Error {
        error: BridgeServerError::BindFailed { detail: "Permission denied".into() },
    });
    library
}

/// The Settings window of `library` on its Automation pane.
async fn open_automation(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    settings.window.click("settings-pane-8");
    settings.app.settle().expect("the Automation pane reads");
    settings
}

/// The middle of the one button that paints `label`.
fn button(settings: &mut Settings, label: &str) -> Point<Pixels> {
    let buttons: Vec<_> = settings
        .window
        .painted_elements()
        .into_iter()
        .filter(|(role, painted, _)| *role == Role::Button && painted == label)
        .collect();
    assert_eq!(buttons.len(), 1, "one button says {label}");
    buttons[0].2.center()
}

/// Clicks the one button that paints `label`, as the pointer does.
fn press(settings: &mut Settings, label: &str) {
    let center = button(settings, label);
    settings.window.visual.simulate_click(center, Modifiers::none());
}

fn shows(settings: &mut Settings, text: &str) -> bool {
    settings.texts().iter().any(|painted| painted == text)
}

fn switch_is_on(settings: &mut Settings) -> bool {
    let switch = settings.node("Switch", "Enable MCP server");
    switch["aria"]["toggled"] == "True"
}

fn type_port(settings: &mut Settings, port: &str) {
    settings.window.click("settings-mcp-port");
    settings.window.shortcut("ctrl-a");
    settings.window.type_text(port);
    settings.app.settle().expect("the field shows the port");
}

#[gpui::test]
async fn refused_mcp_toggle_restores_the_stored_value(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(refusal());
    let mut settings = open_automation(library).await;

    let budget = WorkBudget::discrete("refused_mcp_toggle_restores_the_stored_value")
        .allow_draws(3, "the press, the release and the refusal")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.click("settings-mcp-enabled"));

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
    assert_eq!(asked(&settings, "subscribe_mcp_server_status"), 1);
    let texts = settings.texts();
    assert!(
        texts.iter().any(|text| text.starts_with("Could not update MCP settings")),
        "{texts:?}"
    );
    assert!(!switch_is_on(&mut settings));
    settings.finish();
}

fn asked(settings: &Settings, name: &str) -> usize {
    settings.writes(name).len()
}

#[gpui::test]
async fn disabling_mcp_removes_its_address(_cx: &mut TestAppContext) {
    let mut settings = open_automation(serving()).await;
    assert!(shows(&mut settings, ADDRESS));
    let servers = settings.app.host.libraries[0].servers.clone();
    settings.app.host.line.hold("set_mcp_server_config");
    settings.app.take_work();

    settings.window.click("settings-mcp-enabled");
    settings.app.cx.run_until_parked();
    let press = WorkBudget::discrete("press the MCP switch");
    press.check(&settings.app.take_work()).unwrap_or_else(|error| panic!("{error}"));
    assert!(shows(&mut settings, ADDRESS), "the save is still running");

    let answers = WorkBudget::discrete("disabling_mcp_removes_its_address")
        .allow_draws(3, "the write's answer, the new config and the status");
    settings.app.take_work();
    settings.app.host.line.release("set_mcp_server_config");
    settings.app.settle().expect("the save returns");
    servers.publish_mcp_status(BridgeServerStatus::Disabled);
    settings.app.settle().expect("the status shows");
    answers.check(&settings.app.take_work()).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(settings.writes("set_mcp_server_config"), ["false, 47777"]);
    assert!(shows(&mut settings, "Disabled"));
    assert!(!shows(&mut settings, ADDRESS));
    assert!(!switch_is_on(&mut settings));
    settings.finish();
}

#[gpui::test]
async fn submitting_mcp_port_shows_the_new_address(_cx: &mut TestAppContext) {
    let mut settings = open_automation(serving()).await;
    let servers = settings.app.host.libraries[0].servers.clone();
    type_port(&mut settings, "47778");

    let budget = WorkBudget::discrete("submitting_mcp_port_shows_the_new_address")
        .allow_draws(4, "the key, the write's answer and the status")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    let Settings { app, window, .. } = &mut settings;
    app.counted(budget, |app| {
        window.shortcut("enter");
        app.settle().expect("the save returns");
        servers.publish_mcp_status(running("http://127.0.0.1:47778/mcp"));
    });

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47778"]);
    assert!(shows(&mut settings, "http://127.0.0.1:47778/mcp"));
    settings.finish();
}

#[gpui::test]
async fn save_sends_the_typed_port(_cx: &mut TestAppContext) {
    let mut settings = open_automation(serving()).await;
    type_port(&mut settings, "47778");

    let budget = WorkBudget::discrete("save_sends_the_typed_port")
        .allow_draws(4, "the press, the release, the new config and the write's answer");
    settings.interaction(budget, |window| window.click("settings-mcp-save"));

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47778"]);
    settings.finish();
}

#[gpui::test]
async fn the_status_shows_the_server_once_it_starts(_cx: &mut TestAppContext) {
    let mut settings = open_automation(failed_to_start()).await;
    assert!(shows(&mut settings, "Not running"));
    assert!(shows(&mut settings, "Start failed"));
    let servers = settings.app.host.libraries[0].servers.clone();

    let budget = WorkBudget::discrete("the_status_shows_the_server_once_it_starts").allow_renders(
        "SettingsSidebarView",
        0,
        "the sidebar shows none of this",
    );
    settings.interaction(budget, |_| servers.publish_mcp_status(running(ADDRESS)));

    assert!(shows(&mut settings, ADDRESS));
    assert!(!shows(&mut settings, "Start failed"));
    settings.finish();
}

#[gpui::test]
async fn retry_reads_the_mcp_status_again(_cx: &mut TestAppContext) {
    let mut settings = open_automation(FakeLibrary::new("library-1")).await;
    let servers = settings.app.host.libraries[0].servers.clone();
    servers.fail_mcp_status(BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "The status cannot be read.".into(),
    });
    settings.app.settle().expect("the failure shows");
    servers.set_mcp_status(BridgeServerStatus::Disabled);
    let retry = button(&mut settings, "Retry");

    let budget = WorkBudget::discrete("retry_reads_the_mcp_status_again")
        .allow_draws(4, "the press, the release, the status and the focus leaving Retry");
    settings.interaction(budget, |window| window.visual.simulate_click(retry, Modifiers::none()));

    assert_eq!(asked(&settings, "subscribe_mcp_server_status"), 2);
    assert!(shows(&mut settings, "Disabled"));
    assert!(!shows(&mut settings, "Retry"));
    settings.finish();
}

#[gpui::test]
async fn retry_sends_the_saved_mcp_settings_again(_cx: &mut TestAppContext) {
    let mut settings = open_automation(failed_to_start()).await;
    type_port(&mut settings, "50000");

    press(&mut settings, "Retry");
    settings.app.settle().expect("the retry returns");

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
    settings.finish();
}

#[gpui::test]
async fn details_say_why_the_mcp_server_failed_to_start(_cx: &mut TestAppContext) {
    let mut settings = open_automation(failed_to_start()).await;

    press(&mut settings, "Details");
    settings.app.settle().expect("the alert opens");

    let texts = settings.texts();
    assert!(texts.iter().any(|text| text.contains("Permission\u{a0}denied")), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn copying_the_mcp_token_copies_it(_cx: &mut TestAppContext) {
    let mut settings = open_automation(FakeLibrary::new("library-1")).await;

    let budget = WorkBudget::discrete("copying_the_mcp_token_copies_it")
        .allow_draws(3, "the press, the release and the token")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.click("settings-mcp-copy-token"));

    assert!(shows(&mut settings, "Token copied"));
    let copied = settings.app.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("fixture-token"));
    settings.finish();
}

#[gpui::test]
async fn leaving_the_pane_leaves_the_mcp_save_running(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(refusal());
    let mut settings = open_automation(library).await;
    settings.app.host.line.hold("set_mcp_server_config");
    settings.window.click("settings-mcp-enabled");
    settings.app.cx.run_until_parked();
    settings.window.click("settings-pane-0");
    settings.app.cx.run_until_parked();

    settings.app.host.line.release("set_mcp_server_config");
    settings.app.settle().expect("the refused save returns");

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
    settings.read_aloud();
    let alert = settings.window.alert_message();
    assert!(alert.is_some_and(|message| message.starts_with("Could not update MCP settings")));
    settings.finish();
}

#[gpui::test]
async fn turning_the_switch_leaves_the_token_rotating(_cx: &mut TestAppContext) {
    let mut settings = open_automation(FakeLibrary::new("library-1")).await;
    settings.app.host.line.hold("set_mcp_token");

    settings.window.click("settings-mcp-rotate-token");
    settings.app.cx.run_until_parked();
    settings.window.click("settings-mcp-enabled");
    settings.app.cx.run_until_parked();
    settings.app.host.line.release("set_mcp_token");
    settings.app.settle().expect("the token is stored and the switch saved");

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
    assert_eq!(asked(&settings, "generate_mcp_token"), 1);
    assert_eq!(asked(&settings, "set_mcp_token"), 1);
    assert!(shows(&mut settings, "Token rotated and copied"));
    let copied = settings.app.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("fixture-generated-token"));
    assert!(switch_is_on(&mut settings));
    settings.finish();
}
