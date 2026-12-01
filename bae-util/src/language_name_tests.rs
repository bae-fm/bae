use super::*;

/// A language is named in itself, capitalized as a menu shows it.
#[test]
fn a_language_is_named_in_itself() {
    assert_eq!(own_name("sv").unwrap(), "Svenska");
    assert_eq!(own_name("en").unwrap(), "English");
    assert_eq!(own_name("de").unwrap(), "Deutsch");
    assert!(own_name("PT-br").unwrap().starts_with("Português ("));
}

/// A tag that is no language has no name.
#[test]
fn a_tag_that_is_no_language_has_no_name() {
    assert!(own_name("not a tag").is_err());
}
