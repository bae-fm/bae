use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{
    playback_settings_interaction_tests::{library, open_pane, receiver},
    Settings,
};

/// The Playback pane over one receiver, playback on it when `playing`.
async fn with_receiver(playing: bool) -> Settings {
    let library = library(|config| config.cast_enabled = true);
    library.set_receivers(vec![receiver(playing)]);
    open_pane(library).await
}

/// Opens the receiver's ⋯ menu.
fn open_receiver_menu(settings: &mut Settings) {
    let budget = WorkBudget::discrete("Open the receiver's menu");
    settings.interaction(budget, |window| window.click("more-receiver"));
    settings.read_aloud();
}

#[gpui::test]
async fn playing_on_a_receiver_updates_its_row(_cx: &mut TestAppContext) {
    let mut settings = with_receiver(false).await;
    settings.app.host.line.hold("cast_to");

    let budget = WorkBudget::discrete("playing_on_a_receiver_updates_its_row").allow_draws(
        8,
        "the press, the release, the connection under way, the connected list, core's answer, and \
         three draws of the main window behind, whose bar shows the cast as it connects",
    );
    let window = &mut settings.window;
    settings.app.counted(budget, |app| {
        window.click("cast-receiver");
        app.cx.run_until_parked();
        let texts = window.painted_texts();
        assert!(texts.iter().any(|(text, _)| text == "Connecting…"), "{texts:?}");
        // Core lists playback on the receiver once it is connected.
        app.host.libraries[0].set_receivers(vec![receiver(true)]);
        app.host.line.release("cast_to");
    });

    assert_eq!(settings.writes("cast_to"), ["receiver"]);
    let texts = settings.texts();
    assert!(texts.contains(&"Playing".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Connecting…".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn disconnecting_shows_the_receiver_kind(_cx: &mut TestAppContext) {
    let mut settings = with_receiver(true).await;
    open_receiver_menu(&mut settings);

    let budget = WorkBudget::discrete("disconnecting_shows_the_receiver_kind");
    settings
        .interaction(budget, |window| window.screen_reader_click("MenuItemRadio", "Disconnect"));

    assert_eq!(settings.writes("stop_casting"), [""]);
    let host = settings.app.host.clone();
    let budget = WorkBudget::discrete("disconnecting_shows_the_receiver_kind: the receiver list");
    settings.interaction(budget, |_| host.libraries[0].set_receivers(vec![receiver(false)]));
    let texts = settings.texts();
    assert!(texts.contains(&"Chromecast".to_string()), "{texts:?}");
    assert!(!texts.contains(&"Playing".to_string()), "{texts:?}");
    settings.finish();
}

#[gpui::test]
async fn opening_details_shows_the_receiver_popover(_cx: &mut TestAppContext) {
    let mut settings = with_receiver(false).await;
    // The receiver's row names its kind before the popover does.
    let kinds = |settings: &mut Settings| {
        settings.texts().iter().filter(|text| *text == "Chromecast").count()
    };
    let kinds_in_row = kinds(&mut settings);
    open_receiver_menu(&mut settings);

    let budget = WorkBudget::discrete("opening_details_shows_the_receiver_popover")
        .allow_draws(3, "the choice, the popover and its view taking the keys");
    settings.interaction(budget, |window| window.screen_reader_click("MenuItemRadio", "Details…"));

    let texts = settings.texts();
    for shown in ["Test Room", "Chromecast", "Test Model", "192.0.2.27"] {
        assert!(texts.contains(&shown.to_string()), "{shown}: {texts:?}");
    }
    settings.node("Group", "Test Room");
    assert_eq!(kinds(&mut settings), kinds_in_row + 1);
    settings.finish();
}

#[gpui::test]
async fn turning_off_while_playing_shows_the_receiver_name(_cx: &mut TestAppContext) {
    let mut settings = with_receiver(true).await;

    let budget = WorkBudget::discrete("turning_off_while_playing_shows_the_receiver_name")
        .allow_draws(4, "the press, the release, the question and its button taking the keys");
    settings.interaction(budget, |window| window.click("settings-play-on-other-devices"));

    let question = settings.node("AlertDialog", "Stop playing on Test Room?");
    assert_eq!(question["aria"]["role"], "AlertDialog");
    assert_eq!(settings.writes("set_cast_enabled"), Vec::<String>::new());
    assert_eq!(settings.node("Switch", "Play on other devices")["aria"]["toggled"], "True");
    settings.finish();
}

#[gpui::test]
async fn confirming_turn_off_hides_the_receiver_settings(_cx: &mut TestAppContext) {
    let mut settings = with_receiver(true).await;
    let texts = settings.texts();
    assert!(texts.contains(&"Test Room".to_string()), "{texts:?}");
    settings.window.click("settings-play-on-other-devices");
    settings.app.settle().expect("the question opens");
    settings.read_aloud();

    let budget = WorkBudget::discrete("confirming_turn_off_hides_the_receiver_settings")
        .allow_draws(4, "the choice, the closed question and the setting's new value");
    settings.interaction(budget, |window| window.screen_reader_click("DefaultButton", "Turn off"));

    assert_eq!(settings.writes("set_cast_enabled"), ["false"]);
    let texts = settings.texts();
    for hidden in ["Turn off", "Test Room", "Convert to"] {
        assert!(!texts.contains(&hidden.to_string()), "{hidden}: {texts:?}");
    }
    assert_eq!(settings.node("Switch", "Play on other devices")["aria"]["toggled"], "False");
    settings.finish();
}
