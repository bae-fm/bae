use super::*;
use bae_bridge_shared::{BridgeFactTerm, BridgeTermLabel};
use bae_types::pressing::{MediaCount, Medium, PressingFacts, ReleaseStatus};

fn verbatim_term(text: &str) -> BridgeFactTerm {
    BridgeFactTerm::Worded { label: BridgeTermLabel::Verbatim { text: text.to_string() } }
}

/// Label names and catalog numbers cross as one line each, joined with the
/// catalog's list separator for names.
#[test]
fn label_names_and_catalog_numbers_cross_as_lines_of_names() {
    let line = BridgeFactLine::names(vec!["Label One".to_string(), "Label Two".to_string()]);
    assert_eq!(
        line,
        BridgeFactLine {
            separator: BridgeTermLabel::Localized { key: "core.label.list_separator".to_string() },
            terms: vec![verbatim_term("Label One"), verbatim_term("Label Two")],
        }
    );
    let numbers = BridgeFactLine::names(vec!["CAT-1".to_string()]);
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
    let line = BridgeFactLine::medium(facts);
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
    let line = BridgeFactLine::medium(official);
    assert_eq!(line.terms.len(), 1);
}
