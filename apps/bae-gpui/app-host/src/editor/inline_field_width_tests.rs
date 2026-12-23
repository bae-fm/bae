//! An inline field that fits its value takes the value's width.

use gpui::{px, Pixels, TestAppContext};

use super::inline_field_focus_tests::FittedField;

async fn field_width(value: &'static str) -> Pixels {
    let mut fixture = FittedField::open(value).await;
    let width = fixture.input.visual.debug_bounds("label").expect("the field painted").size.width;
    fixture.finish();
    width
}

#[gpui::test]
async fn a_short_value_takes_its_own_width(_cx: &mut TestAppContext) {
    let short = field_width("Harbor").await;
    let longer = field_width("Harbor Records").await;
    assert!(short < longer, "{short:?} and {longer:?}");
    assert!(longer < px(260.), "{longer:?}");
}
