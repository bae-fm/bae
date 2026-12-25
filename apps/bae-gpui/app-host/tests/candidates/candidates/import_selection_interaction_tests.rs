//! Select All, and what keeps a selected folder selected.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{BridgeImportListOpening, BridgeImportListViewChange};
use bae_gpui_fake_core::FakeImportListFixtures;
use bae_gpui_import_window::ImportCandidateTableLayout;
use bae_gpui_work_budgets::{
    import_list_delivery, import_list_selection, import_list_shift_arrow, import_list_tab,
};
use gpui::TestAppContext;

use super::{
    sidebar_stage::{
        changes, entries, found_releases, on_tab, page, release_key, releases, selects,
        SidebarStage,
    },
    table_stage::{self, renders},
};

/// A Found tab of 200 releases, whose first page holds 32, each answered alone and all
/// together.
pub(super) fn two_hundred() -> FakeImportListFixtures {
    let mut fixtures = found_releases();
    let mut first = page(releases(&(1..=32).collect::<Vec<_>>()), (200, 0, 0));
    first.count.rows = 200;
    fixtures.pages = Default::default();
    fixtures.pages.set(request(), vec![Ok(first)]);
    fixtures.filters = Some(entries([200, 0, 0, 0, 0, 200]));
    let mut keys: Vec<_> = (1..=200).map(release_key).collect();
    keys.sort();
    fixtures.keys.set(request(), vec![Ok(keys.clone())]);
    selects(&mut fixtures, keys, Vec::new());
    fixtures
}

#[gpui::test]
async fn selects_all(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::beside_the_pane(two_hundred()).await;
    stage.click("Release 1");
    stage.counted(import_list_selection("select all"), |stage| stage.keys("ctrl-a"));
    assert!(stage.lists("200 selected"));
    assert_eq!(stage.calls("keys"), [format!("{:?}", request())]);
    assert_eq!(stage.selected().len(), 200);
    assert_eq!(stage.highlighted()[..3], ["Release 1", "Release 2", "Release 3"]);
    stage.finish();
}

