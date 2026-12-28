//! Wrapped text breaks and aligns its lines as the boards' browser does: the space where a line
//! wraps hangs past the line, and is no part of the line's width.

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{
    shaped_width, view_work_counter::ViewWorkCounter, GpuiKeptLineEndings,
};
use bae_gpui_components::GpuiStep;
use gpui::{
    div, px, size, AppContext, Context, IntoElement, ParentElement, Pixels, Render, Styled,
    TextAlign, Window, WindowAppearance,
};

use crate::{
    painted_scene::{Painter, SCALE},
    painted_texts::paint,
};

/// Two words a line, when the line is as wide as two words.
const WORDS: &str = "word word word word";

/// The width of two of the words, to the next pixel: less than a space more than their width.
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
    // The words leave less than a pixel of the line, half of which is before them.
    let moved = centred.sprites[0].bounds.origin.x - left.sprites[0].bounds.origin.x;
    assert!((0.0..=1.0).contains(&moved.as_f32()), "the first line moved {moved:?}");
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

/// [`GpuiKeptLineEndings`] of `text` in a column `width` wide.
struct KeptEndings {
    text: &'static str,
    width: Pixels,
}

impl Render for KeptEndings {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let text = GpuiKeptLineEndings { text: self.text.into() };
        let column = GpuiThemeTextStyle::BODY.styled_div(true).w(self.width).child(text);
        div().flex().items_start().child(column)
    }
}

/// Check that `text`, keeping its line endings in a column half a point wider than `widest` on
/// one line, paints the letters of `lines`.
fn check_kept_lines(text: &'static str, widest: &'static str, lines: &'static str) {
    let mut width = px(0.);
    let painted = Painter::new().paint(|window, cx| {
        let style = GpuiThemeTextStyle::BODY;
        width = shaped_width(widest.into(), style.font(), style.size, window) + px(0.5);
        cx.new(|_| KeptEndings { text, width })
    });
    let expected = paint(lines, Some((width, TextAlign::Left)));
    assert_eq!(painted.sprites, expected.sprites, "{text:?} wraps as {lines:?}");
}

#[test]
fn the_last_two_words_that_fit_one_line_stay_together() {
    check_kept_lines("one two three four", "one two three", "one two\nthree four");
}

#[test]
fn last_two_words_wider_than_a_line_wrap_at_their_space() {
    check_kept_lines("see identifier failed", "identifier", "see\nidentifier\nfailed");
}

#[test]
fn a_no_break_space_before_the_last_word_counts_in_the_width_of_the_pair() {
    check_kept_lines(
        "see identifier\u{a0}kHz failed",
        "identifier\u{a0}kHz",
        "see\nidentifier\u{a0}kHz\nfailed",
    );
}
