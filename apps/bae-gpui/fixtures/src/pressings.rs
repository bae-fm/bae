//! Found pressings of Low Tide Hours, as the design system's previews state them.

use bae_gpui_bae_kit::{
    bridge_edition_terms, bridge_media_terms, bridge_pressing_details, BridgeAgreements,
    BridgeCatalog, BridgeCreditLine, BridgeCreditedName, BridgeDiscogsDetail, BridgeLookupCatalog,
    BridgeLookupRef, BridgeMediaCount, BridgeMedium, BridgeMetadataResult, BridgePressing,
    BridgePressingFacts, BridgePressingLink, BridgePressingSection, BridgeReleaseArea,
    BridgeReleaseGroup, BridgeReleaseGroupSource, BridgeStatedLabelLine, BridgeTermsStatement,
    BridgeTextStatement, BridgeYearStatement,
};

/// What one pressing states, with both catalogs listing it and agreeing on each fact.
pub struct Listed {
    pub id: &'static str,
    pub year: Option<i32>,
    pub label: &'static str,
    pub catalog: &'static str,
    pub area: Option<BridgeReleaseArea>,
    pub medium: BridgeMedium,
    pub details: Vec<BridgeDiscogsDetail>,
}

pub fn us() -> Option<BridgeReleaseArea> {
    Some(BridgeReleaseArea::Country { code: "US".into() })
}

/// The 1992 CD on Harbor Records.
pub fn cd() -> Listed {
    Listed {
        id: "hr-1042",
        year: Some(1992),
        label: "Harbor Records",
        catalog: "HR-1042",
        area: us(),
        medium: BridgeMedium::Cd,
        details: Vec::new(),
    }
}

/// What MusicBrainz and Discogs call their records of the pressing `id`.
fn record_key(id: &str, catalog: BridgeLookupCatalog) -> String {
    let catalog = match catalog {
        BridgeLookupCatalog::MusicBrainz => "mb",
        BridgeLookupCatalog::Discogs => "discogs",
    };
    format!("{id}-{catalog}")
}

/// The pressing as the row of a run states it, linked to its MusicBrainz record.
pub fn pressing(listed: Listed) -> BridgePressing {
    let facts = BridgePressingFacts {
        area: listed.area,
        media: vec![BridgeMediaCount { medium: listed.medium, count: 1 }],
        status: None,
        packaging: None,
        discogs_details: listed.details,
    };
    let sources = [BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs];
    let releases = sources.map(|source| BridgeMetadataResult {
        source,
        release_id: record_key(listed.id, source),
        year: listed.year,
        facts: facts.clone(),
        barcodes: Vec::new(),
        source_group_id: Some("component-low-tide-hours".into()),
    });
    let areas = bridge_edition_terms(None, Vec::new(), facts.area.clone());
    BridgePressing {
        releases: releases.into(),
        labels: vec![BridgeStatedLabelLine {
            names: vec![listed.label.into()],
            catalog_numbers: vec![BridgeTextStatement {
                text: listed.catalog.into(),
                catalogs: Vec::new(),
            }],
        }],
        years: listed
            .year
            .map(|year| BridgeYearStatement { year, catalogs: Vec::new() })
            .into_iter()
            .collect(),
        document_failure: None,
        pick: BridgePressingLink {
            record: BridgeLookupRef {
                catalog: BridgeLookupCatalog::MusicBrainz,
                key: record_key(listed.id, BridgeLookupCatalog::MusicBrainz),
            },
            partners: Vec::new(),
        },
        areas: (!areas.is_empty())
            .then(|| BridgeTermsStatement { terms: areas, catalogs: Vec::new() })
            .into_iter()
            .collect(),
        media: vec![BridgeTermsStatement {
            terms: bridge_media_terms(facts.media.clone()),
            catalogs: Vec::new(),
        }],
        details: bridge_pressing_details(facts),
        chosen: false,
        pick_being_read: false,
        in_library: false,
        agreements: None,
    }
}

/// What the folder's own text agrees with about a pressing: nothing but `notes`, where given.
pub fn agrees_in_nothing(notes: Option<Vec<BridgeTextStatement>>) -> BridgeAgreements {
    BridgeAgreements {
        disc_id: false,
        barcode: false,
        catalog: false,
        label: false,
        year: false,
        country: false,
        notes,
    }
}

/// The folder's Disc ID and barcode agree with the pressing.
pub fn agreements() -> BridgeAgreements {
    BridgeAgreements { disc_id: true, barcode: true, ..agrees_in_nothing(None) }
}

/// Low Tide Hours by Mara Quill, on both catalogs, with `pressings` under it.
pub fn low_tide_hours(titles: &[&str], pressings: Vec<BridgePressing>) -> BridgeReleaseGroup {
    let source = |catalog: BridgeCatalog, page: &str| BridgeReleaseGroupSource {
        source: catalog,
        group_url: Some(page.parse().expect("a catalog's page is a web address")),
        album_links_unread: false,
    };
    BridgeReleaseGroup {
        id: titles.join(" / "),
        titles: titles.iter().map(ToString::to_string).collect(),
        artists: vec![BridgeCreditLine {
            names: vec![BridgeCreditedName { name: "Mara Quill".into(), join: None, link: None }],
        }],
        cover_art: None,
        sources: vec![
            source(
                BridgeCatalog::MusicBrainz,
                "https://musicbrainz.org/release-group/component-low-tide-hours",
            ),
            source(
                BridgeCatalog::Discogs,
                "https://www.discogs.com/master/component-low-tide-hours",
            ),
        ],
        sections: vec![BridgePressingSection {
            album: None,
            pressings,
            narrowed_out: Vec::new(),
            offers_rows: true,
            discogs_page: None,
            discogs_page_with_narrowed_out: None,
        }],
        offers_rows: true,
    }
}
