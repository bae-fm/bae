use super::*;
use crate::release_group::unranked;
use crate::signals::ArtworkImageNumber;
use crate::signals::SourcedValue;
use crate::state::IdentifyState;
use crate::state::{
    step, BarcodeEvidence, CatalogSearch, DiscIdEvidence, IdentifyEvent, LookupState,
    ProviderLookup, SearchProgress, ValueLookup,
};
use crate::{Findings, IdentifyFailure, NarrowedOut, TerminalVerdict};
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::search::MetadataResult;

pub(super) const MB: LookupCatalog = LookupCatalog::MusicBrainz;
const DG: LookupCatalog = LookupCatalog::Discogs;

fn result(source: LookupCatalog, release_id: &str) -> MetadataResult {
    MetadataResult::for_test(source, release_id, Some("g"))
}

/// The barcode the folder's files carry in [`context`].
const FOLDER_BARCODE: &str = "012345678905";

/// `result`, printing the folder's barcode.
fn printing_the_folder_s_code(mut result: MetadataResult) -> MetadataResult {
    result.barcodes = vec![FOLDER_BARCODE.to_string()];
    result
}

fn context() -> SignalsContext {
    SignalsContext {
        providers: vec![MB, DG],
        artwork: ArtworkScan::Absent,
        disc: DiscIdEvidence { signal: DiscIdSignal::Absent, ..Default::default() },
        barcode: BarcodeEvidence {
            codes: vec![SourcedValue::new("A".to_string())],
            had_source: true,
            ..Default::default()
        },
        text: CandidateText::of(&[], &[], &[SourcedValue::new(FOLDER_BARCODE.to_string())]),
        text_settled: true,
        audio: crate::signals::AudioFacts {
            track_count: 9,
            track_lengths_ms: vec![200_000; 9],
            ..Default::default()
        },
        ..SignalsContext::default()
    }
}

/// One code's lookup, with each provider's state as given.
fn code(value: &str, providers: Vec<(LookupCatalog, LookupState)>) -> ValueLookup {
    ValueLookup {
        value: value.to_string(),
        providers: providers
            .into_iter()
            .map(|(source, state)| ProviderLookup { source, state })
            .collect(),
    }
}

fn found(results: Vec<MetadataResult>) -> LookupState {
    LookupState::Done { results }
}

fn in_flight(context: SignalsContext) -> IdentifyState {
    IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::Lookups {
            codes: vec![code(
                "A",
                vec![
                    (MB, LookupState::LookingUp),
                    (DG, found(vec![printing_the_folder_s_code(result(DG, "dg-1"))])),
                ],
            )],
        },
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    }
}

/// The ledger `state`'s run shows.
fn run_of(state: IdentifyState) -> IdentifyRunView {
    RunOutcome::of(&state)
        .and_then(|outcome| outcome.ledger().cloned())
        .unwrap_or_else(|| panic!("a state with a run to lay out, got {state:?}"))
}

/// What `state`'s findings fold into, judged against its text: the cards the
/// run's or the verdict's write stores.
fn judged(state: &IdentifyState) -> (Findings, JudgedFindings) {
    let text = state.candidate_text();
    match RunOutcome::of(state) {
        Some(RunOutcome::Running { ledger, findings, track_count }) => {
            let judged = JudgedFindings::of(&findings, Some(&ledger), &text, track_count);
            (findings, judged)
        }
        Some(RunOutcome::Answered(TerminalVerdict::Found { findings, track_count, ledger })) => {
            let judged = JudgedFindings::of(&findings, ledger.as_ref(), &text, track_count);
            (findings, judged)
        }
        other => panic!("a run with findings, got {other:?}"),
    }
}

/// What the folder's text agrees with about `release_id`, as `judged` holds
/// it for `findings`.
fn agreements_of(findings: &Findings, judged: &JudgedFindings, release_id: &str) -> Agreements {
    let at = findings
        .releases()
        .position(|release| release.release_id == release_id)
        .unwrap_or_else(|| panic!("the findings hold {release_id}"));
    judged.agreements[at]
}

fn run_of_view(view: IdentifyStateView) -> IdentifyRunView {
    match view {
        IdentifyStateView::Triangulating { run, .. } => run,
        IdentifyStateView::Found { run: Some(run), .. }
        | IdentifyStateView::NotFoundAnywhere { run: Some(run) }
        | IdentifyStateView::ManualOnly { run: Some(run), .. }
        | IdentifyStateView::Failed { run: Some(run), .. } => run,
        other => panic!("a state with a run to lay out, got {other:?}"),
    }
}

