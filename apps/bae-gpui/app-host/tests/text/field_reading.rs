//! What a screen reader reads of a text field by range.

use std::{cell::OnceCell, rc::Rc};

use bae_gpui_app_test_support::{reader_field, reader_nodes, reader_text};
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use gpui::{
    accesskit::Rect, div, px, AppContext, Bounds, Context, Div, Entity, EntityInputHandler,
    Focusable, IntoElement, LayoutDirection, Modifiers, ParentElement, Pixels, Render, Styled,
    TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, painted_caret, ComponentWindow},
    right_to_left_fields::boxes,
    test_strings::strings_in,
};

/// Wider than the field, which breaks it over two lines.
const LONG_WORD: &str = "lanternlanternlanternlanternlanternlanternlanternlanternlantern";
/// One paragraph, which the field wraps over three lines or more.
const PARAGRAPH: &str = "Paper kites drift above the quiet harbour wall while the evening ferry \
    counts its lamps and the gulls settle on the long breakwater until the tide turns back";

#[gpui::test]
async fn a_field_at_the_right_reads_where_it_shows(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Text, "abcd efgh").await;
    field.base.input.scale(2.);
    field.base.app.settle().unwrap();
    field.keys("shift-left shift-left");

    let tree = field.base.input.reader_tree();
    let notes = reader_field(&tree, "Notes");
    let selection = notes.text_selection().expect("a selection");
    assert_eq!(selection.text(), "gh");
    let read = selection.bounding_boxes();
    let editor = field.editor.clone();
    let painted = field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.selection_bounds_for_range(7..9, Bounds::default(), window, cx)
        })
    });
    // The value ends at the field's right edge, 400 wide with 16 of padding.
    assert!((painted[0].right() - px(384.)).abs() < px(0.01), "{painted:?}");
    assert_boxes_match(&read, &painted);
}

#[gpui::test]
async fn an_empty_field_at_the_right_reads_its_caret_where_it_shows(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Text, "").await;
    reads_the_caret_where_it_shows(&mut field);
}

#[gpui::test]
async fn an_empty_pin_at_the_right_reads_its_caret_at_the_first_box(_cx: &mut TestAppContext) {
    let mut field = Field::open_in("he", InputKind::Digits(4), "").await;
    let editor = field.editor.clone();
    field.base.input.visual.update(|_, cx| {
        editor.update(cx, |editor, cx| {
            editor.set_pin_cells();
            cx.notify();
        })
    });
    field.base.app.settle().unwrap();
    reads_the_caret_where_it_shows(&mut field);
}

/// Checks that a screen reader reads the caret of `field`, which is empty, at the left edge of
/// what the field reports for it.
fn reads_the_caret_where_it_shows(field: &mut Field) {
    let shown = boxes(field, 0..0)[0].left();
    let tree = field.base.input.reader_tree();
    let notes = reader_field(&tree, "Notes");
    let read = notes.text_selection().expect("a caret").bounding_boxes();
    assert_eq!(read.len(), 1, "{read:?}");
    let scale = field.base.input.visual.update(|window, _| window.scale_factor());
    let expected = f64::from(shown) * f64::from(scale);
    assert!((read[0].x0 - expected).abs() < 0.01, "{} for {expected}", read[0].x0);
}

/// The boxes a screen reader reads are those the field reports, at the window's scale of 2.
fn assert_boxes_match(read: &[Rect], painted: &[Bounds<Pixels>]) {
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

/// Keeps `field`'s box at the window's left in each language, so that its edges are at the same
/// places. What is in the box is laid out from the side that the app's translation reads from.
pub(crate) fn at_the_left(field: Div) -> Div {
    let window = div().flex().flex_col().size_full();
    window.layout_direction(LayoutDirection::LeftToRight).child(field)
}

pub(crate) struct EditorWindow {
    editor: Entity<TextEditor>,
}

impl Render for EditorWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(at_the_left(div().p_4().w(px(400.)).child(self.editor.clone())), cx)
    }
}

/// A focused field alone in a window that a screen reader reads, with the caret at the end.
pub(crate) struct Field {
    pub(crate) base: ComponentWindow<EditorWindow>,
    pub(crate) editor: Entity<TextEditor>,
    /// The window's strings, whose language the field follows.
    pub(crate) strings: Entity<Strings>,
}

impl Field {
    pub(crate) async fn open(input: InputKind, value: &str) -> Self {
        Self::open_in("en-US", input, value).await
    }

