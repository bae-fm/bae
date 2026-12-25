//! In a window that reads from the right, a text that starts at the left in English starts at
//! the right, without a view asking for it, and a centered text stays centered.

use std::collections::BTreeMap;

use bae_gpui_album_grid::GpuiAlbumTile;
use bae_gpui_bae_kit::theme::{AccentChoice, GpuiTheme, GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiAlert, GpuiPopover, PopoverArrow,
};
use bae_gpui_components::{GpuiModalHeader, GpuiSheet, SelectableText, SheetLayout};
use bae_gpui_library_browse::GpuiEditForm;
use gpui::{
    div, px, rgb, size, AppContext, Background, Bounds, Context, Div, IntoElement, ParentElement,
    Render, ScaledPixels, Styled, Window,
};

use crate::{
    component_window::dark_theme,
    painted_scene::{Painted, Painter, SCALE},
    painted_texts::{drag_and_copy, from_left, middle},
    test_strings::strings_in,
};

const HEBREW: &str = "אבג דהו";
const HEBREW_PARAGRAPH: &str = "אבג דהו זחט יכל מנס עפצ קרש תאב גדה וזח";
const ARABIC: &str = "ابت ثجح";
const LATIN: &str = "Abcd efgh";

/// How far from its box's edge the edge of a line's last letter paints, at most, in points: the
/// room that a font leaves beside a letter.
const BESIDE: f32 = 2.;

/// The width of [`column`].
const COLUMN: f32 = 200.;

/// The color of a box whose edges a test reads.
const MARK: u32 = 0xff00ff;

fn marked() -> Background {
    rgb(MARK).into()
}

fn theme() -> GpuiTheme {
    dark_theme(AccentChoice::Orchid)
}

/// `text` in a column wider than it, whose colored box shows where the column's edges are.
fn column(text: impl IntoElement) -> Div {
    GpuiThemeTextStyle::BODY.styled_div(true).w(px(COLUMN)).bg(marked()).child(text)
}

/// `view` in a parent that centers its own text.
fn in_centered(view: impl IntoElement) -> Div {
    div().w(px(400.)).flex().flex_col().items_center().text_center().child(view)
}

struct Shown<F>(F);

impl<E: IntoElement, F: Fn() -> E + 'static> Render for Shown<F> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        (self.0)()
    }
}

/// What a window in `language` paints of the element that `view` makes.
fn painted<E: IntoElement>(language: &'static str, view: impl Fn() -> E + 'static) -> Painted {
    Painter::new().paint(|_, cx| {
        strings_in(language).set_layout_direction(cx);
        cx.new(|_| Shown(view))
    })
}

fn marked_box(painted: &Painted) -> Bounds<ScaledPixels> {
    let quad = painted.quads.iter().find(|quad| quad.background == marked());
    quad.expect("the column paints its box").bounds
}

/// The room in points that `letters` leave between them and the left edge of a box from `left`
/// to `right`, and between them and its right edge.
fn room_between(letters: &[Bounds<ScaledPixels>], left: f32, right: f32) -> (f32, f32) {
    assert!(!letters.is_empty(), "no letter is painted");
    let first = letters.iter().map(|letter| letter.left().as_f32()).fold(f32::MAX, f32::min);
    let last = letters.iter().map(|letter| letter.right().as_f32()).fold(f32::MIN, f32::max);
    ((first - left) / SCALE, (right - last) / SCALE)
}

fn letters(painted: &Painted) -> Vec<Bounds<ScaledPixels>> {
    painted.sprites.iter().map(|sprite| sprite.bounds).collect()
}

/// [`room_between`] of all the letters and the marked box.
fn room(painted: &Painted) -> (f32, f32) {
    let column = marked_box(painted);
    room_between(&letters(painted), column.left().as_f32(), column.right().as_f32())
}

fn assert_at_the_right((left, right): (f32, f32)) {
    assert!(right.abs() < BESIDE, "the text ends {right} points short of the right edge");
    assert!(left > BESIDE, "the text is as wide as its box");
}

