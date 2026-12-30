use std::{
    cell::RefCell,
    ops::{Deref, DerefMut},
    rc::Rc,
    time::Duration,
};

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiTheme, GpuiThemeTextStyle, GpuiWindowTheme, ThemeOpacity},
};
use bae_gpui_bae_kit_views::{focus, line_width, view_work_counter::ViewWorkCounter};
use bae_gpui_components::{
    CommittedTextField, EditingCommitCommands, FieldNote, GpuiPortField, GpuiTextField,
};
use bae_gpui_form_fields::{BoxedField, EditorOptions, InputKind, TextEditor};
use bae_gpui_services::commit_fields::{FieldNotStored, Stored};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, prelude::FluentBuilder, px, AnyView, App, AppContext, Bounds, Context, Entity,
    FocusHandle, IntoElement, ParentElement, Render, Rgba, ScaledPixels, SharedString, Styled,
    Task, TestAppContext, Window, WindowAppearance,
};

use crate::{
    answer::answer_of,
    component_window::{dark_theme, ComponentWindow},
    painted_scene::Painter,
    test_strings,
};

mod focus_tests;
mod theme_tests;

struct FieldWindow {
    root: FocusHandle,
    field: Entity<CommittedTextField>,
    commands: EditingCommitCommands,
    note: Option<SharedString>,
    theme: GpuiTheme,
}

impl Render for FieldWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let field = if let Some(note) = &self.note {
            GpuiTextField {
                label: Some("Name".into()),
                editor: self.field.read(cx).editor().clone(),
                note: Some(FieldNote::Error(note.clone())),
            }
            .element(None, TextDirection::LeftToRight, self.theme, cx)
        } else {
            self.field.clone().into_any_element()
        };
        ViewWorkCounter::root(
            focus::window_root(div().p_4().w(px(400.)), &self.root).child(field),
            cx,
        )
    }
}

struct Fixture {
    base: ComponentWindow<FieldWindow>,
    commits: Rc<RefCell<Vec<String>>>,
}

impl Deref for Fixture {
    type Target = ComponentWindow<FieldWindow>;

    fn deref(&self) -> &Self::Target {
        &self.base
    }
}

impl DerefMut for Fixture {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.base
    }
}

impl Fixture {
    async fn open(value: String, note: Option<SharedString>, accent: AccentChoice) -> Self {
        Self::open_saving(value, note, accent, InputKind::Text, None).await
    }