fn barcode_rows(run: &IdentifyRunView) -> &[SignalValueRow] {
    match &run.barcode {
        BarcodeStepView::Rows { rows, .. } => rows,
        other => panic!("barcode rows, got {other:?}"),
    }
}

fn cells(row: &SignalValueRow) -> Vec<&LookupView> {
    row.cells.iter().map(|cell| &cell.lookup).collect()
}

/// One provider's matches show, badged, while the other is still looking.
#[test]
fn a_landed_provider_s_matches_show_before_the_other_answers() {
    let (findings, judged) = judged(&in_flight(context()));
    assert_eq!(judged.groups.len(), 1);
    assert_eq!(judged.groups[0].sections[0].pressings[0].releases[0].release_id, "dg-1");
    assert_eq!(findings.releases().count(), 1);
    assert_eq!(
        agreements_of(&findings, &judged, "dg-1"),
        Agreements { barcode: true, ..Agreements::NONE }
    );
}

/// A code left out is still a row, its cells saying it was left out, beside the
/// code that was asked.
#[test]
fn a_code_left_out_is_a_row_that_says_nobody_was_asked() {
    let mut context = context();
    context.barcode.codes =
        vec![SourcedValue::new("BOXSET".to_string()), SourcedValue::new("DISC".to_string())];
    context.barcode.excluded = vec!["BOXSET".to_string()];
    context.providers = vec![MB];
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::Lookups {
            codes: vec![code("DISC", vec![(MB, found(vec![result(MB, "mb-1")]))])],
        },
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let run = run_of(state);
    let rows = barcode_rows(&run);
    assert_eq!(
        rows.iter().map(|row| (row.value.as_str(), row.excluded)).collect::<Vec<_>>(),
        vec![("BOXSET", true), ("DISC", false)]
    );
    assert_eq!(cells(&rows[0]), vec![&LookupView::NotAsked { reason: NotAskedReason::LeftOut }]);
    assert!(matches!(cells(&rows[1]).as_slice(), [LookupView::Found { count: 1, .. }]));
}

/// With every code left out, each code is still a row whose cells say it was
/// left out.
#[test]
fn every_code_left_out_lists_them_all_unasked() {
    let mut context = context();
    context.barcode.codes =
        vec![SourcedValue::new("BOXSET".to_string()), SourcedValue::new("DISC".to_string())];
    context.barcode.excluded = vec!["BOXSET".to_string(), "DISC".to_string()];
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::NotAsked {
            codes: vec!["BOXSET".to_string(), "DISC".to_string()],
            reason: NotAskedReason::LeftOut,
        },
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let run = run_of(state);
    let rows = barcode_rows(&run);
    assert!(rows.iter().all(|row| row.excluded));
    let left_out = LookupView::NotAsked { reason: NotAskedReason::LeftOut };
    assert!(rows.iter().all(|row| cells(row) == vec![&left_out, &left_out]));
}

/// A disc ID nobody looked up still reads as read, with its lookup saying why.
#[test]
fn a_disc_id_nobody_looked_up_says_why() {
    for reason in [NotAskedReason::LeftOut, NotAskedReason::NoCatalog] {
        let mut context = context();
        context.disc.signal = DiscIdSignal::Computed {
            discs: vec![crate::signals::ComputedDiscId {
                disc_id: "d".to_string(),
                source_file: Some("rip/Album.LOG".to_string()),
            }],
        };
        let step = run_of(IdentifyState::Triangulating {
            discid: DiscidProgress::NotAsked { reason },
            barcode: BarcodeProgress::NoCodes,
            catalog: CatalogProgress::Skipped,
            isrc: crate::IsrcProgress::Skipped,
            search: SearchProgress::Pending,
            context,
        })
        .disc_id;
        assert_eq!(
            step,
            DiscIdStepView::Read {
                discs: vec![crate::DiscIdRow {
                    disc_id: "d".to_string(),
                    lookup: LookupView::NotAsked { reason },
                }],
            }
        );
    }
}

