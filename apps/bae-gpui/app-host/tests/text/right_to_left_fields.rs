//! The caret, the selection and a click in a field whose text reads from right to left, or in
//! both directions.

use std::ops::Range;

use bae_gpui_form_fields::{ChipValue, FieldChrome, FieldPiece, InputKind};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    point, px, Bounds, EntityInputHandler, Focusable, Modifiers, MouseButton, Pixels, Point,
    TestAppContext,
};

use crate::field_reading::Field;

/// A Latin line with a Hebrew word in it, and the offset whose caret shows at each place of the
/// line from left to right.
const MIXED_LEFT: (&str, [usize; 10]) = ("ab אבג cd", [0, 1, 2, 3, 5, 4, 6, 7, 8, 9]);
/// The same for a Hebrew line with a Latin word in it.
const MIXED_RIGHT: (&str, [usize; 10]) = ("אב cde גה", [9, 8, 7, 6, 4, 5, 3, 2, 1, 0]);

/// Where the field shows the caret before the UTF-16 unit at `offset`.
fn caret(field: &mut Field, offset: usize) -> Point<Pixels> {
    boxes(field, offset..offset)[0].origin
}

pub(crate) fn caret_x(field: &mut Field, offset: usize) -> Pixels {
    caret(field, offset).x
}

/// What the field reports as the places of `range`, in UTF-16 units.
pub(crate) fn boxes(field: &mut Field, range: Range<usize>) -> Vec<Bounds<Pixels>> {
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.selection_bounds_for_range(range, Bounds::default(), window, cx)
        })
    })
}

/// The selected range, in UTF-16 units.
pub(crate) fn selected(field: &mut Field) -> Range<usize> {
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.selected_text_range(false, window, cx).expect("the field takes text").range
        })
    })
}

/// A point of the field's one line at `x`.
fn in_line(field: &mut Field, x: Pixels) -> Point<Pixels> {
    point(x, boxes(field, 0..0)[0].center().y)
}

pub(crate) fn click(field: &mut Field, x: Pixels) {
    let at = in_line(field, x);
    field.base.input("Click in the field", |window| {
        window.visual.simulate_click(at, Modifiers::none());
    });
}

fn drag(field: &mut Field, from: Pixels, to: Pixels) {
    let from = in_line(field, from);
    let to = in_line(field, to);
    let budget = WorkBudget::discrete("Drag over the field's text")
        .allow_draws(3, "GPUI handles the press, the move and the release");
    field.base.counted(budget, |window| {
        let visual = &mut window.visual;
        visual.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
        visual.simulate_mouse_move(to, Some(MouseButton::Left), Modifiers::none());
        visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    });
}

/// Press each of `keys`, which are apart by spaces.
pub(crate) fn press(field: &mut Field, keys: &str) {
    for key in keys.split(' ') {
        field.base.input("Move the caret or the selection", |window| window.shortcut(key));
    }
}

/// The caret places of each offset of `text`, from left to right.
pub(crate) fn places(field: &mut Field, order: &[usize]) -> Vec<Pixels> {
    order.iter().map(|&offset| caret_x(field, offset)).collect()
}

pub(crate) fn rises(places: &[Pixels]) -> bool {
    places.windows(2).all(|pair| pair[0] < pair[1])
}

#[gpui::test]
async fn the_caret_follows_a_hebrew_word(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אבגד").await;
    let from_left = places(&mut field, &[4, 3, 2, 1, 0]);
    assert!(rises(&from_left), "{from_left:?}");

    // A click past either end of the word puts the caret at that end.
    click(&mut field, from_left[4] + px(100.));
    assert_eq!(selected(&mut field), 0..0);
    click(&mut field, from_left[0] + px(1.));
    assert_eq!(selected(&mut field), 4..4);
}

/// The caret places of `text` rise from left to right in the offsets of `order`.
async fn caret_follows((text, order): (&str, [usize; 10])) {
    let mut field = Field::open(InputKind::Text, text).await;
    let from_left = places(&mut field, &order);
    assert!(rises(&from_left), "{from_left:?}");
}

#[gpui::test]
async fn the_caret_follows_a_latin_line_with_a_hebrew_word(_cx: &mut TestAppContext) {
    caret_follows(MIXED_LEFT).await;
}