    /// A field whose writes stay unanswered until `held` receives one answer for each.
    async fn open_saving(
        value: String,
        note: Option<SharedString>,
        accent: AccentChoice,
        input: InputKind,
        held: Option<async_channel::Receiver<Stored>>,
    ) -> Self {
        let commits = Rc::new(RefCell::new(Vec::new()));
        let theme = dark_theme(accent);
        let sent = commits.clone();
        let base = ComponentWindow::open(move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let window_theme = GpuiWindowTheme::fixed(theme, cx);
            let field = cx.new(|cx| {
                CommittedTextField::new(
                    EditorOptions {
                        id: "name".into(),
                        label: "Name".into(),
                        placeholder: "Enter a name".into(),
                        input,
                    },
                    value,
                    cx.new(|_| test_strings::english()),
                    window_theme,
                    move |text, _, cx| {
                        sent.borrow_mut().push(text);
                        let Some(held) = held.clone() else {
                            return Task::ready(Ok(()));
                        };
                        cx.spawn(async move |_| {
                            held.recv().await.expect("the test answers each write")
                        })
                    },
                    window,
                    cx,
                )
            });
            field.read(cx).editor().clone().update(cx, |editor, _| editor.freeze_caret());
            let commands = EditingCommitCommands::new(cx);
            field.update(cx, |field, cx| field.follow(&commands, window, cx));
            FieldWindow { root, field, commands, note, theme }
        })
        .await;
        Self { base, commits }
    }

    fn blur(&mut self) {
        self.update("Leave the name field", |view, window, cx| view.root.focus(window, cx));
    }

    fn turn(&mut self, label: &'static str, enabled: bool) {
        let editor = self.editor();
        self.update(label, move |_, window, cx| {
            editor.update(cx, |editor, cx| editor.set_enabled(enabled, window, cx));
        });
    }

    fn update_stored(&mut self, text: &str) {
        self.app
            .cx
            .update(|cx| {
                self.window.update(cx, |view, window, cx| {
                    view.field.update(cx, |field, cx| field.update_stored(text.into(), window, cx));
                })
            })
            .unwrap();
        self.app.settle().unwrap();
    }

    fn commit_edits(&mut self) -> Task<Stored> {
        let done = self
            .app
            .cx
            .update(|cx| {
                self.window.update(cx, |view, _, cx| view.commands.commit_active_edits(cx))
            })
            .unwrap();
        self.app.settle().unwrap();
        done
    }

    fn editor(&self) -> Entity<TextEditor> {
        self.app.cx.read(|cx| self.window.read(cx).unwrap().field.read(cx).editor().clone())
    }

    fn text(&self) -> String {
        let editor = self.editor();
        self.app.cx.read(|cx| editor.read(cx).text().to_owned())
    }

    fn advance(&self, millis: u64) {
        self.app.cx.executor().advance_clock(Duration::from_millis(millis));
        self.app.settle().unwrap();
    }

    fn finish(mut self) {
        self.base.counted(
            WorkBudget::discrete("Keep the settled name field still")
                .allow_draws(0, "The field has no pending visible work"),
            |_| (),
        );
        self.base.finish();
    }
}

#[test]
fn commit_delay_is_stated() {
    assert_eq!(CommittedTextField::DELAY, Duration::from_millis(400));
}

#[gpui::test]
async fn an_untouched_field_sends_nothing(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.blur();
    assert!(fixture.commits.borrow().is_empty());
    fixture.input("Focus the name field again", |window| window.click("name"));
    fixture.input("Edit the name", |window| window.type_text("A"));
    fixture.advance(399);
    assert!(fixture.commits.borrow().is_empty());
    fixture.advance(1);
    assert_eq!(&*fixture.commits.borrow(), &[fixture.text()]);
    fixture.finish();
}

#[gpui::test]
async fn clearing_a_field_is_an_edit(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.input("Clear the name", |window| window.shortcut("backspace"));
    assert!(fixture.text().is_empty());
    fixture.blur();
    assert_eq!(&*fixture.commits.borrow(), &[""]);
    fixture.advance(400);
    assert_eq!(&*fixture.commits.borrow(), &[""]);
    fixture.finish();
}

#[gpui::test]
async fn a_commit_request_sends_a_pending_edit_once_before_blur(_cx: &mut TestAppContext) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture = Fixture::open_saving(
        "Home music".into(),
        None,
        AccentChoice::Mint,
        InputKind::Text,
        Some(held),
    )
    .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.input("Edit the name", |window| window.type_text("A"));
    let commit = fixture.commit_edits();
    let committed = answer_of(commit, &fixture.app.cx);
    // A save returns once the screen's read has delivered what it stored.
    let sent = fixture.commits.borrow()[0].clone();
    fixture.update_stored(&sent);
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert!(matches!(committed.get(), Some(Ok(()))));
    fixture.blur();
    fixture.advance(400);
    assert_eq!(&*fixture.commits.borrow(), &[fixture.text()]);
    fixture.finish();
}

#[gpui::test]
async fn field_takes_the_keyboard(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("".into(), None, AccentChoice::Mint).await;
    fixture.input("Tab into the name field", |window| window.shortcut("tab"));
    fixture.input("Type into the focused name field", |window| window.type_text("A"));
    assert_eq!(fixture.text(), "A");
    fixture.finish();
}

