//! The person's place in the import list's table: the row on top stays on top as deliveries
//! move it, the list narrowed anew opens at its top, a table drawn again finds the place, and the
//! rows in view hold their pages.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_bae_kit::{
    BridgeError, BridgeErrorCategory, BridgeImportListItem, BridgeImportListOpening,
    BridgeImportListOrder, BridgeImportListRequest, BridgeImportListReveal,
    BridgeImportListViewChange, BridgeInvalidCandidate, BridgeInvalidReason,
};
use bae_gpui_fake_core::FakeImportListFixtures;
use bae_gpui_import_window::ImportCandidateTableLayout;
use bae_gpui_services::import_list_slot::ImportListSlot;
use bae_gpui_work_budgets::{
    import_list_delivery, import_list_scroll, import_list_scroll_ahead_of_rows,
    import_list_scroll_to_new_rows,
};
use gpui::{px, Pixels, TestAppContext};

use super::table_stage::{
    fixtures, grouped, header, page, release, release_row, releases, renders, rows_in_view,
    TableStage, HEIGHT,
};

fn row_height() -> Pixels {
    ImportCandidateTableLayout::row_height()
}

fn header_height() -> Pixels {
    ImportCandidateTableLayout::header_row_height()
}

/// The list narrowed by the text `release`, which opens at its top.
fn narrowable(rows: Vec<BridgeImportListItem>) -> FakeImportListFixtures {
    let mut fixtures = fixtures(rows.clone());
    let narrowed = narrowed_request();
    fixtures.pages.set(narrowed.clone(), vec![Ok(page(rows))]);
    fixtures.change.set(
        (request(), narrowed, Vec::new()),
        vec![Ok(BridgeImportListViewChange {
            opening: BridgeImportListOpening::Top,
            left: Vec::new(),
        })],
    );
    fixtures
}

fn narrowed_request() -> BridgeImportListRequest {
    let mut narrowed = request();
    narrowed.view.filter_text = "release".into();
    narrowed
}

fn narrow(table: &mut TableStage) {
    table.slot.update(&mut table.app.cx, |slot, cx| slot.set_filter_text("release".into(), cx));
    table.app.settle().unwrap();
}

#[gpui::test]
async fn delivery_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(30);
    assert_eq!(table.place().position, 30);
    let top = table.top_of("Release 30");

    // Five folders land above the one on top.
    let rows = (100..105).map(release).chain(releases(80)).collect();
    table.counted(import_list_delivery(), |table| table.deliver(rows));

    assert_eq!(table.place().position, 35);
    assert_eq!(table.place().candidate_key, Some(release_row(30).candidate_key));
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// The count of a delivery can arrive ahead of its rows.
#[gpui::test]
async fn a_count_answered_before_its_rows_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");
    let rows = (100..105).map(release).chain(releases(80)).collect();

    table.list.deliver(&request(), page(rows));
    table.app.cx.run_until_parked();
    assert!(table.app.host.line.hand_on("subscribe_list_count"), "the count owes no answer");
    table.app.cx.run_until_parked();
    table.app.settle().unwrap();

    assert_eq!(table.place().candidate_key, Some(release_row(30).candidate_key));
    assert_eq!(table.place().position, 35);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// The list measures the rows above the view, and the row core follows is the one on top.