/// The arrow moves from the picked release, wherever the list is scrolled, and the list scrolls
/// to show the release it picks.
#[gpui::test]
async fn an_arrow_after_the_row_scrolls_away_moves_from_it(_cx: &mut TestAppContext) {
    let mut fixtures = two_hundred();
    selects(&mut fixtures, vec![release_key(1)], Vec::new());
    selects(&mut fixtures, vec![release_key(2)], Vec::new());
    selects(&mut fixtures, vec![release_key(6)], Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    let top = stage.painted("Release 1").top();
    let pitch = stage.painted("Release 2").top() - top;
    stage.scroll(pitch * 5.);
    stage.counted(import_list_selection("select the row after the picked one"), |stage| {
        stage.keys("down");
    });
    assert_eq!(stage.highlighted(), ["Release 2"]);
    let header = ImportCandidateTableLayout::header_row_height();
    assert_eq!(stage.painted("Release 2").top(), top + header);
    let moved = (request(), vec![release_key(1)], 5_u64, false);
    assert_eq!(stage.calls("release_beside"), [format!("{moved:?}")]);
    stage.finish();
}

/// The key comes before the window draws the release that arrived above the picked one.
#[gpui::test]
async fn an_arrow_moves_from_the_picked_release_when_a_row_arrives_above_it(
    _cx: &mut TestAppContext,
) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.click("Release 2");
    stage.list.deliver(&request(), page(releases(&[4, 1, 2, 3]), (4, 0, 0)));
    stage.keys("down");
    assert_eq!(stage.highlighted(), ["Release 3"]);
    let moved = (request(), vec![release_key(2)], 0_u64, false);
    assert_eq!(stage.calls("release_beside"), [format!("{moved:?}")]);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_with_the_picked_release_gone_picks_the_first_in_view(_cx: &mut TestAppContext) {
    let mut fixtures = two_hundred();
    selects(&mut fixtures, vec![release_key(1)], Vec::new());
    selects(&mut fixtures, vec![release_key(7)], Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    let pitch = stage.painted("Release 2").top() - stage.painted("Release 1").top();
    let mut rest = page(releases(&(2..=32).collect::<Vec<_>>()), (199, 0, 0));
    rest.count.rows = 199;
    stage.list.deliver(&request(), rest);
    stage.app.settle().unwrap();
    stage.scroll(pitch * 5.);
    stage.counted(import_list_selection("select the first row in view"), |stage| {
        stage.keys("down");
    });
    assert_eq!(stage.highlighted(), ["Release 7"]);
    let moved = (request(), vec![release_key(1)], 5_u64, false);
    assert_eq!(stage.calls("release_beside"), [format!("{moved:?}")]);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_up_ends_below_the_pinned_header(_cx: &mut TestAppContext) {
    let mut fixtures = table_stage::fixtures(table_stage::grouped(61, &[0]));
    selects(&mut fixtures, vec![release_key(5)], Vec::new());
    selects(&mut fixtures, vec![release_key(4)], Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    let below_header = stage.painted("Release 1").top();
    let pitch = stage.painted("Release 2").top() - below_header;
    stage.scroll(pitch * 4.);
    assert_eq!(stage.painted("Release 5").top(), below_header);
    stage.click("Release 5");
    stage.counted(import_list_selection("select the release under the pinned header"), |stage| {
        stage.keys("up");
    });
    assert_eq!(stage.highlighted(), ["Release 4"]);
    assert_eq!(stage.painted("Release 4").top(), below_header);
    assert_eq!(stage.calls("release_beside").len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_shift_arrow_back_takes_out_the_release_it_leaves(_cx: &mut TestAppContext) {
    let keys: Vec<_> = (1..=3).map(release_key).collect();
    let mut fixtures = found_releases();
    selects(&mut fixtures, keys.clone(), Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    stage.keys("shift-down");
    stage.counted(import_list_shift_arrow("extend to the row after that"), |stage| {
        stage.keys("shift-down");
    });
    assert_eq!(stage.selected().len(), 3);
    assert_eq!(stage.highlighted(), ["Release 1", "Release 2", "Release 3"]);
    stage.counted(import_list_shift_arrow("take out the release the range leaves"), |stage| {
        stage.keys("shift-up");
    });
    assert_eq!(stage.highlighted(), ["Release 1", "Release 2"]);
    let kept: Vec<_> = keys[..2].iter().map(|key| String::from_utf8_lossy(key)).collect();
    assert_eq!(stage.selected(), kept);
    stage.finish();
}

/// Core's answer to each arrow key's read, which the fake holds until the test hands it on.
const BESIDE: &str = "release_beside";

/// The list of 200 releases with the first one picked, and core's answer to where an arrow key
/// goes held.
async fn holding_the_arrow() -> SidebarStage {
    let mut fixtures = two_hundred();
    for index in [1, 2, 3, 5] {
        selects(&mut fixtures, vec![release_key(index)], Vec::new());
    }
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    stage.app.host.line.hold(BESIDE);
    stage
}

/// Hand on the held answer to the oldest read of `command`, and hold the read that follows it.
fn answer_one(stage: &mut SidebarStage, command: &str) {
    stage.app.host.line.release(command);
    assert!(stage.app.host.line.hand_on(command), "no read of {command} owes an answer");
    stage.app.host.line.hold(command);
    stage.app.settle().unwrap();
}

/// A held arrow key moves one release for each read core answers: the presses that arrive while
/// a read runs wait as one.
#[gpui::test]
async fn a_held_arrow_moves_one_release_for_each_answer(_cx: &mut TestAppContext) {
    let mut stage = holding_the_arrow().await;
    stage.counted(import_list_selection("press the arrow while core reads"), |stage| {
        stage.keys("down down down");
    });
    let from = |index| format!("{:?}", (request(), vec![release_key(index)], 0_u64, false));
    assert_eq!(stage.highlighted(), ["Release 1"]);
    assert_eq!(stage.calls(BESIDE), [from(1)]);
    stage.counted(import_list_selection("move for the first press"), |stage| {
        answer_one(stage, BESIDE);
    });
    assert_eq!(stage.highlighted(), ["Release 2"]);
    stage.counted(import_list_selection("move for the press that waited"), |stage| {
        stage.app.host.line.release(BESIDE);
        stage.app.settle().unwrap();
    });
    assert_eq!(stage.highlighted(), ["Release 3"]);
    assert_eq!(stage.calls(BESIDE), [from(1), from(2)]);
    stage.finish();
}

/// Core's answer to each Shift arrow press.
pub(super) const EXTENSION: &str = "extend_beside";

/// With Shift, a held arrow key extends the selection one release for each read core answers:
/// the presses that arrive while a read runs wait as one.
#[gpui::test]
async fn a_held_shift_arrow_extends_one_release_for_each_answered_read(_cx: &mut TestAppContext) {
    let range = |last| (1..=last).map(release_key).collect::<Vec<_>>();
    let mut fixtures = two_hundred();
    for last in 1..=3 {
        selects(&mut fixtures, range(last), Vec::new());
    }
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    stage.app.host.line.hold(EXTENSION);
    for _ in 0..3 {
        stage.counted(import_list_shift_arrow("press Shift and the arrow"), |stage| {
            stage.keys("shift-down");
        });
    }
    stage.counted(import_list_shift_arrow("extend for the first press"), |stage| {
        answer_one(stage, EXTENSION);
    });
    assert_eq!(stage.highlighted(), ["Release 1", "Release 2"]);
    stage.counted(import_list_shift_arrow("extend for the press that waited"), |stage| {
        stage.app.host.line.release(EXTENSION);
        stage.app.settle().unwrap();
    });
    assert_eq!(stage.highlighted(), ["Release 1", "Release 2", "Release 3"]);
    assert_eq!(stage.calls(EXTENSION).len(), 2);
    stage.finish();
}

/// A Shift press reads the release it picks and the range to it in one read: a release that
/// leaves the list before the read answers is still the range's end.
#[gpui::test]
async fn a_shift_arrow_selects_the_range_its_own_read_answered(_cx: &mut TestAppContext) {
    let range = |last| (1..=last).map(release_key).collect::<Vec<_>>();
    let mut fixtures = two_hundred();
    for last in 1..=3 {
        selects(&mut fixtures, range(last), Vec::new());
    }
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    stage.counted(import_list_shift_arrow("extend to the next row"), |stage| {
        stage.keys("shift-down");
    });
    stage.app.host.line.hold(EXTENSION);
    stage.counted(import_list_shift_arrow("press Shift and the arrow while core reads"), |stage| {
        stage.keys("shift-down");
    });
    let mut rest =
        page(releases(&(1..=32).filter(|index| *index != 3).collect::<Vec<_>>()), (199, 0, 0));
    rest.count.rows = 199;
    stage.list.deliver(&request(), rest);
    stage.app.settle().unwrap();
    stage.counted(import_list_shift_arrow("select the range the read picked"), |stage| {
        stage.app.host.line.release(EXTENSION);
        stage.app.settle().unwrap();
    });
    let selected = [1, 2, 3].map(|index| String::from_utf8(release_key(index)).unwrap());
    assert_eq!(stage.selected(), selected);
    // The list no longer shows the third release, so the range's two other rows show selected.
    assert_eq!(stage.highlighted(), ["Release 1", "Release 2"]);
    assert_eq!(stage.calls(EXTENSION).len(), 2);
    assert_eq!(stage.calls(BESIDE), Vec::<String>::new());
    assert_eq!(stage.calls("keys_between"), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn a_press_of_a_row_drops_the_arrow_that_waits(_cx: &mut TestAppContext) {
    let mut stage = holding_the_arrow().await;
    stage.keys("down down");
    stage.counted(import_list_selection("select a row while a read runs"), |stage| {
        stage.click("Release 5");
    });
    stage.app.host.line.release(BESIDE);
    stage.app.settle().unwrap();
    assert_eq!(stage.highlighted(), ["Release 5"]);
    assert_eq!(stage.calls(BESIDE).len(), 1);
    stage.finish();
}

#[gpui::test]
async fn select_all_drops_the_arrow_on_its_way(_cx: &mut TestAppContext) {
    let mut stage = holding_the_arrow().await;
    stage.keys("down down");
    stage.counted(import_list_selection("select all while a read runs"), |stage| {
        stage.keys("ctrl-a");
    });
    stage.app.host.line.release(BESIDE);
    stage.app.settle().unwrap();
    assert_eq!(stage.selected().len(), 200);
    assert_eq!(stage.calls(BESIDE).len(), 1);
    stage.finish();
}

/// The three releases, all selected by Select All after a press on the first.
async fn all_selected() -> SidebarStage {
    let mut fixtures = found_releases();
    let keys: Vec<_> = (1..=3).map(release_key).collect();
    fixtures.keys.set(request(), vec![Ok(keys.clone())]);
    selects(&mut fixtures, keys, Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 1");
    stage.keys("ctrl-a");
    assert_eq!(stage.selected().len(), 3);
    stage
}

#[gpui::test]
async fn an_arrow_after_select_all_moves_from_the_end_of_the_selection(_cx: &mut TestAppContext) {
    let mut stage = all_selected().await;
    stage.counted(import_list_selection("select the row after the selection"), |stage| {
        stage.keys("down");
    });
    assert_eq!(stage.highlighted(), ["Release 3"]);
    stage.finish();
}

#[gpui::test]
async fn an_up_arrow_after_select_all_moves_from_the_start_of_the_selection(
    _cx: &mut TestAppContext,
) {
    let mut stage = all_selected().await;
    stage.counted(import_list_selection("select the row before the selection"), |stage| {
        stage.keys("up");
    });
    assert_eq!(stage.highlighted(), ["Release 1"]);
    stage.finish();
}

#[gpui::test]
async fn selected_folder_stays_selected_through_its_import(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::open(found_releases()).await;
    stage.click("Release 2");
    stage.list.deliver(&request(), page(releases(&[1, 3]), (2, 1, 0)));
    stage.app.settle().unwrap();
    assert!(!stage.lists("Release 2"));
    assert_eq!(stage.selected(), [String::from_utf8(release_key(2)).unwrap()]);
    stage.finish();
}

#[gpui::test]
async fn a_filter_drops_the_folders_it_hides(_cx: &mut TestAppContext) {
    let mut fixtures = found_releases();
    let skipped = on_tab(bae_gpui_bae_kit::BridgeTriageTab::Skipped);
    let hides = BridgeImportListViewChange {
        opening: BridgeImportListOpening::Top,
        left: vec![release_key(2)],
    };
    fixtures.change = Default::default();
    fixtures.change.set((request(), skipped.clone(), vec![release_key(2)]), vec![Ok(hides)]);
    selects(&mut fixtures, Vec::new(), Vec::new());
    changes(&mut fixtures, skipped.clone(), request(), Vec::new());
    let mut stage = SidebarStage::open(fixtures).await;
    stage.click("Release 2");
    stage.counted(import_list_tab("open the Skipped tab"), |stage| stage.click("Skipped"));
    let change = (request(), skipped, vec![release_key(2)]);
    assert_eq!(stage.calls("view_change"), [format!("{change:?}")]);
    assert!(!stage.lists("Release 2"));
    assert_eq!(stage.selected(), Vec::<String>::new());
    stage.click("Found");
    assert!(stage.lists("Release 2"));
    assert_eq!(stage.highlighted(), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn a_lookup_for_another_folder_renders_no_pane(_cx: &mut TestAppContext) {
    let mut stage = SidebarStage::beside_the_pane(found_releases()).await;
    stage.click("Release 1");
    stage.press("Release 2", gpui::Modifiers::control());
    assert!(stage.lists("2 selected"));
    let mut rows = releases(&[1, 2, 3]);
    let bae_gpui_bae_kit::BridgeImportListItem::Candidate { row, .. } = &mut rows[2] else {
        unreachable!("a release is a candidate");
    };
    row.live.identifying = Some(bae_gpui_bae_kit::BridgeIdentifyingStep::Queued);
    let work = stage.counted(import_list_delivery(), |stage| {
        stage.list.deliver(&request(), page(rows, (3, 0, 0)));
    });
    assert_eq!(renders(&work, "GpuiImportBulk"), 0);
    stage.finish();
}
