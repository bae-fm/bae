use std::collections::BTreeSet;

use icu_plurals::{PluralCategory, PluralRules};

use super::strings;
use crate::strings::{Argument, Strings};

/// Stands in for the strings in [`text!`], which gives it the number of the message a key names,
/// and answers with the plural categories that message has a form for.
struct Forms<'a>(&'a Strings);

impl Forms<'_> {
    fn render(&self, message: usize, _: &[Argument<'_>]) -> BTreeSet<PluralCategory> {
        self.0.plural_categories(message)
    }
}

mod every_locale_has_its_categories {
    use super::{strings, BTreeSet, Forms, PluralRules};

    fn check_forms(locale: &str) {
        let strings = strings(locale);
        assert_eq!(strings.locales().translation(), locale);
        let tag: icu_locale::Locale = locale.parse().expect("a locale");
        let rules = PluralRules::try_new_cardinal(tag.into()).expect("the locale's plural rules");
        let wanted: BTreeSet<_> = rules.categories().collect();
        let releases = text!(Forms(&strings), Localizable, "%lld releases", 0);
        assert_eq!(releases, wanted, "{locale}: %lld releases");
        let more = text!(Forms(&strings), Localizable, "%lld more releases", 0);
        assert_eq!(more, wanted, "{locale}: %lld more releases");
        let files = text!(Forms(&strings), Localizable, "%llu files", 0u64);
        assert_eq!(files, wanted, "{locale}: %llu files");
    }

    fn check(locale: &str, count: i64) {
        let strings = strings(locale);
        assert_eq!(strings.locales().translation(), locale);
        let check_text = |text: &str| {
            assert!(!text.is_empty() && !text.contains('%'), "{locale} {count}: {text}");
        };
        check_text(&text!(strings, Localizable, "%lld releases", count));
        check_text(&text!(strings, Localizable, "%lld more releases", count));
        check_text(&text!(strings, Localizable, "%llu files", count as u64));
    }

    macro_rules! counts {
        ($locale:literal, $($test:ident: $count:literal),+ $(,)?) => {
            $(
                #[test]
                fn $test() {
                    super::check($locale, $count);
                }
            )+
        };
    }

    macro_rules! locales {
        ($($test:ident: $locale:literal),+) => {
            $(
                mod $test {
                    #[test]
                    fn forms() {
                        super::check_forms($locale);
                    }

                    counts!($locale, zero: 0, one: 1, two: 2, three: 3, five: 5,
                        eleven: 11, hundred: 100, million: 1_000_000);
                }
            )+
        };
    }

    crate::shipped_locale_tests!(locales);
}

#[test]
fn english_singular() {
    let strings = strings("en-US");
    assert_eq!(text!(strings, Localizable, "%lld releases", 1), "1 release");
    assert_eq!(text!(strings, Localizable, "%llu files", 1u64), "1 file");
}

mod slavic_and_arabic_forms {
    use super::strings;

    macro_rules! cases {
        ($($test:ident: $locale:literal, $count:literal => $expected:literal),+ $(,)?) => {
            $(
                #[test]
                fn $test() {
                    let strings = strings($locale);
                    assert_eq!(text!(strings, Localizable, "%lld releases", $count), $expected);
                }
            )+
        };
    }

    cases! {
        polish_one: "pl-PL", 1 => "1 wydanie",
        polish_few: "pl-PL", 2 => "2 wydania",
        polish_many: "pl-PL", 5 => "5 wydań",
        arabic_zero: "ar-EG", 0 => "٠ إصدار",
        arabic_one: "ar-EG", 1 => "إصدار واحد",
        arabic_two: "ar-EG", 2 => "إصداران",
        arabic_few: "ar-EG", 3 => "٣ إصدارات",
        arabic_many: "ar-EG", 11 => "١١ إصدارًا",
        arabic_other: "ar-EG", 100 => "١٠٠ إصدار",
    }
}
