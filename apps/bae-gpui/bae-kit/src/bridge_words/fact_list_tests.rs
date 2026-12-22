use bae_bridge_shared::BridgeReleaseName;

use super::{strings, BridgeText, DisplayError, FactList};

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
