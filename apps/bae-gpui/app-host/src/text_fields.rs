use std::{cell::RefCell, rc::Rc, time::Duration};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearanceMode},
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiTheme, GpuiThemeTextStyle, SurfaceTone},
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter};
use bae_gpui_components::{CommittedTextField, FieldNote, GpuiTextField, GpuiToken};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_form_fields::{EditorOptions, InputKind, TextEditor};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Task, TestAppContext, Window, WindowAppearance, WindowHandle,
};

use crate::FakeApp;

struct FieldWindow {
    root: FocusHandle,
    field: Entity<CommittedTextField>,
    note: Option<SharedString>,
    theme: GpuiTheme,
}

impl Render for FieldWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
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
    app: FakeApp,
    input: HarnessWindow,
    window: WindowHandle<FieldWindow>,
    counter: ViewWorkCounter,
    commits: Rc<RefCell<Vec<String>>>,
}

impl Fixture {
    async fn open(value: String, note: Option<SharedString>, accent: AccentChoice) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let commits = Rc::new(RefCell::new(Vec::new()));
        let theme = GpuiTheme::resolve(
            GpuiAppearance { mode: GpuiAppearanceMode::Dark, accent, tone: SurfaceTone::Midnight },
            WindowAppearance::Dark,
        );
        let (counter, opening) = app.cx.update(|cx| {
            let counter = ViewWorkCounter::install(cx);
            let commits = commits.clone();
            let opening = cx.open_window(Default::default(), move |window, cx| {
                cx.new(|cx| {
                    let root = cx.focus_handle();
                    root.focus(window, cx);
                    let field = cx.new(|cx| {
                        CommittedTextField::new(
                            EditorOptions {
                                id: "name".into(),
                                label: "Name".into(),
                                placeholder: "Enter a name".into(),
                                input: InputKind::Text,
                            },
                            value,
                            theme,
                            move |text, _, _| {
                                commits.borrow_mut().push(text);
                                Task::ready(())
                            },
                            window,
                            cx,
                        )
                    });
                    field.read(cx).editor().clone().update(cx, |editor, _| editor.freeze_caret());
                    FieldWindow { root, field, note, theme }
                })
            });
            (counter, opening)
        });
        app.cx.run_until_parked();
        let window = opening.await.unwrap();
        let mut input = HarnessWindow::new(window.into(), &app.cx);
        input.visual.update(|window, _| window.activate_window());
        input.set_viewport();
        app.settle().unwrap();
        Self { app, input, window, counter, commits }
    }

    fn edit(&mut self, label: &'static str, action: impl FnOnce(&mut HarnessWindow)) {
        self.counter.take();
        action(&mut self.input);
        self.app.settle().unwrap();
        WorkBudget::discrete(label).check(&self.counter.take()).unwrap();
    }

    fn blur(&mut self) {
        self.counter.take();
        self.app
            .cx
            .update(|cx| {
                self.window.update(cx, |view, window, cx| {
                    view.root.focus(window, cx);
                })
            })
            .unwrap();
        self.app.settle().unwrap();
        WorkBudget::discrete("Leave the name field").check(&self.counter.take()).unwrap();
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
        self.counter.take();
        self.app.settle().unwrap();
        WorkBudget::discrete("Keep the settled name field still")
            .allow_draws(0, "The field has no pending visible work")
            .check(&self.counter.take())
            .unwrap();
        self.input.visual.update(|window, _| window.remove_window());
        self.app.finish();
    }
}

#[test]
fn commit_delay_is_stated() {
    assert_eq!(CommittedTextField::DELAY, Duration::from_millis(400));
}

#[gpui::test]
async fn an_untouched_field_sends_nothing(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.edit("Focus the name field", |window| window.click("name"));
    fixture.blur();
    assert!(fixture.commits.borrow().is_empty());
    fixture.edit("Focus the name field again", |window| window.click("name"));
    fixture.edit("Edit the name", |window| window.type_text("A"));
    fixture.advance(399);
    assert!(fixture.commits.borrow().is_empty());
    fixture.advance(1);
    assert_eq!(&*fixture.commits.borrow(), &[fixture.text()]);
    fixture.finish();
}

