use crate::test_strings::strings_in;

#[test]
fn ignores_case() {
    let english = strings_in("en");
    assert!(english.has_prefix_ignoring_case("Zörvik", "zör"));
    assert!(english.has_prefix_ignoring_case("ÉLVARN", "él"));
    assert!(!english.has_prefix_ignoring_case("Zörvik", "zorvik"));
}

#[test]
fn empty_prefix() {
    let english = strings_in("en");
    assert!(english.has_prefix_ignoring_case("abc", ""));
    assert!(english.has_prefix_ignoring_case("", ""));
}

#[test]
fn turkish_dotted_i() {
    let turkish = strings_in("tr");
    let english = strings_in("en");
    assert!(turkish.has_prefix_ignoring_case("ISTANBUL", "ıst"));
    assert!(turkish.has_prefix_ignoring_case("İstanbul", "ist"));
    assert!(!english.has_prefix_ignoring_case("ISTANBUL", "ıst"));
    assert!(!english.has_prefix_ignoring_case("İstanbul", "ist"));
}
