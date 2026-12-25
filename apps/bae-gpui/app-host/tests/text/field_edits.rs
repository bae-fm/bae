//! What a text field does with a screen reader's requests to move its caret, select a range and
//! set its value.

use bae_gpui_app_test_support::{reader_field, reader_selection, reader_text};
use bae_gpui_form_fields::InputKind;
use gpui::{
    accesskit::ActionData, AccessibleAction, EntityInputHandler, Focusable, TestAppContext,
};

use crate::field_reading::Field;

/// Asks the field to select from the character `anchor` to the character `focus`.
fn ask_to_select(field: &mut Field, anchor: usize, focus: usize) {
    let selection = reader_selection(&field.base.input.reader_tree(), "Notes", anchor, focus);
    field.ask(AccessibleAction::SetTextSelection, ActionData::SetTextSelection(selection));
}

/// Asks the field to take `value`.
fn ask_to_set(field: &mut Field, value: &str) {
    field.ask(AccessibleAction::SetValue, ActionData::Value(value.into()));
}

impl Field {
    fn ask(&mut self, action: AccessibleAction, data: ActionData) {
        self.base.input.screen_reader_action("TextInput", "Notes", action, Some(data));
        self.base.app.settle().unwrap();
    }

    fn set_enabled(&mut self, enabled: bool) {
        let editor = self.editor.clone();
        self.base.input.visual.update(|window, cx| {
            editor.update(cx, |editor, cx| editor.set_enabled(enabled, window, cx));
        });
        self.base.app.settle().unwrap();
    }

    fn blur(&mut self) {
        self.base.input.visual.update(|window, cx| window.blur(cx));
        self.base.app.settle().unwrap();
    }

    fn focused(&mut self) -> bool {
        let editor = self.editor.clone();
        self.base.input.visual.update(|window, cx| editor.focus_handle(cx).is_focused(window))
    }

    fn text(&mut self) -> String {
        let editor = self.editor.clone();
        self.base.input.visual.update(|_, cx| editor.read(cx).text().to_owned())
    }

    /// Composes `text` as an input method does.
    fn compose(&mut self, text: &str) {
        let editor = self.editor.clone();
        self.base.input.visual.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.replace_and_mark_text_in_range(None, text, None, window, cx)
            })
        });
        self.base.app.settle().unwrap();
    }

    fn composing(&mut self) -> bool {
        let editor = self.editor.clone();
        self.base.input.visual.update(|window, cx| {
            editor.update(cx, |editor, cx| editor.marked_text_range(window, cx).is_some())
        })
    }

    /// The text that the field reads as selected.
    fn selected(&mut self) -> String {
        let tree = self.base.input.reader_tree();
        let notes = reader_field(&tree, "Notes");
        let anchor = notes.text_selection_anchor().expect("the field states its caret");
        let focus = notes.text_selection_focus().expect("the field states its caret");
        if anchor.to_global_usv_index() <= focus.to_global_usv_index() {
            reader_text(anchor, focus)
        } else {
            reader_text(focus, anchor)
        }
    }
}

#[gpui::test]
async fn a_screen_reader_moves_the_caret(_cx: &mut TestAppContext) {
    let value = "Paper kites drift above the quiet harbour wall until the tide turns back";
    let mut field = Field::open(InputKind::Text, value).await;
    let editor = field.editor.clone();
    // With chips, as in a name pattern's field, typed text is on lines that wrap.
    field.base.input.visual.update(|_, cx| {
        editor.update(cx, |editor, cx| editor.set_chips(Vec::new(), cx));
    });
    field.base.app.settle().unwrap();
    let first = field.lines()[0].chars().count();
    assert!(first < value.len(), "the value wraps");

    ask_to_select(&mut field, 6, 6);
    assert_eq!(field.selection(), (6, 6));
    let second = first + 3;
    ask_to_select(&mut field, second, second);
    assert_eq!(field.selection(), (second, second));
    field.base.input.type_text("!");
    field.base.app.settle().unwrap();
    let typed = format!("{}!{}", &value[..second], &value[second..]);
    assert_eq!(field.read(), typed);
}

