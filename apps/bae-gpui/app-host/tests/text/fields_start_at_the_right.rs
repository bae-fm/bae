//! Where a field's text, hint and chips are in the translations that read from right to left.

use bae_gpui_bae_kit::{
    text,
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_form_fields::{ChipValue, EditorOptions, FieldPiece, InputKind, TextEditor};
use gpui::{
    point, px, AppContext, EntityInputHandler, Focusable, Modifiers, Pixels, TestAppContext,
};

use crate::{
    component_window::dark_theme,
    field_reading::Field,
    painted_scene::{Painter, SCALE},
    right_to_left_fields::{boxes, caret_x, click, places, press, rises, selected},
    right_to_left_texts::NarrowField,
    test_strings::strings_in,
};

/// The field's edges in [`Field`]'s window, 400 wide with 16 of padding.
const LEFT: Pixels = px(16.);
const RIGHT: Pixels = px(384.);

fn assert_at(x: Pixels, expected: Pixels) {
    assert!((x - expected).abs() < px(0.01), "{x} for {expected}");
}

/// A field with a chip on each side of " - ".
async fn two_chips(language: &'static str) -> Field {
    let mut field = Field::open_in(language, InputKind::Text, "").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            let chip = |name: &'static str| ChipValue { kind: name, name: name.into() };
            editor.set_chips(vec![chip("אבג"), chip("דהו")], cx);
            let pieces = [FieldPiece::Chip(0), FieldPiece::Text(" - ".into()), FieldPiece::Chip(1)];
            editor.set_pieces(&pieces, window, cx);
        })
    });
    field.base.app.settle().unwrap();
    field
}

async fn starts_at_the_right(language: &'static str, value: &str) {
    let mut field = Field::open_in(language, InputKind::Text, value).await;
    assert_at(caret_x(&mut field, 0), RIGHT);
}

#[gpui::test]
async fn a_hebrew_value_starts_at_the_right(_cx: &mut TestAppContext) {
    starts_at_the_right("he", "אבגד").await;
}

#[gpui::test]
async fn an_arabic_value_starts_at_the_right(_cx: &mut TestAppContext) {
    starts_at_the_right("ar", "ابجد").await;
}

#[gpui::test]
async fn a_latin_value_ends_at_the_right_and_reads_from_the_left(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Text, "/ab/cd").await;
    let from_left = places(&mut field, &[0, 1, 2, 3, 4, 5, 6]);
    assert!(rises(&from_left), "{from_left:?}");
    assert_at(from_left[6], RIGHT);
}

#[gpui::test]
async fn an_empty_field_starts_at_the_right(_cx: &mut TestAppContext) {
    let strings = strings_in("he");
    let hint = text!(&strings, Localizable, "Filter").into_owned();
    let mut field = Field::open_in("he", InputKind::Text, "").await;
    let editor = field.editor.clone();
    let words = hint.clone();
    field.base.input.visual.update(|_, cx| {
        editor.update(cx, |editor, cx| editor.set_words("Notes".into(), words.into(), cx))
    });
    field.base.app.settle().unwrap();
    assert_at(caret_x(&mut field, 0), RIGHT);

    // The hint in a box 100 wide.
    let painted = Painter::new().paint(|window, cx| {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
        let options = EditorOptions {
            id: "filter".into(),
            label: "Filter".into(),
            placeholder: hint.into(),
            input: InputKind::Text,
        };
        let strings = strings_in("he").into_entity(cx);
        let editor =
            cx.new(|cx| TextEditor::new(options, String::new(), strings, theme, window, cx));
        cx.new(|_| NarrowField(editor))
    });
    let letters = painted.sprites.iter().map(|sprite| sprite.bounds.right().as_f32() / SCALE);
    let right = letters.fold(0., f32::max);
    assert!((right - 100.).abs() < 2., "the hint ends at {right}");
}