/// Each code's row shows how each provider answered about that code alone.
#[test]
fn each_code_fills_its_own_cells() {
    let mut context = context();
    context.barcode.codes = vec![
        SourcedValue::new("A".to_string()),
        SourcedValue::new("B".to_string()),
        SourcedValue::new("C".to_string()),
    ];
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::Lookups {
            codes: vec![
                code("A", vec![(MB, found(vec![result(MB, "mb-1")])), (DG, found(Vec::new()))]),
                code(
                    "B",
                    vec![
                        (MB, LookupState::LookingUp),
                        (DG, found(vec![result(DG, "dg-1"), result(DG, "dg-2")])),
                    ],
                ),
                code(
                    "C",
                    vec![
                        (MB, LookupState::Failed { failure: LookupFailure::Timeout }),
                        (DG, found(Vec::new())),
                    ],
                ),
            ],
        },
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let run = run_of(state);
    let rows = barcode_rows(&run);
    assert_eq!(rows.iter().map(|row| row.value.as_str()).collect::<Vec<_>>(), vec!["A", "B", "C"]);
    assert!(matches!(
        cells(&rows[0]).as_slice(),
        [LookupView::Found { count: 1, .. }, LookupView::NoMatch]
    ));
    assert!(matches!(
        cells(&rows[1]).as_slice(),
        [LookupView::LookingUp, LookupView::Found { count: 2, .. }]
    ));
    assert_eq!(
        cells(&rows[2]),
        vec![&LookupView::Failed { failure: LookupFailure::Timeout }, &LookupView::NoMatch]
    );
}

/// The same code read off two files is one row.
#[test]
fn a_code_seen_in_two_places_is_one_row() {
    let mut context = context();
    context.barcode.codes = vec![
        SourcedValue::in_file("A".to_string(), "disc.cue".to_string()),
        SourcedValue::in_file("A".to_string(), "back.jpg".to_string()),
    ];
    let run = run_of(in_flight(context));
    let rows = barcode_rows(&run);
    assert_eq!(rows.iter().map(|row| row.value.as_str()).collect::<Vec<_>>(), vec!["A"]);
}

/// While the artwork is being read, each code read so far is a row of queued
/// cells.
#[test]
fn codes_read_so_far_wait_while_the_artwork_is_still_being_read() {
    let mut context = context();
    context.artwork =
        ArtworkScan::Reading { current: Some("Back.jpg".to_string()), position: 2, total: 3 };
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::Scanning,
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let run = run_of(state);
    let BarcodeStepView::Rows { scanning, rows } = &run.barcode else {
        panic!("rows, got {:?}", run.barcode);
    };
    assert!(scanning);
    assert_eq!(rows.len(), 1);
    assert_eq!(cells(&rows[0]), vec![&LookupView::Queued, &LookupView::Queued]);
    assert!(matches!(run.catalog, CatalogStepView::Numbers { scanning: true, .. }));
    assert!(run.reading_artwork());
    assert_eq!(run.artwork_image, Some(ArtworkImageNumber { position: 2, total: 3 }));
}

/// A run scans before the artwork pass reports its first image, or with no
/// image to read, and then names none.
#[test]
fn a_scanning_step_with_no_image_read_names_none() {
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::Scanning,
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context: context(),
    };
    let run = run_of(state);
    assert!(run.reading_artwork());
    assert_eq!(run.artwork_image, None);
}

/// Chosen catalog numbers are rows and the rest are tiles, one per number.
#[test]
fn chosen_catalog_numbers_are_rows_and_the_rest_are_tiles() {
    let mut context = context();
    context.catalog.numbers = vec!["LBL-1".to_string(), "LBL-2".to_string(), "LBL-3".to_string()];
    context.catalog.chosen = vec!["LBL-2".to_string()];
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::NoCodes,
        catalog: CatalogProgress::Lookups {
            values: vec![CatalogLookup {
                value: "LBL-2".to_string(),
                searches: vec![CatalogSearch {
                    artist: None,
                    providers: vec![
                        ProviderLookup {
                            source: MB,
                            state: LookupState::Done { results: vec![result(MB, "mb-1")] },
                        },
                        ProviderLookup { source: DG, state: LookupState::LookingUp },
                    ],
                }],
            }],
        },
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let run = run_of(state);
    let CatalogStepView::Numbers { scanning, rows, candidates, .. } = &run.catalog else {
        panic!("numbers, got {:?}", run.catalog);
    };
    assert!(!scanning);
    assert!(!run.reading_artwork());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].value, "LBL-2");
    assert!(matches!(
        cells(&rows[0]).as_slice(),
        [LookupView::Found { count: 1, .. }, LookupView::LookingUp]
    ));
    assert_eq!(
        candidates.iter().map(|c| c.value.as_str()).collect::<Vec<_>>(),
        vec!["LBL-1", "LBL-3"]
    );
}

