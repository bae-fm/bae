//! An inline field the person is not in cuts a value that is too long for it.

use bae_gpui_app_host::painted_scene::Painter;
use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{shaped_width, view_work_counter::ViewWorkCounter};
use bae_gpui_release_editing::{GpuiInlineField, ReleaseMetadataLayout};
use gpui::{
    div, px, size, AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render, Styled,
    Window,
};

use super::inline_field_focus_tests::inline_field;

/// An inline field in a column `width` wide.
struct Column {
    field: Entity<GpuiInlineField>,
    width: Pixels,
}

impl Render for Column {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().w(self.width).flex().flex_col().child(self.field.clone())
    }
}

#[test]
fn an_inline_field_value_is_cut_where_its_board_cuts_it() {
    const CUT: &str = "Harbor Hall,…";
    let paint = |value| {
        Painter::new()
            .paint(|window, cx| {
                let style = GpuiThemeTextStyle::BODY;
                let line = shaped_width(CUT.into(), style.font(), style.size, window);
                // The field's words reach both edges of its column.
                let width = line.ceil() + px(1.);
                let field = inline_field(value, false, false, window, cx);
                cx.new(|_| Column { field, width })
            })
            .sprites
    };
    assert_eq!(paint("Harbor Hall, Second Night"), paint(CUT));
}

#[test]
fn a_fitted_title_is_cut_short_of_the_room_for_its_caret() {
    // The release identity's column on its board: 560 points less the cover and the gap after it.
    let column = px(560.) - ReleaseMetadataLayout::COVER_SIZE - ThemeSpace::GROUP;
    let paint = |value| {
        Painter::new()
            .paint_sized(size(px(560.), px(100.)), |window, cx| {
                let field = inline_field(value, true, true, window, cx);
                cx.new(|_| Column { field, width: column })
            })
            .sprites
    };
    assert_eq!(
        paint("Low Tide Hours and Other Songs from the Harbor at Night"),
        paint("Low Tide Hours and Other Songs fr…")
    );
}
