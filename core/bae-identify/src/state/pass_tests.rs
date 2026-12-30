//! When a run asks the next sources, and what it asks them.

use super::*;
use crate::signals::{BarcodeSignal, DiscIdSignal};
use crate::state::tests::{
    five_tracks, lookup_isrcs, mk_result, mk_result_from, one_code, search_answered, search_title,
    step, tagged, DG, MB,
};
use crate::state::{step as raw_step, IdentifyEvent, IdentifyState};
use crate::LookupChoices;
use bae_catalogs::LookupFailure;

/// A run of `providers` with a next source for each of `next_sources`,
/// waiting for signals.
fn started(
    providers: Vec<LookupCatalog>,
    next_sources: Vec<LookupCatalog>,
    title_search: Option<crate::TitleSearch>,
) -> IdentifyState {
    let (state, effects) = step(
        IdentifyState::Idle,
        IdentifyEvent::Started {
            providers,
            next_sources,
            choices: LookupChoices::default(),
            title_search,
        },
    );
    assert!(effects.is_empty());
    state
}

/// The state and effects of the run's one snapshot, of `signals`.
fn read(state: IdentifyState, signals: crate::signals::Signals) -> (IdentifyState, Vec<Effect>) {
    step(
        state,
        IdentifyEvent::SignalsUpdated {
            signals,
            audio: five_tracks(),
            artwork: crate::signals::ArtworkScan::Absent,
        },
    )
}

fn barcode_answered(
    state: IdentifyState,
    source: LookupCatalog,
    outcome: crate::state::LookupOutcome,
) -> (IdentifyState, Vec<Effect>) {
    step(
        state,
        IdentifyEvent::BarcodeLookupAnswered { source, for_barcode: CODE.to_string(), outcome },
    )
}

const CODE: &str = "0000000000017";

fn lookup_code(source: LookupCatalog) -> Effect {
    Effect::LookupBarcode { source, barcode: CODE.to_string() }
}

/// A first pass that finds nothing asks each catalog with a next source the
/// identifiers again, and then the title.
#[test]
fn a_first_pass_that_finds_nothing_asks_the_next_sources() {
    let title = crate::TitleSearch::of("Some Album", "Some Artist");
    let (state, effects) = read(started(vec![MB, DG], vec![MB], title), one_code(CODE));
    assert_eq!(effects, [lookup_code(MB), lookup_code(DG)]);
    assert_eq!(state.asks_from(), AskFrom::First);

    let (state, _) = barcode_answered(state, MB, Ok(Vec::new()));
    let (state, effects) = barcode_answered(state, DG, Ok(Vec::new()));
    let titles = [
        search_title(MB, "Some Album", "Some Artist"),
        search_title(DG, "Some Album", "Some Artist"),
    ];
    assert_eq!(effects, titles);
    assert_eq!(state.asks_from(), AskFrom::First, "the title is part of the first pass");

    let (state, _) = step(state, search_answered(MB, Vec::new()));
    let (state, effects) = step(state, search_answered(DG, Vec::new()));
    assert_eq!(effects, [lookup_code(MB)], "Discogs has no next source");
    assert_eq!(state.asks_from(), AskFrom::Next);

    let (state, effects) = barcode_answered(state, MB, Ok(Vec::new()));
    assert_eq!(effects, [search_title(MB, "Some Album", "Some Artist")]);
    assert_eq!(state.asks_from(), AskFrom::Next);

    let (state, effects) = step(state, search_answered(MB, Vec::new()));
    assert!(effects.is_empty(), "there is no third pass: {effects:?}");
    assert!(matches!(state, IdentifyState::NotFoundAnywhere { .. }), "{state:?}");
}

/// A release found on one catalog alone ends the run without a second pass.
#[test]
fn a_match_on_one_catalog_asks_no_next_source() {
    let (state, _) = read(started(vec![MB, DG], vec![MB, DG], None), one_code(CODE));
    let (state, _) = barcode_answered(state, MB, Ok(vec![mk_result("release", None)]));
    let (state, effects) = barcode_answered(state, DG, Ok(Vec::new()));

    assert!(effects.is_empty(), "{effects:?}");
    assert!(matches!(state, IdentifyState::Found { .. }), "{state:?}");
}

