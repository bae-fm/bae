use std::{cell::RefCell, collections::VecDeque, ops::Range, rc::Rc};

use async_channel::{Receiver, Sender};
use bae_gpui_app_test_support::{reader_field, reader_selection, reader_text, HarnessWindow};
use bae_gpui_bae_kit::theme::{AccentChoice, GpuiTheme, GpuiThemeTextStyle, GpuiWindowTheme};
use bae_gpui_bae_kit_views::{shot_elements::Role, view_work_counter::ViewWorkCounter};
use bae_gpui_components::SaveNameField;
use bae_gpui_form_fields::{ChipValue, FieldPiece, TextEditor};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    accesskit::ActionData, div, AccessibleAction, AppContext, Bounds, ClipboardItem, Context,
    Entity, EntityInputHandler, Focusable, IntoElement, Modifiers, MouseButton, ParentElement,
    Pixels, Render, Styled, TestAppContext, Window,
};

use bae_gpui_app_host::component_window::{dark_theme, painted_caret};

use crate::stage::theme;

const TRACK_NUMBER: usize = 0;
const TITLE: usize = 1;
const ARTIST: usize = 2;

/// The root of the window, which counts the window's draws.
struct Root {
    field: Entity<SaveNameField>,
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(div().size_full().child(self.field.clone()), cx)
    }
}

/// A name pattern's field alone in a window, with each pattern it sends.
struct Bench {
    window: HarnessWindow,
    field: Entity<SaveNameField>,
    stored: Rc<RefCell<Vec<Vec<FieldPiece>>>>,
    /// What the next writes wait for before they answer.
    held: Rc<RefCell<VecDeque<Receiver<()>>>>,
    counter: ViewWorkCounter,
}

fn chip(index: usize) -> FieldPiece {
    FieldPiece::Chip(index)
}

fn text(words: &str) -> FieldPiece {
    FieldPiece::Text(words.into())
}

/// The track number and the title with a space between them.
fn default_pieces() -> Vec<FieldPiece> {
    vec![chip(TRACK_NUMBER), text(" "), chip(TITLE)]
}

fn with(
    mut pieces: Vec<FieldPiece>,
    added: impl IntoIterator<Item = FieldPiece>,
) -> Vec<FieldPiece> {
    pieces.extend(added);
    pieces
}

impl Bench {
    fn open(cx: &mut TestAppContext, pieces: Vec<FieldPiece>) -> Self {
        Self::open_in(cx, theme(), pieces)
    }

    fn open_in(cx: &mut TestAppContext, theme: GpuiTheme, pieces: Vec<FieldPiece>) -> Self {
        let stored = Rc::new(RefCell::new(Vec::new()));
        let held: Rc<RefCell<VecDeque<Receiver<()>>>> = Rc::default();
        let (sent, holds) = (stored.clone(), held.clone());
        let values = [("trackNumber", "Track №"), ("title", "Title"), ("artist", "Artist")]
            .map(|(kind, name)| ChipValue { kind, name: name.into() })
            .to_vec();
        let counter = cx.update(ViewWorkCounter::install);
        let window = cx.add_window(|window, cx| {
            let theme = GpuiWindowTheme::fixed(theme, cx);
            let save = move |pieces, cx: &mut gpui::App| {
                sent.borrow_mut().push(pieces);
                let hold = holds.borrow_mut().pop_front();
                cx.spawn(async move |_| {
                    if let Some(hold) = hold {
                        // A closed channel answers as a sent value does.
                        let _closed = hold.recv().await;
                    }
                })
            };
            let field = cx.new(|cx| {
                let label = "File name".into();
                let strings = cx.new(|_| crate::test_strings::english());
                SaveNameField::new("name", label, values, pieces, strings, theme, save, window, cx)
            });
            Root { field }
        });
        let field = window
            .root(cx)
            .expect("the window has its root")
            .read_with(cx, |root, _| root.field.clone());
        let mut window = HarnessWindow::new(window.into(), cx);
        window.set_viewport();
        cx.run_until_parked();
        Self { window, field, stored, held, counter }
    }

    /// Send the person's input and hold the work it causes to a discrete input's budget.
    fn counted(&mut self, label: &'static str, input: impl FnOnce(&mut HarnessWindow)) {
        self.counter.take();
        input(&mut self.window);
        self.window.visual.run_until_parked();
        let work = self.counter.take();
        WorkBudget::discrete(label).check(&work).unwrap_or_else(|error| panic!("{error}"));
    }

