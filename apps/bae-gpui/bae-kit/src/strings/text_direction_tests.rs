use super::*;

fn strings(language: &str) -> Strings {
    let locales = LocalePreferences { languages: vec![language.into()], ..Default::default() };
    Strings::new(locales.resolve(), MessageBugs::new(|detail| panic!("{detail}")))
}

fn busy(strings: &Strings, receiver: &str) -> String {
    text!(strings, Core, "core.error.category.airplay_busy", receiver).into_owned()
}

#[test]
fn a_sentence_that_starts_in_its_own_direction_has_no_mark() {
    let hebrew = text!(strings("he"), Core, "core.error.category.internal");
    assert!(!hebrew.contains(['\u{2066}', '\u{2067}']), "{hebrew:?}");
    let english = text!(strings("en-US"), Core, "core.error.category.internal");
    assert!(!english.contains(['\u{2066}', '\u{2067}']), "{english:?}");
}

#[test]
fn a_latin_name_in_an_english_sentence_has_no_mark() {
    assert_eq!(
        busy(&strings("en-US"), "Abcd"),
        "Abcd is pairing with another device. Try again when it is done."
    );
}

#[test]
fn a_latin_name_in_a_hebrew_sentence_is_isolated() {
    assert_eq!(
        busy(&strings("he"), "Abcd"),
        "\u{2068}Abcd\u{2069} מבצע כעת התאמה עם מכשיר אחר. נסו שוב כשהוא יסיים."
    );
}

#[test]
fn a_latin_name_that_ends_with_a_bracket_is_isolated_in_a_hebrew_sentence() {
    let sentence = busy(&strings("he"), "Abcd (ef)");
    assert!(sentence.starts_with("\u{2068}Abcd (ef)\u{2069} "), "{sentence:?}");
}

#[test]
fn a_latin_term_has_no_mark() {
    assert_eq!(text!(strings("he"), Core, "ui.gpui.key.control"), "Ctrl");
}

#[test]
fn a_number_with_a_latin_unit_has_no_mark() {
    assert_eq!(text!(strings("he"), Localizable, "%@ MB", "12"), "12 MB");
}

#[test]
fn a_text_of_digits_and_signs_has_no_mark() {
    assert_eq!(text!(strings("he"), Localizable, "%@ → %@", "1", "2"), "1 ← 2");
}

#[test]
fn a_name_of_digits_and_signs_is_isolated_in_a_hebrew_sentence() {
    let sentence = busy(&strings("he"), "1 - 2");
    assert!(sentence.starts_with("\u{2068}1 - 2\u{2069} "), "{sentence:?}");
}

#[test]
fn a_number_in_a_hebrew_sentence_has_no_mark() {
    let sentence = busy(&strings("he"), "12");
    assert!(sentence.starts_with("12 "), "{sentence:?}");
}

#[test]
fn a_sentence_inside_a_sentence_keeps_its_direction() {
    let strings = strings("he");
    let reason = text!(strings, Core, "ui.gpui.settings.subsonic.password_note");
    assert!(reason.starts_with("\u{2067}bae "), "{reason:?}");
    let notice = text!(strings, Core, "core.import.invalid.notice", &reason, "אבג");
    assert_eq!(notice, format!("\u{2068}{reason}\u{2069}. אבג"));
}

#[test]
fn a_list_of_one_name_is_the_name() {
    assert_eq!(strings("he").and_list(["Abcd"].into_iter()), "Abcd");
}

#[test]
fn a_list_reads_in_its_translation() {
    let list = strings("he").and_list(["Abcd", "אבג"].into_iter());
    assert!(list.starts_with("\u{2068}Abcd\u{2069}"), "{list:?}");
    assert_eq!(TextDirection::of_line(&list), TextDirection::RightToLeft);
}
