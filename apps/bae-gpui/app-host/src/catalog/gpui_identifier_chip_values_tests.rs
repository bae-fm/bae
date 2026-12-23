//! A chip that holds several values shows the one core names and counts the rest behind +N.

use bae_gpui_bae_kit::{BridgeCatalogCandidate, BridgeCatalogStep};
use bae_gpui_release_editing::{CatalogCandidateFold, IdentifierChipValues};

use super::bare_run;
use crate::test_strings::english;

fn codes() -> Vec<String> {
    (1..=11).map(|number| format!("XX00000000{number:02}")).collect()
}

fn list() -> IdentifierChipValues {
    IdentifierChipValues { shown: codes()[0].clone(), more_count: 10, all: codes() }
}

fn numbers(count: u32) -> Vec<String> {
    (1..=count).map(|number| format!("HR-100{number}")).collect()
}

#[test]
fn button_reads_the_count() {
    assert_eq!(list().more_title(&english()).as_deref(), Some("+10"));
}

#[test]
fn no_count_no_button() {
    let one = IdentifierChipValues {
        shown: codes()[0].clone(),
        more_count: 0,
        all: vec![codes()[0].clone()],
    };

    assert_eq!(one.more_title(&english()), None);
}

#[test]
fn spoken_lists_every_value() {
    let spoken = list().spoken(&english());

    for code in codes() {
        assert!(spoken.contains(&code), "{spoken} lacks {code}");
    }
}

#[test]
fn catalog_candidates_fold_behind_their_count() {
    let strings = english();
    let fold = CatalogCandidateFold { values: numbers(8), count: 8 };

    assert!(fold.shown(false).is_empty());
    assert_eq!(fold.button_title(false, &strings).as_deref(), Some("+8 more"));
    assert_eq!(fold.shown(true), numbers(8));
    assert_eq!(fold.button_title(true, &strings).as_deref(), Some("Show fewer"));
}

#[test]
fn no_candidates_no_button() {
    let strings = english();
    let fold = CatalogCandidateFold { values: Vec::new(), count: 0 };

    assert_eq!(fold.button_title(false, &strings), None);
    assert_eq!(fold.button_title(true, &strings), None);
}

#[test]
fn run_fold_keeps_core_order_and_count() {
    let mut run = bare_run();
    run.catalog = BridgeCatalogStep::Numbers {
        rows: Vec::new(),
        candidates: numbers(3).into_iter().map(|value| BridgeCatalogCandidate { value }).collect(),
        candidate_count: 3,
    };

    let fold = CatalogCandidateFold::of(&run);

    assert_eq!(fold.values, numbers(3));
    assert_eq!(fold.count, 3);
}
