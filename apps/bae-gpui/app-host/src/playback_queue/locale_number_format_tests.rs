use bae_gpui_bae_kit::{
    strings::{LocalePreferences, MessageBugs, Strings},
    BridgeDurationClock,
};

fn strings(locale: &str) -> Strings {
    Strings::new(
        LocalePreferences { languages: vec![locale.into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    )
}

#[test]
fn latin_clocks() {
    for locale in ["en", "fr", "de", "ja"] {
        let strings = strings(locale);
        assert_eq!(strings.desktop_duration(BridgeDurationClock::of_length(187_000)), "3:07");
        assert_eq!(strings.desktop_duration(BridgeDurationClock::of_length(4_354_000)), "1:12:34");
        assert_eq!(
            strings.desktop_duration(BridgeDurationClock::of_length(360_000_000)),
            "100:00:00"
        );
    }
}

#[test]
fn countdown_sign() {
    let clock = BridgeDurationClock { negative: true, hours: None, minutes: 0, seconds: 42 };
    assert_eq!(strings("de").desktop_duration(clock), "-0:42");
    let arabic = strings("ar").desktop_duration(clock);
    assert!(arabic.ends_with("-0:42") || arabic.ends_with("-٠:٤٢"), "{arabic:?}");
    assert!(arabic.starts_with('\u{200e}') || arabic.starts_with('\u{061c}'), "{arabic:?}");
}

#[test]
fn locale_digits() {
    let clock = BridgeDurationClock::of_length(187_000);
    assert_eq!(strings("fa").desktop_duration(clock), "۳:۰۷");
}