#[gpui::test]
async fn focused_field_rings_outside_its_own_outline(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("".into(), None, AccentChoice::Mint).await;
    fixture.input("Tab into the name field", |window| window.shortcut("tab"));
    let ring = fixture.input.visual.debug_bounds("name").unwrap().dilate(px(3.));
    fixture.input.visual.update(|window, _| {
        let scale = window.scale_factor();
        let outline = window
            .painted_quads()
            .into_iter()
            .find(|quad| quad.bounds == ring.scale(scale))
            .expect("the field paints a ring 3 points outside itself");
        assert!(outline.background.is_transparent(), "the ring leaves the field's fill");
        assert_eq!(outline.border_widths, gpui::Edges::all(px(3.).scale(scale)));
        let radius = (bae_gpui_bae_kit::theme::ThemeRadius::FIELD + px(3.)).scale(scale);
        assert_eq!(outline.corner_radii, gpui::Corners::all(radius));
    });
    fixture.finish();
}

/// Whether the window paints the focus ring, 3 points outside the name field.
fn rings_the_field(fixture: &mut Fixture) -> bool {
    let field = fixture.input.visual.debug_bounds("name").expect("the field shows");
    fixture.input.visual.update(|window, _| {
        let ring = field.dilate(px(3.)).scale(window.scale_factor());
        window.painted_quads().iter().any(|quad| quad.bounds == ring)
    })
}

#[gpui::test]
async fn a_field_turned_off_draws_no_ring_and_gives_up_the_keyboard(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("".into(), None, AccentChoice::Mint).await;
    fixture.input("Tab into the name field", |window| window.shortcut("tab"));
    assert!(rings_the_field(&mut fixture));
    fixture.turn("Turn the field off", false);
    assert!(!rings_the_field(&mut fixture));
    fixture.input("Type into the field that is off", |window| window.type_text("A"));
    assert!(fixture.text().is_empty());
    fixture.finish();
}

#[gpui::test]
async fn field_left_unfocused(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("".into(), None, AccentChoice::Mint).await;
    fixture.input("Type with no field focused", |window| window.type_text("A"));
    assert!(fixture.text().is_empty());
    fixture.finish();
}

/// Where the window paints a field's caret, which is in `accent`.
fn painted_accent_caret(window: &mut Window, accent: Rgba) -> Option<Bounds<ScaledPixels>> {
    let mut quads = window.painted_quads().into_iter();
    quads.find(|quad| quad.background == accent.into()).map(|quad| quad.bounds)
}

#[gpui::test]
async fn field_editor_takes_the_accent(_cx: &mut TestAppContext) {
    for accent in [AccentChoice::Orchid, AccentChoice::Mint] {
        let mut fixture = Fixture::open("Home music".into(), None, accent).await;
        fixture.input("Focus the name field", |window| window.click("name"));
        let theme = fixture.app.cx.read(|cx| fixture.window.read(cx).unwrap().theme);
        fixture.input.visual.update(|window, _| {
            assert!(painted_accent_caret(window, theme.accent()).is_some());
        });
        fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
        let selection = theme.text_selection();
        fixture.input.visual.update(|window, _| {
            assert!(window.painted_quads().iter().any(|quad| quad.background == selection.into()));
        });
        fixture.finish();
    }
}

/// When a port field's text reaches its caller.
#[derive(Clone, Copy)]
enum PortSave {
    Stored,
    Draft,
}

struct PortWindow {
    root: FocusHandle,
    field: AnyView,
}

impl Render for PortWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let field = GpuiPortField::element(self.field.clone(), window);
        ViewWorkCounter::root(focus::window_root(div().p_4(), &self.root).child(field), cx)
    }
}

