//! Wrapped text breaks and aligns its lines as the boards' browser does: the space where a line
//! wraps hangs past the line, and is no part of the line's width.

use bae_gpui_bae_kit::theme::GpuiThemeTextStyle;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use gpui::{
    black, div, AppContext, Context, IntoElement, ParentElement, Pixels, Render, Styled, TextAlign,
    Window,
};

use crate::painted_scene::{Painted, Painter, SCALE};

/// Two words a line, when the line is as wide as two words.
const WORDS: &str = "word word word word";

struct Paragraph {
    text: &'static str,
    /// The paragraph's width and alignment. Without them it takes its text's width.
    column: Option<(Pixels, TextAlign)>,
}

impl Render for Paragraph {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let mut paragraph = GpuiThemeTextStyle::BODY.styled_div(true).bg(black()).child(self.text);
        if let Some((width, align)) = self.column {
            paragraph = paragraph.w(width).text_align(align);
        }
        div().flex().items_start().child(paragraph)
    }
}

fn paint(text: &'static str, column: Option<(Pixels, TextAlign)>) -> Painted {
    Painter::new().paint(|_, cx| cx.new(|_| Paragraph { text, column }))
}

/// The width of two of the words, to the next whole point: less than a space more than their width.
fn two_words() -> Pixels {
    gpui::px(paint("word word", None).quads[0].bounds.size.width.as_f32() / SCALE)
}

#[test]
fn a_line_keeps_the_words_that_fit_without_the_space_after_them() {
    let painted = paint(WORDS, Some((two_words(), TextAlign::Left)));
    let line = GpuiThemeTextStyle::BODY.line_height.expect("the role names a line height");
    assert_eq!(gpui::px(painted.quads[0].bounds.size.height.as_f32() / SCALE), line * 2);
}

#[test]
fn a_centred_line_centres_its_words_without_the_space_after_them() {
    let width = two_words();
    let left = paint(WORDS, Some((width, TextAlign::Left)));
    let centred = paint(WORDS, Some((width, TextAlign::Center)));
    // The words leave less than a point of the line, half of which is before them.
    let moved = centred.sprites[0].bounds.origin.x - left.sprites[0].bounds.origin.x;
    assert!((0.0..=SCALE).contains(&moved.as_f32()), "the first line moved {moved:?}");
}
