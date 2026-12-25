//! Texts that the tests paint: words cut on one line, a grid card's title, a paragraph and the
//! letters that the pointer selects.

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_bae_kit::theme::{AccentChoice, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{shaped_width, view_work_counter::ViewWorkCounter};
use gpui::{
    black, div, point, px, size, App, AppContext, Context, Div, Entity, IntoElement, Keystroke,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    PlatformInput, Point, Render, Styled, TextAlign, Window,
};

use crate::{
    component_window::dark_theme,
    painted_scene::{Painted, PaintedQuad, PaintedSprite, Painter, SCALE},
};

pub(crate) fn body(words: &'static str) -> Div {
    GpuiThemeTextStyle::BODY.styled_div(true).child(words)
}

/// Words on one line in a box `width` wide, cut with an ellipsis where they run out of room.
pub(crate) struct OneLine {
    pub(crate) words: &'static str,
    pub(crate) width: Pixels,
}

impl Render for OneLine {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        body(self.words).w(self.width).truncate()
    }
}

/// Check that `words`, cut on one line in a box as wide as `width` says, paint the glyphs of
/// `cut`.
pub(crate) fn assert_one_line_cut(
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
pub(crate) fn assert_same_glyphs<V: Render>(
    words: &'static str,
    cut: &'static str,
    view: impl Fn(&'static str, &mut Window, &mut App) -> Entity<V>,
) {
    let paint = |words| Painter::new().paint(|window, cx| view(words, window, cx)).sprites;
    assert_eq!(paint(words), paint(cut), "{words:?} is cut to {cut:?}");
}

/// A box half a point wider than the glyphs of `cut`, too little for one more letter.
pub(crate) fn just_wide_enough(cut: &'static str) -> impl Fn(&mut Window) -> Pixels {
    move |window| {
        let style = GpuiThemeTextStyle::BODY;
        shaped_width(cut.into(), style.font(), style.size, window) + px(0.5)
    }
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

/// Check that a grid card `title` wide enough for `cut` alone paints the glyphs of the card
/// titled `cut`.
pub(crate) fn assert_card_title_cut(title: &'static str, cut: &'static str) {
    assert_same_glyphs(title, cut, |title, window, cx| {
        let style = GpuiThemeTextStyle::ROW_TITLE;
        let line = shaped_width(cut.into(), style.font_for("en"), style.size, window);
        // The card's title is as wide as its cover, inside the card's inset.
        let width = line.ceil() + px(1.) + ThemeSpace::COMPACT * 2.;
        cx.new(|_| Card { title, width })
    });
}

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

pub(crate) fn paint(text: &'static str, column: Option<(Pixels, TextAlign)>) -> Painted {
    Painter::new().paint(|_, cx| cx.new(|_| Paragraph { text, column }))
}

/// The letters, from left to right.
pub(crate) fn from_left(mut letters: Vec<PaintedSprite>) -> Vec<PaintedSprite> {
    letters.sort_by(|a, b| a.bounds.origin.x.as_f32().total_cmp(&b.bounds.origin.x.as_f32()));
    letters
}

/// The middle of `letter`, where the pointer goes.
pub(crate) fn middle(letter: &PaintedSprite) -> Point<Pixels> {
    let center = letter.bounds.center();
    point(px(center.x.as_f32() / SCALE), px(center.y.as_f32() / SCALE))
}

/// Presses on the view that `view` makes at `from`, drags to `to` and copies the selection.
/// Returns the window's quads from left to right and the copied words.
pub(crate) fn drag_and_copy<V: Render>(
    view: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    from: Point<Pixels>,
    to: Point<Pixels>,
) -> (Vec<PaintedQuad>, String) {
    let mut painter = Painter::new();
    let window_size = size(px(400.), px(300.));
    let Painted { mut quads, .. } = painter.paint_after(window_size, view, |cx| {
        let press = MouseDownEvent {
            button: MouseButton::Left,
            position: from,
            modifiers: Modifiers::none(),
            click_count: 1,
            first_mouse: false,
        };
        let drag = MouseMoveEvent {
            position: to,
            pressed_button: Some(MouseButton::Left),
            modifiers: Modifiers::none(),
        };
        let release = MouseUpEvent {
            button: MouseButton::Left,
            position: to,
            modifiers: Modifiers::none(),
            click_count: 1,
        };
        let window = cx.windows()[0];
        window
            .update(cx, |_, window, cx| {
                for event in [
                    PlatformInput::MouseDown(press),
                    PlatformInput::MouseMove(drag),
                    PlatformInput::MouseUp(release),
                ] {
                    window.dispatch_event(event, cx);
                }
                let copy = Keystroke::parse("ctrl-c").expect("the keystroke is written");
                window.dispatch_keystroke(copy, cx);
            })
            .expect("the window is open");
    });
    let copied = painter.cx.update(|cx| cx.read_from_clipboard()).and_then(|item| item.text());
    quads.sort_by(|a, b| a.bounds.origin.x.as_f32().total_cmp(&b.bounds.origin.x.as_f32()));
    (quads, copied.expect("the selection is copied"))
}