/// Puts the caret after five narrow digits and after five wide ones, in the port field that
/// `save` makes, and checks that it stands in one place.
async fn assert_port_digits_are_tabular(save: PortSave) {
    let theme = dark_theme(AccentChoice::Mint);
    let style = GpuiThemeTextStyle::BODY;
    let mut proportional_widths = Vec::new();
    let mut carets = Vec::new();
    for digits in ["11111", "44444"] {
        let mut port = ComponentWindow::open(move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let window_theme = GpuiWindowTheme::fixed(theme, cx);
            let strings = test_strings::english().into_entity(cx);
            let value = digits.to_owned();
            let (field, editor) = match save {
                PortSave::Stored => {
                    let field = GpuiPortField::stored(
                        "port",
                        value,
                        window_theme,
                        &strings,
                        |_, _, _| Task::ready(Ok(())),
                        window,
                        cx,
                    );
                    let editor = field.read(cx).editor().clone();
                    (AnyView::from(field), editor)
                }
                PortSave::Draft => {
                    let editor =
                        GpuiPortField::draft("port", value, window_theme, &strings, window, cx);
                    (AnyView::from(editor.clone()), editor)
                }
            };
            editor.update(cx, |editor, _| editor.freeze_caret());
            PortWindow { root, field }
        })
        .await;
        port.input("Focus the port field", |window| window.click("port"));
        port.input("Move to the end of the port", |window| window.shortcut("end"));
        port.input.visual.update(|window, _| {
            let width = line_width(digits.into(), style.font(), style.size, window);
            proportional_widths.push(width);
            let caret = painted_accent_caret(window, theme.accent());
            carets.push(caret.expect("the field paints its caret"));
        });
        port.finish();
    }
    assert_ne!(proportional_widths[0], proportional_widths[1], "the font's digits differ");
    assert_eq!(carets[0], carets[1]);
}

mod digits_are_tabular {
    use super::{assert_port_digits_are_tabular, PortSave, TestAppContext};

    #[gpui::test]
    async fn of_a_stored_port(_cx: &mut TestAppContext) {
        assert_port_digits_are_tabular(PortSave::Stored).await;
    }

    #[gpui::test]
    async fn of_a_draft(_cx: &mut TestAppContext) {
        assert_port_digits_are_tabular(PortSave::Draft).await;
    }
}

#[gpui::test]
async fn shows_an_error_line_unchanged(_cx: &mut TestAppContext) {
    for message in [
        "Upload 100% failed: bucket %@ not found",
        "Region *us-east-1* is wrong for [this bucket](https://example.com)",
        "Request %d of %s was refused",
    ] {
        let mut fixture =
            Fixture::open("us-east-1".into(), Some(message.into()), AccentChoice::Mint).await;
        fixture.counted(
            WorkBudget::discrete("Activate accessibility")
                .allow_draws(1, "GPUI publishes the accessibility tree"),
            |input| input.activate_accessibility(),
        );
        let tree = fixture.input.tree();
        assert!(tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .any(|node| node["aria"]["role"] == "Label" && node["aria"]["value"] == message));
        fixture.input("Focus the named field", |window| {
            window.click_accessible("TextInput", "Name", "name");
        });
        fixture.finish();
    }
}

#[gpui::test]
async fn stored_update_waits_for_the_editor_to_lose_focus(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.update_stored("Library name");
    assert_eq!(fixture.text(), "Home music");
    fixture.blur();
    assert_eq!(fixture.text(), "Library name");
    assert!(fixture.commits.borrow().is_empty());
    fixture.finish();
}

#[gpui::test]
async fn a_stored_update_shows_after_a_commit_request_with_no_text_typed(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.update_stored("Library name");
    let _commit = fixture.commit_edits();
    assert_eq!(fixture.text(), "Library name");
    assert!(fixture.commits.borrow().is_empty());
    fixture.finish();
}

#[gpui::test]
async fn a_stored_update_shows_after_a_commit_request_once_the_sent_text_is_answered(
    _cx: &mut TestAppContext,
) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture = Fixture::open_saving(
        "Home music".into(),
        None,
        AccentChoice::Mint,
        InputKind::Text,
        Some(held),
    )
    .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.type_keys("Type another name", "typed");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    fixture.update_stored("Library name");
    let _commit = fixture.commit_edits();
    assert_eq!(fixture.text(), "typed");
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert_eq!(fixture.text(), "Library name");
    assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    fixture.finish();
}

