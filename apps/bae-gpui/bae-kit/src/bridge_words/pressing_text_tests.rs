//! A pressing's lines read the same shape whichever catalog stated it: the place and the media,
//! then what sets it apart.

use bae_bridge_shared::{
    bridge_media_terms, bridge_pressing_details, BridgeDiscogsDetail, BridgeMediaCount,
    BridgePackaging, BridgePressingFacts, BridgeRegion, BridgeReleaseStatus, BridgeTermLabel,
};

use super::{strings, BridgeText, PressingText};
use crate::{
    bridge_edition_terms, strings::Strings, BridgeEditionLabel, BridgeFactTerm, BridgeMedium,
    BridgeReleaseArea, BridgeReleaseName, BridgeWorkReleaseSummary,
};

fn english() -> Strings {
    strings("en-US")
}

/// Where a pressing was released and what it is made of, as core words them onto its record.
fn summary(facts: &BridgePressingFacts) -> String {
    let mut terms = bridge_edition_terms(None, Vec::new(), facts.area.clone());
    terms.extend(bridge_media_terms(facts.media.clone()));
    PressingText::line(&terms, &english())
}

fn details(facts: &BridgePressingFacts) -> String {
    PressingText::line(&bridge_pressing_details(facts.clone()), &english())
}

fn facts(area: BridgeReleaseArea) -> BridgePressingFacts {
    BridgePressingFacts {
        area: Some(area),
        media: Vec::new(),
        status: None,
        packaging: None,
        discogs_details: Vec::new(),
    }
}

#[test]
fn work_release_lists_medium_first() {
    let release = BridgeWorkReleaseSummary {
        release_id: "release".into(),
        album_id: "album".into(),
        album_title: "Album Title".into(),
        name: BridgeReleaseName::Named { name: "2014 reissue".into() },
        media: vec![BridgeFactTerm::Worded {
            label: BridgeTermLabel::Verbatim { text: "LP".into() },
        }],
        cover: None,
    };
    assert_eq!(release.text(&english()), "LP · 2014 reissue");
}

#[test]
fn both_catalogs_read_the_same_shape() {
    let cd = vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }];
    let country = BridgeReleaseArea::Country { code: "JP".into() };
    let music_brainz = BridgePressingFacts {
        media: cd.clone(),
        status: Some(BridgeReleaseStatus::Official),
        packaging: Some(BridgePackaging::JewelCase),
        ..facts(country.clone())
    };
    let discogs = BridgePressingFacts {
        media: cd,
        status: Some(BridgeReleaseStatus::Promotion),
        discogs_details: vec![BridgeDiscogsDetail::Reissue, BridgeDiscogsDetail::Flac],
        ..facts(country)
    };

    assert_eq!(summary(&music_brainz), summary(&discogs));
    assert_eq!(summary(&discogs), "Japan · CD");
    assert_eq!(
        details(&music_brainz),
        "Jewel case",
        "an official release is not set apart by being official"
    );
    assert_eq!(details(&discogs), "Promo · Reissue · FLAC");
}

#[test]
fn region_name() {
    let facts = facts(BridgeReleaseArea::Region { region: BridgeRegion::UkAndEurope });
    assert_eq!(summary(&facts), "UK & Europe");
}

#[test]
fn labels_carry_their_numbers() {
    let terms = bridge_edition_terms(
        Some(BridgeFactTerm::Year { year: 2001 }),
        vec![
            BridgeEditionLabel {
                name: Some("Harbor Records".into()),
                catalog_numbers: vec!["HR-1".into(), "HR-2".into()],
            },
            BridgeEditionLabel { name: None, catalog_numbers: vec!["TW-7".into()] },
        ],
        None,
    );
    assert_eq!(PressingText::line(&terms, &english()), "2001 · Harbor Records HR-1, HR-2, TW-7");
}
