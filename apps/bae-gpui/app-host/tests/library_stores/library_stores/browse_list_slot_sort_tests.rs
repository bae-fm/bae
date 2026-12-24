use std::fs;

use bae_gpui_bae_kit::{
    BridgeSortDirection::{Ascending, Descending},
    BridgeSortField::{self, Artist, DateAdded, Title, Year},
};
use bae_gpui_services::{
    sort_criterion_representable::{SortCriteria, SortCriterionField},
    user_defaults_codable::BrowseSortPreferences,
};

#[expect(
    clippy::disallowed_methods,
    reason = "the test creates its own temporary desktop preferences directory"
)]
fn edition() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

#[expect(
    clippy::disallowed_methods,
    reason = "the test writes a device preference outside the library"
)]
fn saved(bytes: &[u8]) -> SortCriteria<BridgeSortField> {
    let edition = edition();
    fs::write(edition.path().join(BridgeSortField::FILE), bytes).unwrap();
    BrowseSortPreferences::new(edition.path()).read().unwrap()
}

#[test]
fn nothing_saved() {
    let edition = edition();
    let sort = BrowseSortPreferences::new(edition.path()).read::<BridgeSortField>().unwrap();
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn criteria_persist() {
    let edition = edition();
    let preferences = BrowseSortPreferences::new(edition.path());
    let mut sort = preferences.read::<BridgeSortField>().unwrap();
    sort.replace(DateAdded, Artist).unwrap();
    sort.add(Year);
    preferences.write(&sort).unwrap();
    let reopened = BrowseSortPreferences::new(edition.path()).read::<BridgeSortField>().unwrap();
    assert_eq!(reopened.terms(), &[(Artist, Descending), (Year, Ascending)]);
}

#[test]
fn unknown_field_fails_whole() {
    let sort = saved(
        br#"[{"field":{"title":{}},"direction":{"ascending":{}}},
        {"field":{"unknown":{}},"direction":{"ascending":{}}}]"#,
    );
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn plain_names_fail() {
    let sort = saved(br#"[{"field":"title","direction":"ascending"}]"#);
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn not_data() {
    assert_eq!(saved(b"title").terms(), &[(DateAdded, Descending)]);
}

#[test]
fn empty_list() {
    assert_eq!(saved(b"[]").terms(), &[(DateAdded, Descending)]);
}

#[test]
fn repeated_saved_field_sorts_by_default() {
    let sort = saved(
        br#"[{"field":{"artist":{}},"direction":{"ascending":{}}},
        {"field":{"artist":{}},"direction":{"descending":{}}}]"#,
    );
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
}

#[test]
fn edits_keep_criteria_valid() {
    let mut sort = SortCriteria::<BridgeSortField>::default();
    sort.remove(DateAdded);
    assert_eq!(sort.terms(), &[(DateAdded, Descending)]);
    sort.add(Artist);
    sort.add(Artist);
    sort.replace(DateAdded, Artist).unwrap();
    sort.replace(DateAdded, DateAdded).unwrap();
    assert!(sort.replace(Title, Year).is_err());
    assert_eq!(sort.terms(), &[(DateAdded, Descending), (Artist, Ascending)]);
    sort.set_direction(Artist, Descending).unwrap();
    sort.replace(Artist, Title).unwrap();
    sort.remove(DateAdded);
    assert_eq!(sort.terms(), &[(Title, Descending)]);
}