#[gpui::test]
async fn the_caret_follows_a_hebrew_line_with_a_latin_word(_cx: &mut TestAppContext) {
    caret_follows(MIXED_RIGHT).await;
}

#[gpui::test]
async fn a_selection_covers_the_letters_it_selects(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אבגד").await;
    let letter = boxes(&mut field, 1..2);
    assert_eq!(letter.len(), 1);
    assert_eq!(letter[0].size.width, caret_x(&mut field, 1) - caret_x(&mut field, 2));
}

#[gpui::test]
async fn a_selection_of_both_directions_shows_as_two_boxes(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, MIXED_LEFT.0).await;
    let selection = boxes(&mut field, 1..5);
    assert_eq!(selection.len(), 2, "{selection:?}");
    // The third Hebrew letter shows between the two boxes.
    let third = boxes(&mut field, 5..6);
    assert_eq!(selection[0].right(), third[0].left());
    assert_eq!(selection[1].left(), third[0].right());
}

/// A click one pixel from each caret place of `text` puts the caret there, and a drag between
/// two places selects the text between their offsets.
async fn clicks_land((text, order): (&str, [usize; 10])) {
    let mut field = Field::open(InputKind::Text, text).await;
    let from_left = places(&mut field, &order);
    for (index, (&offset, &place)) in order.iter().zip(&from_left).enumerate() {
        if index > 0 {
            click(&mut field, place - px(1.));
            assert_eq!(selected(&mut field), offset..offset, "left of {offset}");
        }
        if index + 1 < order.len() {
            click(&mut field, place + px(1.));
            assert_eq!(selected(&mut field), offset..offset, "right of {offset}");
        }
    }
    drag(&mut field, from_left[2], from_left[7]);
    let (from, to) = (order[2], order[7]);
    assert_eq!(selected(&mut field), from.min(to)..from.max(to));
}

#[gpui::test]
async fn a_click_in_a_latin_line_with_a_hebrew_word_lands(_cx: &mut TestAppContext) {
    clicks_land(MIXED_LEFT).await;
}

#[gpui::test]
async fn a_click_in_a_hebrew_line_with_a_latin_word_lands(_cx: &mut TestAppContext) {
    clicks_land(MIXED_RIGHT).await;
}

#[gpui::test]
async fn the_arrow_keys_cross_a_hebrew_word_the_way_they_point(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, MIXED_LEFT.0).await;
    press(&mut field, "home right right");
    assert_eq!(selected(&mut field), 2..2);
    for offset in [3, 5, 4, 6, 7] {
        press(&mut field, "right");
        assert_eq!(selected(&mut field), offset..offset);
    }
    for offset in [6, 4, 5, 3, 2] {
        press(&mut field, "left");
        assert_eq!(selected(&mut field), offset..offset);
    }
}

#[gpui::test]
async fn the_arrow_keys_move_the_way_they_point_in_a_hebrew_line(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אבגד").await;
    press(&mut field, "home left");
    assert_eq!(selected(&mut field), 1..1);
    press(&mut field, "right right");
    assert_eq!(selected(&mut field), 0..0);
    press(&mut field, "end right");
    assert_eq!(selected(&mut field), 3..3);
    press(&mut field, "home shift-left shift-left");
    assert_eq!(selected(&mut field), 0..2);
    press(&mut field, "ctrl-a left");
    assert_eq!(selected(&mut field), 4..4);
    press(&mut field, "ctrl-a right");
    assert_eq!(selected(&mut field), 0..0);
}

#[gpui::test]
async fn arrow_keys_follow_text_that_no_frame_has_drawn(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "ab ").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| editor.replace_text_in_range(None, "אב", window, cx));
        let left = cx.build_action("field_editor::Left", None).expect("the field takes Left");
        window.dispatch_action(left, cx);
    });
    field.base.app.settle().unwrap();
    assert_eq!(selected(&mut field), 4..4);
}

