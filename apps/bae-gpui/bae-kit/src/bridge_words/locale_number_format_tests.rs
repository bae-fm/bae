use std::cmp::Ordering;

use bae_bridge_shared::{BridgeAudioFormat, BridgeCountLabel};

use super::{strings, BridgeText, PressingText};
use crate::strings::{LocalePreferences, MessageBugs, Strings};

mod years_are_not_grouped {
    use super::*;

    macro_rules! cases {
        ($($locale:ident),+ $(,)?) => {
            $(
                #[test]
                fn $locale() {
                    let year = PressingText::year(1973, &strings(stringify!($locale)));
                    assert!(!year.contains([',', '.', '\u{a0}', '\u{202f}']), "{year}");
                    assert_eq!(year.chars().count(), 4, "{year}");
                }
            )+
        };
    }

    cases!(en, fr, de, ar, pl);

    #[test]
    fn fa() {
        assert_eq!(PressingText::year(1973, &strings("fa")), "۱۹۷۳");
    }
}

#[test]
fn root_name_order_uses_untailored_collation() {
    let locales = LocalePreferences {
        languages: vec!["sv".into()],
        root_name_order: true,
        ..Default::default()
    };
    let root = Strings::new(locales.resolve(), MessageBugs::new(|detail| panic!("{detail}")));
    assert_eq!(root.compare_names("Å", "Z"), Ordering::Less);
    assert_eq!(strings("sv").compare_names("Å", "Z"), Ordering::Greater);
}

#[test]
fn counts_follow_the_locale() {
    let count = BridgeCountLabel { key: "core.library.album_count".into(), count: 12_345 };
    assert!(strings("fr").count_label(&count).contains("12\u{202f}345"));
    assert!(strings("de").count_label(&count).contains("12.345"));
}

mod bitrate_units_are_translated {
    use super::*;

    fn check(locale: &str, expected: &str) {
        let format = BridgeAudioFormat {
            codec: "MP3".into(),
            sample_rate_hz: 44_100,
            bits_per_sample: None,
            bitrate_kbps: Some(320),
            channels: 2,
        };
        let label = format.text(&strings(locale)).replace('\u{a0}', " ");
        assert!(label.contains(expected), "{label}");
    }

    macro_rules! cases {
        ($($test:ident: $locale:literal => $expected:literal),+ $(,)?) => {
            $(
                #[test]
                fn $test() {
                    check($locale, $expected);
                }
            )+
        };
    }

    cases! {
        french: "fr" => "320 kbit/s",
        polish: "pl" => "320 kb/s",
        arabic: "ar-EG" => "٣٢٠ كيلوبت/ث",
        ukrainian: "uk" => "320 кбіт/с",
    }
}