#[gpui::test]
async fn a_row_that_arrives_just_above_the_top_one_moves_nothing(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll(row_height() * 30. + px(10.));
    let top = table.top_of("Release 30");
    let mut rows = releases(80);
    rows.insert(30, release(100));

    table.deliver(rows);

    assert_eq!(table.place().candidate_key, Some(release_row(30).candidate_key));
    assert_eq!(table.place().position, 31);
    assert_eq!(table.place().offset, px(10.));
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

#[gpui::test]
async fn a_header_on_top_keeps_its_position(_cx: &mut TestAppContext) {
    let mut rows = releases(80);
    rows[30] = header(30);
    let mut table = TableStage::open(fixtures(rows.clone())).await;
    table.scroll(row_height() * 30. + px(4.));

    table.deliver(std::iter::once(release(100)).chain(rows).collect());

    assert_eq!(table.place().position, 30);
    assert_eq!(table.place().offset, px(4.));
    table.finish();
}

/// Rows that land while a table comes back move the row on top as far as those that landed while
/// it was away.
#[gpui::test]
async fn rows_that_land_while_the_table_comes_back_keep_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");
    table.unmount();
    let added = |first, count| (first..first + count).map(release).collect::<Vec<_>>();

    table.app.host.line.hold("subscribe_list_view");
    table.list.deliver(&request(), page([added(100, 5), releases(80)].concat()));
    table.mount();
    table.list.deliver(&request(), page([added(200, 3), added(100, 5), releases(80)].concat()));
    table.app.host.line.release("subscribe_list_view");
    table.app.settle().unwrap();

    assert_eq!(table.place().candidate_key, Some(release_row(30).candidate_key));
    assert_eq!(table.place().position, 38);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// A rescan can find that the folder on top no longer passes validation, and its row stays the
/// folder's. To core's order the broken folder's row is a new one, so the list keeps its position
/// rather than following it.
#[gpui::test]
async fn a_row_on_top_that_fails_validation_stays_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(30);
    let key = release_row(30).candidate_key;
    let mut rows = releases(80);
    rows[30] = BridgeImportListItem::Invalid {
        stable_key: "row-30".into(),
        invalid_candidate: BridgeInvalidCandidate {
            candidate_key: key.clone(),
            folder_path: key,
            source_folder_name: "Release 30".into(),
            watched_folder_path: b"/library".to_vec(),
            separable: false,
            reason: BridgeInvalidReason::NoValidAudio,
            tags: None,
            cover: None,
        },
    };

    table.deliver(rows);

    assert_eq!(table.place().position, 30);
    assert_eq!(table.place().offset, px(0.));
    table.finish();
}

#[gpui::test]
async fn a_remount_answered_before_its_rows_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");
    table.unmount();
    let rows = (100..105).map(release).chain(releases(80)).collect();

    table.app.host.line.hold("subscribe_list_view");
    table.list.deliver(&request(), page(rows));
    table.mount();
    table.app.host.line.release("subscribe_list_view");
    table.app.settle().unwrap();

    assert_eq!(table.place().candidate_key, Some(release_row(30).candidate_key));
    assert_eq!(table.place().position, 35);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

#[gpui::test]
async fn the_first_rows_of_an_empty_list_show_from_its_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(Vec::new())).await;

    table.deliver(releases(80));

    assert_eq!(table.place().position, 0);
    assert!(table.top_of("Release 0") < row_height());
    table.finish();
}

#[gpui::test]
async fn remount_finds_the_place(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll(row_height() * 30. + px(10.));
    let top = table.top_of("Release 30");

    table.unmount();
    table.mount();

    assert_eq!(table.place().position, 30);
    assert_eq!(table.place().offset, px(10.));
    assert_eq!(table.top_of("Release 30"), top);
    // The rows above the place are measured, so the person scrolls up into them.
    table.scroll(-row_height());
    assert_eq!(table.place().position, 29);
    table.finish();
}

/// The list narrowed anew while no table showed it opens at its top, not at the row that was on
/// top under the narrowing before.
#[gpui::test]
async fn remount_under_a_new_narrowing_opens_at_the_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(narrowable(releases(80))).await;
    table.scroll_to_release(30);

    table.unmount();
    narrow(&mut table);
    table.mount();

    assert_eq!(table.place().position, 0);
    assert!(table.top_of("Release 0") < row_height());
    table.finish();
}

#[gpui::test]
async fn an_opening_puts_its_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(narrowable(releases(80))).await;
    table.scroll_to_release(30);

    narrow(&mut table);

    assert_eq!(table.place().position, 0);
    assert!(table.top_of("Release 0") < row_height());
    table.finish();
}

