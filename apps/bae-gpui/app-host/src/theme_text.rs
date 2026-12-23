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
    text: SharedString,
}

impl Render for Lines {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        div()
            .flex()
            .items_start()
            .child(self.role.styled_div(true).bg(black()).child(self.text.clone()))
    }
}

#[test]
fn lines_are_as_tall_as_the_roles_line_height() {
    let mut painter = Painter::new();
    for role in
        [&GpuiThemeTextStyle::DETAIL, &GpuiThemeTextStyle::BODY, &GpuiThemeTextStyle::STRONG]
    {
        let line = role.line_height.expect("the role names a line height");
        for lines in 1..=4 {
            let text = vec!["Line"; lines].join("\n").into();
            let painted = painter.paint(|_, cx| cx.new(|_| Lines { role, text }));
            let height = painted.quads[0].bounds.size.height.as_f32() / SCALE;
            assert_eq!(px(height), line * lines, "{lines} lines");
        }
    }
}

/// Each role with the baseline the boards' browser gives it, in points below the line's top.
/// Chrome rounds Inter's ascent and descent each to a whole pixel and puts half of what they leave
/// of the line, rounded down, above them. GPUI rounds the glyph's place alone, which puts the
/// chip and mono roles' baselines half a point below the boards'.
#[test]
fn each_roles_baseline_is_where_the_boards_browser_puts_it() {
    let mut painter = Painter::new();
    for (role, baseline) in [
        (&GpuiThemeTextStyle::DISPLAY, 43.5),
        (&GpuiThemeTextStyle::HERO, 28.5),
        (&GpuiThemeTextStyle::TITLE, 21.),
        (&GpuiThemeTextStyle::FIGURE, 21.),
        (&GpuiThemeTextStyle::HEADING, 15.),
        (&GpuiThemeTextStyle::CONTENT_TITLE, 16.),
        (&GpuiThemeTextStyle::ROW_TITLE, 12.5),
        (&GpuiThemeTextStyle::STRONG, 12.5),
        (&GpuiThemeTextStyle::BODY, 12.5),
        (&GpuiThemeTextStyle::DETAIL, 11.),
        (&GpuiThemeTextStyle::CELL, 11.),
        (&GpuiThemeTextStyle::FINE, 10.),
        (&GpuiThemeTextStyle::EYEBROW, 11.),
    ] {
        let painted = painter.paint(|_, cx| cx.new(|_| Lines { role, text: "H".into() }));
        let letter = painted.sprites[0].bounds;
        let painted_baseline = (letter.origin.y + letter.size.height).as_f32() / SCALE;
        assert_eq!(
            painted_baseline, baseline,
            "a line of {:?} at {:?}",
            role.line_height, role.size
        );
    }
}
