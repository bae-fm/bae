//! Found's filter in the candidate list's menu: core's entries in core's order, each with its
//! count, the chosen one checked.

use bae_gpui_bae_kit::{BridgePendingFilter, BridgePendingFilterEntry};
use bae_gpui_import_window::ImportListControls;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::stage::{complete, controls, entry, menu_state, with_menu, Stage};
use crate::component_window::takes_clicks;

/// Every entry, In progress holding nothing.
fn entries() -> Vec<BridgePendingFilterEntry> {
    vec![
        entry(BridgePendingFilter::All, 30),
        entry(BridgePendingFilter::NeedsYou, 9),
        entry(BridgePendingFilter::InProgress, 0),
        entry(BridgePendingFilter::Identified, 14),
        entry(BridgePendingFilter::Unmatched, 3),
        entry(BridgePendingFilter::NotLookedUp, 4),
    ]
}

/// The entries' lines, in the menu's order.
const LINES: [&str; 6] = [
    "All (30)",
    "Needs you (9)",
    "In progress (0)",
    "Identified (14)",
    "Unmatched (3)",
    "Not looked up (4)",
];

/// The menu as it opens with `chosen` chosen.
async fn opened(chosen: BridgePendingFilter) -> Stage<ImportListControls> {
    let mut menu = menu_state(entries(), complete());
    menu.pending_filter = chosen;
    let mut stage = controls(with_menu(menu)).await;
    stage.press(WorkBudget::discrete("open the list's menu"), "import-list-menu");
    stage
}

#[gpui::test]
async fn entries_list_in_core_order_with_counts(_cx: &mut TestAppContext) {
    let mut stage = opened(BridgePendingFilter::All).await;
    let words = stage.words();
    let lines: Vec<&str> =
        words.iter().map(String::as_str).filter(|word| LINES.contains(word)).collect();
    assert_eq!(lines, LINES);
    stage.close();
}

#[gpui::test]
async fn the_chosen_entry_is_checked(_cx: &mut TestAppContext) {
    let mut stage = opened(BridgePendingFilter::Identified).await;
    let checked: Vec<_> = LINES
        .iter()
        .filter(|line| stage.node("MenuItemRadio", line)["aria"]["toggled"] == "True")
        .collect();
    assert_eq!(checked, [&"Identified (14)"]);
    stage.close();
}

#[gpui::test]
async fn an_empty_entry_is_disabled(_cx: &mut TestAppContext) {
    let mut stage = opened(BridgePendingFilter::All).await;
    let off: Vec<_> =
        LINES.iter().filter(|line| !takes_clicks(&stage.node("MenuItemRadio", line))).collect();
    assert_eq!(off, [&"In progress (0)"]);
    stage.close();
}

#[gpui::test]
async fn a_chosen_empty_entry_stays_checked(_cx: &mut TestAppContext) {
    let mut stage = opened(BridgePendingFilter::InProgress).await;
    assert_eq!(stage.node("MenuItemRadio", "In progress (0)")["aria"]["toggled"], "True");
    stage.close();
}

#[gpui::test]
async fn choosing_an_entry_sends_it(_cx: &mut TestAppContext) {
    let mut stage = opened(BridgePendingFilter::All).await;
    stage.press_named(WorkBudget::discrete("choose a filter"), "Needs you (9)");
    assert_eq!(stage.log(), ["filter NeedsYou"]);
    stage.close();
}

#[gpui::test]
async fn choosing_the_chosen_entry_again_sends_nothing(_cx: &mut TestAppContext) {
    let mut stage = opened(BridgePendingFilter::Identified).await;
    stage.press_named(WorkBudget::discrete("choose the chosen filter"), "Identified (14)");
    assert!(stage.log().is_empty(), "{:?}", stage.log());
    stage.close();
}
