//! What Find online reads of the folders that the boards open on it.

use bae_gpui_bae_kit::{
    BridgeAgreements, BridgeBarcodeStep, BridgeCandidateCards, BridgeCandidateRuntimeSnapshot,
    BridgeCatalog, BridgeCatalogCandidate, BridgeCatalogStep, BridgeChipLook, BridgeChipState,
    BridgeChipTrailing, BridgeCoverImageType, BridgeCoverLabel, BridgeDiscIdRow, BridgeDiscIdStep,
    BridgeDiscogsDetail, BridgeIdentifierKind, BridgeIdentifyRun, BridgeIdentifyState,
    BridgeIsrcStep, BridgeLookupCatalog, BridgeLookupFailure, BridgeLookupState, BridgeMedium,
    BridgePressing, BridgePressingSection, BridgeRegion, BridgeReleaseArea, BridgeReleaseGroup,
    BridgeReleaseGroupSource, BridgeRemoteCover, BridgeSearchCards, BridgeSearchHead,
    BridgeSearchQuery, BridgeSearchSources, BridgeSearchStatus, BridgeSearchStep,
    BridgeShownIdentifyState, BridgeSignalValueRow, BridgeSourceSearch, BridgeSourceSearchEntry,
    BridgeTextStatement, BridgeTypedSearchHead, BridgeYearStatement,
};
use bae_gpui_fake_core::{FakeCandidate, FakeIdentify};

use super::{
    panes::{catalog_cover, low_tide_hours_on_find_online, not_found},
    rows::Folder,
};
use crate::{main_window::credit, pressings};

/// What a finished run of Low Tide Hours shows besides its three releases.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Matches {
    /// Nothing more.
    Plain,
    /// Thirty catalog numbers that no release confirms.
    LongCatalog,
    /// Ten ISRCs, and a pressing whose records state the year and the notes differently.
    RecordsDiffer,
}

/// The numbers the folder's text offers that no release confirms.
const CANDIDATES: [&str; 30] = [
    "HR-1042-2",
    "HRCD 1042",
    "VICP-60012",
    "HR 1042-1",
    "LC 6006",
    "BN-4055",
    "TOCJ-4055",
    "CDP7.46336",
    "WPCR-80001",
    "SRCS 6512",
    "ESCA-7701",
    "MCD 11600",
    "AMCY-2210",
    "VICP-60011",
    "PHCR-1801",
    "UICY-9150",
    "TOCP-50820",
    "SICP-1046",
    "COCB-53014",
    "POCP-2410",
    "BVCP 21011",
    "MVCZ-10024",
    "KICP-1192",
    "XQAM-1015",
    "SD 19244-2",
    "Z1 12345",
    "MD6-233",
    "RTRADCD 412",
    "WIGCD 101",
    "GEFD-24425",
];

fn chip(look: BridgeChipLook) -> BridgeChipState {
    BridgeChipState { look, trailing: BridgeChipTrailing::Nothing }
}

fn value_row(value: &str, look: BridgeChipLook) -> BridgeSignalValueRow {
    BridgeSignalValueRow { value: value.into(), excluded: false, chip: chip(look) }
}

fn numbers(value: &str, look: BridgeChipLook, offered: &[&str]) -> BridgeCatalogStep {
    BridgeCatalogStep::Numbers {
        rows: vec![value_row(value, look)],
        candidates: offered
            .iter()
            .map(|&value| BridgeCatalogCandidate { value: value.into() })
            .collect(),
        candidate_count: offered.len() as u32,
    }
}

/// What the reads answer of a run that settled in `state`, with no typed search out.
fn identified(state: BridgeIdentifyState, groups: Vec<BridgeReleaseGroup>) -> FakeIdentify {
    FakeIdentify {
        runtime: BridgeCandidateRuntimeSnapshot {
            identify_state: BridgeShownIdentifyState::State { state },
            has_groups: !groups.is_empty(),
            musicbrainz_busy: false,
        },
        cards: BridgeCandidateCards { groups },
        head: BridgeSearchHead { typed: None, signals: None, artwork_image: None },
        sources: BridgeSearchSources { sources: Vec::new() },
        search_cards: BridgeSearchCards { groups: Vec::new() },
    }
}