#[gpui::test]
async fn a_screen_reader_selects_a_range(_cx: &mut TestAppContext) {
    let value = format!("Paper kites {}lantern", "tide ".repeat(70));
    let mut field = Field::open(InputKind::Text, &value).await;

    ask_to_select(&mut field, 6, 11);
    assert_eq!(field.selection(), (6, 11));
    assert_eq!(field.selected(), "kites");

    // A line longer than 255 characters is two runs.
    ask_to_select(&mut field, 200, 300);
    assert_eq!(field.selection(), (200, 300));
    assert_eq!(field.selected(), value[200..300]);

    // The anchor stays where it was asked for, past the focus.
    ask_to_select(&mut field, 11, 6);
    assert_eq!(field.selection(), (11, 6));
}

#[gpui::test]
async fn a_new_value_is_one_edit_that_undo_takes_back(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Paper ").await;
    field.base.input.type_text("kites");
    field.base.app.settle().unwrap();

    ask_to_set(&mut field, "Harbour lights");
    assert_eq!(field.read(), "Harbour lights");
    field.keys("ctrl-z");
    assert_eq!(field.read(), "Paper kites");
    field.keys("ctrl-z");
    assert_eq!(field.read(), "Paper ");
}

#[gpui::test]
async fn a_new_value_follows_the_fields_kind(_cx: &mut TestAppContext) {
    let mut digits = Field::open(InputKind::Digits(4), "12").await;
    ask_to_set(&mut digits, "3a4 5b67");
    assert_eq!(digits.text(), "3456");
    ask_to_set(&mut digits, "");
    assert_eq!(digits.text(), "");

    let mut password = Field::open(InputKind::Secret, "tide").await;
    password.base.input.screen_reader_action(
        "PasswordInput",
        "Notes",
        AccessibleAction::SetValue,
        Some(ActionData::Value("harbour".into())),
    );
    password.base.app.settle().unwrap();
    assert_eq!(password.text(), "harbour");
    password.keys("ctrl-z");
    assert_eq!(password.text(), "harbour");
}

#[gpui::test]
async fn a_field_takes_the_focus_with_a_request(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Paper kites").await;
    field.blur();
    assert!(!field.focused());
    ask_to_select(&mut field, 0, 5);
    assert!(field.focused());
    assert_eq!(field.selected(), "Paper");

    field.blur();
    ask_to_set(&mut field, "Harbour");
    assert!(field.focused());
    assert_eq!(field.text(), "Harbour");
}

#[gpui::test]
async fn a_disabled_field_ignores_requests(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Paper kites").await;
    field.set_enabled(false);
    ask_to_select(&mut field, 0, 5);
    ask_to_set(&mut field, "Harbour");
    assert!(!field.focused());
    assert_eq!(field.text(), "Paper kites");
    field.set_enabled(true);
    assert_eq!(field.selection(), (11, 11));
}

#[gpui::test]
async fn a_field_keeps_a_text_being_composed(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Paper ").await;
    field.compose("か");
    let composed = field.selection();
    ask_to_select(&mut field, 0, 5);
    assert_eq!(field.selection(), composed);
    assert!(field.composing());

    ask_to_set(&mut field, "Harbour");
    assert!(!field.composing());
    assert_eq!(field.read(), "Harbour");
}

#[gpui::test]
async fn a_request_for_an_older_text_does_nothing(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Paper kites").await;
    let selection = reader_selection(&field.base.input.reader_tree(), "Notes", 6, 11);
    let request = field.base.input.action_request(
        "TextInput",
        "Notes",
        AccessibleAction::SetTextSelection,
        Some(ActionData::SetTextSelection(selection)),
    );
    let editor = field.editor.clone();
    // The request arrives before the field draws its new text.
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| editor.set_text("Reeds".into(), window, cx));
        window.handle_test_accessibility_action(request, cx);
    });
    field.base.app.settle().unwrap();
    assert_eq!(field.selection(), (5, 5));
}
