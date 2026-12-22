use bae_bridge_shared::{BridgeAudioFormat, BridgeCountLabel};

use super::{strings, BridgeText, PressingText};

#[test]
fn years_are_not_grouped() {
    for locale in ["en", "fr", "de", "ar", "pl"] {
        let year = PressingText::year(1973, &strings(locale));
        assert!(!year.contains([',', '.', '\u{a0}', '\u{202f}']), "{locale}: {year}");
        assert_eq!(year.chars().count(), 4, "{locale}: {year}");
    }
    assert_eq!(PressingText::year(1973, &strings("fa")), "۱۹۷۳");
}

#[test]
fn counts_follow_the_locale() {
    let count = BridgeCountLabel { key: "core.library.album_count".into(), count: 12_345 };
    assert!(strings("fr").count_label(&count).contains("12\u{202f}345"));
    assert!(strings("de").count_label(&count).contains("12.345"));
}

#[test]
fn bitrate_units_are_translated() {
    let format = BridgeAudioFormat {
        codec: "MP3".into(),
        sample_rate_hz: 44_100,
        bits_per_sample: None,
        bitrate_kbps: Some(320),
        channels: 2,
    };
    for (locale, expected) in
        [("fr", "320 kbit/s"), ("pl", "320 kb/s"), ("ar-EG", "٣٢٠ كيلوبت/ث"), ("uk", "320 кбіт/с")]
    {
        assert!(format.text(&strings(locale)).replace('\u{a0}', " ").contains(expected));
    }
}
