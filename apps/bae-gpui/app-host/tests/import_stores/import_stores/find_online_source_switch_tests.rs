//! The words of the source switches that the Find online pane reads.

use bae_gpui_bae_kit::text;

/// The words that the source switches show, as `locale` has them.
fn source_switch_words(locale: &str) -> [String; 4] {
    let strings = crate::test_strings::strings_in(locale);
    [
        text!(strings, Localizable, "Search %@", "Discogs"),
        text!(strings, Localizable, "No source to search"),
        text!(strings, Localizable, "Add %@ to find more pressings", "Discogs"),
        text!(
            strings,
            Localizable,
            "Many regional releases, reissues and vinyl pressings are only on %@. Tokens are free: create one in your %@ account settings.",
            "Discogs",
            "Discogs"
        ),
    ]
    .map(|words| words.into_owned())
}

/// Each of those strings has its own words in `locale`, in a locale other than English.
fn assert_translated(locale: &str) {
    for (translated, english) in source_switch_words(locale).iter().zip(source_switch_words("en")) {
        assert!(
            locale == "en" || *translated != english,
            "{locale} has no translation of {english}"
        );
    }
}

mod the_source_switch_strings_ship_in_every_locale {
    macro_rules! locales {
        ($($test:ident: $locale:literal),+) => {
            $(
                #[test]
                fn $test() {
                    super::assert_translated($locale);
                }
            )+
        };
    }

    bae_gpui_bae_kit::shipped_locale_tests!(locales);
}