fn assert_at_the_left((left, right): (f32, f32)) {
    assert!(left.abs() < BESIDE, "the text starts {left} points past the left edge");
    assert!(right > BESIDE, "the text is as wide as its box");
}

#[test]
fn a_short_paragraph_starts_at_the_right_in_hebrew() {
    assert_at_the_right(room(&painted("he", || column(HEBREW))));
}

#[test]
fn a_short_paragraph_starts_at_the_right_in_arabic() {
    assert_at_the_right(room(&painted("ar", || column(ARABIC))));
}

#[test]
fn each_line_of_a_wrapped_paragraph_starts_at_the_right_in_hebrew() {
    let painted = painted("he", || column(HEBREW_PARAGRAPH).w(px(90.)));
    let column = marked_box(&painted);
    let line_height = GpuiThemeTextStyle::BODY.line_height.expect("body text has a line height");
    let mut lines = BTreeMap::<usize, Vec<_>>::new();
    for letter in letters(&painted) {
        let down = (letter.center().y - column.top()).as_f32() / SCALE;
        lines.entry((down / line_height.as_f32()) as usize).or_default().push(letter);
    }
    assert!(lines.len() > 2, "the paragraph wraps");
    for (line, letters) in lines {
        let (_, right) = room_between(&letters, column.left().as_f32(), column.right().as_f32());
        assert!(right.abs() < BESIDE, "line {line} ends {right} points short of the right edge");
    }
}

/// Where each letter is, from the marked box's corner, from left to right.
fn places(painted: &Painted) -> Vec<(f32, f32, f32)> {
    let corner = marked_box(painted).origin;
    let place = |letter: Bounds<ScaledPixels>| {
        let from_corner = letter.origin - corner;
        (from_corner.x.as_f32(), from_corner.y.as_f32(), letter.size.width.as_f32())
    };
    let mut places: Vec<_> = letters(painted).into_iter().map(place).collect();
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    places
}

#[test]
fn a_latin_name_in_a_hebrew_column_is_at_the_right() {
    let hebrew = painted("he", || column(LATIN));
    assert_at_the_right(room(&hebrew));
    // Its letters stand as English paints them, from left to right, moved to the right.
    #[expect(
        clippy::disallowed_methods,
        reason = "the English column that the Hebrew one is compared with aligns right"
    )]
    let english = painted("en-US", || column(LATIN).text_right());
    assert_eq!(places(&hebrew), places(&english));
}

#[test]
fn a_centered_text_stays_centered_in_hebrew() {
    let (left, right) = room(&painted("he", || column(HEBREW).text_center()));
    assert!((left - right).abs() < BESIDE, "{left} points at the left and {right} at the right");
    assert!(left > BESIDE, "the text is as wide as its box");
}

#[test]
fn a_paragraph_starts_at_the_left_in_english() {
    assert_at_the_left(room(&painted("en-US", || column(LATIN))));
}

#[test]
fn an_open_window_moves_its_text_when_the_translation_changes() {
    let mut painter = Painter::new();
    let strings = painter.cx.update(|cx| strings_in("en-US").into_entity(cx));
    let hebrew = strings_in("he").locales().clone();
    let painted = painter.paint_after(
        size(px(400.), px(300.)),
        |_, cx| cx.new(|_| Shown(|| column(HEBREW))),
        |cx| strings.update(cx, |strings, cx| strings.refresh(hebrew, cx)),
    );
    assert_at_the_right(room(&painted));
}

#[test]
fn a_sheet_in_a_centered_parent_starts_its_text_at_the_right_in_hebrew() {
    let sheet = || GpuiSheet {
        width: px(300.),
        layout: SheetLayout::Content(None),
        content: column(HEBREW).into_any_element(),
        footer: None,
        theme: theme(),
        dimmed: false,
    };
    assert_at_the_right(room(&painted("he", move || in_centered(sheet()))));
}

#[test]
fn a_popover_in_a_centered_parent_starts_its_text_at_the_right_in_hebrew() {
    let popover = || GpuiPopover {
        theme: theme(),
        width: px(COLUMN),
        flush: true,
        arrow: PopoverArrow::Middle,
        content: column(HEBREW).into_any_element(),
    };
    assert_at_the_right(room(&painted("he", move || in_centered(popover()))));
}

