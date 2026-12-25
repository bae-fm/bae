//! A text takes the width of its glyphs, to the next device pixel, and a text whose box is as wide
//! as its glyphs shows its words whole on their lines.

use std::cell::Cell;

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_bae_kit::{
    fonts::MONOSPACE_FAMILY,
    theme::{AccentChoice, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::{shaped_width, view_work_counter::ViewWorkCounter};
use gpui::{
    black, div, font, px, size, App, AppContext, Context, Div, Entity, IntoElement, ParentElement,
    Pixels, Render, Styled, Window,
};

use crate::{
    component_window::dark_theme,
    painted_scene::{Painter, SCALE},
};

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

/// A person's description, which the person page cuts at four lines, up to its cut on the board.
macro_rules! description_to_the_cut {
    () => {
        "Mara Quill is a singer, guitarist and songwriter who has made records for more than \
forty years, alone, with her quartet and with the Northlight String Quartet. She writes most of \
her songs on a guitar she bought second-hand as a student, and records them in a few takes. Her \
live shows mix new songs with old ones, and she is known for rewriting a verse on the night. She \
has produced"
    };
}

#[test]
fn a_clamped_text_is_cut_where_its_board_cuts_it() {
    // The letters one at a time are wider than the line they make, so lines broken by their
    // sum would move the third line's last word to the fourth and cut the text earlier.
    const DESCRIPTION: &str = concat!(
        description_to_the_cut!(),
        " records for younger singers, and she keeps a small label."
    );
    const CUT: &str = concat!(description_to_the_cut!(), "…");
    let paint = |text: fn(&'static str) -> Div, words: &'static [&'static str]| {
        Painter::new()
            .paint_sized(size(px(700.), px(200.)), |_, cx| cx.new(|_| Row { text, words }))
            .sprites
    };
    let clamped =
        paint(|words| body(words).w(px(601.)).line_clamp(4).text_ellipsis(), &[DESCRIPTION]);
    let cut = paint(|words| body(words).w(px(601.)), &[CUT]);
    assert_eq!(clamped, cut);
}

/// Words on one line in a box `width` wide, cut with an ellipsis where they run out of room.
struct OneLine {
    words: &'static str,
    width: Pixels,
}

impl Render for OneLine {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        body(self.words).w(self.width).truncate()
    }
}

/// Check that `words`, cut on one line in a box as wide as `width` says, paint the glyphs of
/// `cut`.
fn assert_one_line_cut(
    words: &'static str,
    width: impl Fn(&mut Window) -> Pixels,
    cut: &'static str,
) {
    assert_same_glyphs(words, cut, |words, window, cx| {
        let width = width(window);
        cx.new(|_| OneLine { words, width })
    });
}

/// Check that the view `view` makes of `words` paints the glyphs of the one it makes of `cut`.
fn assert_same_glyphs<V: Render>(
    words: &'static str,
    cut: &'static str,
    view: impl Fn(&'static str, &mut Window, &mut App) -> Entity<V>,
) {
    let paint = |words| Painter::new().paint(|window, cx| view(words, window, cx)).sprites;
    assert_eq!(paint(words), paint(cut), "{words:?} is cut to {cut:?}");
}

/// A box half a point wider than the glyphs of `cut`, too little for one more letter.
fn just_wide_enough(cut: &'static str) -> impl Fn(&mut Window) -> Pixels {
    move |window| {
        let style = GpuiThemeTextStyle::BODY;
        shaped_width(cut.into(), style.font(), style.size, window) + px(0.5)
    }
}

#[test]
fn a_one_line_text_is_cut_where_its_board_cuts_it() {
    // The release file table's board cuts an audio format in its column after a space.
    assert_one_line_cut("FLAC · 44.1 kHz · 16-bit · Stereo", |_| px(112.), "FLAC · 44.1 kHz …");
}

#[test]
fn a_one_line_text_keeps_the_punctuation_before_its_ellipsis() {
    assert_one_line_cut(
        "Harbor Hall, Second Night",
        just_wide_enough("Harbor Hall,…"),
        "Harbor Hall,…",
    );
}

#[test]
fn a_one_line_text_is_cut_by_the_width_of_its_kerned_letters() {
    // The kerning of the letters makes them narrower together than one at a time.
    assert_one_line_cut("AVAVAVAVAVAVAVAV", just_wide_enough("AVAVAVAVA…"), "AVAVAVAVA…");
}

/// A grid card with no cover.
struct Card {
    title: &'static str,
    width: Pixels,
}

impl Render for Card {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let tile = GpuiAlbumTile {
            title: self.title.into(),
            artist: None,
            year: None,
            cover: None,
            open: false,
            selected: false,
            unplayable: false,
        };
        tile.element(self.width, dark_theme(AccentChoice::Orchid), "en".into(), None)
    }
}

#[test]
fn a_grid_card_title_is_cut_where_its_board_cuts_it() {
    const CUT: &str = "Harbor Hall,…";
    assert_same_glyphs("Harbor Hall, Second Night", CUT, |title, window, cx| {
        let style = GpuiThemeTextStyle::ROW_TITLE;
        let line = shaped_width(CUT.into(), style.font_for("en"), style.size, window);
        // The card's title is as wide as its cover, inside the card's inset.
        let width = line.ceil() + px(1.) + ThemeSpace::COMPACT * 2.;
        cx.new(|_| Card { title, width })
    });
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
