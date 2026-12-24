use bae_gpui_bae_kit::text;
use bae_gpui_bae_kit_services::{cast_toggle_action, CastToggleAction};
use gpui::TestAppContext;

use super::playback_settings_interaction_tests::{library, open_pane};
use crate::test_strings::strings_in;

#[test]
fn enabling_applies_directly() {
    assert_eq!(cast_toggle_action(true, None), CastToggleAction::Apply(true));
    assert_eq!(
        cast_toggle_action(true, Some("Living Room Speaker")),
        CastToggleAction::Apply(true)
    );
}

#[test]
fn disabling_idle_applies_directly() {
    assert_eq!(cast_toggle_action(false, None), CastToggleAction::Apply(false));
}

#[test]
fn disabling_while_casting_confirms() {
    assert_eq!(
        cast_toggle_action(false, Some("Living Room Speaker")),
        CastToggleAction::ConfirmDisconnect("Living Room Speaker")
    );
}

#[gpui::test]
async fn browses_while_the_window_is_open(_cx: &mut TestAppContext) {
    let mut settings = open_pane(library(|config| config.cast_enabled = true)).await;
    assert_eq!(settings.writes("start_discovery"), ["SettingsPage"]);
    assert_eq!(settings.writes("stop_discovery"), Vec::<String>::new());

    settings.window.visual.update(|window, _| window.remove_window());
    settings.app.settle().expect("the window closes");

    assert_eq!(settings.writes("start_discovery"), ["SettingsPage"]);
    assert_eq!(settings.writes("stop_discovery"), ["SettingsPage"]);
    settings.finish();
}

mod play_on_strings_have_every_localization {
    use super::*;

    macro_rules! locales {
        ($($test:ident: $locale:literal),+) => {
            $(
                #[test]
                fn $test() {
                    assert_translated($locale);
                }
            )+
        };
    }

    bae_gpui_bae_kit::shipped_locale_tests!(locales);
}

/// The strings that say what Play on does, as `locale` has them.
fn play_on_words(locale: &'static str) -> Vec<String> {
    let strings = strings_in(locale);
    [
        text!(strings, Localizable, "Play on…"),
        text!(strings, Localizable, "Playing on %@", "Den"),
        text!(strings, Localizable, "No receivers found"),
        text!(strings, Localizable, "Play on other devices"),
        text!(strings, Localizable, "Scan for Cast, AirPlay, and UPnP receivers on your network."),
        text!(strings, Localizable, "Stop playing on %@?", "Den"),
        text!(strings, Localizable, "Could not play on %@", "Den"),
        text!(strings, Localizable, "Could not play on the receiver"),
        text!(strings, Localizable, "Turn off"),
        text!(strings, Localizable, "Receivers on your network"),
        text!(strings, Localizable, "Looking for receivers…"),
        text!(strings, Core, "ui.gpui.settings.playback.restores"),
        text!(strings, Core, "ui.gpui.settings.playback.restore_unread"),
        text!(strings, Core, "ui.gpui.settings.playback.loudness_off"),
        text!(strings, Core, "ui.gpui.settings.playback.loudness_track"),
        text!(strings, Core, "ui.gpui.settings.playback.loudness_album"),
        text!(strings, Core, "ui.gpui.settings.playback.convert_to"),
    ]
    .into_iter()
    .map(|word| word.into_owned())
    .collect()
}

/// Every one of those strings has words in `locale`, its own ones in a locale other than English.
fn assert_translated(locale: &'static str) {
    for (translated, source) in play_on_words(locale).into_iter().zip(play_on_words("en")) {
        assert!(!translated.is_empty(), "{locale} has no wording for {source:?}");
        assert!(
            locale == "en" || translated != source,
            "{locale} uses the source wording for {source:?}"
        );
    }
}
