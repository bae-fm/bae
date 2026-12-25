//! Each entry of Found's filter shows its own rows.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{BridgeImportListRequest, BridgeNarrowedCount, BridgePendingFilter};
use bae_gpui_work_budgets::import_list_view_change;
use gpui::TestAppContext;

use super::sidebar_stage::{changes, entries, found_releases, page, releases, SidebarStage};

/// Each entry that holds a row, with its menu line and the releases it keeps.
const ENTRIES: [(BridgePendingFilter, &str, &[usize]); 5] = [
    (BridgePendingFilter::All, "All (7)", &[1, 2, 3, 4, 5, 6, 7]),
    (BridgePendingFilter::NeedsYou, "Needs you (4)", &[1, 2, 3, 4]),
    (BridgePendingFilter::Identified, "Identified (1)", &[5]),
    (BridgePendingFilter::Unmatched, "Unmatched (1)", &[6]),
    (BridgePendingFilter::NotLookedUp, "Not looked up (1)", &[7]),
];

fn filtered(filter: BridgePendingFilter) -> BridgeImportListRequest {
    let mut request = request();
    request.view.pending_filter = filter;
    request
}

/// Choose the entry of `chosen`, from *Needs you* for *All* and from *All* for the others.
async fn chooses(chosen: BridgePendingFilter) {
    let mut fixtures = found_releases();
    fixtures.pages = Default::default();
    fixtures.filters = Some(entries([7, 4, 0, 1, 1, 1]));
    for (filter, _, shown) in ENTRIES {
        let mut rows = page(releases(shown), (7, 0, 0));
        if filter != BridgePendingFilter::All {
            let shown = shown.len() as u32;
            rows.count.narrowed = Some(BridgeNarrowedCount { shown, total: 7 });
        }
        fixtures.pages.set(filtered(filter), vec![Ok(rows)]);
    }
    let from = if chosen == BridgePendingFilter::All {
        BridgePendingFilter::NeedsYou
    } else {
        BridgePendingFilter::All
    };
    changes(&mut fixtures, request(), filtered(from), Vec::new());
    changes(&mut fixtures, filtered(from), filtered(chosen), Vec::new());
    let (_, title, shown) =
        ENTRIES.into_iter().find(|(filter, ..)| *filter == chosen).expect("a listed entry");

    let mut stage = SidebarStage::open(fixtures).await;
    if chosen == BridgePendingFilter::All {
        stage.open_menu();
        stage.click("Needs you (4)");
    }
    stage.open_menu();
    let asked = stage.calls("view_change").len();
    stage.counted(import_list_view_change("choose a filter"), |stage| stage.click(title));
    let listed: Vec<usize> =
        (1..=7).filter(|index| stage.lists(&format!("Release {index}"))).collect();
    assert_eq!(listed, shown);
    assert!(stage.names("Tab").contains(&"Found, 7".to_owned()));
    if chosen != BridgePendingFilter::All {
        assert!(stage.lists(&format!("{} of 7", shown.len())));
    }
    let change = (filtered(from), filtered(chosen), Vec::<Vec<u8>>::new());
    assert_eq!(stage.calls("view_change")[asked..], [format!("{change:?}")]);
    stage.finish();
}

#[gpui::test]
async fn shows_all_found(_cx: &mut TestAppContext) {
    chooses(BridgePendingFilter::All).await;
}

#[gpui::test]
async fn shows_all_needs_you_reasons(_cx: &mut TestAppContext) {
    chooses(BridgePendingFilter::NeedsYou).await;
}

#[gpui::test]
async fn shows_identified_found(_cx: &mut TestAppContext) {
    chooses(BridgePendingFilter::Identified).await;
}

#[gpui::test]
async fn shows_unmatched_found(_cx: &mut TestAppContext) {
    chooses(BridgePendingFilter::Unmatched).await;
}

#[gpui::test]
async fn shows_not_looked_up_found(_cx: &mut TestAppContext) {
    chooses(BridgePendingFilter::NotLookedUp).await;
}