/// A settled state's ledger is the run's last frame with the last answers
/// filled in, each release in it as the run last read it.
#[test]
fn a_settled_state_carries_the_ledger_its_last_frame_showed() {
    let mut context = context();
    context.barcode.codes =
        vec![SourcedValue::new("A".to_string()), SourcedValue::new("B".to_string())];
    let in_flight = IdentifyState::Triangulating {
        discid: DiscidProgress::Skipped,
        barcode: BarcodeProgress::Lookups {
            codes: vec![
                code(
                    "A",
                    vec![
                        (MB, found(Vec::new())),
                        (DG, LookupState::Failed { failure: LookupFailure::Network }),
                    ],
                ),
                code("B", vec![(MB, LookupState::LookingUp), (DG, found(Vec::new()))]),
            ],
        },
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let last_frame = run_of(in_flight.clone());
    let (settled, _) = step(
        in_flight,
        IdentifyEvent::BarcodeLookupAnswered {
            source: MB,
            for_barcode: "B".to_string(),
            outcome: Ok(vec![result(MB, "mb-1")]),
        },
    );
    // The offered record's document is read before the run settles; this
    // one cannot be had, which leaves the record as its lookup stated it.
    let (settled, _) = step(
        settled,
        IdentifyEvent::ReleasesRead {
            read: vec![crate::documents::ReleaseReading {
                release: bae_catalogs::records::LookupRef::new(MB, "mb-1"),
                document: Err(bae_catalogs::LookupFailure::Network),
            }],
        },
    );
    let IdentifyState::Failed { findings, .. } = &settled else {
        panic!("a failed lookup fails the run: {settled:?}");
    };
    let offered = findings.matches.clone();
    let ledger = run_of(settled);

    assert_eq!(ledger.providers, last_frame.providers);
    assert_eq!(ledger.disc_id, last_frame.disc_id);
    let before = barcode_rows(&last_frame);
    let after = barcode_rows(&ledger);
    assert_eq!(cells(&after[0]), cells(&before[0]));
    assert!(matches!(cells(&before[1]).as_slice(), [LookupView::LookingUp, LookupView::NoMatch]));
    assert!(matches!(
        cells(&after[1]).as_slice(),
        [LookupView::Found { count: 1, .. }, LookupView::NoMatch]
    ));
    // The cell shows the record as the run last read it, its document
    // wanting, as the offered row does.
    assert_eq!(offered[0].document_failure, Some(LookupFailure::Network));
    assert_eq!(cells(&after[1])[0].releases(), offered.iter().collect::<Vec<_>>());
}

/// A folder with nothing to look up records no ledger.
#[test]
fn a_run_with_no_inputs_records_no_ledger() {
    let blank =
        SignalsContext { providers: Vec::new(), barcode: BarcodeEvidence::default(), ..context() };
    let settled = crate::state::settle_for_tests(
        DiscidProgress::Skipped,
        BarcodeProgress::Skipped,
        CatalogProgress::Skipped,
        SearchProgress::Skipped,
        blank,
    );
    assert!(matches!(
        RunOutcome::of(&settled),
        Some(RunOutcome::Answered(TerminalVerdict::ManualOnly { ledger: None, .. }))
    ));
}

/// A folder with only catalog numbers still records a run that offers them as
/// tiles.
#[test]
fn a_manual_only_folder_with_catalog_numbers_offers_them() {
    let mut context =
        SignalsContext { providers: vec![MB], barcode: BarcodeEvidence::default(), ..context() };
    context.catalog.numbers = vec!["LBL-1".to_string()];
    let settled = crate::state::settle_for_tests(
        DiscidProgress::Skipped,
        BarcodeProgress::Skipped,
        CatalogProgress::Skipped,
        SearchProgress::Skipped,
        context,
    );
    let Some(RunOutcome::Answered(TerminalVerdict::ManualOnly { ledger: Some(run), .. })) =
        RunOutcome::of(&settled)
    else {
        panic!("a run with tiles");
    };
    assert_eq!(run.disc_id, DiscIdStepView::Absent);
    assert_eq!(run.barcode, BarcodeStepView::Absent);
    assert!(matches!(
        &run.catalog,
        CatalogStepView::Numbers { candidates, rows, .. } if candidates.len() == 1 && rows.is_empty()
    ));
}

/// A CUE over audio no CD holds says so, with the sample rate.
#[test]
fn a_sheet_over_audio_no_cd_holds_says_why_it_was_not_read() {
    let mut context = context();
    context.disc.signal = DiscIdSignal::NotCdAudio;
    let run = run_of(in_flight(context));
    assert_eq!(run.disc_id, DiscIdStepView::NotCdAudio);
}

/// A found lookup carries the album cards its count stands for.
#[test]
fn a_found_lookup_names_its_releases() {
    let mut context = context();
    context.disc.signal = DiscIdSignal::Computed {
        discs: vec![crate::signals::ComputedDiscId {
            disc_id: "d".to_string(),
            source_file: Some("rip/Album.LOG".to_string()),
        }],
    };
    let state = IdentifyState::Triangulating {
        discid: DiscidProgress::Lookups {
            discs: vec![crate::DiscLookup {
                disc_id: "d".to_string(),
                state: crate::LookupState::Done {
                    results: vec![result(MB, "mb-1"), result(MB, "mb-2")],
                },
            }],
        },
        barcode: BarcodeProgress::NoCodes,
        catalog: CatalogProgress::Skipped,
        isrc: crate::IsrcProgress::Skipped,
        search: SearchProgress::Pending,
        context,
    };
    let run = run_of(state);
    let DiscIdStepView::Read { discs } = &run.disc_id else {
        panic!("a found disc ID, got {:?}", run.disc_id);
    };
    let [crate::DiscIdRow { lookup: LookupView::Found { count, groups }, .. }] = discs.as_slice()
    else {
        panic!("a found disc ID, got {:?}", run.disc_id);
    };
    let count = *count;
    assert_eq!(count, 2);
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].pressings().count(), 2);
}