    fn hold_next_write(&self) -> Sender<()> {
        let (release, hold) = async_channel::bounded(1);
        self.held.borrow_mut().push_back(hold);
        release
    }

    /// The field being typed in, with the caret at the end.
    fn edit(&mut self) {
        let field = self.field.clone();
        self.window.visual.update(|window, cx| {
            let focus = field.read(cx).editor().focus_handle(cx);
            focus.focus(window, cx);
        });
        self.window.shortcut("end");
    }

    fn leave(&mut self) {
        self.window.visual.update(|window, cx| window.blur(cx));
        self.window.visual.run_until_parked();
    }

    fn pieces(&mut self) -> Vec<FieldPiece> {
        let field = self.field.clone();
        self.window.visual.update(|_, cx| field.read(cx).editor().read(cx).pieces())
    }

    fn update_stored(&mut self, pieces: Vec<FieldPiece>) {
        let field = self.field.clone();
        self.window.visual.update(|window, cx| {
            field.update(cx, |field, cx| field.update_stored(pieces, window, cx))
        });
        self.window.visual.run_until_parked();
    }

    fn last_stored(&self) -> Vec<FieldPiece> {
        self.stored.borrow().last().cloned().expect("a pattern was sent")
    }

    fn paste(&mut self, item: ClipboardItem) {
        self.window.visual.update(|_, cx| cx.write_to_clipboard(item));
        self.window.shortcut("ctrl-v");
    }

    /// The selection in the field's text, counted as the system counts it.
    fn selection(&mut self) -> Range<usize> {
        let editor = self.editor();
        self.window.visual.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                let selection = editor.selected_text_range(true, window, cx);
                selection.expect("the field has a selection").range
            })
        })
    }

    /// Where the field paints a caret before the character at `at`.
    fn painted_caret(&mut self, at: usize) -> Bounds<Pixels> {
        let editor = self.editor();
        painted_caret(&mut self.window, &editor, at)
    }

    fn editor(&mut self) -> Entity<TextEditor> {
        let field = self.field.clone();
        self.window.visual.update(|_, cx| field.read(cx).editor().clone())
    }

    /// Asks the field for `action` with `data`, as a screen reader does.
    fn ask(&mut self, action: AccessibleAction, data: ActionData) {
        self.counted("a screen reader's request", |window| {
            window.screen_reader_action("TextInput", "File name", action, Some(data))
        });
    }

    /// Asks the field to select from the character `anchor` to the character `focus`.
    fn ask_to_select(&mut self, anchor: usize, focus: usize) {
        let selection = reader_selection(&self.window.reader_tree(), "File name", anchor, focus);
        self.ask(AccessibleAction::SetTextSelection, ActionData::SetTextSelection(selection));
    }

    /// The box of the chip named `name`.
    fn chip_box(&mut self, name: &str) -> Bounds<Pixels> {
        self.window
            .painted_elements()
            .into_iter()
            .find(|(role, label, _)| *role == Role::Text && label == name)
            .map(|(_, _, bounds)| bounds)
            .expect("the field draws the chip")
    }
}

#[gpui::test]
fn shows_the_stored_pattern_as_it_is(cx: &mut TestAppContext) {
    let pieces = vec![text("  "), chip(ARTIST), text(" -   "), chip(TITLE), text("  ")];
    let mut bench = Bench::open(cx, pieces.clone());
    assert_eq!(bench.pieces(), pieces);
}

#[gpui::test]
fn typed_text_is_stored_as_typed(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    bench.window.type_text("  (live)  ");
    bench.window.visual.run_until_parked();
    assert_eq!(bench.last_stored(), with(default_pieces(), [text("  (live)  ")]));
}

#[gpui::test]
fn added_chip_follows_the_typed_text(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    bench.window.type_text(" - ");
    bench.window.visual.run_until_parked();
    let field = bench.field.clone();
    bench
        .window
        .visual
        .update(|window, cx| field.update(cx, |field, cx| field.add(ARTIST, window, cx)));
    bench.window.visual.run_until_parked();

    assert_eq!(bench.last_stored(), with(default_pieces(), [text(" - "), chip(ARTIST)]));
    let focused = bench
        .window
        .visual
        .update(|window, cx| field.read(cx).editor().focus_handle(cx).is_focused(window));
    assert!(!focused);
}

