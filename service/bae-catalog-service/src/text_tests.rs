use super::*;

#[test]
fn words_drop_accents_and_case() {
    assert_eq!(words("Ärger & Søn"), ["arger", "and", "son"]);
}

#[test]
fn a_chinese_character_is_a_word_and_matches_its_simplified_form() {
    assert_eq!(words("樂隊 Live"), ["乐", "队", "live"]);
    assert_eq!(words("乐队"), ["乐", "队"]);
}

#[test]
fn an_acronym_and_a_possessive_are_one_word() {
    assert_eq!(words("U.S.A. Ann's 1990-2000"), ["usa", "ann", "1990-2000"]);
}

#[test]
fn a_label_is_asked_for_by_its_words_in_order() {
    let stored = label_terms("Label Records Group");
    assert!(asked_label_terms("label records").iter().all(|term| stored.contains(term)));
    assert!(!asked_label_terms("records label").iter().all(|term| stored.contains(term)));
}