// ── Resuming a stored verdict ───────────────────────────────────────────────

/// A recorded ledger: a disc ID that found one release, and a barcode
/// MusicBrainz found nothing for and Discogs found one.
fn recorded_ledger() -> IdentifyRunView {
    IdentifyRunView {
        providers: vec![MB, DG],
        disc_id: DiscIdStepView::Read {
            discs: vec![crate::DiscIdRow {
                disc_id: "disc-1".to_string(),
                lookup: LookupView::Found {
                    count: 1,
                    groups: (group_results(
                        unranked(vec![MetadataResult::for_test(MB, "mb-1", Some("g"))]),
                        None,
                    )),
                },
            }],
        },
        barcode: BarcodeStepView::Rows {
            scanning: false,
            rows: vec![SignalValueRow {
                value: "0123456789012".to_string(),
                excluded: false,
                cells: vec![
                    ProviderCell { source: MB, lookup: LookupView::NoMatch },
                    ProviderCell {
                        source: DG,
                        lookup: LookupView::Found {
                            count: 1,
                            groups: (group_results(
                                unranked(vec![MetadataResult::for_test(DG, "dg-1", Some("g"))]),
                                None,
                            )),
                        },
                    },
                ],
            }],
        },
        catalog: CatalogStepView::NoneFound,
        isrc: crate::IsrcStepView::Absent,
        search: SearchStepView::NotNeeded,
        artwork_image: None,
    }
}

/// A resumed verdict shows its recorded ledger unchanged, including a provider
/// whose answers were narrowed out.
#[test]
fn a_resumed_verdict_shows_the_ledger_its_run_recorded() {
    let verdict = TerminalVerdict::Found {
        findings: Findings {
            matches: vec![MetadataResult::for_test(MB, "mb-1", Some("g"))],
            pressings: vec![0],
            narrowed_out: NarrowedOut {
                matches: vec![MetadataResult::for_test(DG, "dg-1", Some("g"))],
                pressings: vec![0],
            },
            medium_conflict: None,
            named_notes: Vec::new(),
        },
        track_count: 9,
        ledger: Some(recorded_ledger()),
    };
    let cards = VerdictCards {
        decision: Some(FoundDecision::Picks("mb-1".to_string())),
        ..VerdictCards::default()
    };
    let run = run_of_view(IdentifyStateView::of(RunOutcome::Answered(verdict), cards));
    assert_eq!(run, recorded_ledger());
    assert_eq!(run.providers, vec![MB, DG]);
    assert!(matches!(
        cells(&barcode_rows(&run)[0]).as_slice(),
        [LookupView::NoMatch, LookupView::Found { count: 1, .. }]
    ));
}