#[test]
fn an_edit_form_in_a_centered_parent_starts_its_text_at_the_right_in_hebrew() {
    let form = || GpuiEditForm { rows: vec![column(HEBREW).into_any_element()], theme: theme() };
    assert_at_the_right(room(&painted("he", move || in_centered(form()))));
}

#[test]
fn a_modal_header_in_a_centered_parent_starts_its_title_at_the_right_in_hebrew() {
    let header = || GpuiModalHeader {
        title: HEBREW.into(),
        subtitle: None,
        large: false,
        actions: Vec::new(),
        theme: theme(),
    };
    let painted = painted("he", move || in_centered(header()));
    let edge = ThemeSpace::EDGE.as_f32();
    assert_at_the_right(room_between(&letters(&painted), edge * SCALE, (400. - edge) * SCALE));
}

#[test]
fn an_alert_in_a_centered_parent_starts_its_text_at_the_right_in_hebrew() {
    let alert = || GpuiAlert {
        theme: theme(),
        title: "אבג".into(),
        // Too long for one line, which keeps the alert from centering its words.
        message: Some(format!("{HEBREW_PARAGRAPH} {HEBREW_PARAGRAPH}").into()),
        spinner: false,
        details: None,
        suppression: None,
        actions: Vec::new(),
        bundled_fonts: true,
        dimmed: false,
    };
    let painted = painted("he", move || in_centered(alert()));
    // The title is the highest line, and the message fills the lines under it.
    let all = letters(&painted);
    let top = all.iter().map(|letter| letter.top().as_f32()).fold(f32::MAX, f32::min);
    let line = GpuiThemeTextStyle::STRONG.line_height.expect("an alert's title has a line height");
    let (title, message): (Vec<_>, Vec<_>) =
        all.iter().partition(|letter| letter.top().as_f32() < top + line.as_f32() * SCALE);
    let right = |letters: &[Bounds<ScaledPixels>]| {
        letters.iter().map(|letter| letter.right().as_f32()).fold(f32::MIN, f32::max) / SCALE
    };
    let (title, message) = (right(&title), right(&message));
    assert!(
        (title - message).abs() < BESIDE,
        "the title ends at {title} and the message at {message}"
    );
}

#[test]
fn a_grid_cards_title_starts_at_the_right_in_hebrew() {
    let card = || {
        let tile = GpuiAlbumTile {
            title: HEBREW.into(),
            artist: None,
            year: None,
            cover: None,
            open: false,
            selected: false,
            unplayable: false,
        };
        let tile = tile.element(px(COLUMN), theme(), "he".into(), None);
        // A column in a window that reads from the right puts the card at its right.
        div().w(px(400.)).child(div().w(px(COLUMN)).child(tile))
    };
    let painted = painted("he", card);
    // The title is under the square cover, whose side is as wide as the card inside its inset.
    let inset = ThemeSpace::COMPACT.as_f32();
    let title: Vec<_> = letters(&painted)
        .into_iter()
        .filter(|letter| letter.top().as_f32() > (COLUMN - inset) * SCALE)
        .collect();
    let card_left = 400. - COLUMN;
    assert_at_the_right(room_between(&title, (card_left + inset) * SCALE, (400. - inset) * SCALE));
}

#[test]
fn the_pointer_selects_in_a_hebrew_paragraph_at_the_right() {
    let paragraph = || {
        column(SelectableText {
            id: "words".into(),
            text: "אבגד".into(),
            cut: None,
            single_line: true,
            theme: theme(),
        })
    };
    let shown = painted("he", paragraph);
    assert_at_the_right(room(&shown));
    // From the first letter, which is the rightmost, to the third.
    let letters = from_left(shown.sprites);
    let (_, copied) = drag_and_copy(
        move |_, cx| {
            strings_in("he").set_layout_direction(cx);
            cx.new(|_| Shown(paragraph))
        },
        middle(&letters[3]),
        middle(&letters[1]),
    );
    assert_eq!(copied, "אב");
}