#[gpui::test]
async fn rows_in_view_hold_their_pages(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(200))).await;
    let held = |table: &TableStage, position: usize| {
        table.rows.read_with(&table.app.cx, |rows, _| rows.row(position).is_some())
    };
    assert!(!held(&table, 120));

    table.scroll_to_release(120);

    assert!(held(&table, 120));
    table.finish();
}

/// The list measures rows past the table's foot, and reads rows for none of them: its window
/// stays on the rows on screen, a screen reader's too.
#[gpui::test]
async fn row_drawn_off_screen_leaves_the_window(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(200))).await;
    table.window.activate_accessibility();
    table.app.settle().unwrap();

    let names = table.names("ListItem");

    assert_eq!(names.len(), rows_in_view(), "{names:?}");
    let viewport = table.rows.read_with(&table.app.cx, |rows, _| rows.viewport());
    assert_eq!(viewport, 0..rows_in_view());
    assert!(table.rows.read_with(&table.app.cx, |rows, _| rows.row(150).is_none()));
    assert_eq!(table.place().position, 0);
    table.finish();
}

/// A row whose page has not arrived shows its place, and takes a row's room.
#[gpui::test]
async fn a_row_that_has_not_arrived_shows_its_place(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(200))).await;
    table.app.host.line.hold("subscribe_list_view");
    // The list has read the rows in view and a screen of rows past them. From `top` on, the
    // view reaches past those, to `unread`.
    let top = 2 * rows_in_view() + 2;
    let unread = format!("Release {}", 3 * rows_in_view());

    // A turn of the wheel for each row, since the table measures rows as it comes to them.
    for _ in 0..top {
        table.wheel(row_height());
    }

    assert!(table.painted_at(&unread).is_empty());
    assert!(table.top_of(&format!("Release {top}")) < row_height());
    table.app.host.line.release("subscribe_list_view");
    table.app.settle().unwrap();
    table.top_of(&unread);
    table.finish();
}

#[gpui::test]
async fn a_row_below_the_view_draws_no_cell(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(200))).await;

    let work = table.counted(import_list_delivery(), |table| table.deliver(releases(201)));

    assert_eq!(renders(&work, "GpuiImportRow"), 0, "{work:?}");
    let count = table.rows.read_with(&table.app.cx, |rows, _| rows.position_count());
    assert_eq!(count, 201);
    table.finish();
}

#[gpui::test]
async fn a_changed_row_draws_its_cell_only(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(200))).await;
    let mut rows = releases(200);
    let BridgeImportListItem::Candidate { row, .. } = &mut rows[2] else { unreachable!() };
    row.folder_name = "Renamed".into();

    let work = table.counted(import_list_delivery(), |table| table.deliver(rows));

    assert_eq!(renders(&work, "GpuiImportRow"), 1, "{work:?}");
    table.top_of("Renamed");
    table.finish();
}

#[gpui::test]
async fn a_delivery_to_100_000_folders_renders_the_rows_on_screen_alone(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(100_000))).await;
    table.scroll_to_release(30);
    let moves = table.calls("import_list_view.set_visible").len();
    let rows = (100_000..100_001).map(release).chain(releases(100_000)).collect();

    let work = table.counted(import_list_delivery(), |table| table.deliver(rows));

    // The rows on screen draw as they arrive, and again in their kept place.
    assert!(renders(&work, "GpuiImportRow") <= 2 * (rows_in_view() + 1), "{work:?}");
    assert_eq!(table.place().position, 31);
    assert_eq!(table.calls("import_list_view.set_visible").len(), moves + 1);
    table.finish();
}

/// A header's row is shorter than a release's. The header of the group on top is pinned over the
/// rows, and leaves with the last row of its group.
#[gpui::test]
async fn header_pinned_while_its_group_leaves(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(grouped(80, &[0, 20]))).await;
    let resting = table.painted_at("Group 0")[0];

    // The second header is on top, found by position and not by dividing by one height.
    let to_second = header_height() + row_height() * 19.;
    table.scroll(to_second);
    assert_eq!(table.place().position, 20);
    // The pinned header stands over the group's own row, and the two read as one.
    assert_eq!(table.top_of("Group 20"), resting);

    // The first group's last row is part way off the top: its header is still the one pinned,
    // and leaves with the row.
    table.scroll(px(4.) - row_height());
    assert_eq!(table.place().position, 19);
    assert_eq!(table.painted_at("Group 0"), [resting - px(4.)]);
    table.finish();
}