fn cover_art(art: &str) -> BridgeRemoteCover {
    let cover = catalog_cover(art);
    let bae_gpui_bae_kit::BridgeCoverImageSource::Remote { image } = cover else {
        unreachable!("a catalog serves a remote cover")
    };
    BridgeRemoteCover {
        image,
        source_name: "Cover Art Archive".into(),
        label: BridgeCoverLabel::Lead {
            release_group: true,
            picture_type: BridgeCoverImageType::Front,
        },
    }
}

/// The three releases that a run of Low Tide Hours found.
fn low_tide_hours_group(matches: Matches) -> BridgeReleaseGroup {
    let agreeing = |listed, disc_id, barcode, catalog| {
        let agreements =
            BridgeAgreements { disc_id, barcode, catalog, ..pressings::agrees_in_nothing(None) };
        BridgePressing { agreements: Some(agreements), ..pressings::pressing(listed) }
    };
    let mut us = agreeing(pressings::cd(), true, true, true);
    us.chosen = true;
    if matches == Matches::RecordsDiffer {
        us.years = vec![
            BridgeYearStatement { year: 1992, catalogs: vec![BridgeLookupCatalog::MusicBrainz] },
            BridgeYearStatement { year: 1993, catalogs: vec![BridgeLookupCatalog::Discogs] },
        ];
        let note = |text: &str, catalog| BridgeTextStatement {
            text: text.into(),
            catalogs: vec![catalog],
        };
        us.agreements.as_mut().expect("the pressing agrees").notes = Some(vec![
            note("first pressing", BridgeLookupCatalog::MusicBrainz),
            note("club edition", BridgeLookupCatalog::Discogs),
        ]);
    }
    let europe = pressings::Listed {
        id: "hr-1042-eu",
        area: Some(BridgeReleaseArea::Region { region: BridgeRegion::Europe }),
        ..pressings::cd()
    };
    let reissue = pressings::Listed {
        id: "hrlp-1042",
        year: Some(2014),
        catalog: "HRLP-1042",
        area: None,
        medium: BridgeMedium::Vinyl,
        details: vec![BridgeDiscogsDetail::Reissue],
        ..pressings::cd()
    };
    let rows = vec![
        us,
        agreeing(europe, false, false, true),
        BridgePressing { in_library: true, ..pressings::pressing(reissue) },
    ];
    let titles: &[&str] = if matches == Matches::RecordsDiffer {
        &["Low Tide Hours", "Low Tide Hours (Remastered)"]
    } else {
        &["Low Tide Hours"]
    };
    let mut group = pressings::low_tide_hours(titles, rows);
    group.cover_art = Some(cover_art("Low Tide Hours"));
    // Each row has a record from Discogs, so the album has a page for its data.
    let page = "https://www.discogs.com/master/component-low-tide-hours";
    group.sections[0].discogs_page = Some(page.parse().expect("a catalog's page is a web address"));
    group.sections[0].discogs_page_with_narrowed_out = group.sections[0].discogs_page.clone();
    group
}

fn low_tide_hours_run(matches: Matches) -> BridgeIdentifyRun {
    let found = BridgeChipLook::Found;
    let offered: &[&str] = if matches == Matches::LongCatalog { &CANDIDATES } else { &[] };
    let isrc = if matches == Matches::RecordsDiffer {
        let isrcs: Vec<String> = (1..=10).map(|number| format!("USHR192001{number:02}")).collect();
        BridgeIsrcStep::Read {
            shown: isrcs[0].clone(),
            more_count: isrcs.len() as u32 - 1,
            isrcs,
            lookup: BridgeLookupState::Found { count: 1 },
            chip: chip(BridgeChipLook::On),
        }
    } else {
        BridgeIsrcStep::Absent
    };
    BridgeIdentifyRun {
        providers: vec![BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs],
        disc_id: BridgeDiscIdStep::Read {
            discs: vec![BridgeDiscIdRow {
                disc_id: "v8n2Kq1Z…".into(),
                lookup: BridgeLookupState::Found { count: 1 },
                chip: chip(found),
            }],
        },
        barcode: BridgeBarcodeStep::Rows { rows: vec![value_row("0 41234 56789 2", found)] },
        catalog: numbers("HR-1042", found, offered),
        isrc,
        search: BridgeSearchStep::NotNeeded,
        found_kinds: vec![
            BridgeIdentifierKind::DiscId,
            BridgeIdentifierKind::Barcode,
            BridgeIdentifierKind::Catalog,
        ],
        reading_artwork: false,
        artwork_image: None,
    }
}

