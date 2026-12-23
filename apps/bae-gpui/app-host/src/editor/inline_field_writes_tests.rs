//! What the parts' fields send reaches the form in the order the person made it.

use bae_gpui_bae_kit::BridgeCandidateEditField;
use bae_gpui_bae_kit_services::{ReleaseEditForm, ReleaseFormChange};
use bae_gpui_components::CommittedTextField;
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use bae_gpui_form_fields::{EditorOptions, InputKind};
use bae_gpui_release_editing::{GpuiInlineField, InlineFieldOptions, ReleaseFieldWriter};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, TestAppContext,
    Window,
};

use super::host::{opening, EditorHost, PartSetup};
use crate::component_window::ComponentWindow;

/// The album title's and the pressing year's fields.
struct TwoFields {
    title: Entity<GpuiInlineField>,
    year: Entity<GpuiInlineField>,
}

fn field(
    setup: &PartSetup,
    id: &'static str,
    value: String,
    named: BridgeCandidateEditField,
    window: &mut Window,
    cx: &mut Context<TwoFields>,
) -> Entity<GpuiInlineField> {
    let editor = EditorOptions {
        id: id.into(),
        label: id.into(),
        placeholder: "\u{2014}".into(),
        input: InputKind::Text,
    };
    let options = InlineFieldOptions {
        editor,
        large: false,
        quiet: false,
        fits_value: false,
        empty_mark: true,
    };
    let writer: ReleaseFieldWriter = setup.writer.clone();
    let field = cx.new(|cx| {
        GpuiInlineField::new(
            options,
            value,
            setup.theme.clone(),
            &setup.commands,
            move |value, window, cx| {
                let change =
                    move |_: &mut gpui::App| ReleaseFormChange::Field { field: named, value };
                writer.send(change, window, cx)
            },
            window,
            cx,
        )
    });
    let committed: Entity<CommittedTextField> = field.read(cx).field().clone();
    committed.read(cx).editor().clone().update(cx, |editor, _| editor.freeze_caret());
    field
}

impl TwoFields {
    fn new(setup: PartSetup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let values = setup.values.clone();
        Self {
            title: field(
                &setup,
                "title",
                values.album_title,
                BridgeCandidateEditField::AlbumTitle,
                window,
                cx,
            ),
            year: field(
                &setup,
                "year",
                values.pressing.year,
                BridgeCandidateEditField::PressingYear,
                window,
                cx,
            ),
        }
    }
}

impl Render for TwoFields {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().child(self.title.clone()).child(self.year.clone())
    }
}

fn change(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    match change {
        ReleaseFormChange::Field { field: BridgeCandidateEditField::AlbumTitle, value } => {
            form.values.album_title.clone_from(value)
        }
        ReleaseFormChange::Field { field: BridgeCandidateEditField::PressingYear, value } => {
            form.values.pressing.year.clone_from(value)
        }
        other => panic!("these fields send a title or a year, not {other:?}"),
    }
}

async fn open() -> ComponentWindow<EditorHost<TwoFields>> {
    EditorHost::open(opening(), change, TwoFields::new, |fields, form, window, cx| {
        let values = form.edit();
        let title = values.album_title;
        fields.title.update(cx, |field, cx| field.set_value(title, window, cx));
        let year = values.pressing.year;
        fields.year.update(cx, |field, cx| field.set_value(year, window, cx));
    })
    .await
}

/// The changes the fake form has taken, in order.
fn changes(fixture: &ComponentWindow<EditorHost<TwoFields>>) -> Vec<String> {
    let calls = fixture.app.host.line.calls().into_iter();
    calls.filter(|call| call.name == "release_edit.change").map(|call| call.arguments).collect()
}

fn sent(field: BridgeCandidateEditField, value: &str) -> String {
    format!("{:?}", ReleaseFormChange::Field { field, value: value.into() })
}

fn type_text(fixture: &mut ComponentWindow<EditorHost<TwoFields>>, value: &str) {
    for character in value.chars() {
        fixture.input("Type a character", |window| window.type_text(&character.to_string()));
    }
}

/// Clicks into a field and types `value` over what it shows.
fn retype(fixture: &mut ComponentWindow<EditorHost<TwoFields>>, field: &'static str, value: &str) {
    fixture.input("Focus the field", |window| window.click(field));
    fixture.input("Select the field's text", |window| window.shortcut("ctrl-a"));
    type_text(fixture, value);
}

/// Has the form answer its next changes only when the test sends on the returned channels.
fn hold_answers(
    fixture: &mut ComponentWindow<EditorHost<TwoFields>>,
) -> [async_channel::Sender<()>; 2] {
    let (first, first_held) = async_channel::unbounded();
    let (second, second_held) = async_channel::unbounded();
    let view = fixture.window;
    fixture.app.cx.update(|cx| {
        view.update(cx, |host, _, _| host.held.extend([first_held, second_held])).unwrap();
    });
    [first, second]
}

fn answer(fixture: &mut ComponentWindow<EditorHost<TwoFields>>, held: &async_channel::Sender<()>) {
    fixture.app.counted(WorkBudget::discrete("The form answers"), |_| {
        held.send_blocking(()).unwrap();
    });
}

