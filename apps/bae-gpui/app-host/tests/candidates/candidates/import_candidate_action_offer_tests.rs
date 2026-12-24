use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeCandidateActionGroup, BridgeSelectionOffer};
use bae_gpui_bae_kit_views::MenuEntry;
use bae_gpui_import_window::{candidate_action_menu_items, CandidateActionMenu, PerformOffer};
use bae_gpui_services::import_candidate_action_offer::ImportCandidateActionOffer;
use std::rc::Rc;

use crate::test_strings::english;

fn offered() -> Vec<BridgeSelectionOffer> {
    use BridgeCandidateAction::{Identify, RevealFolder, Skip};
    use BridgeCandidateActionGroup::{Folder, Metadata, Placement};
    let offer =
        |action, count, enabled, group| BridgeSelectionOffer { action, count, enabled, group };
    vec![
        offer(RevealFolder, 1, true, Folder),
        offer(Skip, 1, true, Placement),
        offer(Identify, 3, false, Metadata),
    ]
}

/// Each offer core sends for the row is one offer for that row, in the order core sends them,
/// with the number of rows it applies to and whether it can run, as core sends them.
#[test]
fn a_rows_menu_offers_what_core_offers() {
    let key = vec![1, 2, 3];
    let offers: Vec<_> = offered()
        .iter()
        .map(|offer| ImportCandidateActionOffer::new(offer, Some(key.clone())))
        .collect();
    use BridgeCandidateAction::{Identify, RevealFolder, Skip};
    let actions: Vec<_> = offers.iter().map(|offer| offer.action).collect();
    assert_eq!(actions, [RevealFolder, Skip, Identify]);
    assert_eq!(offers.iter().map(|offer| offer.applicable).collect::<Vec<_>>(), [1, 1, 3]);
    assert_eq!(offers.iter().map(|offer| offer.enabled).collect::<Vec<_>>(), [true, true, false]);
    assert!(offers.iter().all(|offer| offer.row_key.as_ref() == Some(&key)));
}

/// The menu parts the groups of core's offers, and a selection's menu counts the folders.
#[test]
fn a_menu_parts_the_groups() {
    let strings = english();
    let perform: PerformOffer = Rc::new(|_, _, _| ());
    let lines = |is_selection| {
        // In core's order, which is the order above backwards.
        let offers = offered()
            .iter()
            .rev()
            .map(|offer| ImportCandidateActionOffer::new(offer, None))
            .collect();
        let menu = CandidateActionMenu { offers, is_selection };
        candidate_action_menu_items(menu, &perform, &strings)
            .into_iter()
            .map(|entry| match entry {
                MenuEntry::Item(item) => format!("{} {}", item.title, item.enabled),
                MenuEntry::Divider => "-".into(),
                _ => panic!("a row's menu has items and dividers"),
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        lines(false),
        ["Identify false", "-", "Skip true", "-", "Show in file manager true"]
    );
    assert_eq!(
        lines(true),
        [
            "Identify selected (3) false",
            "-",
            "Skip selected (1) true",
            "-",
            "Show in file manager (1) true"
        ]
    );
}
