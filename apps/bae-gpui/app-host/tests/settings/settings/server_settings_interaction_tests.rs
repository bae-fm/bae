use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeMcpConfig, BridgeNetworkChoice, BridgeNotRunningTone,
    BridgeServedAddress, BridgeServerError, BridgeServerStatus, BridgeSubsonicNetwork,
    BridgeSubsonicNotRunning, BridgeSubsonicStatus, BridgeSubsonicView,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_components::CommittedTextField;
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

/// Adds what the MCP switch draws to `drawn`, unless it drew that last, while the fake core
/// owes what it owes.
fn record_switch(settings: &mut Settings, drawn: &mut Vec<bool>) {
    let switch = settings.node_now("Switch", "Enable MCP server");
    let on = switch["aria"]["toggled"] == "True";
    if drawn.last() != Some(&on) {
        drawn.push(on);
    }
}

/// Turns the MCP switch to `chosen`, hands on the fake core's answers one at a time and then
/// the server's new status. The switch draws its old value and then `chosen` alone, the address
/// follows the status, and the work stays within `budget`.
async fn turned_mcp_switch_draws_the_choice_once(chosen: bool, budget: WorkBudget) {
    let library = if chosen { FakeLibrary::new("library-1") } else { serving() };
    let mut settings = open_automation(library).await;
    let servers = settings.app.host.libraries[0].servers.clone();
    settings.read_aloud();
    assert_eq!(shows(&mut settings, ADDRESS), !chosen);
    let mut drawn = Vec::new();
    record_switch(&mut settings, &mut drawn);
    settings.app.take_work();

    settings.window.click("settings-mcp-enabled");
    record_switch(&mut settings, &mut drawn);
    assert_eq!(shows(&mut settings, ADDRESS), !chosen, "the save is still running");
    while settings.app.host.line.hand_on_next() {
        record_switch(&mut settings, &mut drawn);
    }
    let status = if chosen { running(ADDRESS) } else { BridgeServerStatus::Disabled };
    servers.publish_mcp_status(status);
    settings.app.settle().expect("the status shows");
    record_switch(&mut settings, &mut drawn);
    budget.check(&settings.app.take_work()).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(drawn, [!chosen, chosen]);
    assert_eq!(settings.writes("set_mcp_server_config"), [format!("{chosen}, 47777")]);
    assert_eq!(shows(&mut settings, ADDRESS), chosen);
    assert_eq!(shows(&mut settings, "Disabled"), !chosen);
    settings.finish();
}

mod a_turned_mcp_switch_draws_the_choice_once {
    use super::*;

    #[gpui::test]
    async fn on(_cx: &mut TestAppContext) {
        let budget = WorkBudget::discrete("a_turned_mcp_switch_draws_the_choice_once_on")
            .allow_draws(6, "the press, the release, the save's answers and the new status");
        turned_mcp_switch_draws_the_choice_once(true, budget).await;
    }

    #[gpui::test]
    async fn off(_cx: &mut TestAppContext) {
        let budget = WorkBudget::discrete("a_turned_mcp_switch_draws_the_choice_once_off")
            .allow_draws(6, "the press, the release, the save's answers and the new status");
        turned_mcp_switch_draws_the_choice_once(false, budget).await;
    }
}

