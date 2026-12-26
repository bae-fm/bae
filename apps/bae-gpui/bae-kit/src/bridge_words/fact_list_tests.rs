use std::cell::RefCell;
use std::rc::Rc;

use bae_bridge_people::BridgeCatalogSays;
use bae_bridge_shared::{BridgeReleaseArea, BridgeReleaseName};

use super::{strings, BridgeText, CatalogSaysLine, DisplayError, FactList};
use crate::{
    strings::{LocalePreferences, MessageBugs, Strings},
    text_direction::TextDirection,
};

#[test]
fn joins_facts() {
    let strings = strings("en-US");
    let separator = FactList::separator(&strings);
    assert_eq!(
        FactList::joined([Some("Vinyl"), Some("1973")], &strings),
        format!("Vinyl{separator}1973")
    );
}

#[test]
fn skips_missing_facts() {
    let strings = strings("en-US");
    let separator = FactList::separator(&strings);
    assert_eq!(
        FactList::joined([None, Some("Vinyl"), Some(""), Some("UK")], &strings),
        format!("Vinyl{separator}UK")
    );
    assert!(FactList::joined([None, Some("")], &strings).is_empty());
}

#[test]
fn glyph_has_no_spaces() {
    let strings = strings("en-US");
    let glyph = FactList::glyph(&strings);
    assert!(!glyph.is_empty());
    assert!(FactList::separator(&strings).contains(glyph));
    assert_eq!(glyph, glyph.trim());
}

#[test]
fn context_line() {
    let error = DisplayError::new("Disk full".into());
    assert_eq!(
        error.adding_context("Save failed", &strings("en-US")).line,
        "Save failed: Disk full"
    );
}

#[test]
fn described_name() {
    let name = BridgeReleaseName::Described { year: Some(1997), media: vec![] };
    assert_eq!(name.text(&strings("en-US")), "1997");
}

#[test]
fn catalog_says_omits_missing_subtitle() {
    let says = BridgeCatalogSays::MusicBrainz {
        disambiguation: None,
        kind: None,
        country: None,
        begin: None,
        end: None,
    };
    assert_eq!(says.line(&strings("en-US")), None);
}

#[test]
fn catalog_says_uses_the_readers_comma() {
    let says = BridgeCatalogSays::MusicBrainz {
        disambiguation: Some("String quartet".into()),
        kind: None,
        country: Some("DE".into()),
        begin: Some("1997".into()),
        end: None,
    };
    let line = says.line(&strings("ar")).expect("the facts make a line");
    assert!(line.starts_with('\u{2067}'), "{line:?}");
    assert_eq!(TextDirection::without_isolates(&line), "String quartet، DE، 1997");
}

#[test]
fn invalid_country_reports_a_bug() {
    let reports = Rc::new(RefCell::new(Vec::new()));
    let captured = reports.clone();
    let strings = Strings::new(
        LocalePreferences::default().resolve(),
        MessageBugs::new(move |detail| captured.borrow_mut().push(detail.to_string())),
    );
    let area = BridgeReleaseArea::Country { code: "invalid".into() };
    assert_eq!(area.text(&strings), "Something went wrong.");
    assert_eq!(
        reports.borrow().as_slice(),
        ["The app could not parse a country code: \"invalid\" (Invalid subtag)"]
    );
}