/// Another write can set the old value back before the screen's read runs again, so the read
/// delivers no new value, and the write of the field answers that core stored its text.
#[gpui::test]
async fn a_stored_text_that_another_write_replaced_shows_the_stored_value(
    _cx: &mut TestAppContext,
) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture = Fixture::open_saving(
        "Home music".into(),
        None,
        AccentChoice::Mint,
        InputKind::Text,
        Some(held),
    )
    .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.type_keys("Type another name", "typed");
    fixture.blur();
    assert_eq!(fixture.text(), "typed");

    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert_eq!(fixture.text(), "Home music");
    assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    fixture.finish();
}

async fn assert_turning_a_field_off_sends_what_was_typed(input: InputKind) {
    let mut fixture = Fixture::open_saving("".into(), None, AccentChoice::Mint, input, None).await;
    fixture.input("Focus the field", |window| window.click("name"));
    fixture.input("Type into the field", |window| window.type_text("A"));
    assert!(fixture.commits.borrow().is_empty());

    fixture.turn("Turn the field off", false);
    assert_eq!(&*fixture.commits.borrow(), &["A"]);
    fixture.advance(400);
    assert_eq!(&*fixture.commits.borrow(), &["A"]);

    // A field that kept its draft would not take this value.
    fixture.turn("Turn the field on", true);
    fixture.update_stored("stored");
    assert_eq!(fixture.text(), "stored");
    assert_eq!(&*fixture.commits.borrow(), &["A"]);
    fixture.finish();
}

mod turning_off_sends_what_was_typed {
    use super::*;

    #[gpui::test]
    async fn in_a_text_field(_cx: &mut TestAppContext) {
        assert_turning_a_field_off_sends_what_was_typed(InputKind::Text).await;
    }

    #[gpui::test]
    async fn in_a_secret_field(_cx: &mut TestAppContext) {
        assert_turning_a_field_off_sends_what_was_typed(InputKind::Secret).await;
    }
}

async fn assert_a_commit_request_waits_for_a_turned_off_field(input: InputKind) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture =
        Fixture::open_saving("".into(), None, AccentChoice::Mint, input, Some(held)).await;
    fixture.input("Focus the field", |window| window.click("name"));
    fixture.input("Type into the field", |window| window.type_text("A"));
    fixture.turn("Turn the field off", false);
    assert_eq!(&*fixture.commits.borrow(), &["A"]);

    let commit = fixture.commit_edits();
    let committed = answer_of(commit, &fixture.app.cx);
    fixture.app.settle().unwrap();
    assert!(committed.get().is_none(), "the request was answered before its write was");
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert!(matches!(committed.get(), Some(Ok(()))));
    fixture.finish();
}

mod a_commit_request_waits_for_a_turned_off_field {
    use super::*;

    #[gpui::test]
    async fn of_text(_cx: &mut TestAppContext) {
        assert_a_commit_request_waits_for_a_turned_off_field(InputKind::Text).await;
    }

    #[gpui::test]
    async fn of_a_secret(_cx: &mut TestAppContext) {
        assert_a_commit_request_waits_for_a_turned_off_field(InputKind::Secret).await;
    }
}

/// Waits out the pause after an edit, and shows the field what the store then has.
fn pause(fixture: &mut Fixture) {
    fixture.advance(400);
    let sent = fixture.commits.borrow().last().cloned().expect("the field sent its text");
    fixture.update_stored(&sent);
}

#[gpui::test]
async fn an_undo_is_sent_as_typing_is(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("ab".into(), None, AccentChoice::Mint).await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.input("Move to the end of the name", |window| window.shortcut("end"));
    fixture.input("Type a letter", |window| window.type_text("c"));
    pause(&mut fixture);
    fixture.input("Undo the typing", |window| window.shortcut("ctrl-z"));
    assert_eq!(fixture.text(), "ab");
    pause(&mut fixture);
    fixture.input("Redo the typing", |window| window.shortcut("ctrl-shift-z"));
    pause(&mut fixture);
    assert_eq!(&*fixture.commits.borrow(), &["abc", "ab", "abc"]);
    fixture.finish();
}