#[gpui::test]
async fn an_arrow_key_on_a_value_shown_cut_moves_in_its_whole_text(_cx: &mut TestAppContext) {
    let value = "Harbour ".repeat(40);
    let end = value.encode_utf16().count();
    let mut field = Field::open(InputKind::Text, &value).await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, _| editor.set_chrome(FieldChrome::Inline));
        window.blur(cx);
    });
    field.base.app.settle().unwrap();
    // The field shows the value cut, so the carets past the cut are at one place.
    assert_eq!(caret_x(&mut field, end), caret_x(&mut field, end - 5));
    // The key arrives before the focused field draws its whole value.
    field.base.input.visual.update(|window, cx| {
        editor.focus_handle(cx).focus(window, cx);
        let left = cx.build_action("field_editor::Left", None).expect("the field takes Left");
        window.dispatch_action(left, cx);
    });
    field.base.app.settle().unwrap();
    assert_eq!(selected(&mut field), end - 1..end - 1);
}

#[gpui::test]
async fn a_tab_in_a_hebrew_line_reads_as_a_space(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אב\tגד").await;
    let from_left = places(&mut field, &[5, 4, 3, 2, 1, 0]);
    assert!(rises(&from_left), "{from_left:?}");
}

#[gpui::test]
async fn a_pasted_closing_mark_leaves_the_letters_in_their_line(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אב\u{2069}גד").await;
    let from_left = places(&mut field, &[5, 4, 3, 2, 1, 0]);
    assert!(rises(&from_left[..3]) && rises(&from_left[3..]), "{from_left:?}");
    // The mark takes no width.
    assert_eq!(from_left[2], from_left[3]);
}

#[gpui::test]
async fn a_zero_width_space_before_a_hebrew_word_shows_at_the_line_start(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "\u{200B}אב").await;
    let from_left = places(&mut field, &[3, 2, 1]);
    assert!(rises(&from_left), "{from_left:?}");
    assert_eq!(caret_x(&mut field, 0), from_left[2]);
}

#[gpui::test]
async fn a_long_hebrew_code_wraps_between_its_groups(_cx: &mut TestAppContext) {
    let code = "אבגד".repeat(60);
    let mut field = Field::open(InputKind::GroupedCode, &code).await;
    // The field shows each group of four letters and then a space.
    for group in 0..60 {
        let first = group * 5;
        let (start, last) = (caret(&mut field, first), caret(&mut field, first + 3));
        assert_eq!(start.y, last.y, "group {group}");
    }
    assert!(caret(&mut field, 0).y < caret(&mut field, 59 * 5).y);
}

#[gpui::test]
async fn a_space_after_a_hebrew_word_is_on_its_left(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אבג ").await;
    assert!(caret_x(&mut field, 4) < caret_x(&mut field, 3));
}

#[gpui::test]
async fn arabic_letters_that_share_a_glyph_have_places_of_their_own(_cx: &mut TestAppContext) {
    // The second and third letters are lam and alef, which show as one glyph.
    let mut field = Field::open(InputKind::Text, "بلاب").await;
    let from_left = places(&mut field, &[3, 2, 1]);
    assert!(rises(&from_left), "{from_left:?}");
}

#[gpui::test]
async fn a_click_on_the_left_of_the_last_letter_goes_before_it(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Harbour").await;
    let before_last = caret_x(&mut field, 6);
    click(&mut field, before_last + px(1.));
    assert_eq!(selected(&mut field), 6..6);
}

#[gpui::test]
async fn a_hebrew_word_between_chips_has_its_places(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            let chip = |name: &'static str| ChipValue { kind: name, name: name.into() };
            editor.set_chips(vec![chip("Artist"), chip("Year")], cx);
            let pieces =
                [FieldPiece::Chip(0), FieldPiece::Text(" אבג ".into()), FieldPiece::Chip(1)];
            editor.set_pieces(&pieces, window, cx);
        })
    });
    field.base.app.settle().unwrap();
    let from_left = places(&mut field, &[0, 1, 2, 4, 3, 5, 6, 7]);
    assert!(rises(&from_left), "{from_left:?}");

    click(&mut field, (from_left[0] + from_left[1]) / 2.);
    assert_eq!(selected(&mut field), 0..1);
    click(&mut field, (from_left[6] + from_left[7]) / 2.);
    assert_eq!(selected(&mut field), 6..7);
}