/// Low Tide Hours on Find online's Automatic after its run found three releases.
pub fn low_tide_hours_matches(matches: Matches) -> FakeCandidate {
    let state = BridgeIdentifyState::Found {
        run: Some(low_tide_hours_run(matches)),
        track_count: 5,
        narrowed_out_count: 0,
        folder_check: None,
        offers_shared_album: false,
        cover_failure: None,
    };
    let mut folder = low_tide_hours_on_find_online();
    folder.identify = Some(identified(state, vec![low_tide_hours_group(matches)]));
    folder
}

/// Low Tide Hours on Find online's Automatic while its run is out: the Disc ID and the
/// barcode have found releases, and the barcode and the catalog number still ask.
pub fn low_tide_hours_searching() -> FakeCandidate {
    let searching = |look| BridgeChipState { look, trailing: BridgeChipTrailing::Searching };
    let mut run = low_tide_hours_run(Matches::Plain);
    run.barcode = BridgeBarcodeStep::Rows {
        rows: vec![BridgeSignalValueRow {
            chip: searching(BridgeChipLook::Found),
            ..value_row("0 41234 56789 2", BridgeChipLook::Found)
        }],
    };
    run.catalog = BridgeCatalogStep::Numbers {
        rows: vec![BridgeSignalValueRow {
            chip: searching(BridgeChipLook::On),
            ..value_row("HR-1042", BridgeChipLook::On)
        }],
        candidates: Vec::new(),
        candidate_count: 0,
    };
    run.found_kinds = vec![BridgeIdentifierKind::DiscId, BridgeIdentifierKind::Barcode];
    // The European pressing is the catalog number's, which has not answered.
    let mut group = low_tide_hours_group(Matches::Plain);
    let pressings = &mut group.sections[0].pressings;
    pressings.remove(1);
    pressings[0].chosen = false;
    let state = BridgeIdentifyState::Triangulating { run, narrowed_out_count: 0 };
    unsettled(state, group)
}

/// Low Tide Hours on Find online's Automatic while MusicBrainz, turning everyone away, keeps
/// its run waiting.
pub fn low_tide_hours_busy() -> FakeCandidate {
    let mut folder = low_tide_hours_searching();
    let identify = folder.identify.as_mut().expect("Low Tide Hours states its identification");
    identify.runtime.musicbrainz_busy = true;
    folder
}

/// Low Tide Hours on Find online's Automatic after its run found three releases, and the
/// barcode's other lookup timed out.
pub fn low_tide_hours_lookup_failed() -> FakeCandidate {
    let mut run = low_tide_hours_run(Matches::Plain);
    let failure = BridgeLookupFailure::Timeout;
    run.barcode = BridgeBarcodeStep::Rows {
        rows: vec![BridgeSignalValueRow {
            chip: BridgeChipState {
                look: BridgeChipLook::Found,
                trailing: BridgeChipTrailing::Failed { failure },
            },
            ..value_row("0 41234 56789 2", BridgeChipLook::Found)
        }],
    };
    let state = BridgeIdentifyState::Failed {
        run: Some(run),
        failure_lines: None,
        narrowed_out_count: 0,
        offers_shared_album: false,
    };
    // The run picks no release where a lookup failed.
    let mut group = low_tide_hours_group(Matches::Plain);
    group.sections[0].pressings[0].chosen = false;
    unsettled(state, group)
}

/// Low Tide Hours on Find online with the one album `group` of a run that stands in `state`
/// and picked no release, so the folder waits on nothing from the person.
fn unsettled(state: BridgeIdentifyState, group: BridgeReleaseGroup) -> FakeCandidate {
    let mut folder = low_tide_hours_on_find_online();
    folder.head.live.needs_you = None;
    folder.identify = Some(identified(state, vec![group]));
    folder
}