#[gpui::test]
async fn two_turns_of_the_mcp_switch_draw_each_choice_once(_cx: &mut TestAppContext) {
    let mut settings = open_automation(FakeLibrary::new("library-1")).await;
    settings.read_aloud();
    let mut drawn = Vec::new();
    record_switch(&mut settings, &mut drawn);
    let budget = WorkBudget::discrete("two_turns_of_the_mcp_switch_draw_each_choice_once")
        .allow_draws(10, "two presses, two releases and the two saves' answers");
    settings.app.take_work();

    settings.window.click("settings-mcp-enabled");
    record_switch(&mut settings, &mut drawn);
    // The first save makes its change, and returns after the app has read it.
    assert!(settings.app.host.line.hand_on_next(), "the first save makes its change");
    record_switch(&mut settings, &mut drawn);
    settings.window.click("settings-mcp-enabled");
    record_switch(&mut settings, &mut drawn);
    while settings.app.host.line.hand_on_next() {
        record_switch(&mut settings, &mut drawn);
    }
    settings.app.settle().expect("both saves return");
    budget.check(&settings.app.take_work()).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(drawn, [false, true, false]);
    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777", "false, 47777"]);
    assert!(shows(&mut settings, "Disabled"));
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
    assert!(shows(&mut settings, "Disabled"));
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
    let servers = settings.app.host.libraries[0].servers.clone();
    type_port(&mut settings, "50000");
    let retry = button(&mut settings, "Retry");

    let budget = WorkBudget::discrete("retry_sends_the_saved_mcp_settings_again").allow_draws(
        5,
        "the press, the release, the write's answer, the status and the focus leaving Retry",
    );
    let Settings { app, window, .. } = &mut settings;
    app.counted(budget, |app| {
        window.visual.simulate_click(retry, Modifiers::none());
        app.settle().expect("the retry returns");
        servers.publish_mcp_status(running(ADDRESS));
    });

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
    assert!(shows(&mut settings, ADDRESS));
    assert!(!shows(&mut settings, "Start failed"));
    settings.finish();
}

#[gpui::test]
async fn details_say_why_the_mcp_server_failed_to_start(_cx: &mut TestAppContext) {
    let mut settings = open_automation(failed_to_start()).await;
    let details = button(&mut settings, "Details");

    let budget = WorkBudget::discrete("details_say_why_the_mcp_server_failed_to_start")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.visual.simulate_click(details, Modifiers::none()));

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

mod turning_the_switch_leaves_the_token_rotating {
    use super::*;

    #[gpui::test]
    async fn rotating_alone(_cx: &mut TestAppContext) {
        let mut settings = open_automation(FakeLibrary::new("library-1")).await;

        let budget = WorkBudget::discrete("rotating_the_mcp_token_copies_the_new_one")
            .allow_draws(3, "the press, the release and the stored token")
            .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
        settings.interaction(budget, |window| window.click("settings-mcp-rotate-token"));

        assert_eq!(asked(&settings, "set_mcp_token"), 1);
        assert!(shows(&mut settings, "Token rotated and copied"));
        let copied = settings.app.cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("fixture-generated-token"));
        settings.finish();
    }

    #[gpui::test]
    async fn rotating_while_the_switch_saves(_cx: &mut TestAppContext) {
        let mut settings = open_automation(FakeLibrary::new("library-1")).await;
        settings.app.host.line.hold("set_mcp_token");

        settings.window.click("settings-mcp-rotate-token");
        settings.app.cx.run_until_parked();
        let budget = WorkBudget::discrete("turning_the_switch_leaves_the_token_rotating")
            .allow_draws(4, "the press, the release, the new config and the write's answer");
        settings.interaction(budget, |window| window.click("settings-mcp-enabled"));
        assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
        settings.app.host.line.release("set_mcp_token");
        settings.app.settle().expect("the token is stored and the switch saved");

        assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
        assert_eq!(asked(&settings, "generate_mcp_token"), 1);
        assert_eq!(settings.writes("set_mcp_token"), ["fixture-generated-token"]);
        assert!(shows(&mut settings, "Token rotated and copied"));
        let copied = settings.app.cx.read_from_clipboard().and_then(|item| item.text());
        assert_eq!(copied.as_deref(), Some("fixture-generated-token"));
        assert!(switch_is_on(&mut settings));
        settings.finish();
    }
}

