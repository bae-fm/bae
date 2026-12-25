//! Text in a role that names a line height takes that height for each line, and has its baseline
//! where the boards draw it.

use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{
    black, div, px, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window,
};

use crate::painted_scene::{Painter, SCALE};

struct Lines {
    role: &'static GpuiThemeTextStyle,
    /// The texts set in the role, side by side.
    texts: Vec<SharedString>,
}

impl Render for Lines {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().flex().items_start().children(
            self.texts
                .iter()
                .map(|text| self.role.styled_div(true).bg(black()).child(text.clone())),
        )
    }
}

/// The heights of one, two, three and four lines in `role`.
fn assert_lines_take_the_roles_line_height(role: &'static GpuiThemeTextStyle) {
    let line = role.line_height.expect("the role names a line height");
    let texts = [1, 2, 3, 4].map(|lines| vec!["Line"; lines].join("\n").into()).to_vec();
    let painted = Painter::new().paint(|_, cx| cx.new(|_| Lines { role, texts }));
    let heights: Vec<_> =
        painted.quads.iter().map(|quad| px(quad.bounds.size.height.as_f32() / SCALE)).collect();
    assert_eq!(heights, [1, 2, 3, 4].map(|lines| line * lines));
}

#[test]
fn lines_are_the_roles_height_in_detail() {
    assert_lines_take_the_roles_line_height(&GpuiThemeTextStyle::DETAIL);
}

#[test]
fn lines_are_the_roles_height_in_body() {
    assert_lines_take_the_roles_line_height(&GpuiThemeTextStyle::BODY);
}

#[test]
fn lines_are_the_roles_height_in_strong() {
    assert_lines_take_the_roles_line_height(&GpuiThemeTextStyle::STRONG);
}

fn assert_baseline(role: &'static GpuiThemeTextStyle, baseline: f32) {
    let painted = Painter::new().paint(|_, cx| cx.new(|_| Lines { role, texts: vec!["H".into()] }));
    let letter = painted.sprites[0].bounds;
    assert_eq!((letter.origin.y + letter.size.height).as_f32() / SCALE, baseline);
}

/// A test for each role, with the baseline the boards' browser gives it, in points below the line's
/// top. Chrome rounds Inter's ascent and descent each to a whole pixel and puts half of what they
/// leave of the line, rounded down, above them.
macro_rules! baselines {
    ($($test:ident: $role:ident at $baseline:literal,)*) => {$(
        #[test]
        fn $test() {
            assert_baseline(&GpuiThemeTextStyle::$role, $baseline);
        }
    )*};
}

baselines! {
    display_baseline_is_the_boards: DISPLAY at 43.5,
    hero_baseline_is_the_boards: HERO at 28.5,
    title_baseline_is_the_boards: TITLE at 21.0,
    figure_baseline_is_the_boards: FIGURE at 21.0,
    heading_baseline_is_the_boards: HEADING at 15.0,
    content_title_baseline_is_the_boards: CONTENT_TITLE at 16.0,
    row_title_baseline_is_the_boards: ROW_TITLE at 12.5,
    strong_baseline_is_the_boards: STRONG at 12.5,
    body_baseline_is_the_boards: BODY at 12.5,
    detail_baseline_is_the_boards: DETAIL at 11.0,
    cell_baseline_is_the_boards: CELL at 11.0,
    fine_baseline_is_the_boards: FINE at 10.0,
    chip_baseline_is_the_boards: CHIP at 10.0,
    eyebrow_baseline_is_the_boards: EYEBROW at 11.0,
    mono_baseline_is_the_boards: MONO at 11.5,
}
