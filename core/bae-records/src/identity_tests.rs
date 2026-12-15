use super::*;

#[test]
fn a_fact_has_one_id_and_different_facts_do_not_share_one() {
    assert_eq!(work_person_id("w", "a", 0), work_person_id("w", "a", 0));
    assert_ne!(work_person_id("w", "a", 0), work_person_id("w", "a", 1));
    assert_ne!(
        person_id(Some("x"), None),
        person_id(None, Some("x")),
        "a MusicBrainz and a Discogs id with one spelling are different artists"
    );
    assert_eq!(person_id(Some("x"), Some("y")), person_id(Some("x"), None));
    assert_eq!(person_id(None, None), None);
    assert_ne!(label_id(Some("x"), None), person_id(Some("x"), None));
    assert_eq!(label_id(Some("x"), Some("y")), label_id(Some("x"), None));
    assert_eq!(label_id(None, None), None);
}