#[gpui::test]
fn the_stored_pattern_does_not_overwrite_what_is_being_typed(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    bench.window.type_text("ab");
    bench.window.visual.run_until_parked();
    // The store shows the pattern as it was a keystroke ago.
    bench.update_stored(with(default_pieces(), [text("a")]));
    assert_eq!(bench.pieces(), with(default_pieces(), [text("ab")]));
}

#[gpui::test]
fn the_stored_pattern_is_shown_when_not_typing(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let changed = vec![chip(ARTIST), text(" - "), chip(TITLE)];
    bench.update_stored(changed.clone());
    assert_eq!(bench.pieces(), changed);
}

#[gpui::test]
fn the_field_draws_the_stored_pattern_once_its_write_returns(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let release = bench.hold_next_write();
    bench.edit();
    bench.window.type_text("x");
    bench.leave();
    let typed = with(default_pieces(), [text("x")]);
    assert_eq!(bench.pieces(), typed);

    release.try_send(()).expect("the write waits");
    bench.window.visual.run_until_parked();

    assert_eq!(bench.last_stored(), typed);
    // The store has not shown the write yet, so the field draws what it shows.
    assert_eq!(bench.pieces(), default_pieces());
}

#[gpui::test]
fn the_newest_waiting_pattern_replaces_an_older_one(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let release = bench.hold_next_write();
    bench.edit();
    bench.window.type_text("abc");
    release.try_send(()).expect("the write waits");
    bench.window.visual.run_until_parked();

    let sent = bench.stored.borrow().clone();
    assert_eq!(sent, [with(default_pieces(), [text("a")]), with(default_pieces(), [text("abc")])]);
}

mod typed_text_between_chips_is_stored_between_them {
    use super::*;

    #[gpui::test]
    fn left_to_right_text(cx: &mut TestAppContext) {
        let mut bench = Bench::open(cx, default_pieces());
        bench.edit();
        bench.window.shortcut("home right");
        bench.window.type_text("-");
        bench.window.visual.run_until_parked();
        assert_eq!(bench.last_stored(), [chip(TRACK_NUMBER), text("- "), chip(TITLE)]);
    }

    #[gpui::test]
    fn right_to_left_text(cx: &mut TestAppContext) {
        let mut bench = Bench::open(cx, default_pieces());
        bench.edit();
        bench.window.shortcut("home right");
        bench.window.type_text("שלום");
        bench.window.visual.run_until_parked();
        assert_eq!(bench.last_stored(), [chip(TRACK_NUMBER), text("שלום "), chip(TITLE)]);
    }
}

#[gpui::test]
fn a_dragged_chip_comes_back_as_the_chip(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let title = bench.chip_box("Title");
    let first = bench.chip_box("Track №");
    let at = gpui::point(first.left(), first.center().y);
    bench.window.visual.simulate_mouse_down(title.center(), MouseButton::Left, Modifiers::none());
    bench.window.visual.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    bench.window.visual.simulate_mouse_up(at, MouseButton::Left, Modifiers::none());
    bench.window.visual.run_until_parked();

    assert_eq!(bench.last_stored(), [chip(TITLE), chip(TRACK_NUMBER), text(" ")]);
}

/// A key pressed while a chip is dragged edits the text, and the release then moves nothing.
#[gpui::test]
fn an_edit_during_a_chip_drag_ends_the_drag(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let first = bench.chip_box("Track №");
    let title = bench.chip_box("Title");
    let end = gpui::point(title.right(), title.center().y);
    bench.window.visual.simulate_mouse_down(first.center(), MouseButton::Left, Modifiers::none());
    bench.window.shortcut("backspace");
    bench.window.visual.simulate_mouse_move(end, MouseButton::Left, Modifiers::none());
    bench.window.visual.simulate_mouse_up(end, MouseButton::Left, Modifiers::none());
    bench.window.visual.run_until_parked();

    assert_eq!(bench.last_stored(), [text(" "), chip(TITLE)]);
}