/// A page landing above the rows in view can turn a release's row into a header: the rows in
/// view stay where they are.
#[gpui::test]
async fn height_change_above_the_view_keeps_the_view_still(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll(row_height() * 30. + px(10.));
    let top = table.top_of("Release 30");

    let mut rows = releases(80);
    rows[29] = header(29);
    table.counted(import_list_delivery(), |table| table.deliver(rows));

    assert_eq!(table.place().position, 30);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// A row that changes height, and each row it moves, is drawn at its final place in the draws
/// the delivery takes, with no frame between.
#[gpui::test]
async fn a_height_change_animates_no_row(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    let above = table.top_of("Release 1");
    let below = table.top_of("Release 3");

    let mut rows = releases(80);
    rows[2] = header(2);
    table.counted(import_list_delivery(), |table| table.deliver(rows));

    assert_eq!(table.top_of("Release 1"), above);
    assert_eq!(table.top_of("Release 3"), below - (row_height() - header_height()));
    table.finish();
}

#[gpui::test]
async fn one_step_of_a_scroll_takes_one_draw(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    let moves = table.calls("import_list_view.set_visible").len();

    table.counted(import_list_scroll(), |table| table.wheel(px(2.)));
    assert_eq!(table.place().offset, px(2.));
    assert_eq!(table.calls("import_list_view.set_visible").len(), moves);

    table.counted(import_list_scroll_to_new_rows(), |table| table.wheel(row_height()));
    assert_eq!(table.place().position, 1);
    assert_eq!(table.calls("import_list_view.set_visible").len(), moves + 1);
    table.finish();
}

/// The list of 80 releases, in which the one at `position` can be revealed.
fn revealable(position: usize) -> FakeImportListFixtures {
    let mut fixtures = fixtures(releases(80));
    let revealed = BridgeImportListReveal { request: request(), position: position as u64 };
    let key = release_row(position).candidate_key;
    fixtures.reveal.set((request(), key), vec![Ok(Some(revealed))]);
    fixtures
}

#[gpui::test]
async fn a_reveal_puts_its_row_in_the_middle(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(revealable(61)).await;
    let on_top = table.top_of("Release 0");

    table
        .slot
        .update(&mut table.app.cx, |slot, cx| {
            slot.reveal_candidate(release_row(61).candidate_key, cx)
        })
        .unwrap();
    table.app.settle().unwrap();

    assert_eq!(table.top_of("Release 61"), on_top + (px(HEIGHT) - row_height()) / 2.);
    table.finish();
}

#[gpui::test]
async fn a_scroll_by_the_person_cancels_a_reveal_that_waits(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(revealable(61)).await;
    let on_top = table.top_of("Release 0");
    table.app.host.line.hold("reveal_candidate");
    let key = release_row(61).candidate_key;
    table.slot.update(&mut table.app.cx, |slot, cx| slot.reveal_candidate(key, cx)).unwrap();
    table.app.cx.run_until_parked();

    table.counted(import_list_scroll_to_new_rows(), |table| {
        table.wheel(row_height());
        table.app.host.line.release("reveal_candidate");
    });

    assert_eq!(table.top_of("Release 1"), on_top);
    assert_eq!(table.place().position, 1);
    table.finish();
}

/// A second reveal of one release reads the list again and leaves the table where it is, and
/// core still follows the row on top.
#[gpui::test]
async fn a_list_read_again_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(revealable(61)).await;
    for _ in 0..2 {
        let key = release_row(61).candidate_key;
        table.slot.update(&mut table.app.cx, |slot, cx| slot.reveal_candidate(key, cx)).unwrap();
        table.app.settle().unwrap();
    }
    let before = table.place();

    table.deliver((100..105).map(release).chain(releases(80)).collect());

    assert_eq!(table.place().candidate_key, before.candidate_key);
    assert_eq!(table.place().position, before.position + 5);
    assert_eq!(table.place().offset, before.offset);
    table.finish();
}