/// A verdict with no recorded ledger resumes without one.
#[test]
fn a_verdict_with_no_recorded_ledger_resumes_without_one() {
    let verdict: TerminalVerdict = TerminalVerdict::Failed {
        failures: vec![IdentifyFailure::DiscId(LookupFailure::Network)],
        findings: Findings::default(),
        track_count: 9,
        ledger: None,
    };
    assert!(matches!(
        IdentifyStateView::of(RunOutcome::Answered(verdict), VerdictCards::default()),
        IdentifyStateView::Failed { run: None, .. }
    ));
}

// ── What agreement narrowed out ─────────────────────────────────────────────

/// A run's ledger whose one disc ID's lookup found `found`: what the Disc ID
/// agreement is read from.
fn disc_id_ledger(found: &[MetadataResult]) -> IdentifyRunView {
    IdentifyRunView {
        providers: vec![MB],
        disc_id: DiscIdStepView::Read {
            discs: vec![crate::DiscIdRow {
                disc_id: "d".to_string(),
                lookup: LookupView::answered(&found.to_vec()),
            }],
        },
        barcode: crate::BarcodeStepView::Absent,
        catalog: CatalogStepView::NoneFound,
        isrc: crate::IsrcStepView::Absent,
        search: SearchStepView::NotNeeded,
        artwork_image: None,
    }
}

/// Rows agreement set aside stay on their album's card, badged and with a
/// status; an album with no offered row is a card of its own, after every card
/// that offers one, in the same list.
#[test]
fn what_agreement_narrowed_out_stays_on_its_album_s_card() {
    let mut context = context();
    context.disc.signal = DiscIdSignal::Computed {
        discs: vec![crate::signals::ComputedDiscId { disc_id: "d".to_string(), source_file: None }],
    };
    let other_album = MetadataResult::for_test(MB, "mb-other", Some("g-other"));
    let shared = printing_the_folder_s_code(result(MB, "mb-shared"));
    context.disc.answers = vec![vec![shared.clone(), result(MB, "mb-only"), other_album.clone()]];
    context.barcode.results = vec![shared];

    let disc_answers = context.disc.answers[0].clone();
    let mut state = crate::state::re_derive_for_tests(context);
    let IdentifyState::Found { ledger, .. } = &mut state else {
        panic!("the signals agree on one release");
    };
    *ledger = Some(disc_id_ledger(&disc_answers));
    let (findings, judged) = judged(&state);
    let groups = &judged.groups;
    assert_eq!(
        groups.iter().map(|group| group.id.as_str()).collect::<Vec<_>>(),
        vec!["g", "g-other"],
        "each album is one card across the disclosure, the offering one first"
    );
    assert_eq!(groups[0].sections.len(), 1);
    let rows = |pressings: &[crate::release_group::Pressing]| -> Vec<String> {
        pressings.iter().map(|pressing| pressing.lead().release_id.clone()).collect()
    };
    assert_eq!(rows(&groups[0].sections[0].pressings), vec!["mb-shared"]);
    assert_eq!(rows(&groups[0].sections[0].narrowed_out), vec!["mb-only"]);
    assert_eq!(groups[1].pressings().count(), 0);
    assert_eq!(rows(&groups[1].sections[0].narrowed_out), vec!["mb-other"]);
    let only = agreements_of(&findings, &judged, "mb-only");
    assert!(only.disc_id, "a row set aside is badged");
    assert!(!only.barcode);
}

/// When the disc ID and barcode name different releases, the disc ID's is
/// offered and the barcode's is set aside.
#[test]
fn the_disc_id_s_release_outranks_a_barcode_that_named_another() {
    let mut context = context();
    context.disc.signal = DiscIdSignal::Computed {
        discs: vec![crate::signals::ComputedDiscId { disc_id: "d".to_string(), source_file: None }],
    };
    context.disc.answers = vec![vec![result(MB, "mb-disc")]];
    context.barcode.results = vec![result(MB, "mb-barcode")];

    let (_, JudgedFindings { groups, .. }) = judged(&crate::state::re_derive_for_tests(context));
    assert_eq!(groups.len(), 1);
    assert_eq!(
        groups[0].pressings().map(|row| row.lead().release_id.as_str()).collect::<Vec<_>>(),
        vec!["mb-disc"]
    );
    assert_eq!(
        groups[0].narrowed_out().map(|row| row.lead().release_id.as_str()).collect::<Vec<_>>(),
        vec!["mb-barcode"]
    );
}