#[gpui::test]
async fn a_password_field_keeps_no_undo(_cx: &mut TestAppContext) {
    let mut fixture =
        Fixture::open_saving("".into(), None, AccentChoice::Mint, InputKind::Secret, None).await;
    fixture.update("Save the password when finished", |view, _, cx| {
        view.field.update(cx, |field, _| field.save_only_when_finished());
    });
    fixture.input("Focus the password field", |window| window.click("name"));
    fixture.type_keys("Type a password", "secret");
    fixture.input("Press Ctrl+Z", |window| window.shortcut("ctrl-z"));
    assert_eq!(fixture.text(), "secret");
    fixture.advance(400);
    assert!(fixture.commits.borrow().is_empty());
    fixture.input("Press Return", |window| window.shortcut("enter"));
    assert_eq!(&*fixture.commits.borrow(), &["secret"]);
    fixture.finish();
}

#[gpui::test]
async fn an_undo_after_a_dropped_character_takes_the_typing_back(_cx: &mut TestAppContext) {
    let mut fixture =
        Fixture::open_saving("".into(), None, AccentChoice::Mint, InputKind::Digits(5), None).await;
    fixture.input("Focus the port field", |window| window.click("name"));
    fixture.type_keys("Type digits around a letter", "1a2");
    assert_eq!(fixture.text(), "12");
    fixture.input("Undo the typing", |window| window.shortcut("ctrl-z"));
    assert_eq!(fixture.text(), "");
    fixture.input("Redo the typing", |window| window.shortcut("ctrl-shift-z"));
    assert_eq!(fixture.text(), "12");
    fixture.finish();
}

#[gpui::test]
async fn a_refused_text_is_sent_again_by_the_next_request(_cx: &mut TestAppContext) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture = Fixture::open_saving(
        "stored".into(),
        None,
        AccentChoice::Mint,
        InputKind::Text,
        Some(held),
    )
    .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.type_keys("Type another name", "typed");
    fixture.blur();
    answer.try_send(Err(FieldNotStored)).unwrap();
    fixture.app.settle().unwrap();

    fixture.update_stored("changed");
    assert_eq!(fixture.text(), "typed");

    let commit = fixture.commit_edits();
    let committed = answer_of(commit, &fixture.app.cx);
    fixture.app.settle().unwrap();
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert!(matches!(committed.get(), Some(Ok(()))));
    assert_eq!(&*fixture.commits.borrow(), &["typed", "typed"]);
    fixture.finish();
}

/// The second request comes in the turn that hears the first one's answer, as an import's does.
#[gpui::test]
async fn a_request_made_as_the_one_before_is_answered_waits_for_nothing(_cx: &mut TestAppContext) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture =
        Fixture::open_saving("".into(), None, AccentChoice::Mint, InputKind::Text, Some(held))
            .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.type_keys("Type a name", "typed");

    let next_waits = fixture
        .app
        .cx
        .update(|cx| {
            fixture.window.update(cx, |view, _, cx| {
                let commands = view.commands.clone();
                let sent = commands.send_active_texts(cx);
                cx.spawn(async move |_, cx| {
                    assert!(sent.answered().await.is_ok());
                    cx.update(|cx| commands.send_active_texts(cx)).is_waiting()
                })
            })
        })
        .unwrap();
    let next_waits = answer_of(next_waits, &fixture.app.cx);
    fixture.app.settle().unwrap();
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();

    assert_eq!(next_waits.get(), Some(false));
    assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    fixture.finish();
}