/// The run that found nothing for a folder with no Disc ID and no barcode, asking
/// `providers`, whose catalog number and title matched nothing.
fn not_found_state(
    title: &str,
    catalog_number: &str,
    providers: Vec<BridgeLookupCatalog>,
) -> BridgeIdentifyState {
    let on = BridgeChipLook::On;
    let run = BridgeIdentifyRun {
        providers,
        disc_id: BridgeDiscIdStep::Absent,
        barcode: BridgeBarcodeStep::Absent,
        catalog: numbers(catalog_number, on, &[]),
        isrc: BridgeIsrcStep::Absent,
        search: BridgeSearchStep::Searched {
            album: title.into(),
            artist: "Odile Fen".into(),
            chip: chip(on),
        },
        found_kinds: Vec::new(),
        reading_artwork: false,
        artwork_image: None,
    };
    BridgeIdentifyState::NotFoundAnywhere { run: Some(run) }
}

/// Copper Sky's album on MusicBrainz, in two pressings.
fn copper_sky_group() -> BridgeReleaseGroup {
    let listed = |id, year, catalog, area, medium, details| {
        pressings::pressing(pressings::Listed {
            id,
            year: Some(year),
            label: "Fen Records",
            catalog,
            area,
            medium,
            details,
        })
    };
    let uk = Some(BridgeReleaseArea::Country { code: "GB".into() });
    let lp = listed("copper-sky-lp", 1972, "FR-12", uk, BridgeMedium::Vinyl, Vec::new());
    let remaster = vec![BridgeDiscogsDetail::Remastered];
    let cd = listed("copper-sky-cd", 1995, "FRCD-12", None, BridgeMedium::Cd, remaster);
    BridgeReleaseGroup {
        id: "copper-sky".into(),
        titles: vec!["Copper Sky".into()],
        artists: vec![credit("Odile Fen")],
        cover_art: Some(cover_art("Copper Sky")),
        sources: vec![BridgeReleaseGroupSource {
            source: BridgeCatalog::MusicBrainz,
            group_url: Some(
                "https://musicbrainz.org/release-group/copper-sky"
                    .parse()
                    .expect("a catalog's page is a web address"),
            ),
            album_links_unread: false,
        }],
        sections: vec![BridgePressingSection {
            album: None,
            pressings: vec![lp, cd],
            narrowed_out: Vec::new(),
            offers_rows: true,
            discogs_page: None,
            discogs_page_with_narrowed_out: None,
        }],
        offers_rows: true,
    }
}

/// Copper Sky, which no catalog has, with a typed search of its title out: MusicBrainz has
/// answered it, and Discogs has not.
pub fn copper_sky() -> FakeCandidate {
    let providers = vec![BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs];
    let mut identify = identified(not_found_state("Copper Sky", "FR-12", providers), Vec::new());
    identify.head.typed = Some(BridgeTypedSearchHead {
        query: BridgeSearchQuery::General {
            artist: "Odile Fen".into(),
            album: "Copper Sky".into(),
        },
        unusable_barcode: None,
        status: BridgeSearchStatus::Searching,
    });
    identify.sources.sources = vec![BridgeSourceSearchEntry {
        source: BridgeLookupCatalog::Discogs,
        state: BridgeSourceSearch::Searching,
    }];
    identify.search_cards.groups = vec![copper_sky_group()];
    let mut folder = not_found(Folder::CopperSky, "Copper Sky");
    folder.identify = Some(identify);
    folder
}

/// Copper Sky with a typed search of its title that MusicBrainz, turning everyone away, has
/// yet to answer.
pub fn copper_sky_busy() -> FakeCandidate {
    let mut folder = copper_sky();
    let identify = folder.identify.as_mut().expect("Copper Sky states its identification");
    identify.runtime.musicbrainz_busy = true;
    identify.sources.sources = vec![BridgeSourceSearchEntry {
        source: BridgeLookupCatalog::MusicBrainz,
        state: BridgeSourceSearch::Searching,
    }];
    identify.search_cards.groups = Vec::new();
    folder
}

/// Winter Kitchen, which no catalog has, in a library that asks MusicBrainz alone.
pub fn winter_kitchen() -> FakeCandidate {
    let providers = vec![BridgeLookupCatalog::MusicBrainz];
    let state = not_found_state("Winter Kitchen", "ODF-7", providers);
    let mut folder = not_found(Folder::WinterKitchen, "Winter Kitchen");
    folder.identify = Some(identified(state, Vec::new()));
    folder
}