#[gpui::test]
fn home_and_end_stay_on_the_caret_s_line_of_a_wrapped_pattern(cx: &mut TestAppContext) {
    let words = "harbour lantern ".repeat(20);
    let mut bench = Bench::open(cx, vec![text(&words), chip(TITLE)]);
    bench.edit();
    let end = bench.selection().end;
    let last_line = bench.painted_caret(end).top();

    bench.counted("Home in a wrapped pattern", |window| window.shortcut("home"));
    let start = bench.selection().start;
    assert!(start > 0, "the pattern wraps, and Home stays off its first line");
    assert_eq!(bench.painted_caret(start).top(), last_line);
    bench.counted("Shift-End in a wrapped pattern", |window| window.shortcut("shift-end"));
    assert_eq!(bench.selection(), start..end);
}

#[gpui::test]
fn a_copied_chip_pastes_as_the_chip(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let title = bench.chip_box("Title");
    bench.window.visual.simulate_click(title.center(), Modifiers::none());
    bench.window.shortcut("ctrl-c");
    bench.window.shortcut("home");
    bench.window.shortcut("ctrl-v");
    bench.window.visual.run_until_parked();

    let pasted = with(vec![chip(TITLE)], default_pieces());
    assert_eq!(bench.last_stored(), pasted);
}

#[gpui::test]
fn pasted_text_is_plain_text_on_one_line(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    bench.paste(ClipboardItem::new_string("a\nb".into()));
    bench.window.visual.run_until_parked();
    assert_eq!(bench.last_stored(), with(default_pieces(), [text("a b")]));
}

#[gpui::test]
fn a_chip_reads_as_its_value(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.window.activate_accessibility();
    bench.window.visual.run_until_parked();
    let field = bench.window.accessible_node("TextInput", "File name");
    assert_eq!(field["aria"]["value"], "Track № Title");

    let tree = bench.window.reader_tree();
    let field = reader_field(&tree, "File name");
    let after_chip = field.text_position_from_global_usv_index(7).expect("a place after the chip");
    assert_eq!(reader_text(after_chip, field.document_end()), " Title");

    bench.edit();
    bench.window.shortcut("home right");
    let tree = bench.window.reader_tree();
    let field = reader_field(&tree, "File name");
    let caret = field.text_selection_focus().expect("a caret");
    assert_eq!(caret.to_global_usv_index(), 7);

    let first = bench.chip_box("Track №");
    bench.window.visual.simulate_click(first.center(), Modifiers::none());
    let tree = bench.window.reader_tree();
    let field = reader_field(&tree, "File name");
    let selection = field.text_selection().expect("a selection");
    assert_eq!(selection.text(), "Track №");
}

/// "Track № Title" reads as the chip from 0 to 7, a space, and the chip from 8 to 13.
#[gpui::test]
fn a_range_over_part_of_a_chips_name_selects_the_chip(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.window.activate_accessibility();
    bench.window.visual.run_until_parked();

    bench.ask_to_select(2, 4);
    let tree = bench.window.reader_tree();
    let field = reader_field(&tree, "File name");
    assert_eq!(field.text_selection().expect("a selection").text(), "Track №");
    bench.counted("Delete the chip", |window| window.shortcut("backspace"));
    assert_eq!(bench.pieces(), [text(" "), chip(TITLE)]);
}

/// Asks for a caret before the character `asked`, inside a chip's name, and checks that it goes
/// before the character `goes`.
fn asks_for_a_caret_inside_a_chip(cx: &mut TestAppContext, asked: usize, goes: usize) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.window.activate_accessibility();
    bench.window.visual.run_until_parked();

    bench.ask_to_select(asked, asked);
    let tree = bench.window.reader_tree();
    let field = reader_field(&tree, "File name");
    let caret = field.text_selection_focus().expect("a caret");
    assert_eq!(caret.to_global_usv_index(), goes);
}

#[gpui::test]
fn a_caret_in_the_first_half_of_the_first_chips_name_goes_before_it(cx: &mut TestAppContext) {
    asks_for_a_caret_inside_a_chip(cx, 2, 0);
}

#[gpui::test]
fn a_caret_in_the_second_half_of_the_first_chips_name_goes_after_it(cx: &mut TestAppContext) {
    asks_for_a_caret_inside_a_chip(cx, 5, 7);
}

#[gpui::test]
fn a_caret_in_the_first_half_of_the_last_chips_name_goes_before_it(cx: &mut TestAppContext) {
    asks_for_a_caret_inside_a_chip(cx, 9, 8);
}

