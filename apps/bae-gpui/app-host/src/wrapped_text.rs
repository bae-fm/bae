//! Wrapped text breaks and aligns its lines as the boards' browser does: the space where a line
//! wraps hangs past the line, and is no part of the line's width.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiStep;
use gpui::{
    black, div, px, size, AppContext, Context, IntoElement, ParentElement, Pixels, Render, Styled,
    TextAlign, Window, WindowAppearance,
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

/// A step whose line under the headline has `words` words.
struct WordsStep {
    words: usize,
}

impl Render for WordsStep {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        GpuiStep {
            title: "word".into(),
            text: Some(vec!["word"; self.words].join(" ").into()),
            theme: GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
        }
        .element("step-title", [])
    }
}

/// Paints a [`WordsStep`] in a window `width` points wide, and checks that its letters stay
/// inside the step's padding and that the last line under the headline has more than one word.
fn check_last_line_of_step(width: f32, words: usize) {
    let painted = Painter::new()
        .paint_sized(size(px(width), px(300.)), |_, cx| cx.new(|_| WordsStep { words }));
    let page = ThemeSpace::PAGE.as_f32();
    for sprite in &painted.sprites {
        let left = sprite.bounds.origin.x.as_f32();
        let right = left + sprite.bounds.size.width.as_f32();
        assert!(
            left >= page * SCALE && right <= (width - page) * SCALE,
            "a letter spans {left} to {right}, past the step's padding"
        );
    }
    let line = GpuiThemeTextStyle::BODY.line_height.expect("the role names a line height");
    let bottoms = painted.sprites.iter().map(|sprite| sprite.bounds.bottom().as_f32());
    let lowest = bottoms.clone().fold(0., f32::max);
    let last_line = bottoms.filter(|bottom| lowest - bottom < line.as_f32() * SCALE / 2.).count();
    assert!(last_line > "word".len(), "the last line has {last_line} letters");
}

#[test]
fn the_line_under_a_steps_headline_leaves_no_word_alone() {
    // Wider than the heading and the step's padding, so the heading takes its full width, which
    // is one word too narrow for the line.
    check_last_line_of_step(600., 13);
}

#[test]
fn a_narrow_windows_step_leaves_no_word_alone_under_its_headline() {
    // The line fits the heading's full width, and the window leaves the heading 300 points.
    check_last_line_of_step(364., 9);
}
