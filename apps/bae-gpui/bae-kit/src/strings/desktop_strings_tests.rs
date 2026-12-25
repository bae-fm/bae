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

fn assert_locale(languages: &[&str], device: &str, translation: &str) {
    let locales = preferences(languages, None).resolve();
    assert_eq!(locales.device_language.to_string(), device);
    assert_eq!(locales.translation(), translation);
}

#[test]
fn desktop_strings_british_english() {
    assert_locale(&["en-GB"], "en-GB", "en");
}

#[test]
fn desktop_strings_second_preference() {
    assert_locale(&["is-IS", "pl-PL", "en"], "is-IS", "pl");
}

#[test]
fn desktop_strings_first_matching_preference() {
    assert_locale(&["en-GB", "pl"], "en-GB", "en");
}

#[test]
fn desktop_strings_hebrew_alias() {
    assert_locale(&["iw-IL"], "he-IL", "he");
}

#[test]
fn desktop_strings_bare_portuguese() {
    assert_locale(&["pt"], "pt", "pt-BR");
}

#[test]
fn desktop_strings_brazilian_portuguese() {
    assert_locale(&["pt-BR"], "pt-BR", "pt-BR");
}

#[test]
fn desktop_strings_angolan_portuguese() {
    assert_locale(&["pt-AO"], "pt-AO", "pt-PT");
}

#[test]
fn desktop_strings_explicit_chinese_script() {
    assert_locale(&["zh-Hans-TW"], "zh-Hans-TW", "zh-Hans");
}

#[test]
fn desktop_strings_traditional_chinese() {
    assert_locale(&["zh-HK"], "zh-HK", "zh-Hant");
}

#[test]
fn desktop_strings_simplified_chinese() {
    assert_locale(&["zh-SG"], "zh-SG", "zh-Hans");
}

#[test]
fn desktop_strings_norwegian_alias() {
    assert_locale(&["no"], "nb", "nb");
}

#[test]
fn desktop_strings_invalid_preference() {
    assert_locale(&["bad!tag", "pl"], "pl", "pl");
}

#[test]
fn desktop_strings_absent_preference() {
    assert_locale(&[], "und", "en");
}

#[test]
fn desktop_strings_keeps_regional_extensions() {
    let locales = preferences(&["en-GB"], Some("fr-CA-u-nu-arab")).resolve();
    assert_eq!(locales.numbers.to_string(), "fr-CA-u-nu-arab");
}

#[test]
fn desktop_strings_uses_the_compiled_apple_tables() {
    let polish = strings("pl");
    assert!(matches!(text!(polish, Localizable, "Search"), Cow::Borrowed("Szukaj")));
    assert_eq!(text!(polish, History, "Everyone"), "Wszyscy");
}

#[test]
fn desktop_strings_reorders_japanese_arguments() {
    assert_eq!(
        text!(strings("ja"), Localizable, "Now playing, %@ by %@", "Track", "Artist"),
        "再生中、Artist の Track"
    );
}

fn assert_polish_selected_count(count: i64, line: &str) {
    assert_eq!(text!(strings("pl"), Localizable, "%lld selected", count), line);
}

#[test]
fn desktop_strings_polish_selected_1() {
    assert_polish_selected_count(1, "1 zaznaczony");
}

#[test]
fn desktop_strings_polish_selected_2() {
    assert_polish_selected_count(2, "2 zaznaczone");
}

#[test]
fn desktop_strings_polish_selected_5() {
    assert_polish_selected_count(5, "5 zaznaczonych");
}

fn assert_arabic_album_count(count: u64, line: &str) {
    assert_eq!(
        strings("ar-EG")
            .count_label(&BridgeCountLabel { key: "core.library.album_count".into(), count }),
        line
    );
}

#[test]
fn desktop_strings_arabic_albums_0() {
    assert_arabic_album_count(0, "٠ ألبوم");
}

#[test]
fn desktop_strings_arabic_albums_1() {
    assert_arabic_album_count(1, "ألبوم واحد");
}

#[test]
fn desktop_strings_arabic_albums_2() {
    assert_arabic_album_count(2, "ألبومان");
}

#[test]
fn desktop_strings_arabic_albums_3() {
    assert_arabic_album_count(3, "٣ ألبومات");
}

#[test]
fn desktop_strings_arabic_albums_11() {
    assert_arabic_album_count(11, "١١ ألبومًا");
}

#[test]
fn desktop_strings_arabic_albums_100() {
    assert_arabic_album_count(100, "١٠٠ ألبوم");
}

#[test]
fn desktop_strings_hebrew_dual() {
    assert_eq!(text!(strings("he"), Core, "core.duration.hours", 2), "שעתיים");
}

#[test]
fn desktop_strings_resolves_the_explicit_cast_key() {
    assert_eq!(
        text!(strings("en"), Core, "core.cast.ended", "Receiver"),
        "Playback on Receiver stopped."
    );
}

#[test]
fn desktop_strings_formats_french_numbers_in_english_text() {
    let english = Strings::new(
        preferences(&["en"], Some("fr-FR")).resolve(),
        MessageBugs::new(|detail| panic!("{detail}")),
    );
    assert_eq!(
        text!(english, Core, "core.activity.releases_done", 1234, 2500),
        "1\u{202f}234 of 2\u{202f}500 releases"
    );
}

#[test]
fn desktop_strings_formats_u64_maximum() {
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
    assert_eq!(strings.message(&malformed), "Something went wrong.");
    assert_eq!(strings.message(&malformed), "Something went wrong.");
    assert_eq!(strings.message(&unknown), "Something went wrong.");
    assert_eq!(strings.message(&unknown), "Something went wrong.");
    assert_eq!(reports.borrow().len(), 2);
    assert!(reports.borrow()[0].contains("total"));
    assert!(reports.borrow()[1].contains("core.unknown"));
}

#[test]
fn desktop_strings_reorders_japanese_bridge_progress() {
    let progress = BridgeMessage {
        key: "core.download.bytes_progress".into(),
        args: vec![
            BridgeMessageArg::new("done", "1 MB".into()),
            BridgeMessageArg::new("total", "4 MB".into()),
        ],
    };
    assert_eq!(strings("ja").message(&progress), "4 MB中1 MB");
}

#[test]
fn desktop_strings_omits_hebrew_bridge_count() {
    let hours = BridgeMessage {
        key: "core.duration.hours".into(),
        args: vec![BridgeMessageArg::new("hours", "2".into())],
    };
    assert_eq!(strings("he").message(&hours), "שעתיים");
}

fn assert_wait(language: &str, seconds: u64, line: &str) {
    assert_eq!(strings(language).wait_duration(seconds), line);
}

#[test]
fn desktop_strings_hebrew_wait_zero() {
    assert_wait("he", 0, "0 שניות");
}

#[test]
fn desktop_strings_hebrew_wait_seconds() {
    assert_wait("he", 5, "5 שניות");
}

#[test]
fn desktop_strings_hebrew_wait_minute() {
    assert_wait("he", 60, "1 דקה");
}

#[test]
fn desktop_strings_hebrew_wait_hours() {
    assert_wait("he", 7_200, "שעתיים");
}

#[test]
fn desktop_strings_arabic_wait_zero() {
    assert_wait("ar", 0, "0 ثانية");
}

#[test]
fn desktop_strings_arabic_wait_seconds() {
    assert_wait("ar", 5, "5 ثوان");
}

#[test]
fn desktop_strings_arabic_wait_minute() {
    assert_wait("ar", 60, "دقيقة");
}

#[test]
fn desktop_strings_arabic_wait_hours() {
    assert_wait("ar", 7_200, "ساعتان");
}