#[gpui::test]
async fn the_first_chip_is_at_the_right(_cx: &mut TestAppContext) {
    let mut field = two_chips("he").await;
    let from_left = places(&mut field, &[5, 4, 3, 2, 1, 0]);
    assert!(rises(&from_left), "{from_left:?}");
    // A chip keeps its margin from the field's edge.
    assert!(RIGHT - from_left[5] < px(8.), "{from_left:?}");

    click(&mut field, (from_left[5] + from_left[4]) / 2.);
    assert_eq!(selected(&mut field), 0..1);
    click(&mut field, (from_left[1] + from_left[0]) / 2.);
    assert_eq!(selected(&mut field), 4..5);
}

#[gpui::test]
async fn a_field_changes_sides_with_the_language(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אבגד").await;
    assert!(caret_x(&mut field, 0) < RIGHT - px(100.));
    let strings = field.strings.clone();
    let locales = strings_in("he").locales().clone();
    field
        .base
        .input
        .visual
        .update(|_, cx| strings.update(cx, |strings, cx| strings.refresh(locales, cx)));
    field.base.app.settle().unwrap();
    assert_at(caret_x(&mut field, 0), RIGHT);
}

#[gpui::test]
async fn a_hebrew_value_stays_at_the_left_in_english(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "אבגד").await;
    assert_at(caret_x(&mut field, 4), LEFT);
}

/// Takes the focus from `field`.
fn blur(field: &mut Field) {
    field.base.input.visual.update(|window, cx| window.blur(cx));
    field.base.app.settle().unwrap();
}

/// Gives the focus back to `field`, whose caret is at the end, and checks that it paints the
/// caret inside itself.
fn shows_the_caret_at_the_end(field: &mut Field, end: usize) {
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| editor.focus_handle(cx).focus(window, cx));
    field.base.app.settle().unwrap();
    let x = field.painted_caret(end).left();
    assert!(x >= LEFT - px(1.) && x <= RIGHT + px(1.), "the caret is at {x}");
}

#[gpui::test]
async fn a_latin_value_too_long_for_its_field_shows_its_start(_cx: &mut TestAppContext) {
    let value = "lantern harbour ".repeat(6);
    let mut field = Field::open_in("he", InputKind::Text, &value).await;
    blur(&mut field);
    assert_at(caret_x(&mut field, 0), LEFT);
    assert!(caret_x(&mut field, 1) > LEFT);
    shows_the_caret_at_the_end(&mut field, value.len());
}

#[gpui::test]
async fn a_hebrew_value_too_long_for_its_field_shows_its_start(_cx: &mut TestAppContext) {
    let value = "אבגד ".repeat(20);
    let mut field = Field::open_in("he", InputKind::Text, &value).await;
    blur(&mut field);
    assert_at(caret_x(&mut field, 0), RIGHT);
    assert!(caret_x(&mut field, 1) < RIGHT);
    shows_the_caret_at_the_end(&mut field, value.encode_utf16().count());
}

#[gpui::test]
async fn typing_moves_the_text_away_from_the_right_edge(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Text, "").await;
    for (typed, letter) in ["א", "ב", "ג"].into_iter().enumerate() {
        let editor = field.editor.clone();
        field.base.input.visual.update(|window, cx| {
            editor.update(cx, |editor, cx| editor.replace_text_in_range(None, letter, window, cx))
        });
        field.base.app.settle().unwrap();
        assert_at(caret_x(&mut field, 0), RIGHT);
        assert!(caret_x(&mut field, typed + 1) < RIGHT);
    }
}

#[gpui::test]
async fn the_left_key_moves_to_the_next_chip(_cx: &mut TestAppContext) {
    let mut field = two_chips("he").await;
    field.place(0);
    press(&mut field, "left");
    assert_eq!(selected(&mut field), 1..1);
}

