use super::strings;

mod every_locale_has_its_categories {
    use super::strings;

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
        ($($test:ident: $locale:literal),+ $(,)?) => {
            $(
                mod $test {
                    counts!($locale, zero: 0, one: 1, two: 2, three: 3, five: 5,
                        eleven: 11, hundred: 100, million: 1_000_000);
                }
            )+

            #[test]
            fn covers_shipped_locales() {
                let mut tested = [$($locale),+];
                tested.sort_unstable();
                let mut shipped = crate::strings::shipped_locales().to_vec();
                shipped.sort_unstable();
                assert_eq!(tested.as_slice(), shipped.as_slice());
            }
        };
    }

    locales! {
        ar: "ar", bg: "bg", cs: "cs", da: "da", de: "de", el: "el", en: "en",
        es: "es", fi: "fi", fr: "fr", he: "he", hr: "hr", hu: "hu", it: "it",
        ja: "ja", ko: "ko", nb: "nb", nl: "nl", pl: "pl", pt_br: "pt-BR",
        pt_pt: "pt-PT", ro: "ro", sk: "sk", sv: "sv", tr: "tr", uk: "uk",
        zh_hans: "zh-Hans", zh_hant: "zh-Hant",
    }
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
