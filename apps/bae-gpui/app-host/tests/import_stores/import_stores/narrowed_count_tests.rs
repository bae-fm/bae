use bae_gpui_bae_kit::{BridgeNarrowedCount, BridgePendingFilter};
use bae_gpui_fake_core::FakeImportListPage;
use bae_gpui_services::ui_store::ImportFilters;
use gpui::TestAppContext;

use super::{
    check_work,
    import_list_slot_tests::{fixtures, page, Test},
};
use crate::import_fixtures::request;

/// The list's first page, whose count keeps `shown` of 84 rows.
fn counted_page(shown: u32) -> FakeImportListPage {
    let mut rows = page();
    rows.count.narrowed = Some(BridgeNarrowedCount { shown, total: 84 });
    rows
}

/// A slot that shows its list, whose count keeps 7 of 84 rows.
fn shown_list(cx: &mut TestAppContext) -> Test {
    let mut fixtures = fixtures();
    fixtures.pages.set(request(), vec![Ok(counted_page(7))]);
    let test = Test::new(fixtures, cx);
    test.show(cx);
    test.settle(cx);
    test
}

fn assert_count(
    test: &Test,
    filters: ImportFilters,
    expected: Option<BridgeNarrowedCount>,
    cx: &mut TestAppContext,
) {
    test.list
        .slot
        .read_with(cx, |slot, cx| assert_eq!(slot.narrowed_count(&filters, cx), expected));
    check_work(&test.work);
}

#[gpui::test]
fn a_count_for_the_filter_shown(cx: &mut TestAppContext) {
    let test = shown_list(cx);
    let count = Some(BridgeNarrowedCount { shown: 7, total: 84 });
    assert_count(&test, ImportFilters::default(), count, cx);
}

#[gpui::test]
fn a_count_for_other_text_is_not(cx: &mut TestAppContext) {
    let test = shown_list(cx);
    assert_count(&test, ImportFilters { text: "mel".into(), ..Default::default() }, None, cx);
}

#[gpui::test]
fn a_count_for_another_entry_is_not(cx: &mut TestAppContext) {
    let test = shown_list(cx);
    let filters = ImportFilters { pending: BridgePendingFilter::NeedsYou, ..Default::default() };
    assert_count(&test, filters, None, cx);
}

#[gpui::test]
fn a_new_count_of_the_list_shown(cx: &mut TestAppContext) {
    let test = shown_list(cx);
    test.fake.deliver(&request(), counted_page(8));
    test.settle(cx);
    let count = Some(BridgeNarrowedCount { shown: 8, total: 84 });
    assert_count(&test, ImportFilters::default(), count, cx);
}