#[gpui::test]
async fn chips_wrap_from_the_right(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Text, "").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.set_chips(vec![ChipValue { kind: "name", name: "אבגדה".into() }], cx);
            let pieces = (0..12)
                .flat_map(|_| [FieldPiece::Chip(0), FieldPiece::Text(" - ".into())])
                .collect::<Vec<_>>();
            editor.set_pieces(&pieces, window, cx);
        })
    });
    field.base.app.settle().unwrap();
    // Each line's top, its first offset and the rightmost of its caret places.
    let mut lines: Vec<(Pixels, usize, Pixels)> = Vec::new();
    for offset in 0..=48 {
        let caret = boxes(&mut field, offset..offset)[0];
        match lines.last_mut() {
            Some((top, _, right)) if *top == caret.top() => *right = (*right).max(caret.left()),
            _ => lines.push((caret.top(), offset, caret.left())),
        }
    }
    assert!(lines.len() > 1, "{lines:?}");
    // A line that starts with a chip has the chip's margin on its right.
    assert!(lines.iter().all(|(_, _, right)| RIGHT - *right < px(8.)), "{lines:?}");

    field.place(0);
    press(&mut field, "down");
    let second = lines[1].1;
    assert_eq!(selected(&mut field), second..second);
}

/// Checks that each row of `value` ends at the right edge, and that a click one pixel from each
/// caret place selects that place's offset.
async fn clicks_and_selection_follow(kind: InputKind, value: &str, rows: usize) {
    let mut field = Field::open_in("he", kind, value).await;
    let editor = field.editor.clone();
    let end = field.base.input.visual.update(|_, cx| editor.read(cx).text().encode_utf16().count());
    let selection = boxes(&mut field, 0..end);
    assert_eq!(selection.len(), rows, "{selection:?}");
    for row in selection {
        assert_at(row.right(), RIGHT);
    }
    for offset in 0..=end {
        let caret = boxes(&mut field, offset..offset)[0];
        let inside = if caret.left() > RIGHT - px(1.) { px(-1.) } else { px(1.) };
        let at = point(caret.left() + inside, caret.center().y);
        field.base.input("Click in the field", |window| {
            window.visual.simulate_click(at, Modifiers::none());
        });
        assert_eq!(selected(&mut field), offset..offset);
    }
}

#[gpui::test]
async fn a_click_and_a_selection_follow_a_latin_value(_cx: &mut TestAppContext) {
    clicks_and_selection_follow(InputKind::Text, "abcd efgh", 1).await;
}

#[gpui::test]
async fn a_click_and_a_selection_follow_a_hebrew_value(_cx: &mut TestAppContext) {
    clicks_and_selection_follow(InputKind::Text, "אבגד הוזח", 1).await;
}

#[gpui::test]
async fn a_click_and_a_selection_follow_a_code_on_two_rows(_cx: &mut TestAppContext) {
    clicks_and_selection_follow(InputKind::GroupedCode, &"abcd".repeat(14), 2).await;
}

#[gpui::test]
async fn the_dots_of_a_password_start_at_the_right(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Secret, "abc").await;
    let from_left = places(&mut field, &[3, 2, 1, 0]);
    assert!(rises(&from_left), "{from_left:?}");
    assert_at(from_left[3], RIGHT);
}

#[gpui::test]
async fn the_boxes_of_a_pin_keep_their_order_at_the_right(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Digits(4), "1234").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|_, cx| {
        editor.update(cx, |editor, cx| {
            editor.set_pin_cells();
            cx.notify();
        })
    });
    field.base.app.settle().unwrap();
    let cells = [0, 1, 2, 3].map(|cell| boxes(&mut field, cell..cell)[0]);
    assert!(rises(&cells.map(|cell| cell.left())), "{cells:?}");
    assert_at(cells[3].right(), RIGHT);

    let second = cells[1].center();
    field.base.input("Click in the field", |window| {
        window.visual.simulate_click(second, Modifiers::none());
    });
    assert_eq!(selected(&mut field), 1..1);
}
