#![cfg(desktop)]

use super::*;
use bae_catalogs::search::MetadataResult;
use bae_identify::release_group::{group_formed_rows, unranked, Pressing, ReleaseGroup};
use bae_identify::signals::{DiscIdSignal, SourcedValue};
use bae_identify::state::{DiscIdEvidence, SignalsContext};
use bae_identify::{
    Agreements, BarcodeProgress, CatalogProgress, DiscidProgress, FoundDecision, IdentifyState,
    LookupState, MatchCards, ProviderLookup, RowAgreements, RunOutcome, TerminalVerdict,
    ValueLookup, VerdictCards,
};
use bae_records::LibraryStatus;

/// A result with every field the mirrors render filled in.
fn metadata_result(release_id: &str, group_id: &str) -> MetadataResult {
    MetadataResult {
        title: "Album Title".to_string(),
        artist: Some(bae_types::credits::CreditLine::of_name("Artist Name")),
        year: Some(1999),
        labels: vec![bae_types::pressing::ReleaseLabel::of(Some("Label A"), Some("AB 100"))],
        area: Some(bae_types::pressing::ReleaseArea::Country(
            bae_types::pressing::Country::from_code("US").unwrap(),
        )),
        media: bae_types::pressing::StatedMedia::PerMedium(vec![Some(
            bae_types::pressing::Medium::Cd,
        )]),
        ..MetadataResult::for_test(LookupCatalog::MusicBrainz, release_id, Some(group_id))
    }
}

fn empty_context() -> SignalsContext {
    SignalsContext {
        providers: Vec::new(),
        servers: Default::default(),
        choices: Default::default(),
        lookups: Default::default(),
        artwork: bae_identify::signals::ArtworkScan::Absent,
        origin: bae_catalogs::AudioOrigin::default(),
        disc: Default::default(),
        barcode: Default::default(),
        catalog: Default::default(),
        search: Default::default(),
        text: Default::default(),
        text_settled: true,
        audio: Default::default(),
        isrc: Default::default(),
        documents: bae_identify::documents::DocumentReading::Pending,
        pressings: Vec::new(),
        full_reads: Vec::new(),
        track_titles: Vec::new(),
    }
}

/// `outcome` with `cards`, the cards its rows stored, as the automation
/// surface shows it, each release it names read as not in the library.
fn shown(outcome: RunOutcome, cards: VerdictCards) -> AutomationIdentifyState {
    let view = bae_identify::IdentifyStateView::of(outcome, cards);
    let statuses = library_checks(&view)
        .iter()
        .map(|check| LibraryStatus::absent(&check.release_id))
        .collect();
    automation_identify_state(view, statuses)
}

/// One card of `releases`, each its own row, in the order given.
fn card_of(releases: Vec<MetadataResult>) -> Vec<ReleaseGroup> {
    let rows: Vec<u32> = (0..releases.len() as u32).collect();
    group_formed_rows(unranked(releases), &rows, Vec::new(), &[], None)
}

/// `groups` with each row judged: the badges `badges` gives for its lead
/// release, as the verdict's rows store them.
fn judged(mut groups: Vec<ReleaseGroup>, badges: &[(&str, Agreements)]) -> Vec<ReleaseGroup> {
    for row in groups
        .iter_mut()
        .flat_map(|group| &mut group.sections)
        .flat_map(|section| &mut section.pressings)
    {
        let fields = badges
            .iter()
            .find(|(release_id, _)| *release_id == row.lead().release_id)
            .expect("each row has its badges")
            .1;
        *row = Pressing::stored(
            row.releases.clone(),
            row.statements().clone(),
            row.choice(),
            row.in_library(),
            Some(RowAgreements { fields, notes: None }),
        );
    }
    groups
}

/// `result`, printing the barcode `code`.
fn printing(
    mut result: bae_catalogs::search::MetadataResult,
    code: &str,
) -> bae_catalogs::search::MetadataResult {
    result.barcodes = vec![code.to_string()];
    result
}

/// A run's ledger whose one disc ID's lookup found `found`: what the Disc
/// ID agreement is read from.
fn disc_id_ledger(found: &[bae_catalogs::search::MetadataResult]) -> bae_identify::IdentifyRunView {
    use bae_identify::release_group::{group_results, unranked};
    use bae_identify::{
        BarcodeStepView, CatalogStepView, DiscIdRow, DiscIdStepView, IdentifyRunView, IsrcStepView,
        LookupView, SearchStepView,
    };
    IdentifyRunView {
        providers: vec![LookupCatalog::MusicBrainz],
        disc_id: DiscIdStepView::Read {
            discs: vec![DiscIdRow {
                disc_id: "disc-1".to_string(),
                lookup: LookupView::Found {
                    count: found.len() as u32,
                    groups: group_results(unranked(found.to_vec()), None),
                },
            }],
        },
        barcode: BarcodeStepView::Absent,
        catalog: CatalogStepView::NoneFound,
        isrc: IsrcStepView::Absent,
        search: SearchStepView::NotNeeded,
        artwork_image: None,
    }
}