#[gpui::test]
async fn a_cancelled_request_leaves_the_write_running(_cx: &mut TestAppContext) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture =
        Fixture::open_saving("".into(), None, AccentChoice::Mint, InputKind::Text, Some(held))
            .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.type_keys("Type a name", "typed");

    drop(fixture.commit_edits());
    fixture.app.settle().unwrap();
    // The field shows a stored value only once its write has answered.
    fixture.update_stored("stored");
    assert_eq!(fixture.text(), "typed");
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert_eq!(fixture.text(), "stored");
    fixture.finish();
}

#[gpui::test]
async fn a_replaced_write_answers_as_the_one_that_replaced_it(_cx: &mut TestAppContext) {
    assert_a_request_waits_for_the_later_write(false).await;
}

#[gpui::test]
async fn a_replaced_write_sent_before_the_request_answers_as_the_one_that_replaced_it(
    _cx: &mut TestAppContext,
) {
    assert_a_request_waits_for_the_later_write(true).await;
}

/// Checks that a request to commit, made while the field's first write is unanswered, is
/// answered only once the later write that replaced the first one is. The field sends the first
/// write itself on Return if `sent_before_the_request`, and on the request otherwise.
async fn assert_a_request_waits_for_the_later_write(sent_before_the_request: bool) {
    let (answer, held) = async_channel::bounded(1);
    let mut fixture =
        Fixture::open_saving("".into(), None, AccentChoice::Mint, InputKind::Text, Some(held))
            .await;
    fixture.input("Focus the name field", |window| window.click("name"));
    fixture.type_keys("Type a name", "typed");
    if sent_before_the_request {
        fixture.input("Press Return on the name", |window| window.shortcut("enter"));
        assert_eq!(&*fixture.commits.borrow(), &["typed"]);
    }
    let commit = fixture.commit_edits();
    let committed = answer_of(commit, &fixture.app.cx);
    fixture.app.settle().unwrap();

    fixture.input("Focus the name field again", |window| window.click("name"));
    fixture.input("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.type_keys("Type another name", "typed again");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert!(committed.get().is_none(), "the request was answered before the later write was");
    answer.try_send(Ok(())).unwrap();
    fixture.app.settle().unwrap();
    assert!(matches!(committed.get(), Some(Ok(()))));
    assert_eq!(&*fixture.commits.borrow(), &["typed", "typed again"]);
    fixture.finish();
}

/// A boxed field that is off, or one that is on under a view at the off opacity.
struct DimmedField {
    editor: Entity<TextEditor>,
    enabled: bool,
}

impl DimmedField {
    fn new(input: InputKind, enabled: bool, window: &mut Window, cx: &mut App) -> Entity<Self> {
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let theme = GpuiWindowTheme::fixed(theme, cx);
        let editor = BoxedField::editor(
            EditorOptions {
                id: "region".into(),
                label: "Region".into(),
                placeholder: "Region".into(),
                input,
            },
            "us-east-1".into(),
            cx.new(|_| test_strings::english()),
            theme,
            window,
            cx,
        );
        editor.update(cx, |editor, cx| editor.set_enabled(enabled, window, cx));
        cx.new(|_| Self { editor, enabled })
    }
}

impl Render for DimmedField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .p_4()
            .w(px(232.))
            .when(self.enabled, |view| view.opacity(ThemeOpacity::OFF))
            .child(self.editor.clone())
    }
}

fn assert_a_turned_off_field_dims_as_a_whole(input: InputKind) {
    let mut painter = Painter::new();
    let off = painter.paint(|window, cx| DimmedField::new(input, false, window, cx));
    let dimmed = painter.paint(|window, cx| DimmedField::new(input, true, window, cx));
    // Each character is a glyph, or a round quad for a secret's, over the field's box.
    assert!(off.sprites.len() + off.quads.len() > "us-east-1".len());
    assert_eq!(off, dimmed);
}

mod dims_as_a_whole {
    use super::*;

    #[test]
    fn text() {
        assert_a_turned_off_field_dims_as_a_whole(InputKind::Text);
    }

    #[test]
    fn secret() {
        assert_a_turned_off_field_dims_as_a_whole(InputKind::Secret);
    }
}
