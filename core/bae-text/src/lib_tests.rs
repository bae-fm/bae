use super::*;

#[test]
fn squash_keeps_only_letters_and_digits() {
    assert_eq!(squash("WPCR-80001"), "wpcr80001");
    assert_eq!(squash("WPCR 80001"), "wpcr80001");
    assert_eq!(squash("Ärtist Näme"), "artistname");
}

#[test]
fn a_stop_word_is_one_however_it_is_cased_or_accented() {
    assert!(is_stop_word("The"));
    assert!(is_stop_word("and"));
    assert!(is_stop_word("Dé"));
    assert!(!is_stop_word("Theory"));
    assert!(!is_stop_word("&"));
}