#[test]
fn found_state_crosses_each_row_with_its_badges_in_card_order() {
    let matches = vec![
        metadata_result("rel-1", "group-1"),
        printing(metadata_result("rel-2", "group-1"), "0123456789012"),
    ];
    let outcome = RunOutcome::Answered(TerminalVerdict::Found {
        track_count: 12,
        findings: bae_identify::Findings {
            matches: matches.clone(),
            // Two pressings of one album: each release is its own row.
            pressings: vec![0, 1],
            ..Default::default()
        },
        ledger: Some(disc_id_ledger(&matches)),
    });
    // The cards as the verdict's rows hold them: `rel-2` prints the folder's
    // barcode as well, so its row is on top.
    let cards = VerdictCards {
        cards: MatchCards {
            groups: judged(
                card_of(vec![matches[1].clone(), matches[0].clone()]),
                &[
                    ("rel-2", Agreements { disc_id: true, barcode: true, ..Agreements::NONE }),
                    ("rel-1", Agreements { disc_id: true, ..Agreements::NONE }),
                ],
            ),
        },
        decision: Some(FoundDecision::Declined(None)),
        ..VerdictCards::default()
    };

    let json = serde_json::to_value(shown(outcome, cards)).unwrap();
    assert_eq!(json["kind"], "found");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1, "both matches share one release group");
    // The rows cross in the cards' order.
    let pressings = groups[0]["sections"][0]["pressings"].as_array().unwrap();
    assert_eq!(pressings[0]["releases"][0]["release_id"], "rel-2");
    assert_eq!(pressings[1]["releases"][0]["release_id"], "rel-1");
    // Each row carries its own badges.
    assert_eq!(pressings[0]["agreements"]["disc_id"], true);
    assert_eq!(pressings[0]["agreements"]["barcode"], true);
    assert_eq!(pressings[1]["agreements"]["disc_id"], true);
    assert_eq!(pressings[1]["agreements"]["barcode"], false);
    // Statuses are keyed by release id, so a reader aligns them by id.
    let statuses = json["library_statuses"].as_array().unwrap();
    for release_id in ["rel-1", "rel-2"] {
        assert!(statuses.iter().any(|entry| entry["release_id"] == release_id));
    }
}

/// A found verdict over several albums crosses with each release on its own
/// card, in the cards' order, with its badges.
#[test]
fn a_found_verdict_crosses_each_card_with_its_badges() {
    let disc = metadata_result("rel-disc", "g-d");
    let bar = printing(metadata_result("rel-bar", "g-b"), "0123456789012");
    let outcome = RunOutcome::Answered(TerminalVerdict::Found {
        track_count: 9,
        findings: bae_identify::Findings {
            matches: vec![disc.clone(), bar.clone()],
            // One release each, so each is its own row.
            pressings: vec![0, 1],
            ..Default::default()
        },
        ledger: Some(disc_id_ledger(std::slice::from_ref(&disc))),
    });
    let cards = VerdictCards {
        cards: MatchCards {
            groups: judged(
                [card_of(vec![disc]), card_of(vec![bar])].concat(),
                &[
                    ("rel-disc", Agreements { disc_id: true, ..Agreements::NONE }),
                    ("rel-bar", Agreements { barcode: true, ..Agreements::NONE }),
                ],
            ),
        },
        decision: Some(FoundDecision::Declined(None)),
        ..VerdictCards::default()
    };

    let json = serde_json::to_value(shown(outcome, cards)).unwrap();
    assert_eq!(json["kind"], "found");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2, "the two releases are two release groups");
    assert_eq!(groups[0]["sections"][0]["pressings"][0]["releases"][0]["release_id"], "rel-disc");
    assert_eq!(groups[1]["sections"][0]["pressings"][0]["releases"][0]["release_id"], "rel-bar");
    assert_eq!(groups[0]["sections"][0]["pressings"][0]["agreements"]["disc_id"], true);
    assert_eq!(groups[1]["sections"][0]["pressings"][0]["agreements"]["barcode"], true);
    assert_eq!(json["track_count"], 9);
}