/// What the title's and the year's fields show.
fn shown(fixture: &ComponentWindow<EditorHost<TwoFields>>) -> [String; 2] {
    let view = fixture.window;
    fixture.app.cx.read(|cx| {
        let fields = view.read(cx).unwrap().part.read(cx);
        [&fields.title, &fields.year]
            .map(|field| field.read(cx).field().read(cx).editor().read(cx).text().to_owned())
    })
}

#[gpui::test]
async fn an_answer_that_is_late_holds_the_edit_after_it(_cx: &mut TestAppContext) {
    let mut fixture = open().await;
    let [first, second] = hold_answers(&mut fixture);

    retype(&mut fixture, "title", "Open Water");
    retype(&mut fixture, "year", "2001");
    fixture.input("Press Return", |window| window.shortcut("enter"));
    answer(&mut fixture, &second);
    assert!(changes(&fixture).is_empty(), "the second edit waits for the first one's answer");

    answer(&mut fixture, &first);
    assert_eq!(
        changes(&fixture),
        [
            sent(BridgeCandidateEditField::AlbumTitle, "Open Water"),
            sent(BridgeCandidateEditField::PressingYear, "2001"),
        ]
    );
    let view = fixture.window;
    let values = fixture.app.cx.read(|cx| view.read(cx).unwrap().form.edit());
    assert_eq!(
        (values.album_title.as_str(), values.pressing.year.as_str()),
        ("Open Water", "2001")
    );
    assert_eq!(shown(&fixture), ["Open Water", "2001"]);
    fixture.finish();
}

#[gpui::test]
async fn an_older_answer_leaves_the_newer_text_in_its_field(_cx: &mut TestAppContext) {
    let mut fixture = open().await;
    let [first, second] = hold_answers(&mut fixture);

    retype(&mut fixture, "title", "Open");
    fixture.app.counted(WorkBudget::discrete("Stop typing"), |app| {
        app.cx.executor().advance_clock(CommittedTextField::DELAY);
    });
    type_text(&mut fixture, " Water");
    fixture.input("Leave for the year", |window| window.click("year"));
    answer(&mut fixture, &first);
    assert_eq!(shown(&fixture), ["Open Water", "1997"]);

    answer(&mut fixture, &second);
    assert_eq!(shown(&fixture), ["Open Water", "1997"]);
    assert_eq!(
        changes(&fixture),
        [
            sent(BridgeCandidateEditField::AlbumTitle, "Open"),
            sent(BridgeCandidateEditField::AlbumTitle, "Open Water"),
        ]
    );
    fixture.finish();
}

#[gpui::test]
async fn a_stored_update_that_arrives_as_the_focus_leaves_keeps_the_unsent_text(
    _cx: &mut TestAppContext,
) {
    let mut fixture = open().await;
    retype(&mut fixture, "title", "Open");
    fixture.app.counted(WorkBudget::discrete("Stop typing"), |app| {
        app.cx.executor().advance_clock(CommittedTextField::DELAY);
    });
    type_text(&mut fixture, " Water");
    let view = fixture.window;
    // One update moves the focus and hands the field a stored value, before the draw that tells
    // the field it was left.
    fixture.app.counted(
        WorkBudget::discrete("Leave as the stored title changes")
            .allow_draws(3, "GPUI draws the focus's move, the sent title and the form's answer"),
        |app| {
            app.cx.update(|cx| {
                view.update(cx, |host, window, cx| {
                    host.root.focus(window, cx);
                    let title = host.part.read(cx).title.clone();
                    title.update(cx, |title, cx| title.set_value("Elsewhere".into(), window, cx));
                })
                .unwrap()
            });
        },
    );
    assert_eq!(shown(&fixture), ["Open Water", "1997"]);
    assert_eq!(
        changes(&fixture),
        [
            sent(BridgeCandidateEditField::AlbumTitle, "Open"),
            sent(BridgeCandidateEditField::AlbumTitle, "Open Water"),
        ]
    );
    fixture.finish();
}

#[gpui::test]
async fn a_commit_of_the_focused_field_sends_its_text_once(_cx: &mut TestAppContext) {
    let mut fixture = open().await;
    retype(&mut fixture, "year", "2001");
    let view = fixture.window;
    let mut committed = None;
    fixture.app.counted(WorkBudget::discrete("Commit the field with the focus"), |app| {
        committed = Some(app.cx.update(|cx| {
            view.update(cx, |host, _, cx| host.commands.commit_active_edits(cx)).unwrap()
        }));
    });
    committed.expect("the form's host asked for a commit").await;
    fixture.app.counted(
        WorkBudget::discrete("Wait past the typing pause")
            .allow_draws(0, "The committed field has no pending visible work"),
        |app| app.cx.executor().advance_clock(CommittedTextField::DELAY),
    );
    assert_eq!(changes(&fixture), [sent(BridgeCandidateEditField::PressingYear, "2001")]);
    assert_eq!(shown(&fixture), ["Northern Sound", "2001"]);
    fixture.finish();
}
