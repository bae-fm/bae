//! Folding folder groups from their headers and from the list's menu.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{
    BridgeImportGroupMember, BridgeImportListFolds, BridgeImportListItem, BridgeImportListOpening,
    BridgeImportListRequest, BridgeImportListViewChange, BridgeImportQueueSummary,
};
use bae_gpui_fake_core::FakeImportListFixtures;
use bae_gpui_work_budgets::{import_list_shift_arrow, import_list_view_change};
use gpui::TestAppContext;

use super::{
    import_selection_interaction_tests::EXTENSION,
    sidebar_stage::{found_releases, page, release_key, selects, SidebarStage},
    table_stage::{group_header, member, release},
};

/// The request with every group open but `shut`, or shut but `open` with `all`.
fn folded(all: bool, group: bool) -> BridgeImportListRequest {
    let groups = if group { vec![group_header(0).group.key] } else { Vec::new() };
    let mut request = request();
    request.folds = if all {
        BridgeImportListFolds::AllBut { groups }
    } else {
        BridgeImportListFolds::Only { groups }
    };
    request
}

/// `Group 0` with two members, then a release outside it, or the shut header alone before it.
fn rows(open: bool) -> Vec<BridgeImportListItem> {
    let mut header = group_header(0);
    header.entry_count = 2;
    header.expanded = open;
    header.shows_no_member = !open;
    let mut rows = vec![BridgeImportListItem::GroupHeader { header: header.clone() }];
    if open {
        for (index, last) in [(2, false), (3, true)] {
            rows.push(member(
                index,
                Some(BridgeImportGroupMember { header: header.clone(), last }),
            ));
        }
    }
    rows.push(release(1));
    rows
}

/// A list with the group, under each way of folding it and each change between two of them.
fn grouped_fixtures() -> FakeImportListFixtures {
    let mut fixtures = found_releases();
    fixtures.summary =
        Some(BridgeImportQueueSummary { has_watched_folders: true, has_groups: true });
    fixtures.pages = Default::default();
    let folds = [
        (folded(false, false), true),
        (folded(false, true), false),
        (folded(true, false), false),
        (folded(true, true), true),
    ];
    for (request, open) in &folds {
        fixtures.pages.set(request.clone(), vec![Ok(page(rows(*open), (3, 0, 0)))]);
        for (after, _) in &folds {
            let change = BridgeImportListViewChange {
                opening: BridgeImportListOpening::InPlace,
                left: Vec::new(),
            };
            fixtures.change.set((request.clone(), after.clone(), Vec::new()), vec![Ok(change)]);
        }
    }
    fixtures
}

async fn grouped() -> SidebarStage {
    SidebarStage::open(grouped_fixtures()).await
}

fn shows_members(stage: &mut SidebarStage, open: bool) {
    assert!(stage.lists("Group 0"));
    assert!(stage.lists("Release 1"));
    assert_eq!(stage.lists("Release 2"), open);
    assert_eq!(stage.lists("Release 3"), open);
}

/// The list reads the folds `after`, asked for in the one view change since the first `asked`.
fn changed(
    stage: &mut SidebarStage,
    asked: usize,
    before: BridgeImportListRequest,
    after: BridgeImportListRequest,
) {
    assert_eq!(stage.calls("subscribe_list_count").last(), Some(&format!("{after:?}")));
    stage.assert_reads_rows(&after);
    let change = (before, after, Vec::<Vec<u8>>::new());
    assert_eq!(stage.calls("view_change")[asked..], [format!("{change:?}")]);
    assert!(stage.names("Tab").contains(&"Found, 3".to_owned()));
    assert_eq!(stage.calls("candidate_position"), Vec::<String>::new());
    assert_eq!(stage.selected(), Vec::<String>::new());
}

fn collapse_all(stage: &mut SidebarStage) {
    stage.open_menu();
    stage.click("Collapse all");
}

#[gpui::test]
async fn collapses_group(_cx: &mut TestAppContext) {
    let mut stage = grouped().await;
    stage.counted(import_list_view_change("fold a group"), |stage| stage.click_named("Group 0"));
    shows_members(&mut stage, false);
    changed(&mut stage, 0, folded(false, false), folded(false, true));
    stage.finish();
}

#[gpui::test]
async fn expands_group(_cx: &mut TestAppContext) {
    let mut stage = grouped().await;
    collapse_all(&mut stage);
    let asked = stage.calls("view_change").len();
    stage.counted(import_list_view_change("open a group"), |stage| stage.click_named("Group 0"));
    shows_members(&mut stage, true);
    changed(&mut stage, asked, folded(true, false), folded(true, true));
    stage.finish();
}

#[gpui::test]
async fn collapses_all_groups(_cx: &mut TestAppContext) {
    let mut stage = grouped().await;
    stage.open_menu();
    stage.counted(import_list_view_change("fold every group"), |stage| stage.click("Collapse all"));
    shows_members(&mut stage, false);
    changed(&mut stage, 0, folded(false, false), folded(true, false));
    stage.finish();
}

#[gpui::test]
async fn expands_all_groups(_cx: &mut TestAppContext) {
    let mut stage = grouped().await;
    collapse_all(&mut stage);
    stage.open_menu();
    let asked = stage.calls("view_change").len();
    stage.counted(import_list_view_change("open every group"), |stage| stage.click("Expand all"));
    shows_members(&mut stage, true);
    changed(&mut stage, asked, folded(true, false), folded(false, false));
    stage.finish();
}

/// A read of a Shift press selects nothing once the person folded a group while core read: its
/// range is of the list from before the fold.
#[gpui::test]
async fn folding_a_group_drops_the_shift_arrow_on_its_way(_cx: &mut TestAppContext) {
    let keys = |indices: &[usize]| indices.iter().copied().map(release_key).collect::<Vec<_>>();
    let mut fixtures = grouped_fixtures();
    for selected in [&[][..], &[2], &[2, 3], &[1, 2, 3]] {
        selects(&mut fixtures, keys(selected), Vec::new());
    }
    let change = BridgeImportListViewChange {
        opening: BridgeImportListOpening::InPlace,
        left: keys(&[2, 3]),
    };
    let fold = (folded(false, false), folded(false, true), keys(&[2, 3]));
    fixtures.change.set(fold, vec![Ok(change)]);
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 2");
    stage.keys("shift-down");
    stage.app.host.line.hold(EXTENSION);
    stage.keys("shift-down");
    stage.click_named("Group 0");

    stage.counted(import_list_shift_arrow("drop the answer of the folded list"), |stage| {
        stage.app.host.line.release(EXTENSION);
        stage.app.settle().unwrap();
    });

    assert_eq!(stage.highlighted(), Vec::<String>::new());
    assert_eq!(stage.selected(), Vec::<String>::new());
    assert_eq!(stage.calls(EXTENSION).len(), 2);
    stage.finish();
}
