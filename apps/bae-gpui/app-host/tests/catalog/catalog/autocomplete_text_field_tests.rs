use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use bae_gpui_bae_kit::theme::{AccentChoice, GpuiTheme, GpuiWindowTheme, ThemeOpacity};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_form_fields::{
    AutocompleteTextField, EditorEvent, EditorOptions, InputKind, TextEditor,
};
use gpui::{
    accesskit::ActionData, div, prelude::FluentBuilder, px, AccessibleAction, App, AppContext,
    Context, Entity, EntityInputHandler, FocusHandle, Focusable, IntoElement, ParentElement,
    Render, Styled, TestAppContext, Window, WindowAppearance,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    painted_scene::Painter,
};

fn album_field(
    value: &str,
    suggestions: &[&str],
    theme: Entity<GpuiWindowTheme>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<AutocompleteTextField> {
    let strings = crate::test_strings::english().into_entity(cx);
    let options = EditorOptions {
        id: "album".into(),
        label: "Album Title".into(),
        placeholder: "Album Title".into(),
        input: InputKind::Text,
    };
    let value = value.to_owned();
    let suggestions = suggestions.iter().map(|suggestion| (*suggestion).to_owned()).collect();
    cx.new(|cx| {
        let mut field = AutocompleteTextField::new(options, value, strings, theme, window, cx);
        field.set_suggestions(suggestions);
        field
    })
}

struct FieldWindow {
    root: FocusHandle,
    field: Entity<AutocompleteTextField>,
    endings: Rc<Cell<usize>>,
    /// The text the field's owner read after each edit the field told it of.
    told: Rc<RefCell<Vec<String>>>,
}

impl Render for FieldWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let editor = self.field.read(cx).editor().clone();
        ViewWorkCounter::root(
            focus::window_root(div().p_4().w(px(280.)), &self.root).child(editor),
            cx,
        )
    }
}

/// What these tests do with the album field's window.
trait FieldTests {
    async fn with_field(value: &'static str, suggestions: &'static [&'static str]) -> Self;
    fn editor(&self) -> Entity<TextEditor>;
    /// Focus the field and give it `text` at once, as the input method commits it.
    fn complete(&mut self, text: &str);
    /// Focus the field and type `text` a key at a time.
    fn focus_and_type(&mut self, text: &str);
    /// The field's text and its selection in UTF-16 units.
    fn contents(&self) -> (String, std::ops::Range<usize>);
    /// The text the field last told its owner.
    fn told(&self) -> String;
    fn focused(&self) -> bool;
}

impl FieldTests for ComponentWindow<FieldWindow> {
    async fn with_field(value: &'static str, suggestions: &'static [&'static str]) -> Self {
        Self::open(move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
            let field = album_field(value, suggestions, theme, window, cx);
            let endings = Rc::new(Cell::new(0));
            let counted = endings.clone();
            let told = Rc::new(RefCell::new(Vec::new()));
            let records = told.clone();
            cx.subscribe(&field, move |_, field, event, cx| match event {
                EditorEvent::Blurred => counted.set(counted.get() + 1),
                EditorEvent::Edited { .. } => {
                    let text = field.read(cx).editor().read(cx).text().to_owned();
                    records.borrow_mut().push(text);
                }
                EditorEvent::Submitted | EditorEvent::Escaped => {}
            })
            .detach();
            FieldWindow { root, field, endings, told }
        })
        .await
    }

    fn editor(&self) -> Entity<TextEditor> {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().field.read(cx).editor().clone())
    }

    fn complete(&mut self, text: &str) {
        self.input("Focus the album field", |window| window.click("album"));
        let editor = self.editor();
        self.update("Type into the album field", move |_, window, cx| {
            editor.update(cx, |editor, cx| editor.replace_text_in_range(None, text, window, cx));
        });
    }

    fn focus_and_type(&mut self, text: &str) {
        self.input("Focus the album field", |window| window.click("album"));
        self.type_keys("Type a character", text);
    }

    fn contents(&self) -> (String, std::ops::Range<usize>) {
        let editor = self.editor();
        let window = self.window;
        self.app
            .cx
            .update(|cx| {
                window.update(cx, |_, window, cx| {
                    editor.update(cx, |editor, cx| {
                        let selection = editor.selected_text_range(false, window, cx);
                        (editor.text().to_owned(), selection.expect("the field is on").range)
                    })
                })
            })
            .unwrap()
    }

    fn told(&self) -> String {
        let told = self.app.cx.read(|cx| self.window.read(cx).unwrap().told.clone());
        let last = told.borrow().last().cloned();
        last.expect("the field told its owner of an edit")
    }

    fn focused(&self) -> bool {
        let editor = self.editor();
        let window = self.window;
        self.app
            .cx
            .update(|cx| {
                window.update(cx, |_, window, cx| editor.focus_handle(cx).is_focused(window))
            })
            .unwrap()
    }
}

#[gpui::test]
async fn ascii_completion_selects_suffix(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &["abcd"]).await;
    fixture.complete("ab");
    assert_eq!(fixture.contents(), ("abcd".to_owned(), 2..4));
    fixture.finish();
}

#[gpui::test]
async fn a_value_a_screen_reader_sets_is_not_completed(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &["abcd"]).await;
    fixture.input.activate_accessibility();
    fixture.app.settle().unwrap();
    fixture.input("Set the album's value", |window| {
        let value = Some(ActionData::Value("ab".into()));
        window.screen_reader_action("TextInput", "Album Title", AccessibleAction::SetValue, value);
    });
    assert_eq!(fixture.contents(), ("ab".to_owned(), 2..2));
    assert_eq!(fixture.told(), "ab");
    fixture.finish();
}