/// A title that only the first source's title search finds is a release the
/// first pass found.
#[test]
fn a_title_the_first_source_finds_asks_no_next_source() {
    let title = crate::TitleSearch::of("Some Album", "Some Artist");
    let (state, _) = read(started(vec![MB], vec![MB], title), one_code(CODE));
    let (state, effects) = barcode_answered(state, MB, Ok(Vec::new()));
    assert_eq!(effects, [search_title(MB, "Some Album", "Some Artist")]);

    let (state, effects) = step(state, search_answered(MB, vec![mk_result("release", None)]));

    assert!(effects.is_empty(), "{effects:?}");
    assert!(matches!(state, IdentifyState::Found { .. }), "{state:?}");
}

/// A release a next source finds answers the run, and nothing asks the title
/// again.
#[test]
fn a_release_a_next_source_finds_answers_the_run() {
    let title = crate::TitleSearch::of("Some Album", "Some Artist");
    let (state, _) = read(started(vec![DG], vec![DG], title), one_code(CODE));
    let (state, _) = barcode_answered(state, DG, Ok(Vec::new()));
    let (state, effects) = step(state, search_answered(DG, Vec::new()));
    assert_eq!(effects, [lookup_code(DG)]);

    let found = mk_result_from(DG, "release", None);
    let (state, effects) = barcode_answered(state, DG, Ok(vec![found]));

    assert!(effects.is_empty(), "{effects:?}");
    assert!(matches!(state, IdentifyState::Found { .. }), "{state:?}");
}

/// The second pass runs although lookups of the first failed, and asks none of
/// them again: every source has failed it.
#[test]
fn a_failed_lookup_is_not_asked_again() {
    let (state, _) = read(started(vec![MB, DG], vec![MB, DG], None), one_code(CODE));
    let (state, _) = barcode_answered(state, MB, Err(LookupFailure::Network));
    let (state, effects) = barcode_answered(state, DG, Ok(Vec::new()));
    assert_eq!(effects, [lookup_code(DG)]);

    let (state, effects) = barcode_answered(state, DG, Ok(Vec::new()));

    assert!(effects.is_empty(), "{effects:?}");
    assert!(matches!(state, IdentifyState::Failed { .. }), "{state:?}");
}

/// The ISRCs are asked of the next source like the other identifiers.
#[test]
fn the_second_pass_asks_the_isrcs() {
    let code = "XX0000000001";
    let (state, effects) = read(started(vec![MB], vec![MB], None), tagged(&[code]));
    assert_eq!(effects, [lookup_isrcs(&[code])]);

    let (state, effects) =
        step(state, IdentifyEvent::IsrcLookupAnswered { outcome: Ok(Vec::new()) });

    assert_eq!(effects, [lookup_isrcs(&[code])]);
    assert_eq!(state.asks_from(), AskFrom::Next);
}

/// A run with no identifier to ask again goes on to the next sources' title.
#[test]
fn a_run_of_a_title_alone_asks_the_next_sources_the_title() {
    let title = crate::TitleSearch::of("Some Album", "Some Artist");
    let nothing = crate::state::tests::signals(DiscIdSignal::Absent, BarcodeSignal::Absent, &[]);
    let (state, effects) = read(started(vec![MB], vec![MB], title), nothing);
    assert_eq!(effects, [search_title(MB, "Some Album", "Some Artist")]);

    let (state, effects) = step(state, search_answered(MB, Vec::new()));
    assert_eq!(effects, [search_title(MB, "Some Album", "Some Artist")]);
    assert_eq!(state.asks_from(), AskFrom::Next);

    let (_, effects) = raw_step(state, search_answered(MB, Vec::new()));
    assert!(effects.is_empty(), "{effects:?}");
}