#[gpui::test]
async fn leaving_the_pane_leaves_the_mcp_save_running(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(refusal());
    let mut settings = open_automation(library).await;
    settings.app.host.line.hold("set_mcp_server_config");
    settings.window.click("settings-mcp-enabled");
    settings.app.cx.run_until_parked();
    let budget = WorkBudget::discrete("leaving_the_pane_leaves_the_mcp_save_running");
    settings.interaction(budget, |window| window.click("settings-pane-0"));
    assert!(shows(&mut settings, "Theme"));

    settings.app.host.line.release("set_mcp_server_config");
    settings.app.settle().expect("the refused save returns");

    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 47777"]);
    settings.read_aloud();
    let alert = settings.window.alert_message();
    assert!(alert.is_some_and(|message| message.starts_with("Could not update MCP settings")));
    settings.finish();
}

const SUBSONIC_ADDRESS: &str = "http://localhost:4533";

fn view(status: BridgeSubsonicStatus, networks: &[(&str, Option<&str>)]) -> BridgeSubsonicView {
    let networks = networks
        .iter()
        .map(|(interface, address)| BridgeNetworkChoice {
            interface: (*interface).into(),
            address: address.map(str::to_owned),
        })
        .collect();
    BridgeSubsonicView { status, networks, password_saved: false }
}

fn not_running(causes: Vec<BridgeSubsonicNotRunning>) -> BridgeSubsonicStatus {
    BridgeSubsonicStatus::NotRunning { causes, tone: BridgeNotRunningTone::Warning }
}

/// A library whose Subsonic server is on, whose username is "listener" and which says `view`.
fn subsonic_on(view: BridgeSubsonicView) -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    let config = library.config.as_mut().expect("the fake library has a config");
    config.subsonic.enabled = true;
    config.subsonic.username = "listener".into();
    library.servers.publish_subsonic(view);
    library
}

/// The Settings window of `library` on its Subsonic pane.
async fn open_subsonic(library: FakeLibrary) -> Settings {
    let mut settings = Settings::open(library).await;
    settings.window.click("settings-pane-7");
    settings.app.settle().expect("the Subsonic pane opens");
    settings
}

/// Makes the window the one the person works in, whose fields hear that they were left.
fn activate(settings: &mut Settings) {
    settings.window.visual.update(|window, _| window.activate_window());
    settings.app.settle().expect("the window is active");
}

/// Replaces what `field` holds by `text`, as typed at the keyboard.
fn type_into(settings: &mut Settings, field: &'static str, text: &str) {
    settings.window.click(field);
    settings.window.shortcut("ctrl-a");
    settings.window.type_text(text);
    settings.app.cx.run_until_parked();
}

fn field_value(settings: &mut Settings, role: &str, label: &str) -> String {
    settings.node(role, label)["aria"]["value"].as_str().unwrap_or_default().to_owned()
}

/// What each field the window paints shows while it is empty.
fn placeholders(settings: &mut Settings) -> Vec<String> {
    let painted = settings.window.painted_semantics().into_iter();
    painted.filter_map(|(semantics, _)| semantics.placeholder).collect()
}

/// The window says twice that a value is required: beside the username's field, then beside the
/// password's.
fn assert_notes_stand_beside_their_fields(settings: &mut Settings) {
    let painted = settings.window.painted_texts().into_iter();
    let mut notes: Vec<_> = painted
        .filter(|(text, _)| text == "Required to start the server")
        .map(|(_, bounds)| bounds)
        .collect();
    notes.sort_by(|one, other| one.top().partial_cmp(&other.top()).expect("a text has a place"));
    assert_eq!(notes.len(), 2, "{notes:?}");
    for (note, id) in
        notes.into_iter().zip(["settings-subsonic-username", "settings-subsonic-password"])
    {
        let field = settings.window.visual.debug_bounds(id).expect("the field shows");
        let apart = (note.top() - field.top()).abs();
        assert!(apart < field.size.height + note.size.height, "{id}: {note:?}, {field:?}");
    }
}