    /// A field as [`Self::open`] gives it, in an app that shows `language`.
    pub(crate) async fn open_in(language: &'static str, input: InputKind, value: &str) -> Self {
        let value = value.to_owned();
        let shown = Rc::new(OnceCell::new());
        let made = shown.clone();
        let mut base = ComponentWindow::open(move |window, cx| {
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx);
            let strings = strings_in(language).into_entity(cx);
            made.set(strings.clone()).expect("the window is built once");
            let options = EditorOptions {
                id: "notes".into(),
                label: "Notes".into(),
                placeholder: "Write a note".into(),
                input,
            };
            let editor = cx.new(|cx| TextEditor::new(options, value, strings, theme, window, cx));
            editor.update(cx, |editor, _| editor.freeze_caret());
            editor.focus_handle(cx).focus(window, cx);
            EditorWindow { editor }
        })
        .await;
        let editor = base.app.cx.read(|cx| base.window.read(cx).unwrap().editor.clone());
        base.input.activate_accessibility();
        base.app.settle().unwrap();
        let strings = shown.get().expect("the window is built").clone();
        Self { base, editor, strings }
    }

    /// A field whose typed text is on lines that wrap, as in a name pattern's field, which
    /// takes chips.
    pub(crate) async fn open_wrapping(value: &str) -> Self {
        let mut field = Self::open(InputKind::Text, value).await;
        let editor = field.editor.clone();
        field.base.input.visual.update(|_, cx| {
            editor.update(cx, |editor, cx| editor.set_chips(Vec::new(), cx));
        });
        field.base.app.settle().unwrap();
        field
    }

    /// Presses each of `keys` in turn, each within a discrete input's budget.
    pub(crate) fn keys(&mut self, keys: &str) {
        for key in keys.split(' ') {
            self.base.input("a key in a field", |window| window.shortcut(key));
        }
    }

    /// Puts the caret before the character at `at`.
    pub(crate) fn place(&mut self, at: usize) {
        let editor = self.editor.clone();
        self.base.input.visual.update(|window, cx| {
            editor.update(cx, |editor, cx| editor.set_selected_text_range(at..at, window, cx))
        });
        self.base.app.settle().unwrap();
    }

    /// Where the field paints a caret before the character at `at`.
    pub(crate) fn painted_caret(&mut self, at: usize) -> Bounds<Pixels> {
        painted_caret(&mut self.base.input, &self.editor, at)
    }

    /// Whether a screen reader reads the caret as ending a line, not as starting one.
    pub(crate) fn caret_reads_at_a_line_s_end(&mut self) -> bool {
        let tree = self.base.input.reader_tree();
        let field = reader_field(&tree, "Notes");
        let caret = field.text_selection_focus().expect("the field states its caret");
        caret.is_line_end() && !caret.is_line_start()
    }

    /// The text of the whole field, read as a range.
    pub(crate) fn read(&mut self) -> String {
        let tree = self.base.input.reader_tree();
        reader_field(&tree, "Notes").document_range().text()
    }

    /// Where the selection started and where its moving end is, counted in characters.
    pub(crate) fn selection(&mut self) -> (usize, usize) {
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
    pub(crate) fn lines(&mut self) -> Vec<String> {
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
    let mut field = Field::open_wrapping(&paragraph).await;
    assert_eq!(field.read(), paragraph);
    assert_eq!(field.word_at(paragraph.find("quiet").unwrap() + 2), "quiet ");
    assert_eq!(field.word_at(paragraph.find("wall").unwrap()), "wall");
    assert_eq!(field.word_at(paragraph.find(',').unwrap()), ", ");

    let lines = field.lines();
    assert!(lines[0].len() < paragraph.len(), "the paragraph wraps: {lines:?}");
    assert_eq!(lines.concat(), paragraph);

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
            &long_word, "until ", "the ", "tide ", "turns ", "back",
        ]
    );

    // The caret at the start of the second line reads there, not at the end of the first. Home
    // goes to the start of the last line, and each Up keeps the caret at its row's start.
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
    assert_boxes_match(&read, &painted);
}

