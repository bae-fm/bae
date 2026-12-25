//! Text outside a field that reads from right to left, or in both directions: where it is cut,
//! how it wraps and which letters the pointer selects.

use std::{cell::RefCell, ops::Range, rc::Rc};

use bae_gpui_bae_kit::theme::{AccentChoice, GpuiThemeTextStyle, GpuiWindowTheme};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::SelectableText;
use bae_gpui_form_fields::{EditorOptions, FieldChrome, InputKind, TextEditor};
use gpui::{
    div, point, px, rgb, size, App, AppContext, Bounds, Context, Entity, HighlightStyle, Hsla,
    IntoElement, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, PlatformInput, Point, Render, Styled, StyledText, TextAlign, TextLayout,
    Window,
};

use crate::{
    component_window::dark_theme,
    field_reading::at_the_left,
    painted_scene::{Painted, PaintedQuad, PaintedSprite, Painter, SCALE},
    painted_texts::{
        assert_card_title_cut, assert_one_line_cut, body, just_wide_enough, paint, OneLine,
    },
};

const HEBREW_NAME: &str = "אבג דהו זחט";
const HEBREW_NAME_CUT: &str = "אבג דהו…";

#[test]
fn a_long_hebrew_name_is_cut_at_its_end() {
    assert_one_line_cut(HEBREW_NAME, just_wide_enough(HEBREW_NAME_CUT), HEBREW_NAME_CUT);
    // The leftmost glyph is as tall as an ellipsis.
    let leftmost = &from_left(paint(HEBREW_NAME_CUT, None).sprites)[0];
    assert_eq!(leftmost.bounds.size.height, paint("…", None).sprites[0].bounds.size.height);
}

#[test]
fn a_long_hebrew_card_title_is_cut_at_its_end() {
    assert_card_title_cut(HEBREW_NAME, HEBREW_NAME_CUT);
}

#[test]
fn an_ellipsis_rasters_the_same_after_a_hebrew_letter() {
    let ellipsis = || paint("…", None).sprites;
    let before = ellipsis();
    // Noto Sans Hebrew's first variation axis is its weight, and Inter's is its optical size.
    paint("א", None);
    assert_eq!(ellipsis(), before);
}

#[test]
fn a_hebrew_paragraph_breaks_in_reading_order() {
    const WORDS: &str = "אבג דהו זחט יכל";
    const LINES: &str = "אבג דהו\nזחט יכל";
    // As wide as the wider line, to the next pixel.
    let width = px(paint(LINES, None).quads[0].bounds.size.width.as_f32() / SCALE);
    let column = Some((width, TextAlign::Left));
    assert_eq!(paint(WORDS, column).sprites, paint(LINES, column).sprites);
}

/// Text that the pointer selects, in a box as wide as `column` says and aligned as it says.
struct Selectable {
    text: &'static str,
    column: Option<(Pixels, TextAlign)>,
}

impl Render for Selectable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let text = SelectableText {
            id: "words".into(),
            text: self.text.into(),
            cut: None,
            single_line: true,
            theme: dark_theme(AccentChoice::Orchid),
        };
        let mut holder = GpuiThemeTextStyle::BODY.styled_div(true).child(text);
        if let Some((width, align)) = self.column {
            holder = holder.w(width).text_align(align);
        }
        div().flex().items_start().child(holder)
    }
}

/// The letters, from left to right.
fn from_left(mut letters: Vec<PaintedSprite>) -> Vec<PaintedSprite> {
    letters.sort_by(|a, b| a.bounds.origin.x.as_f32().total_cmp(&b.bounds.origin.x.as_f32()));
    letters
}

fn selectable(
    text: &'static str,
    column: Option<(Pixels, TextAlign)>,
) -> impl Fn(&mut Window, &mut App) -> Entity<Selectable> {
    move |_, cx| cx.new(|_| Selectable { text, column })
}

/// The letters of `text` as a [`Selectable`] paints them, from left to right.
fn painted_letters(text: &'static str, column: Option<(Pixels, TextAlign)>) -> Vec<PaintedSprite> {
    from_left(Painter::new().paint(selectable(text, column)).sprites)
}

/// The middle of `letter`, where the pointer goes.
fn middle(letter: &PaintedSprite) -> Point<Pixels> {
    let center = letter.bounds.center();
    point(px(center.x.as_f32() / SCALE), px(center.y.as_f32() / SCALE))
}

