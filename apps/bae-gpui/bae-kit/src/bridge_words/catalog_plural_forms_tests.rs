use super::strings;

#[test]
fn every_locale_has_its_categories() {
    for locale in crate::strings::shipped_locales() {
        let strings = strings(locale);
        for count in [0, 1, 2, 3, 5, 11, 100, 1_000_000] {
            let cases = [
                text!(strings, Localizable, "%lld releases", count),
                text!(strings, Localizable, "%lld more releases", count),
                text!(strings, Localizable, "%llu files", count as u64),
            ];
            for text in cases {
                assert!(!text.is_empty(), "{locale} {count}");
                assert!(!text.contains('%'), "{locale} {count}: {text}");
            }
        }
    }
}

#[test]
fn english_singular() {
    let strings = strings("en-US");
    assert_eq!(text!(strings, Localizable, "%lld releases", 1), "1 release");
    assert_eq!(text!(strings, Localizable, "%llu files", 1u64), "1 file");
}

#[test]
fn slavic_and_arabic_forms() {
    let pl = strings("pl-PL");
    assert_eq!(text!(pl, Localizable, "%lld releases", 1), "1 wydanie");
    assert_eq!(text!(pl, Localizable, "%lld releases", 2), "2 wydania");
    assert_eq!(text!(pl, Localizable, "%lld releases", 5), "5 wydań");
    let ar = strings("ar-EG");
    for (count, expected) in [
        (0, "٠ إصدار"),
        (1, "إصدار واحد"),
        (2, "إصداران"),
        (3, "٣ إصدارات"),
        (11, "١١ إصدارًا"),
        (100, "١٠٠ إصدار"),
    ] {
        assert_eq!(text!(ar, Localizable, "%lld releases", count), expected);
    }
}
