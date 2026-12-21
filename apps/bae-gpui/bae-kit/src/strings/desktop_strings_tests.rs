use bae_bridge_shared::{BridgeMessage, BridgeMessageArg};
use std::cell::RefCell;
use std::rc::Rc;

use super::*;

fn preferences(languages: &[&str], numbers: Option<&str>) -> LocalePreferences {
    LocalePreferences {
        languages: languages.iter().map(ToString::to_string).collect(),
        numbers: numbers.map(str::to_owned),
        ..Default::default()
    }
}

fn strings(language: &str) -> Strings {
    Strings::new(
        preferences(&[language], None).resolve(),
        MessageBugs::new(|detail| panic!("{detail}")),
    )
}

#[test]
fn desktop_strings_matches_languages_in_preference_order() {
    for (languages, device, translation) in [
        (vec!["en-GB"], "en-GB", "en"),
        (vec!["is-IS", "pl-PL", "en"], "is-IS", "pl"),
        (vec!["en-GB", "pl"], "en-GB", "en"),
        (vec!["iw-IL"], "he-IL", "he"),
        (vec!["pt"], "pt", "pt-BR"),
        (vec!["pt-BR"], "pt-BR", "pt-BR"),
        (vec!["pt-AO"], "pt-AO", "pt-PT"),
        (vec!["zh-Hans-TW"], "zh-Hans-TW", "zh-Hans"),
        (vec!["zh-HK"], "zh-HK", "zh-Hant"),
        (vec!["zh-SG"], "zh-SG", "zh-Hans"),
        (vec!["no"], "nb", "nb"),
        (vec!["bad!tag", "pl"], "pl", "pl"),
        (vec![], "und", "en"),
    ] {
        let locales = preferences(&languages, None).resolve();
        assert_eq!(locales.device_language.to_string(), device);
        assert_eq!(catalog::LOCALES[locales.translation], translation);
    }
}

#[test]
fn desktop_strings_keeps_regional_extensions() {
    let locales = LocalePreferences {
        languages: vec!["en-GB".into()],
        numbers: Some("fr-CA-u-nu-arab".into()),
        time: Some("en-GB-u-hc-h12".into()),
        ..Default::default()
    }
    .resolve();
    assert_eq!(locales.numbers.to_string(), "fr-CA-u-nu-arab");
    assert_eq!(locales.time.to_string(), "en-GB-u-hc-h12");
}

#[test]
fn desktop_strings_uses_the_compiled_apple_tables() {
    let polish = strings("pl");
    assert!(matches!(text!(polish, Localizable, "Search"), Cow::Borrowed("Szukaj")));
    assert_eq!(text!(polish, History, "Everyone"), "Wszyscy");
    for (count, line) in [(1, "1 zaznaczony"), (2, "2 zaznaczone"), (5, "5 zaznaczonych")] {
        assert_eq!(text!(polish, Localizable, "%lld selected", count), line);
    }
    assert_eq!(
        text!(strings("ja"), Localizable, "Now playing, %@ by %@", "Track", "Artist"),
        "再生中、Artist の Track"
    );
}

#[test]
fn desktop_strings_uses_translation_grammar_and_regional_digits() {
    let arabic = strings("ar-EG");
    for (count, line) in [
        (0, "٠ ألبوم"),
        (1, "ألبوم واحد"),
        (2, "ألبومان"),
        (3, "٣ ألبومات"),
        (11, "١١ ألبومًا"),
        (100, "١٠٠ ألبوم"),
    ] {
        assert_eq!(
            arabic.count_label(&BridgeCountLabel { key: "core.library.album_count".into(), count }),
            line
        );
    }
    assert_eq!(text!(strings("he"), Core, "core.duration.hours", 2), "שעתיים");
    assert_eq!(
        text!(strings("en"), Core, "core.cast.ended", "Receiver"),
        "Playback on Receiver stopped."
    );
    let english = Strings::new(
        preferences(&["en"], Some("fr-FR")).resolve(),
        MessageBugs::new(|detail| panic!("{detail}")),
    );
    assert_eq!(
        text!(english, Core, "core.activity.releases_done", 1234, 2500),
        "1\u{202f}234 of 2\u{202f}500 releases"
    );
    assert_eq!(
        strings("en-US").count_label(&BridgeCountLabel {
            key: "core.library.album_count".into(),
            count: u64::MAX,
        }),
        "18,446,744,073,709,551,615 albums"
    );
}

#[test]
fn desktop_strings_binds_named_arguments_and_reports_bad_signatures_once() {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let captured = reports.clone();
    let strings = Strings::new(
        preferences(&["en"], None).resolve(),
        MessageBugs::new(move |detail| {
            captured.borrow_mut().push(detail.to_string());
        }),
    );
    let message = BridgeMessage {
        key: "core.activity.releases_done".into(),
        args: vec![
            BridgeMessageArg::new("total", "2".into()),
            BridgeMessageArg::new("done", "1".into()),
        ],
    };
    assert_eq!(strings.message(&message), "1 of 2 releases");

    let mut malformed = message.clone();
    malformed.args[0].value = "two".into();
    let unknown = BridgeMessage { key: "core.unknown".into(), args: Vec::new() };
    for message in [malformed, unknown] {
        assert_eq!(strings.message(&message), "Something went wrong.");
        assert_eq!(strings.message(&message), "Something went wrong.");
    }
    assert_eq!(reports.borrow().len(), 2);
    assert!(reports.borrow()[0].contains("total"));
    assert!(reports.borrow()[1].contains("core.unknown"));
}
