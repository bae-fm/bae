//! What a screen reader reads of a text field by range.

use bae_gpui_app_test_support::{reader_field, reader_nodes, reader_text};
use bae_gpui_bae_kit::theme::{AccentChoice, GpuiWindowTheme};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use gpui::{
    div, px, AppContext, Bounds, Context, Entity, EntityInputHandler, Focusable, IntoElement,
    ParentElement, Render, Styled, TestAppContext, Window,
};

use crate::component_window::{dark_theme, ComponentWindow};

/// Wider than the field, which breaks it over two lines.
const LONG_WORD: &str = "lanternlanternlanternlanternlanternlanternlanternlanternlantern";

struct EditorWindow {
    editor: Entity<TextEditor>,
}

impl Render for EditorWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().p_4().w(px(400.)).child(self.editor.clone()), cx)
    }
}

/// A focused field alone in a window that a screen reader reads, with the caret at the end.
struct Field {
    base: ComponentWindow<EditorWindow>,
    editor: Entity<TextEditor>,
}

impl Field {
    async fn open(input: InputKind, value: &str) -> Self {
        let value = value.to_owned();
        let mut base = ComponentWindow::open(move |window, cx| {
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
            let options = EditorOptions {
                id: "notes".into(),
                label: "Notes".into(),
                placeholder: "Write a note".into(),
                input,
            };
            let editor = cx.new(|cx| TextEditor::new(options, value, theme, window, cx));
            editor.update(cx, |editor, _| editor.freeze_caret());
            editor.focus_handle(cx).focus(window, cx);
            EditorWindow { editor }
        })
        .await;
        let editor = base.app.cx.read(|cx| base.window.read(cx).unwrap().editor.clone());
        base.input.activate_accessibility();
        base.app.settle().unwrap();
        Self { base, editor }
    }

    fn keys(&mut self, keys: &str) {
        self.base.input.shortcut(keys);
        self.base.app.settle().unwrap();
    }

    /// The text of the whole field, read as a range.
    fn read(&mut self) -> String {
        let tree = self.base.input.reader_tree();
        reader_field(&tree, "Notes").document_range().text()
    }

    /// Where the selection started and where its moving end is, counted in characters.
    fn selection(&mut self) -> (usize, usize) {
        let tree = self.base.input.reader_tree();
        let field = reader_field(&tree, "Notes");
        let anchor = field.text_selection_anchor().expect("the field states its caret");
        let focus = field.text_selection_focus().expect("the field states its caret");
        (anchor.to_global_usv_index(), focus.to_global_usv_index())
    }

    /// What a screen reader reads as the word at the character `index`.
    fn word_at(&mut self, index: usize) -> String {
        let tree = self.base.input.reader_tree();
        let field = reader_field(&tree, "Notes");
        let at = field.text_position_from_global_usv_index(index).expect("a place in the text");
        let start = if at.is_word_start() { at } else { at.backward_to_word_start() };
        reader_text(start, start.forward_to_word_end())
    }

    /// Each line, as a screen reader moves through them.
    fn lines(&mut self) -> Vec<String> {
        let tree = self.base.input.reader_tree();
        let notes = reader_field(&tree, "Notes");
        let mut start = notes.document_start();
        let mut lines = Vec::new();
        loop {
            let end = start.forward_to_line_end();
            lines.push(reader_text(start, end));
            if end.is_document_end() {
                return lines;
            }
            start = start.forward_to_line_start();
        }
    }
}

#[gpui::test]
async fn a_wrapped_value_reads_by_word_and_by_line(_cx: &mut TestAppContext) {
    let paragraph = format!(
        "Paper kites drift above the quiet harbour wall, {LONG_WORD} until the tide turns back"
    );
    let text = format!("{paragraph}\nSecond shelf");
    let mut field = Field::open(InputKind::Multiline, &text).await;
    assert_eq!(field.read(), text);
    assert_eq!(field.word_at(text.find("quiet").unwrap() + 2), "quiet ");
    assert_eq!(field.word_at(text.find("wall").unwrap()), "wall");
    assert_eq!(field.word_at(text.find(',').unwrap()), ", ");

    let lines = field.lines();
    assert!(lines[0].len() < paragraph.len(), "the paragraph wraps: {lines:?}");
    assert_eq!(lines.concat(), text);

    let tree = field.base.input.reader_tree();
    let notes = reader_field(&tree, "Notes");
    let mut start = notes.document_start();
    let mut words = Vec::new();
    while !start.is_document_end() {
        let next = start.forward_to_word_start();
        words.push(reader_text(start, next));
        start = next;
    }
    let long_word = format!("{LONG_WORD} ");
    assert_eq!(
        words,
        [
            "Paper ", "kites ", "drift ", "above ", "the ", "quiet ", "harbour ", "wall", ", ",
            &long_word, "until ", "the ", "tide ", "turns ", "back\n", "Second ", "shelf",
        ]
    );

    // The caret at the start of the second line reads there, not at the end of the first. Home
    // goes to the start of the last paragraph, and each Up keeps the caret at its row's start.
    field.keys("home");
    for _ in 2..lines.len() {
        field.keys("up");
    }
    assert_eq!(field.selection().1, lines[0].chars().count());
    let tree = field.base.input.reader_tree();
    let notes = reader_field(&tree, "Notes");
    let caret = notes.text_selection_focus().expect("a caret");
    assert!(caret.is_line_start(), "the caret is on the second line");
}