/// The list's rows with three releases that arrived above them.
fn three_arrived() -> Vec<BridgeImportListItem> {
    (100..103).map(release).chain(releases(80)).collect()
}

/// Run the app until it waits, then hand on the answer `operation` owes.
fn answer(table: &mut TableStage, operation: &str) {
    table.app.cx.run_until_parked();
    assert!(table.app.host.line.hand_on(operation), "{operation} owes no answer");
    table.app.cx.run_until_parked();
}

/// The list of `asked` is `rows` once its first rows answer, ahead of its count.
fn arrive_as_the_list_opens(
    table: &mut TableStage,
    asked: &BridgeImportListRequest,
    rows: Vec<BridgeImportListItem>,
) {
    answer(table, "subscribe_list_view");
    table.list.deliver(asked, page(rows));
    answer(table, "subscribe_list_view");
    table.app.settle().unwrap();
}

#[gpui::test]
async fn a_release_that_arrives_during_a_retry_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");

    table.slot.update(&mut table.app.cx, ImportListSlot::retry);
    answer(&mut table, "view_change");
    arrive_as_the_list_opens(&mut table, &request(), three_arrived());

    assert_eq!(table.place().position, 33);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

#[gpui::test]
async fn a_scroll_that_cancels_a_reveal_of_replaced_rows_keeps_the_row_on_top(
    _cx: &mut TestAppContext,
) {
    let mut table = TableStage::open(revealable(8)).await;
    let on_top = table.top_of("Release 0");
    let key = release_row(8).candidate_key;
    table.slot.update(&mut table.app.cx, |slot, cx| slot.reveal_candidate(key, cx)).unwrap();
    // The reveal's read replaces the rows, around the rows on screen, and they wait for their
    // answers.
    answer(&mut table, "reveal_candidate");

    table.wheel(row_height());
    table.app.settle().unwrap();
    table.deliver(three_arrived());

    assert_eq!(table.place().position, 4);
    assert_eq!(table.top_of("Release 1"), on_top);
    table.finish();
}

/// A second reveal finds nothing while the first one's rows wait, and the list is still read and
/// opened, so core follows the row the person puts on top.
#[gpui::test]
async fn a_reveal_that_finds_nothing_after_rows_were_replaced_keeps_the_row_on_top(
    _cx: &mut TestAppContext,
) {
    let mut fixtures = revealable(8);
    let gone = release_row(9).candidate_key;
    fixtures.reveal.set((request(), gone.clone()), vec![Ok(None)]);
    let mut table = TableStage::open(fixtures).await;
    let on_top = table.top_of("Release 0");
    let key = release_row(8).candidate_key;
    table.slot.update(&mut table.app.cx, |slot, cx| slot.reveal_candidate(key, cx)).unwrap();
    answer(&mut table, "reveal_candidate");

    table.slot.update(&mut table.app.cx, |slot, cx| slot.reveal_candidate(gone, cx)).unwrap();
    table.app.settle().unwrap();
    table.wheel(row_height());
    table.app.settle().unwrap();
    table.deliver(three_arrived());

    assert_eq!(table.place().position, 4);
    assert_eq!(table.top_of("Release 1"), on_top);
    table.finish();
}

/// The list of 80 releases, which the oldest first order shows the other way round.
fn reorderable() -> FakeImportListFixtures {
    let mut reordered = request();
    reordered.view.order = BridgeImportListOrder::OldestFirst;
    let mut fixtures = fixtures(releases(80));
    let rows = (0..80).rev().map(release).collect();
    fixtures.pages.set(reordered.clone(), vec![Ok(page(rows))]);
    fixtures.change.set(
        (request(), reordered, Vec::new()),
        vec![Ok(BridgeImportListViewChange {
            opening: BridgeImportListOpening::InPlace { position: None },
            left: Vec::new(),
        })],
    );
    fixtures
}