// ── Why nothing was picked ──────────────────────────────────────────────────

/// A found sole release that lists no tracks states the check it failed,
/// which says why nothing was picked; one that fits states none and picks
/// itself.
#[test]
fn a_found_release_states_the_check_against_the_folder_it_failed() {
    let lone = |listed: bae_catalogs::search::SourceTracks| TerminalVerdict::Found {
        findings: Findings {
            matches: vec![MetadataResult {
                source_tracks: Some(listed),
                ..MetadataResult::for_test(DG, "dg-1", Some("g"))
            }],
            pressings: vec![0],
            narrowed_out: NarrowedOut::default(),
            medium_conflict: None,
            named_notes: Vec::new(),
        },
        track_count: 13,
        ledger: None,
    };
    let judged = |verdict: TerminalVerdict| {
        let TerminalVerdict::Found { findings, track_count, .. } = verdict else {
            panic!("a found verdict");
        };
        match crate::unattended_pick(
            &findings.matches,
            &findings.pressings,
            findings.medium_conflict,
            track_count,
        ) {
            Ok(pick) => (Some(pick.records[0].release_id.clone()), None),
            Err(declined) => (None, declined.folder_check()),
        }
    };
    assert_eq!(
        judged(lone(bae_catalogs::search::SourceTracks::Nothing)),
        (None, Some(crate::FolderCheck::SourceTracksUnknown))
    );
    assert_eq!(
        judged(lone(bae_catalogs::search::SourceTracks::Listed { count: 13 })),
        (Some("dg-1".to_string()), None)
    );
}

/// The ranking's notes point, which the Notes badge shows, goes to the
/// release the folder names by what only its notes write, and never to the
/// row that ranking set aside for it.
#[test]
fn the_notes_badge_is_on_the_row_the_folder_names_by_its_notes() {
    let mut context = context();
    context.disc.signal = DiscIdSignal::Computed {
        discs: vec![crate::signals::ComputedDiscId { disc_id: "d".to_string(), source_file: None }],
    };
    let noted = |release_id: &str, note: &str| MetadataResult {
        notes: vec![note.to_string()],
        ..MetadataResult::for_test(MB, release_id, Some("g"))
    };
    context.disc.answers = vec![vec![
        noted("mb-alpha", "Pressed By Plant Alpha"),
        noted("mb-beta", "Made In Nordland By Plant Beta"),
    ]];
    context.text = crate::CandidateText::of(
        &[crate::signals::TextLine {
            text: "Album (Nordland)".to_string(),
            origin: crate::signals::TextOrigin::FolderName,
        }],
        &[],
        &[],
    );

    let IdentifyState::Found { findings, .. } = crate::state::re_derive_for_tests(context) else {
        panic!("the disc ID found both pressings");
    };
    assert_eq!(
        findings.named_notes,
        vec![crate::NamedNote {
            release: bae_catalogs::records::LookupRef::new(MB, "mb-beta"),
            note: "Made In Nordland By Plant Beta".to_string(),
        }]
    );
}

/// The Notes badge says what the ranking weighed: a word a look-alike's
/// notes share cancels in the ranking, so the ranking's notes point goes to
/// no release once that row is left out as a look-alike.
#[test]
fn the_notes_badge_reads_the_ranking_s_answer() {
    let mut context = context();
    context.disc.signal = DiscIdSignal::Computed {
        discs: vec![crate::signals::ComputedDiscId { disc_id: "d".to_string(), source_file: None }],
    };
    let noted = |release_id: &str, note: &str| MetadataResult {
        year: Some(1987),
        notes: vec![note.to_string()],
        ..MetadataResult::for_test(MB, release_id, Some("g"))
    };
    context.disc.answers = vec![vec![
        noted("mb-alpha", "Plant Alpha"),
        noted("mb-alpha-copy", "Plant Alpha"),
        noted("mb-beta", "Plant Beta"),
    ]];
    context.text = crate::CandidateText::of(
        &[crate::signals::TextLine {
            text: "Album (Alpha)".to_string(),
            origin: crate::signals::TextOrigin::FolderName,
        }],
        &[],
        &[],
    );

    let IdentifyState::Found { findings, .. } = crate::state::re_derive_for_tests(context) else {
        panic!("the disc ID found every pressing");
    };
    assert!(findings.named_notes.is_empty());
}