#[gpui::test]
async fn the_caret_and_the_selection_read_where_the_field_shows_them(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Harbour lights").await;
    field.base.input.scale(2.);
    field.base.app.settle().unwrap();
    assert_eq!(field.selection(), (14, 14));
    field.keys("left left");
    assert_eq!(field.selection(), (12, 12));
    field.keys("home right right right");
    assert_eq!(field.selection(), (3, 3));
    field.keys("shift-right shift-right shift-right");
    assert_eq!(field.selection(), (3, 6));
    field.keys("shift-left");
    assert_eq!(field.selection(), (3, 5));
    field.keys("end shift-left shift-left");
    assert_eq!(field.selection(), (14, 12));

    let tree = field.base.input.reader_tree();
    let notes = reader_field(&tree, "Notes");
    let selection = notes.text_selection().expect("a selection");
    assert_eq!(selection.text(), "ts");
    let read = selection.bounding_boxes();
    let editor = field.editor.clone();
    let painted = field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.selection_bounds_for_range(12..14, Bounds::default(), window, cx)
        })
    });
    assert_eq!(read.len(), painted.len(), "{read:?} for {painted:?}");
    for (read, painted) in read.iter().zip(painted) {
        let painted = painted.scale(2.);
        let edges = [
            (read.x0, painted.left()),
            (read.y0, painted.top()),
            (read.x1, painted.right()),
            (read.y1, painted.bottom()),
        ];
        for (read, painted) in edges {
            assert!((read - f64::from(painted)).abs() < 0.01, "{read} for {painted:?}");
        }
    }
}

#[gpui::test]
async fn a_text_longer_than_one_run_reads_whole(_cx: &mut TestAppContext) {
    let start = "reed ".repeat(60);
    let text = format!("{start}lantern {}", "tide ".repeat(59));
    let mut field = Field::open(InputKind::Text, &text).await;
    assert_eq!(field.read(), text);
    assert_eq!(field.lines(), std::slice::from_ref(&text));
    assert_eq!(field.word_at(start.len() + 2), "lantern ");
    assert_eq!(field.selection(), (text.len(), text.len()));
}

#[gpui::test]
async fn an_empty_field_has_a_caret_to_read(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Multiline, "").await;
    assert_eq!(field.read(), "");
    assert_eq!(field.selection(), (0, 0));

    // The line after a last line break is empty too.
    field.base.input.type_text("Kites");
    field.keys("enter");
    assert_eq!(field.lines(), ["Kites\n", ""]);
    assert_eq!(field.selection(), (6, 6));
}

#[gpui::test]
async fn a_password_reads_as_its_dots(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Secret, "tide-pool 9").await;
    assert_eq!(field.read(), "•".repeat(11));
    let tree = field.base.input.reader_tree();
    for node in reader_nodes(&tree) {
        for words in [node.label(), node.value()].into_iter().flatten() {
            assert!(!words.contains("tide") && !words.contains("pool"), "{words}");
        }
    }
    assert_eq!(field.selection(), (11, 11));
    field.keys("home");
    assert_eq!(field.selection(), (0, 0));
    field.keys("right");
    assert_eq!(field.selection(), (1, 1));
}

#[gpui::test]
async fn a_text_being_composed_is_read(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "Paper ").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.replace_and_mark_text_in_range(None, "か", None, window, cx)
        })
    });
    field.base.app.settle().unwrap();
    assert_eq!(field.read(), "Paper か");
    let tree = field.base.input.reader_tree();
    assert_eq!(reader_field(&tree, "Notes").value().as_deref(), Some("Paper か"));
}
