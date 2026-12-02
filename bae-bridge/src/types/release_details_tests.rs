use super::*;
use crate::types::{BridgeFactTerm, BridgeTermLabel};
use bae_types::pressing::{MediaCount, Medium, PressingFacts, ReleaseStatus};

fn verbatim_term(text: &str) -> BridgeFactTerm {
    BridgeFactTerm::Worded { label: BridgeTermLabel::Verbatim { text: text.to_string() } }
}

fn line_of(fact: BridgeReleaseFact) -> BridgeFactLine {
    match fact {
        BridgeReleaseFact::Label { line }
        | BridgeReleaseFact::CatalogNumber { line }
        | BridgeReleaseFact::Country { line }
        | BridgeReleaseFact::Medium { line } => line,
        other => panic!("{other:?} is no line"),
    }
}

/// Label names and catalog numbers cross as one line each, joined with the
/// catalog's list separator for names.
#[test]
fn label_names_and_catalog_numbers_cross_as_lines_of_names() {
    let line = line_of(BridgeReleaseFact::from_core(core::ReleaseFact::Label {
        names: vec!["Label One".to_string(), "Label Two".to_string()],
    }));
    assert_eq!(
        line,
        BridgeFactLine {
            separator: BridgeTermLabel::Localized { key: "core.label.list_separator".to_string() },
            terms: vec![verbatim_term("Label One"), verbatim_term("Label Two")],
        }
    );
    let numbers = line_of(BridgeReleaseFact::from_core(core::ReleaseFact::CatalogNumber {
        numbers: vec!["CAT-1".to_string()],
    }));
    assert_eq!(numbers.terms, vec![verbatim_term("CAT-1")]);
}

/// The medium line names the media with their counts, then the details the
/// pressing's line names: an official status is no detail.
#[test]
fn the_medium_line_names_the_media_then_the_details() {
    let facts = PressingFacts {
        media: vec![MediaCount { medium: Medium::Cd, count: 2 }],
        status: Some(ReleaseStatus::Promotion),
        ..PressingFacts::default()
    };
    let line = line_of(BridgeReleaseFact::from_core(core::ReleaseFact::Medium { facts }));
    assert_eq!(
        line.separator,
        BridgeTermLabel::Localized { key: "core.audio.list_separator".to_string() }
    );
    assert_eq!(
        line.terms,
        vec![
            BridgeFactTerm::Counted {
                count: 2,
                label: BridgeTermLabel::Verbatim { text: "CD".to_string() },
            },
            BridgeFactTerm::Worded {
                label: BridgeTermLabel::Localized {
                    key: "core.pressing.status.promotion".to_string()
                },
            },
        ]
    );
    let official = PressingFacts {
        media: vec![MediaCount { medium: Medium::Cd, count: 1 }],
        status: Some(ReleaseStatus::Official),
        ..PressingFacts::default()
    };
    let line = line_of(BridgeReleaseFact::from_core(core::ReleaseFact::Medium { facts: official }));
    assert_eq!(line.terms.len(), 1);
}

/// The head says what the release states, and nothing for a line it states
/// no value of.
#[test]
fn the_head_has_a_line_only_when_the_release_states_a_value_of_it() {
    let sections = vec![BridgeReleaseSection::Release {
        facts: vec![
            BridgeReleaseFact::from_core(core::ReleaseFact::Label {
                names: vec!["Label One".to_string()],
            }),
            BridgeReleaseFact::from_core(core::ReleaseFact::Released { year: 1992 }),
        ],
    }];
    let head = BridgeReleaseHead::of(&sections);
    assert_eq!(head.year, Some(1992));
    let edition = head.edition.expect("a label makes an edition line");
    assert!(edition.label.is_some());
    assert!(edition.catalog_number.is_none() && edition.country.is_none());
    assert!(head.copy.is_none() && head.audio.is_none() && head.catalogs.is_empty());

    let empty = BridgeReleaseHead::of(&[]);
    assert!(empty.year.is_none() && empty.edition.is_none());
}