#[gpui::test]
async fn clearing_a_field_is_an_edit(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.edit("Focus the name field", |window| window.click("name"));
    fixture.edit("Select the name", |window| window.shortcut("ctrl-a"));
    fixture.edit("Clear the name", |window| window.shortcut("backspace"));
    assert!(fixture.text().is_empty());
    fixture.blur();
    assert_eq!(&*fixture.commits.borrow(), &[""]);
    fixture.advance(400);
    assert_eq!(&*fixture.commits.borrow(), &[""]);
    fixture.finish();
}

#[gpui::test]
async fn pending_edit_drains_once_before_blur(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.edit("Focus the name field", |window| window.click("name"));
    fixture.edit("Edit the name", |window| window.type_text("A"));
    let done = fixture
        .app
        .cx
        .update(|cx| {
            fixture.window.update(cx, |view, window, cx| {
                view.field.update(cx, |field, cx| field.drain(window, cx))
            })
        })
        .unwrap();
    fixture.app.settle().unwrap();
    done.await;
    fixture.blur();
    fixture.advance(400);
    assert_eq!(&*fixture.commits.borrow(), &[fixture.text()]);
    fixture.finish();
}

#[gpui::test]
async fn field_takes_the_keyboard(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("".into(), None, AccentChoice::Mint).await;
    fixture.edit("Tab into the name field", |window| window.shortcut("tab"));
    fixture.edit("Type into the focused name field", |window| window.type_text("A"));
    assert_eq!(fixture.text(), "A");
    fixture.finish();
}

#[gpui::test]
async fn field_left_unfocused(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("".into(), None, AccentChoice::Mint).await;
    fixture.edit("Type with no field focused", |window| window.type_text("A"));
    assert!(fixture.text().is_empty());
    fixture.finish();
}

#[gpui::test]
async fn field_editor_takes_the_accent(_cx: &mut TestAppContext) {
    for accent in [AccentChoice::Orchid, AccentChoice::Mint] {
        let mut fixture = Fixture::open("Home music".into(), None, accent).await;
        fixture.edit("Focus the name field", |window| window.click("name"));
        fixture.edit("Select the name", |window| window.shortcut("ctrl-a"));
        let color = fixture.app.cx.read(|cx| fixture.window.read(cx).unwrap().theme.accent());
        fixture.input.visual.update(|window, _| {
            assert!(window
                .painted_quads()
                .iter()
                .any(|quad| { quad.background == color.opacity(0.3).into() }));
        });
        fixture.finish();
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
        fixture.counter.take();
        fixture.input.activate_accessibility();
        fixture.app.settle().unwrap();
        WorkBudget::discrete("Activate accessibility")
            .allow_draws(1, "GPUI publishes the accessibility tree")
            .check(&fixture.counter.take())
            .unwrap();
        let tree = fixture.input.tree();
        assert!(tree["nodes"]
            .as_object()
            .unwrap()
            .values()
            .any(|node| node["aria"]["role"] == "Label" && node["aria"]["value"] == message));
        fixture.edit("Focus the named field", |window| {
            window.click_accessible("TextInput", "Name", "name");
        });
        fixture.finish();
    }
}

#[test]
fn name_reads_in_its_font_and_accent() {
    let token = GpuiToken::new("Artist");
    assert_eq!(token.name_in(0..6), Some("Artist"));
    assert!(GpuiThemeTextStyle::BODY.font().family.starts_with("Inter"));
}

#[test]
fn range_past_the_end_reads_nothing() {
    assert_eq!(GpuiToken::new("Artist").name_in(2..7), None);
}

#[gpui::test]
async fn stored_update_waits_for_the_editor_to_lose_focus(_cx: &mut TestAppContext) {
    let mut fixture = Fixture::open("Home music".into(), None, AccentChoice::Mint).await;
    fixture.edit("Focus the name field", |window| window.click("name"));
    fixture
        .app
        .cx
        .update(|cx| {
            fixture.window.update(cx, |view, window, cx| {
                view.field.update(cx, |field, cx| {
                    field.update_stored("Library name".into(), window, cx);
                });
            })
        })
        .unwrap();
    fixture.app.settle().unwrap();
    assert_eq!(fixture.text(), "Home music");
    fixture.blur();
    assert_eq!(fixture.text(), "Library name");
    assert!(fixture.commits.borrow().is_empty());
    fixture.finish();
}