#[gpui::test]
fn a_caret_in_the_second_half_of_the_last_chips_name_goes_after_it(cx: &mut TestAppContext) {
    asks_for_a_caret_inside_a_chip(cx, 12, 13);
}

#[gpui::test]
fn a_new_value_keeps_the_chips_it_names(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.window.activate_accessibility();
    bench.window.visual.run_until_parked();

    bench.ask(AccessibleAction::SetValue, ActionData::Value("Track № - Title".into()));
    assert_eq!(bench.last_stored(), [chip(TRACK_NUMBER), text(" - "), chip(TITLE)]);
    bench.counted("Undo the new value", |window| window.shortcut("ctrl-z"));
    assert_eq!(bench.pieces(), default_pieces());

    bench.ask(AccessibleAction::SetValue, ActionData::Value("Track № - Song".into()));
    assert_eq!(bench.last_stored(), [chip(TRACK_NUMBER), text(" - Song")]);
}

#[gpui::test]
fn name_reads_in_its_font_and_accent(cx: &mut TestAppContext) {
    // Not the app's standard accent, so a chip that ignores its theme's accent fails.
    let theme = dark_theme(AccentChoice::Mint);
    let mut bench = Bench::open_in(cx, theme, vec![chip(ARTIST)]);
    let painted = bench.window.painted_semantics();
    let (said, _) = painted
        .iter()
        .find(|(said, _)| said.role == Role::Text && said.label.as_deref() == Some("Artist"))
        .expect("the field paints the name");
    let text = said.text.as_ref().expect("the name is a text");
    assert_eq!(text.font(), GpuiThemeTextStyle::BODY.font());
    assert_eq!(text.font_size, GpuiThemeTextStyle::BODY.size.into());
    assert_eq!(text.color, theme.accent().into());
}

#[gpui::test]
fn delete_keys_remove_a_chip_at_each_end_of_a_line(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    bench.window.shortcut("backspace");
    bench.window.shortcut("home delete");
    bench.window.visual.run_until_parked();
    assert_eq!(bench.pieces(), [text(" ")]);
}

#[gpui::test]
fn undo_and_redo_store_the_pattern_they_show(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    let shortened = vec![chip(TRACK_NUMBER), text(" ")];
    bench.edit();
    for (label, keys, shown) in [
        ("Delete a chip", "backspace", shortened.clone()),
        ("Undo the deletion", "ctrl-z", default_pieces()),
        ("Redo the deletion", "ctrl-shift-z", shortened.clone()),
    ] {
        bench.counted(label, |window| window.shortcut(keys));
        assert_eq!(bench.pieces(), shown);
        // The store shows each pattern it takes.
        bench.update_stored(bench.last_stored());
    }
    assert_eq!(*bench.stored.borrow(), [shortened.clone(), default_pieces(), shortened]);
}

#[gpui::test]
fn undo_after_a_redraw_leaves_the_drawn_pattern(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    bench.window.type_text("x");
    bench.leave();
    let changed = vec![chip(ARTIST), text(" - "), chip(TITLE)];
    bench.update_stored(changed.clone());
    bench.edit();
    let stored = bench.stored.borrow().len();
    bench.counted("Undo after the redraw", |window| window.shortcut("ctrl-z"));
    assert_eq!(bench.pieces(), changed);
    assert_eq!(bench.stored.borrow().len(), stored);
}

#[gpui::test]
fn marked_text_is_stored_once_it_is_accepted(cx: &mut TestAppContext) {
    let mut bench = Bench::open(cx, default_pieces());
    bench.edit();
    let editor = bench.field.clone();
    let editor = bench.window.visual.update(|_, cx| editor.read(cx).editor().clone());
    bench.window.visual.update(|window, cx| {
        editor.update(cx, |editor, cx| {
            editor.replace_and_mark_text_in_range(None, "か", None, window, cx)
        })
    });
    bench.window.visual.run_until_parked();
    assert!(bench.stored.borrow().is_empty());

    bench
        .window
        .visual
        .update(|window, cx| editor.update(cx, |editor, cx| editor.unmark_text(window, cx)));
    bench.window.visual.run_until_parked();
    assert_eq!(bench.last_stored(), with(default_pieces(), [text("か")]));
}
