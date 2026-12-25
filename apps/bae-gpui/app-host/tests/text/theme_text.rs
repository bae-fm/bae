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

mod lines_are_the_roles_height {
    use super::*;

    #[test]
    fn in_detail() {
        assert_lines_take_the_roles_line_height(&GpuiThemeTextStyle::DETAIL);
    }

    #[test]
    fn in_body() {
        assert_lines_take_the_roles_line_height(&GpuiThemeTextStyle::BODY);
    }

    #[test]
    fn in_strong() {
        assert_lines_take_the_roles_line_height(&GpuiThemeTextStyle::STRONG);
    }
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

mod baseline_is_the_browsers {
    use super::*;

    baselines! {
        display: DISPLAY at 43.5,
        hero: HERO at 28.5,
        title: TITLE at 21.0,
        figure: FIGURE at 21.0,
        heading: HEADING at 15.0,
        content_title: CONTENT_TITLE at 16.0,
        row_title: ROW_TITLE at 12.5,
        strong: STRONG at 12.5,
        body: BODY at 12.5,
        detail: DETAIL at 11.0,
        cell: CELL at 11.0,
        fine: FINE at 10.0,
        chip: CHIP at 10.0,
        eyebrow: EYEBROW at 11.0,
        mono: MONO at 11.5,
    }
}