/// Presses on `text` at `from`, drags to `to` and copies the selection. Returns the window's
/// quads from left to right and the copied words.
fn drag_and_copy(
    text: &'static str,
    column: Option<(Pixels, TextAlign)>,
    from: Point<Pixels>,
    to: Point<Pixels>,
) -> (Vec<PaintedQuad>, String) {
    let mut painter = Painter::new();
    let window_size = size(px(400.), px(300.));
    let Painted { mut quads, .. } =
        painter.paint_after(window_size, selectable(text, column), |cx| {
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

/// Drags over `text` from the middle of the letter `from` to that of the letter `to`, counted
/// from the left, and copies the selection. Returns the window's letters from left to right, its
/// quads from left to right and the copied words.
fn select(
    text: &'static str,
    column: Option<(Pixels, TextAlign)>,
    from: usize,
    to: usize,
) -> (Vec<PaintedSprite>, Vec<PaintedQuad>, String) {
    let letters = painted_letters(text, column);
    let (quads, copied) = drag_and_copy(text, column, middle(&letters[from]), middle(&letters[to]));
    (letters, quads, copied)
}

/// Which of `letters`, counted from the left, have their middle over `quad`.
fn under(quad: &PaintedQuad, letters: &[PaintedSprite]) -> Vec<usize> {
    let (left, right) = (quad.bounds.left(), quad.bounds.right());
    (0..letters.len())
        .filter(|&letter| {
            let middle = letters[letter].bounds.center().x;
            left < middle && middle < right
        })
        .collect()
}

#[test]
fn the_pointer_selects_the_hebrew_letters_it_passes() {
    // From the first letter, which is the rightmost, to the third.
    let (letters, quads, copied) = select("אבגד", None, 3, 1);
    assert_eq!(copied, "אב");
    assert_eq!(quads.len(), 1);
    assert_eq!(under(&quads[0], &letters), [2, 3]);
}

#[test]
fn a_selection_across_both_directions_shows_two_blocks() {
    // The letters from the left are a, b, ג, ב, א, c, d. From the "b" up to the "ב".
    let (letters, quads, copied) = select("ab אבג cd", None, 1, 3);
    assert_eq!(copied, "b א");
    assert_eq!(quads.len(), 2);
    assert_eq!(under(&quads[0], &letters), [1]);
    assert_eq!(under(&quads[1], &letters), [4]);
}

#[test]
fn the_pointer_selects_in_hebrew_text_aligned_to_the_right() {
    let column = Some((px(200.), TextAlign::Right));
    let (letters, quads, copied) = select("אבגד", column, 3, 1);
    assert_eq!(copied, "אב");
    assert_eq!(under(&quads[0], &letters), [2, 3]);
}

#[test]
fn the_pointer_selects_in_latin_text_aligned_to_the_right() {
    let column = Some((px(200.), TextAlign::Right));
    let (letters, quads, copied) = select("abcd", column, 0, 2);
    assert_eq!(copied, "ab");
    assert_eq!(under(&quads[0], &letters), [0, 1]);
}

/// Presses on a centered Hebrew line at `edge` points from the window's left, beside the line,
/// drags to its third letter and returns the copied words.
fn drag_from_beside_to_third_letter(edge: f32) -> String {
    let column = Some((px(200.), TextAlign::Center));
    // The third letter, ג, is the second from the left.
    let third = middle(&painted_letters("אבגד", column)[1]);
    drag_and_copy("אבגד", column, point(px(edge), third.y), third).1
}

#[test]
fn a_press_past_a_hebrew_lines_left_edge_goes_to_its_end() {
    assert_eq!(drag_from_beside_to_third_letter(5.), "גד");
}

#[test]
fn a_press_past_a_hebrew_lines_right_edge_goes_to_its_start() {
    assert_eq!(drag_from_beside_to_third_letter(195.), "אב");
}

#[test]
fn a_long_name_that_starts_with_latin_is_cut_at_its_end() {
    const CUT: &str = "abc אבג…";
    assert_one_line_cut("abc אבג דהו", just_wide_enough(CUT), CUT);
}

#[test]
fn a_long_name_that_starts_with_hebrew_is_cut_at_its_end() {
    const CUT: &str = "אבג abc…";
    assert_one_line_cut("אבג abc דהו", just_wide_enough(CUT), CUT);
}

/// Checks that a run of joined Arabic letters too long for a box `width` wide is painted inside
/// it, with an ellipsis at its left.
fn assert_arabic_name_stays_in(width: f32) {
    const NAME: &str = "مممممممممممممممم";
    let painted =
        Painter::new().paint(|_, cx| cx.new(|_| OneLine { words: NAME, width: px(width) }));
    let letters = from_left(painted.sprites);
    let ellipsis = paint("…", None).sprites[0].bounds.size.height;
    assert_eq!(letters[0].bounds.size.height, ellipsis, "no ellipsis");
    let right = letters.last().expect("letters show").bounds.right().as_f32();
    assert!(right <= width * SCALE + 1., "a letter ends at {right}");
}

#[test]
fn a_long_arabic_name_stays_in_a_box_40_wide() {
    assert_arabic_name_stays_in(40.);
}

#[test]
fn a_long_arabic_name_stays_in_a_box_55_wide() {
    assert_arabic_name_stays_in(55.);
}

#[test]
fn a_long_arabic_name_stays_in_a_box_70_wide() {
    assert_arabic_name_stays_in(70.);
}

#[test]
fn a_long_arabic_name_stays_in_a_box_85_wide() {
    assert_arabic_name_stays_in(85.);
}

#[test]
fn a_long_arabic_name_stays_in_a_box_100_wide() {
    assert_arabic_name_stays_in(100.);
}

#[test]
fn a_clamped_hebrew_paragraph_ends_with_an_ellipsis() {
    const WORDS: &str = "אבג דהו זחט יכל מנס עפצ";
    const CUT: &str = "אבג דהו זחט יכל…";
    // As wide as the wider of the cut's two lines, to the next pixel.
    let lines = paint("אבג דהו\nזחט יכל…", None);
    let width = px(lines.quads[0].bounds.size.width.as_f32() / SCALE);
    let clamped = Painter::new().paint(|_, cx| cx.new(|_| Clamped { words: WORDS, width }));
    assert_eq!(clamped.sprites, paint(CUT, Some((width, TextAlign::Left))).sprites);
}

/// A text that `TextDirection::line` marks as reading from right to left, with a Latin word first.
const MARKED: &str = "\u{2067}abc אבג דהו זחט\u{2069}";

#[test]
fn a_marked_text_wraps_in_the_direction_of_its_mark() {
    const LINES: &str = "\u{2067}abc אבג\u{2069}\n\u{2067}דהו זחט\u{2069}";
    let width = px(paint(LINES, None).quads[0].bounds.size.width.as_f32() / SCALE);
    let column = Some((width, TextAlign::Left));
    assert_eq!(paint(MARKED, column).sprites, paint(LINES, column).sprites);
}

#[test]
fn a_marked_text_is_cut_on_the_left() {
    const CUT: &str = "\u{2067}abc אבג…\u{2069}";
    assert_one_line_cut(MARKED, just_wide_enough(CUT), CUT);
    let ellipsis = paint("…", None).sprites[0].bounds.size.height;
    assert_eq!(from_left(paint(CUT, None).sprites)[0].bounds.size.height, ellipsis);
}

#[test]
fn a_latin_phrase_that_wraps_in_a_hebrew_paragraph_keeps_its_order() {
    const WORDS: &str = "אבג abc def דהו";
    // The second line reads from right to left, as the paragraph does.
    const LINES: &str = "אבג abc\n\u{2067}def דהו\u{2069}";
    let width = px(paint(LINES, None).quads[0].bounds.size.width.as_f32() / SCALE);
    let column = Some((width, TextAlign::Left));
    assert_eq!(paint(WORDS, column).sprites, paint(LINES, column).sprites);
}

/// A paragraph whose second line ends with an ellipsis where more follows.
struct Clamped {
    words: &'static str,
    width: Pixels,
}

impl Render for Clamped {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        body(self.words).w(self.width).line_clamp(2).text_ellipsis()
    }
}

/// A paragraph with the word of `range` in red, and what its layout says of its boxes.
struct Colored {
    text: &'static str,
    range: Range<usize>,
    width: Option<Pixels>,
    layout: Rc<RefCell<Option<TextLayout>>>,
}

impl Render for Colored {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let red = HighlightStyle { color: Some(rgb(0xff0000).into()), ..Default::default() };
        let text = StyledText::new(self.text).with_highlights([(self.range.clone(), red)]);
        *self.layout.borrow_mut() = Some(text.layout().clone());
        let mut holder = GpuiThemeTextStyle::BODY.styled_div(true).child(text);
        if let Some(width) = self.width {
            holder = holder.w(width);
        }
        div().flex().items_start().child(holder)
    }
}

/// What a [`Colored`] paints, and the boxes its layout gives for the range.
fn painted_boxes(
    text: &'static str,
    range: Range<usize>,
    width: Option<Pixels>,
) -> (Painted, Vec<Bounds<Pixels>>) {
    let layout = Rc::new(RefCell::new(None));
    let shared = layout.clone();
    let painted = Painter::new()
        .paint(|_, cx| cx.new(|_| Colored { text, range: range.clone(), width, layout: shared }));
    let layout = layout.borrow().clone().expect("the text rendered");
    (painted, layout.range_bounds(range))
}

/// Checks that the boxes of `range` of `text`, `width` wide, cover the letters that are painted
/// in the color of the range and leave out the others.
fn assert_boxes_cover(text: &'static str, range: Range<usize>, width: Option<Pixels>) {
    let (painted, boxes) = painted_boxes(text, range, width);
    let red = Hsla::from(rgb(0xff0000));
    let mut colored = 0;
    for letter in &painted.sprites {
        let at = middle(letter);
        let inside = boxes.iter().any(|words| words.contains(&at));
        assert_eq!(inside, letter.color == red, "a letter at {at:?}, boxes {boxes:?}");
        colored += usize::from(letter.color == red);
    }
    assert!(colored > 0, "no letter of {text} is in the range's color");
}

#[test]
fn the_boxes_of_a_hebrew_word_are_over_its_letters() {
    // The middle word of a Hebrew paragraph.
    assert_boxes_cover("אבג דהו זחט", 7..13, None);
}

#[test]
fn the_boxes_of_a_range_across_both_directions_are_over_its_letters() {
    // From the "b" up to the "ב", which are in two blocks.
    assert_boxes_cover("ab אבג cd", 1..5, None);
}

#[test]
fn the_boxes_of_a_word_on_the_second_line_are_over_its_letters() {
    let width = px(paint("אבג דהו\nזחט יכל", None).quads[0].bounds.size.width.as_f32() / SCALE);
    assert_boxes_cover("אבג דהו זחט יכל", 21..27, Some(width));
}

#[test]
fn the_first_box_of_a_range_has_its_first_letter() {
    // From the "ג" up to the "a", which is left of it.
    let (_, boxes) = painted_boxes("אבג abc", 4..8, None);
    assert_eq!(boxes.len(), 2, "{boxes:?}");
    assert!(boxes[0].left() > boxes[1].left(), "{boxes:?}");
}

/// A field without the focus in a box 100 points wide.
pub(crate) struct NarrowField(pub(crate) Entity<TextEditor>);

impl Render for NarrowField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        at_the_left(div().w(px(100.)).child(self.0.clone()))
    }
}