#[gpui::test]
async fn a_text_of_both_directions_reads_where_it_shows(_cx: &mut TestAppContext) {
    let mut field = Field::open(InputKind::Text, "ab אבג cd").await;
    field.base.input.scale(2.);
    field.base.app.settle().unwrap();
    assert_eq!(field.read(), "ab אבג cd");

    let tree = field.base.input.reader_tree();
    let notes = reader_field(&tree, "Notes");
    let at = |index| notes.text_position_from_global_usv_index(index).expect("a place");
    let mut word = at(3).to_degenerate_range();
    word.set_end(at(6));
    assert_eq!(word.text(), "אבג");
    let read = word.bounding_boxes();
    let editor = field.editor.clone();
    let painted = field.base.input.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.selection_bounds_for_range(3..6, Bounds::default(), window, cx)
        })
    });
    assert_boxes_match(&read, &painted);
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
    let mut field = Field::open(InputKind::Text, "").await;
    assert_eq!(field.read(), "");
    assert_eq!(field.selection(), (0, 0));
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

#[gpui::test]
async fn home_and_end_stay_on_the_caret_s_line_of_a_wrapped_paragraph(_cx: &mut TestAppContext) {
    let mut field = Field::open_wrapping(PARAGRAPH).await;
    let lines = field.lines();
    assert!(lines.len() >= 3, "the paragraph wraps twice: {lines:?}");
    let start = lines[0].len();
    let end = start + lines[1].len();
    let middle = start + 5;
    field.place(middle);
    let second_line = field.painted_caret(middle).top();

    field.keys("home");
    assert_eq!(field.selection(), (start, start));
    // The place where the text wraps ends the second line and starts the third. End leaves the
    // caret on the second, where it stays.
    field.keys("end end");
    assert_eq!(field.selection(), (end, end));
    assert_eq!(field.painted_caret(end).top(), second_line);
    assert!(field.caret_reads_at_a_line_s_end());
    field.keys("home");
    assert_eq!(field.selection(), (start, start));

    field.place(middle);
    field.keys("shift-home");
    assert_eq!(field.selection(), (middle, start));
    field.place(middle);
    field.keys("shift-end");
    assert_eq!(field.selection(), (middle, end));
}

#[gpui::test]
async fn a_caret_at_a_wrapped_line_s_end_moves_from_that_line(_cx: &mut TestAppContext) {
    let mut field = Field::open_wrapping(PARAGRAPH).await;
    let lines = field.lines();
    let end = lines[0].len() + lines[1].len();
    field.place(lines[0].len() + 5);
    let second_line = field.painted_caret(lines[0].len() + 5).top();

    field.keys("end up");
    let (_, above) = field.selection();
    assert!(field.painted_caret(above).top() < second_line, "Up leaves the second line");

    // A click where the second line ends puts the caret there too.
    field.keys("down end");
    let at_end = field.painted_caret(end);
    field.place(0);
    field.base.input("a click in a field", |window| {
        window.visual.simulate_click(at_end.center(), Modifiers::none())
    });
    assert_eq!(field.selection(), (end, end));
    assert_eq!(field.painted_caret(end).top(), second_line);
    assert!(field.caret_reads_at_a_line_s_end());
}

#[gpui::test]
async fn end_among_spaces_past_a_wrapped_line_does_not_scroll_the_field(_cx: &mut TestAppContext) {
    // The spaces where a line wraps hang past it, here far past the field's edge.
    let start = format!("Paper kites{}", " ".repeat(120));
    let mut field = Field::open_wrapping(&format!("{start}drift")).await;
    assert_eq!(field.lines(), [start.as_str(), "drift"]);
    field.place(0);
    let inside = field.painted_caret(6);

    field.keys("end");
    assert_eq!(field.selection(), (start.len(), start.len()));
    assert_eq!(field.painted_caret(start.len()).top(), inside.top());
    assert_eq!(field.painted_caret(6), inside);
}

#[gpui::test]
async fn ctrl_home_and_ctrl_end_go_to_the_whole_text_s_ends(_cx: &mut TestAppContext) {
    let mut field = Field::open_wrapping(PARAGRAPH).await;
    // A place on a line that is neither the first nor the last.
    let (middle, end) = (100, PARAGRAPH.len());
    field.place(middle);
    field.keys("ctrl-home");
    assert_eq!(field.selection(), (0, 0));
    field.keys("ctrl-end");
    assert_eq!(field.selection(), (end, end));
    field.place(middle);
    field.keys("ctrl-shift-home");
    assert_eq!(field.selection(), (middle, 0));
    field.place(middle);
    field.keys("ctrl-shift-end");
    assert_eq!(field.selection(), (middle, end));
}