/// A run in flight crosses as its ledger, one row per code and one cell per
/// provider, beside the cards its rows hold so far.
#[test]
fn triangulating_lists_each_code_with_one_cell_per_provider() {
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Lookups {
            discs: vec![bae_identify::DiscLookup {
                disc_id: "disc-hash".to_string(),
                state: LookupState::LookingUp,
            }],
        },
        barcode: BarcodeProgress::Lookups {
            codes: vec![
                ValueLookup {
                    value: "0123456789012".to_string(),
                    providers: vec![
                        ProviderLookup {
                            source: LookupCatalog::MusicBrainz,
                            state: LookupState::Done { results: Vec::new() },
                        },
                        ProviderLookup {
                            source: LookupCatalog::Discogs,
                            state: LookupState::Done {
                                results: vec![printing(
                                    metadata_result("rel-dg", "group-1"),
                                    "0123456789012",
                                )],
                            },
                        },
                    ],
                },
                ValueLookup {
                    value: "9999999999999".to_string(),
                    providers: vec![
                        ProviderLookup {
                            source: LookupCatalog::MusicBrainz,
                            state: LookupState::LookingUp,
                        },
                        ProviderLookup {
                            source: LookupCatalog::Discogs,
                            state: LookupState::Done { results: Vec::new() },
                        },
                    ],
                },
            ],
        },
        catalog: CatalogProgress::Skipped,
        isrc: bae_identify::IsrcProgress::Skipped,
        search: bae_identify::SearchProgress::Pending,
        context: SignalsContext {
            providers: vec![LookupCatalog::MusicBrainz, LookupCatalog::Discogs],
            disc: DiscIdEvidence {
                signal: DiscIdSignal::Computed {
                    discs: vec![bae_identify::signals::ComputedDiscId {
                        disc_id: "disc-hash".to_string(),
                        source_file: Some("rip.log".to_string()),
                    }],
                },
                ..Default::default()
            },
            barcode: bae_identify::state::BarcodeEvidence {
                codes: vec![
                    SourcedValue::in_file("0123456789012".to_string(), "back.jpg".to_string()),
                    SourcedValue::in_file("9999999999999".to_string(), "inlay.jpg".to_string()),
                ],
                had_source: true,
                ..Default::default()
            },
            ..empty_context()
        },
    };
    let outcome = RunOutcome::of(&state).expect("a run in flight");
    // Discogs's match is already on the list while MusicBrainz is out.
    let cards = VerdictCards {
        cards: MatchCards {
            groups: judged(
                card_of(vec![printing(metadata_result("rel-dg", "group-1"), "0123456789012")]),
                &[("rel-dg", Agreements { barcode: true, ..Agreements::NONE })],
            ),
        },
        ..VerdictCards::default()
    };

    let json = serde_json::to_value(shown(outcome, cards)).unwrap();
    assert_eq!(json["kind"], "triangulating");
    let run = &json["run"];
    assert_eq!(run["providers"], serde_json::json!(["music_brainz", "discogs"]));
    assert_eq!(run["disc_id"]["kind"], "read");
    assert_eq!(run["disc_id"]["discs"][0]["disc_id"], "disc-hash");
    assert_eq!(run["disc_id"]["discs"][0]["lookup"]["kind"], "looking_up");
    assert_eq!(run["barcode"]["kind"], "rows");
    assert_eq!(run["barcode"]["scanning"], false);
    let rows = run["barcode"]["rows"].as_array().unwrap();
    assert_eq!(rows[0]["value"], "0123456789012");
    assert_eq!(rows[0]["cells"][0]["source"], "music_brainz");
    assert_eq!(rows[0]["cells"][0]["lookup"]["kind"], "no_match");
    assert_eq!(rows[0]["cells"][1]["source"], "discogs");
    assert_eq!(rows[0]["cells"][1]["lookup"]["kind"], "found");
    assert_eq!(rows[0]["cells"][1]["lookup"]["count"], 1);
    assert_eq!(
        rows[0]["cells"][1]["lookup"]["groups"][0]["sections"][0]["pressings"][0]["releases"][0]
            ["release_id"],
        "rel-dg"
    );
    assert_eq!(rows[1]["value"], "9999999999999");
    assert_eq!(rows[1]["cells"][0]["lookup"]["kind"], "looking_up");
    assert_eq!(rows[1]["cells"][1]["lookup"]["kind"], "no_match");
    assert_eq!(run["catalog"]["kind"], "none_found");
    let groups = json["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["sections"][0]["pressings"][0]["releases"][0]["release_id"], "rel-dg");
    assert_eq!(groups[0]["sections"][0]["pressings"][0]["agreements"]["barcode"], true);
}