/// The letters that a field in `chrome` with `value` paints, from left to right.
fn field_letters(value: &'static str, chrome: FieldChrome) -> Vec<PaintedSprite> {
    let painted = Painter::new().paint(|window, cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
        let options = EditorOptions {
            id: "name".into(),
            label: "Name".into(),
            placeholder: "Enter a name".into(),
            input: InputKind::Text,
        };
        let strings = cx.new(|_| crate::test_strings::english());
        let editor =
            cx.new(|cx| TextEditor::new(options, value.into(), strings, theme, window, cx));
        editor.update(cx, |editor, _| editor.set_chrome(chrome));
        cx.new(|_| NarrowField(editor))
    });
    from_left(painted.sprites)
}

/// The first letter, ל, is taller than each of the others.
const LONG_VALUE: &str = "לאבג דהו זחט יכמ נסע פצק רשת אבג דהו";

/// Checks that a field in `chrome` with [`LONG_VALUE`] paints its first letter at its right edge.
fn assert_field_shows_its_start(chrome: FieldChrome) {
    let letters = field_letters(LONG_VALUE, chrome);
    let rightmost = letters.last().expect("the field paints letters");
    let first = paint("ל", None).sprites[0].bounds.size.height;
    assert_eq!(rightmost.bounds.size.height, first, "another letter shows first");
    let right = rightmost.bounds.right().as_f32();
    assert!(right <= 100. * SCALE + 1., "the value ends at {right}");
}

#[test]
fn a_long_hebrew_value_shows_its_start_without_the_focus() {
    assert_field_shows_its_start(FieldChrome::Bare);
}

#[test]
fn a_cut_hebrew_value_shows_its_start_and_an_ellipsis_without_the_focus() {
    assert_field_shows_its_start(FieldChrome::Inline);
    let ellipsis = paint("…", None).sprites[0].bounds.size.height;
    let leftmost = &field_letters(LONG_VALUE, FieldChrome::Inline)[0];
    assert_eq!(leftmost.bounds.size.height, ellipsis);
}