#[gpui::test]
async fn utf16_shorter_completion_does_not_crash(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &["\u{1EAD}x"]).await;
    fixture.complete("a\u{0323}\u{0302}");
    assert_eq!(fixture.contents(), ("\u{1EAD}x".to_owned(), 2..2));
    fixture.finish();
}

#[gpui::test]
async fn deleting_part_of_a_completion_completes_nothing(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &["abcde"]).await;
    fixture.focus_and_type("ab");
    assert_eq!(fixture.contents(), ("abcde".to_owned(), 2..5));
    fixture.input("Move to the end of the field", |window| window.shortcut("end"));
    fixture.input("Delete the last letter", |window| window.shortcut("backspace"));
    assert_eq!(fixture.contents(), ("abcd".to_owned(), 4..4));
    assert_eq!(fixture.told(), "abcd");
    fixture.input("Delete the next letter", |window| window.shortcut("backspace"));
    fixture.type_keys("Type the next letter", "d");
    assert_eq!(fixture.contents(), ("abcde".to_owned(), 4..5));
    assert_eq!(fixture.told(), "abcde");
    fixture.finish();
}

#[gpui::test]
async fn typing_over_a_completion_completes_again(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &["abcd"]).await;
    fixture.focus_and_type("abc");
    assert_eq!(fixture.contents(), ("abcd".to_owned(), 3..4));
    fixture.finish();
}

#[gpui::test]
async fn undoing_a_deletion_completes_nothing(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("abc", &["abcd"]).await;
    fixture.input("Focus the album field", |window| window.click("album"));
    fixture.input("Move to the end of the field", |window| window.shortcut("end"));
    fixture.input("Delete the last letter", |window| window.shortcut("backspace"));
    assert_eq!(fixture.contents(), ("ab".to_owned(), 2..2));
    fixture.input("Undo the deletion", |window| window.shortcut("ctrl-z"));
    assert_eq!(fixture.contents(), ("abc".to_owned(), 3..3));
    assert_eq!(fixture.told(), "abc");
    fixture.input("Redo the deletion", |window| window.shortcut("ctrl-shift-z"));
    assert_eq!(fixture.contents(), ("ab".to_owned(), 2..2));
    assert_eq!(fixture.told(), "ab");
    fixture.finish();
}

#[gpui::test]
async fn undoing_a_completed_word_empties_the_field(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &["abcd"]).await;
    fixture.focus_and_type("ab");
    assert_eq!(fixture.contents(), ("abcd".to_owned(), 2..4));
    fixture.input("Undo the typing", |window| window.shortcut("ctrl-z"));
    assert_eq!(fixture.contents().0, "");
    assert_eq!(fixture.told(), "");
    fixture.input("Redo the typing", |window| window.shortcut("ctrl-shift-z"));
    assert_eq!(fixture.contents().0, "abcd");
    assert_eq!(fixture.told(), "abcd");
    fixture.finish();
}

#[gpui::test]
async fn redoing_typed_text_completes_nothing(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("", &[]).await;
    fixture.focus_and_type("ab");
    fixture.input("Undo the typing", |window| window.shortcut("ctrl-z"));
    assert_eq!(fixture.contents().0, "");
    assert_eq!(fixture.told(), "");
    fixture.update("A suggestion arrives", |view, _, cx| {
        view.field.update(cx, |field, _| field.set_suggestions(vec!["abcd".to_owned()]));
    });
    fixture.input("Redo the typing", |window| window.shortcut("ctrl-shift-z"));
    assert_eq!(fixture.contents(), ("ab".to_owned(), 2..2));
    assert_eq!(fixture.told(), "ab");
    fixture.finish();
}

#[test]
fn utf16_shorter_completion_range_falls_back_to_inserted_end() {
    let range = AutocompleteTextField::completion_selection_range("a\u{0323}\u{0302}", "\u{1EAD}x");

    assert_eq!(range, 2..2);
}

struct DimmedField {
    field: Entity<AutocompleteTextField>,
    dimmed: bool,
}

impl Render for DimmedField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .p_4()
            .w(px(232.))
            .when(self.dimmed, |view| view.opacity(ThemeOpacity::OFF))
            .child(self.field.read(cx).editor().clone())
    }
}

#[test]
fn off_dims_as_a_whole() {
    let mut painter = Painter::new();
    let mut paint = |off: bool| {
        painter.paint(move |window, cx| {
            let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
            let theme = GpuiWindowTheme::fixed(theme, cx);
            let field = album_field("Low Tide Hours", &[], theme, window, cx);
            let editor = field.read(cx).editor().clone();
            editor.update(cx, |editor, cx| editor.set_enabled(!off, window, cx));
            cx.new(|_| DimmedField { field, dimmed: !off })
        })
    };
    let off = paint(true);
    let dimmed = paint(false);

    assert!(!off.sprites.is_empty());
    assert_eq!(off, dimmed);
}

#[gpui::test]
async fn turning_off_ends_the_editing(_cx: &mut TestAppContext) {
    let mut fixture = ComponentWindow::with_field("Low Tide Hours", &[]).await;
    fixture.input("Focus the album field", |window| window.click("album"));
    let editor = fixture.editor();
    fixture.update("Turn the album field off", move |_, window, cx| {
        editor.update(cx, |editor, cx| editor.set_enabled(false, window, cx));
    });
    assert!(!fixture.focused());
    assert_eq!(fixture.app.cx.read(|cx| fixture.window.read(cx).unwrap().endings.get()), 1);

    let editor = fixture.editor();
    fixture.update("Ask the field that is off to take the keyboard", move |_, window, cx| {
        editor.update(cx, |editor, cx| editor.focus_and_select(window, cx));
    });
    assert!(!fixture.focused());
    fixture.finish();
}
