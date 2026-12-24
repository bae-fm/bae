//! A text takes the width of its glyphs, to the next device pixel, and a text whose box is as wide
//! as its glyphs shows its words whole on their lines.

use std::cell::Cell;

use bae_gpui_bae_kit::{
    fonts::MONOSPACE_FAMILY,
    theme::{GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shaped_width, view_work_counter::ViewWorkCounter};
use gpui::{
    black, div, font, px, AppContext, Context, Div, IntoElement, ParentElement, Pixels, Render,
    Styled, Window,
};

use crate::painted_scene::{Painter, SCALE};

/// Texts side by side at the window's leading edge, each in a black box.
struct Row {
    text: fn(&'static str) -> Div,
    words: &'static [&'static str],
}

impl Render for Row {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let texts = self.words.iter().map(|&words| (self.text)(words).flex_none().bg(black()));
        div().flex().items_start().gap(ThemeSpace::RELATED).children(texts)
    }
}

fn body(words: &'static str) -> Div {
    GpuiThemeTextStyle::BODY.styled_div(true).child(words)
}

#[test]
fn texts_side_by_side_stand_at_the_ends_of_the_glyphs_before_them() {
    // Each letter is less than half a point past a whole one.
    let words = &["i", "l", "word"];
    let ends = Cell::new(0.);
    let painted = Painter::new().paint(|window, cx| {
        let style = GpuiThemeTextStyle::BODY;
        let pixels = |text: &'static str| {
            (shaped_width(text.into(), style.font(), style.size, window).as_f32() * SCALE).ceil()
        };
        ends.set(pixels(words[0]) + pixels(words[1]) + ThemeSpace::RELATED.as_f32() * SCALE * 2.);
        cx.new(|_| Row { text: body, words })
    });
    assert_eq!(painted.quads[2].bounds.origin.x.as_f32(), ends.get());
}

#[test]
fn a_clamped_text_as_wide_as_its_glyphs_is_not_cut() {
    // The kerning of the letters makes them narrower together than one at a time.
    let clamped = |words| body(words).line_clamp(2).text_ellipsis();
    const WORDS: &str = "To\nAVAVAVAVAVAV";
    let painted = Painter::new().paint(|_, cx| cx.new(|_| Row { text: clamped, words: &[WORDS] }));
    assert_eq!(painted.sprites.len(), WORDS.replace('\n', "").len());
}

/// The letters' size at which the glyphs of "a b" are 52.800003 points wide. That is 66 pixels at
/// [`QUARTER_LARGER`], and 66 pixels are 52.8 points, a hair less than the glyphs.
const HAIR_OVER_A_PIXEL: Pixels = px(29.32856);
const QUARTER_LARGER: f32 = 1.25;
const LINE: Pixels = px(32.);

#[test]
fn a_text_a_hair_wider_than_its_pixels_keeps_its_last_word_on_the_line() {
    let painted = Painter::at_scale(QUARTER_LARGER).paint(|window, cx| {
        let width =
            shaped_width("a b".into(), font(MONOSPACE_FAMILY), HAIR_OVER_A_PIXEL, window).as_f32();
        let pixels = (width * QUARTER_LARGER).ceil();
        assert!(pixels / QUARTER_LARGER < width, "{width} points fit in {pixels} pixels");
        let text = |words| {
            div()
                .font_family(MONOSPACE_FAMILY)
                .text_size(HAIR_OVER_A_PIXEL)
                .line_height(LINE)
                .child(words)
        };
        cx.new(|_| Row { text, words: &["a b"] })
    });
    let height = painted.quads[0].bounds.size.height.as_f32() / QUARTER_LARGER;
    assert_eq!(px(height), LINE);
}