#[gpui::test]
async fn the_subsonic_note_is_read_without_marks_in_hebrew(_cx: &mut TestAppContext) {
    let mut settings = Settings::open_in(FakeLibrary::new("library-1"), "he").await;
    settings.window.click("settings-pane-7");
    settings.app.settle().expect("the Subsonic pane opens");
    settings.read_aloud();

    let nodes = settings.window.read_aria();
    let note = "bae שומר את סיסמת Subsonic שלך בצרור המפתחות של המערכת.";
    assert!(nodes.iter().any(|node| node["value"] == note), "no node reads the note: {nodes:?}");

    settings.finish();
}

#[gpui::test]
async fn enabling_subsonic_without_credentials_shows_offline(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    let servers = settings.app.host.libraries[0].servers.clone();

    let budget = WorkBudget::discrete("enabling_subsonic_without_credentials_shows_offline")
        .allow_draws(
            5,
            "the press, the release, the new config, what the server says, and the main window \
             behind, whose Activity button shows that the server needs attention",
        );
    let Settings { app, window, .. } = &mut settings;
    app.counted(budget, |app| {
        window.click("settings-subsonic-enabled");
        app.settle().expect("the switch is saved");
        let causes = vec![
            BridgeSubsonicNotRunning::MissingUsername,
            BridgeSubsonicNotRunning::MissingPassword,
        ];
        servers.publish_subsonic(view(not_running(causes), &[]));
    });

    assert_eq!(settings.writes("set_subsonic_enabled"), ["true"]);
    assert!(shows(&mut settings, "Not running"));
    assert!(shows(&mut settings, "Offline"));
    assert_eq!(field_value(&mut settings, "TextInput", "Username"), "");
    assert_eq!(field_value(&mut settings, "PasswordInput", "Password"), "");
    // The port's, the username's and the password's fields have no placeholder.
    assert_eq!(placeholders(&mut settings), ["", "", ""]);
    assert_notes_stand_beside_their_fields(&mut settings);
    let switch = settings.node("Switch", "Subsonic server");
    assert_eq!(switch["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn choosing_every_network_shows_the_new_network(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    assert!(shows(&mut settings, "This computer only"));
    let budget = WorkBudget::discrete("choosing_every_network_shows_the_new_network")
        .allow_draws(3, "the press, the release and the menu");
    settings.interaction(budget, |window| window.click("settings-subsonic-network"));
    let every = painted_center(&mut settings, "Every network");

    let budget = WorkBudget::discrete("choosing_every_network_shows_the_new_network")
        .allow_draws(4, "the press, the release, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.visual.simulate_click(every, Modifiers::none()));

    assert_eq!(settings.writes("set_subsonic_network"), ["Every"]);
    assert_eq!(asked(&settings, "subscribe_subsonic"), 1);
    assert!(shows(&mut settings, "Every network"));
    assert!(!shows(&mut settings, "This computer only"));
    settings.finish();
}

/// The middle of the first place that paints `text`.
fn painted_center(settings: &mut Settings, text: &str) -> Point<Pixels> {
    let painted = settings.window.painted_texts();
    let found = painted.iter().find(|(painted, _)| painted == text);
    found.unwrap_or_else(|| panic!("nothing says {text}: {painted:?}")).1.center()
}

#[gpui::test]
async fn submitting_subsonic_port_shows_the_new_port(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    type_into(&mut settings, "settings-subsonic-port", "4540");

    let budget = WorkBudget::discrete("submitting_subsonic_port_shows_the_new_port")
        .allow_draws(3, "the key, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("set_subsonic_port"), ["4540"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Port"), "4540");
    settings.finish();
}

/// A library whose Subsonic server is set to port 8080.
fn subsonic_at_8080() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.config.as_mut().expect("the fake library has a config").subsonic.port = 8080;
    library
}

#[gpui::test]
async fn a_port_with_leading_zeros_is_the_number_it_writes(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(subsonic_at_8080()).await;
    activate(&mut settings);

    type_into(&mut settings, "settings-subsonic-port", "08080");
    let budget = WorkBudget::discrete("leaving_a_port_that_writes_the_stored_number")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.shortcut("tab"));
    assert!(settings.writes("set_subsonic_port").is_empty());
    assert_eq!(field_value(&mut settings, "TextInput", "Port"), "8080");

    type_into(&mut settings, "settings-subsonic-port", "08081");
    let budget = WorkBudget::discrete("leaving_a_port_that_writes_a_new_number")
        .allow_draws(3, "the key, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.shortcut("tab"));
    assert_eq!(settings.writes("set_subsonic_port"), ["8081"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Port"), "8081");
    settings.finish();
}

#[gpui::test]
async fn a_pause_in_a_port_keeps_its_zeros_on_screen(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(subsonic_at_8080()).await;
    activate(&mut settings);

    type_into(&mut settings, "settings-subsonic-port", "080");
    let budget = WorkBudget::discrete("a_pause_in_a_port_saves_it")
        .allow_draws(3, "the pause, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.app.counted(budget, |app| app.cx.executor().advance_clock(CommittedTextField::DELAY));
    assert_eq!(settings.writes("set_subsonic_port"), ["80"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Port"), "080");

    let budget = WorkBudget::discrete("leaving_a_saved_port_shows_its_number").allow_renders(
        "SettingsSidebarView",
        0,
        "the sidebar shows none of this",
    );
    settings.interaction(budget, |window| window.shortcut("tab"));
    assert_eq!(settings.writes("set_subsonic_port"), ["80"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Port"), "80");
    settings.finish();
}

#[gpui::test]
async fn saving_a_port_with_leading_zeros_shows_its_number(_cx: &mut TestAppContext) {
    let mut library = serving();
    library.config.as_mut().expect("the fake library has a config").mcp.port = 8080;
    let mut settings = open_automation(library).await;

    type_port(&mut settings, "08080");
    let budget = WorkBudget::discrete("saving_a_port_with_leading_zeros_shows_its_number")
        .allow_draws(3, "the key, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.shortcut("enter"));
    assert_eq!(settings.writes("set_mcp_server_config"), ["true, 8080"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Port"), "8080");
    settings.finish();
}

#[gpui::test]
async fn submitting_username_shows_the_new_name(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    type_into(&mut settings, "settings-subsonic-username", "listener");

    let budget = WorkBudget::discrete("submitting_username_shows_the_new_name")
        .allow_draws(3, "the key, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("set_subsonic_username"), ["listener"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Username"), "listener");
    settings.finish();
}

#[gpui::test]
async fn leaving_the_username_field_saves_it(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    activate(&mut settings);
    type_into(&mut settings, "settings-subsonic-username", "listener");

    let budget = WorkBudget::discrete("leaving_the_username_field_saves_it")
        .allow_draws(3, "the key, the new config and the write's answer")
        .allow_renders("SettingsSidebarView", 0, "the sidebar shows none of this");
    settings.interaction(budget, |window| window.shortcut("tab"));

    assert_eq!(settings.writes("set_subsonic_username"), ["listener"]);
    assert_eq!(field_value(&mut settings, "TextInput", "Username"), "listener");
    settings.finish();
}

#[gpui::test]
async fn submitting_password_shows_the_saved_marker(_cx: &mut TestAppContext) {
    let network = [("wlan0", Some("192.0.2.25"))];
    let library = subsonic_on(view(BridgeSubsonicStatus::Off, &network));
    library.servers.answer_subsonic_password(BridgeSubsonicView {
        password_saved: true,
        ..view(BridgeSubsonicStatus::Off, &network)
    });
    let mut settings = open_subsonic(library).await;
    activate(&mut settings);
    type_into(&mut settings, "settings-subsonic-password", "fixture-password");

    let budget = WorkBudget::discrete("submitting_password_shows_the_saved_marker")
        .allow_draws(3, "the key, what the server says and the emptied field");
    settings.interaction(budget, |window| window.shortcut("enter"));

    assert_eq!(settings.writes("set_subsonic_password"), ["fixture-password"]);
    assert_eq!(field_value(&mut settings, "PasswordInput", "Password"), "");
    // The dots stand for the saved password once the field is left.
    settings.window.shortcut("tab");
    settings.app.settle().expect("the focus moves");
    // The port's and the username's fields have none.
    assert_eq!(placeholders(&mut settings), ["", "", "••••••••"]);
    settings.finish();
}

#[gpui::test]
async fn a_pause_in_the_password_saves_nothing(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    type_into(&mut settings, "settings-subsonic-password", "fixture-pass");

    settings.app.cx.executor().advance_clock(CommittedTextField::DELAY);
    settings.app.settle().expect("the pause passes");

    assert!(settings.writes("set_subsonic_password").is_empty());

    // The field still has the typed text, so Enter sends the whole password.
    settings.window.type_text("word");
    settings.window.shortcut("enter");
    settings.app.settle().expect("the save returns");

    assert_eq!(settings.writes("set_subsonic_password"), ["fixture-password"]);
    settings.finish();
}

#[gpui::test]
async fn an_emptied_password_field_saves_nothing(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.config_edit = Err(refusal());
    library.servers.publish_subsonic(BridgeSubsonicView {
        password_saved: true,
        ..view(BridgeSubsonicStatus::Off, &[])
    });
    let mut settings = open_subsonic(library).await;
    activate(&mut settings);
    type_into(&mut settings, "settings-subsonic-password", "fixture-password");
    settings.window.shortcut("enter");
    settings.app.settle().expect("the refused save returns");
    settings.read_aloud();
    assert!(settings.window.alert_message().is_some());
    settings.window.screen_reader_click("DefaultButton", "OK");
    settings.app.settle().expect("the alert closes");
    assert_eq!(settings.window.alert_message(), None);
    type_into(&mut settings, "settings-subsonic-password", "");
    settings.window.shortcut("backspace");
    settings.app.settle().expect("the field is empty");
    assert_eq!(focused(&mut settings), "Password");

    let budget = WorkBudget::discrete("an_emptied_password_field_saves_nothing").allow_renders(
        "SettingsSidebarView",
        0,
        "the sidebar shows none of this",
    );
    settings.interaction(budget, |window| window.shortcut("tab"));

    assert_eq!(settings.writes("set_subsonic_password"), ["fixture-password"]);
    // The dots of the saved password show in the emptied field. The port's and the
    // username's fields have none.
    assert_eq!(placeholders(&mut settings), ["", "", "••••••••"]);
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn leaving_the_pane_saves_the_typed_username(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    activate(&mut settings);
    type_into(&mut settings, "settings-subsonic-username", "listener");

    settings.window.click("settings-pane-0");
    settings.app.settle().expect("the Appearance pane opens");

    assert_eq!(settings.writes("set_subsonic_username"), ["listener"]);
    settings.finish();
}

#[gpui::test]
async fn copying_the_address_uses_the_visible_url(_cx: &mut TestAppContext) {
    let address = BridgeServedAddress { url: SUBSONIC_ADDRESS.into(), interface: None };
    let running = BridgeSubsonicStatus::Running { addresses: vec![address] };
    let mut settings = open_subsonic(subsonic_on(view(running, &[]))).await;
    assert!(shows(&mut settings, SUBSONIC_ADDRESS));
    let copy = button(&mut settings, "Copy");

    let budget = WorkBudget::discrete("copying_the_address_uses_the_visible_url").allow_renders(
        "SettingsSidebarView",
        0,
        "the sidebar shows none of this",
    );
    settings.interaction(budget, |window| window.visual.simulate_click(copy, Modifiers::none()));

    let copied = settings.app.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(SUBSONIC_ADDRESS));
    settings.finish();
}

#[gpui::test]
async fn retry_sends_the_saved_subsonic_switch_again(_cx: &mut TestAppContext) {
    let causes = vec![BridgeSubsonicNotRunning::Failed { detail: "Permission denied".into() }];
    let mut settings = open_subsonic(subsonic_on(view(not_running(causes), &[]))).await;
    assert!(shows(&mut settings, "Start failed"));
    let servers = settings.app.host.libraries[0].servers.clone();
    let retry = button(&mut settings, "Retry");

    let budget = WorkBudget::discrete("retry_sends_the_saved_subsonic_switch_again").allow_draws(
        5,
        "the press, the release, the write's answer, what the server says, and the main window \
             behind, whose Activity button drops the server's attention",
    );
    let Settings { app, window, .. } = &mut settings;
    app.counted(budget, |app| {
        window.visual.simulate_click(retry, Modifiers::none());
        app.settle().expect("the retry returns");
        let address = BridgeServedAddress { url: SUBSONIC_ADDRESS.into(), interface: None };
        let running = BridgeSubsonicStatus::Running { addresses: vec![address] };
        servers.publish_subsonic(view(running, &[]));
    });

    assert_eq!(settings.writes("set_subsonic_enabled"), ["true"]);
    assert!(shows(&mut settings, SUBSONIC_ADDRESS));
    assert!(!shows(&mut settings, "Start failed"));
    settings.finish();
}

#[gpui::test]
async fn a_network_with_no_name_shows_its_interface(_cx: &mut TestAppContext) {
    let network = [("enp3s0", Some("192.0.2.25"))];
    let mut library = subsonic_on(view(BridgeSubsonicStatus::Off, &network));
    let config = library.config.as_mut().expect("the fake library has a config");
    config.subsonic.network = BridgeSubsonicNetwork::Interface { interface: "enp3s0".into() };
    let mut settings = open_subsonic(library).await;
    assert!(shows(&mut settings, "enp3s0"));

    settings.window.click("settings-subsonic-network");
    settings.app.settle().expect("the menu opens");

    assert!(shows(&mut settings, "enp3s0 · 192.0.2.25"));
    settings.finish();
}

#[gpui::test]
async fn a_disconnected_network_says_so_in_the_menu(_cx: &mut TestAppContext) {
    let causes = vec![BridgeSubsonicNotRunning::NetworkGone { interface: "wlan0".into() }];
    let networks = [("wlan0", None), ("tailscale0", Some("100.64.0.3"))];
    let mut library = subsonic_on(view(not_running(causes), &networks));
    let config = library.config.as_mut().expect("the fake library has a config");
    config.subsonic.network = BridgeSubsonicNetwork::Interface { interface: "wlan0".into() };
    let mut settings = open_subsonic(library).await;
    assert!(shows(&mut settings, "Not running: Wi-Fi is not connected"));

    settings.window.click("settings-subsonic-network");
    settings.app.settle().expect("the menu opens");

    assert!(shows(&mut settings, "Wi-Fi · not connected"));
    assert!(shows(&mut settings, "Tailscale · 100.64.0.3"));
    settings.finish();
}

/// The name of the control that has the focus.
fn focused(settings: &mut Settings) -> String {
    settings.app.cx.run_until_parked();
    settings.window.focused_aria()["label"].as_str().unwrap_or_default().to_owned()
}

#[gpui::test]
async fn tab_moves_through_the_subsonic_controls_in_order(_cx: &mut TestAppContext) {
    let mut settings = open_subsonic(FakeLibrary::new("library-1")).await;
    activate(&mut settings);
    settings.read_aloud();
    settings.window.click("settings-subsonic-port");

    let mut order = vec![focused(&mut settings)];
    for keys in ["tab", "tab", "shift-tab", "shift-tab", "shift-tab", "shift-tab"] {
        settings.window.shortcut(keys);
        order.push(focused(&mut settings));
    }

    let expected =
        ["Port", "Username", "Password", "Username", "Port", "Available on", "Subsonic server"];
    assert_eq!(order, expected);
    settings.finish();
}
