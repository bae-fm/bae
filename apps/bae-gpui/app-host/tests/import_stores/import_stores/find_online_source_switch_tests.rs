//! The words of the source switches that the Find online pane reads.

use bae_gpui_bae_kit::{strings::shipped_locales, text};

#[test]
fn the_source_switch_strings_ship_in_every_locale() {
    let words = |locale: &str| {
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
    };
    let english = words("en");
    for locale in shipped_locales().iter().filter(|locale| **locale != "en") {
        for (translated, english) in words(locale).iter().zip(&english) {
            assert_ne!(translated, english, "{locale} has no translation of {english}");
        }
    }
}