fn set_oldest_first(table: &mut TableStage) {
    table.slot.update(&mut table.app.cx, |slot, cx| {
        slot.set_order(BridgeImportListOrder::OldestFirst, cx)
    });
}

#[gpui::test]
async fn another_order_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(reorderable()).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");

    set_oldest_first(&mut table);
    table.app.settle().unwrap();

    assert_eq!(table.place().position, 49);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// The person's scroll while another order's rows are read stays: the row they put on top is the
/// one on top once the rows land.
#[gpui::test]
async fn a_scroll_while_another_order_is_read_stays(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(reorderable()).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");
    set_oldest_first(&mut table);
    // Core answers the view change, and then the new order's rows wait.
    answer(&mut table, "view_change");

    // `counted` settles before its action, which would land the rows ahead of the scroll.
    table.app.take_work();
    table.wheel(row_height());
    table.app.settle().unwrap();
    import_list_scroll_ahead_of_rows().check(&table.app.take_work()).unwrap();

    assert_eq!(table.place().position, 48);
    assert_eq!(table.top_of("Release 31"), top);
    table.finish();
}

/// The person goes back to the order on screen before the other order's rows land.
#[gpui::test]
async fn a_release_that_arrives_as_the_order_on_screen_is_read_again_keeps_the_row_on_top(
    _cx: &mut TestAppContext,
) {
    let mut table = TableStage::open(reorderable()).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");
    set_oldest_first(&mut table);
    answer(&mut table, "view_change");

    table.slot.update(&mut table.app.cx, |slot, cx| slot.set_order(request().view.order, cx));
    answer(&mut table, "view_change");
    arrive_as_the_list_opens(&mut table, &request(), three_arrived());

    assert_eq!(table.place().position, 33);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// The new order's rows answer before its count, and the list is not on screen until both have.
#[gpui::test]
async fn a_release_that_arrives_as_another_order_opens_keeps_the_row_on_top(
    _cx: &mut TestAppContext,
) {
    let mut table = TableStage::open(reorderable()).await;
    table.scroll_to_release(30);
    let top = table.top_of("Release 30");
    let mut reordered = request();
    reordered.view.order = BridgeImportListOrder::OldestFirst;
    set_oldest_first(&mut table);
    answer(&mut table, "view_change");
    let rows = (100..103).map(release).chain((0..80).rev().map(release)).collect();
    arrive_as_the_list_opens(&mut table, &reordered, rows);

    assert_eq!(table.place().candidate_key, Some(release_row(30).candidate_key));
    assert_eq!(table.place().position, 52);
    assert_eq!(table.top_of("Release 30"), top);
    table.finish();
}

/// More rows land above than the list's window holds, so the row on top leaves the window
/// until core says where it is.
#[gpui::test]
async fn a_delivery_past_the_window_keeps_the_row_on_top(_cx: &mut TestAppContext) {
    let mut table = TableStage::open(fixtures(releases(80))).await;
    table.scroll_to_release(3);
    let top = table.top_of("Release 3");

    let rows = (100..600).map(release).chain(releases(80)).collect();
    table.counted(import_list_delivery(), |table| table.deliver(rows));

    assert_eq!(table.place().position, 503);
    assert_eq!(table.top_of("Release 3"), top);
    table.finish();
}

/// A page of rows that fails after the list's first answers is reported.
#[gpui::test]
async fn a_page_read_that_fails_is_reported(_cx: &mut TestAppContext) {
    let table = TableStage::open(fixtures(releases(200))).await;
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");

    table.list.fail(&request(), error.clone());
    table.app.settle().unwrap();

    assert!(table.reported.take().contains(&error));
    let failure = table.slot.read_with(&table.app.cx, |slot, _| slot.failure().cloned());
    assert_eq!(failure, Some(error));
    table.finish();
}
