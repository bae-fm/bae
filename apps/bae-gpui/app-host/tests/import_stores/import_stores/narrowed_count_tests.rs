use bae_gpui_bae_kit::{BridgeNarrowedCount, BridgePendingFilter};
use bae_gpui_services::ui_store::ImportFilters;
use gpui::TestAppContext;

use super::{
    check_work,
    import_list_slot_tests::{fixtures, page, Test},
};
use crate::import_fixtures::request;

fn assert_count(
    filters: ImportFilters,
    expected: Option<BridgeNarrowedCount>,
    cx: &mut TestAppContext,
) {
    let mut rows = page();
    rows.count.narrowed = Some(BridgeNarrowedCount { shown: 7, total: 84 });
    let mut fixtures = fixtures();
    fixtures.pages.set(request(), vec![Ok(rows)]);
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    test.list
        .slot
        .read_with(cx, |slot, cx| assert_eq!(slot.narrowed_count(&filters, cx), expected));
    check_work(&test.work);
}

#[gpui::test]
fn a_count_for_the_filter_shown(cx: &mut TestAppContext) {
    assert_count(ImportFilters::default(), Some(BridgeNarrowedCount { shown: 7, total: 84 }), cx);
}

#[gpui::test]
fn a_count_for_other_text_is_not(cx: &mut TestAppContext) {
    assert_count(ImportFilters { text: "mel".into(), ..Default::default() }, None, cx);
}

#[gpui::test]
fn a_count_for_another_entry_is_not(cx: &mut TestAppContext) {
    let filters = ImportFilters { pending: BridgePendingFilter::NeedsYou, ..Default::default() };
    assert_count(filters, None, cx);
}
