//! What the parts' fields send reaches the form in the order the person made it.

use bae_gpui_bae_kit::BridgeCandidateEditField;
use bae_gpui_bae_kit_services::{ReleaseEditForm, ReleaseFormChange};
use bae_gpui_components::CommittedTextField;
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use bae_gpui_release_editing::{GpuiInlineField, InlineFieldOptions, ReleaseFieldWriter};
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
    let options = InlineFieldOptions {
        id: id.into(),
        label: id.into(),
        placeholder: "\u{2014}".into(),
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
            setup.theme,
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

fn retype(
    fixture: &mut ComponentWindow<EditorHost<TwoFields>>,
    field: &'static str,
    value: &'static str,
) {
    fixture.input.click(field);
    fixture.input.shortcut("ctrl-a");
    fixture.input.type_text(value);
    fixture.input.shortcut("enter");
    fixture.app.cx.run_until_parked();
}

#[gpui::test]
async fn an_answer_that_is_late_holds_the_edit_after_it(_cx: &mut TestAppContext) {
    let mut fixture = open().await;
    let (first, first_held) = async_channel::unbounded();
    let (second, second_held) = async_channel::unbounded();
    let view = fixture.window;
    fixture.app.cx.update(|cx| {
        view.update(cx, |host, _, _| host.held.extend([first_held, second_held])).unwrap();
    });

    retype(&mut fixture, "title", "Open Water");
    retype(&mut fixture, "year", "2001");
    second.send_blocking(()).unwrap();
    fixture.app.cx.run_until_parked();
    assert!(changes(&fixture).is_empty(), "the second edit waits for the first one's answer");

    first.send_blocking(()).unwrap();
    fixture.app.cx.run_until_parked();
    assert_eq!(
        changes(&fixture),
        [
            sent(BridgeCandidateEditField::AlbumTitle, "Open Water"),
            sent(BridgeCandidateEditField::PressingYear, "2001"),
        ]
    );
    let values = fixture.app.cx.read(|cx| view.read(cx).unwrap().form.edit());
    assert_eq!(
        (values.album_title.as_str(), values.pressing.year.as_str()),
        ("Open Water", "2001")
    );
    fixture.finish();
}

#[gpui::test]
async fn a_commit_of_the_focused_field_sends_its_text_once(_cx: &mut TestAppContext) {
    let mut fixture = open().await;
    fixture.input.click("year");
    fixture.input.shortcut("ctrl-a");
    fixture.input.type_text("2001");
    let view = fixture.window;
    let committed = fixture.app.cx.update(|cx| {
        view.update(cx, |host, window, cx| host.commands.commit_active_edits(window, cx)).unwrap()
    });
    fixture.app.cx.run_until_parked();
    committed.await;
    fixture.app.cx.executor().advance_clock(CommittedTextField::DELAY);
    fixture.app.cx.run_until_parked();
    assert_eq!(changes(&fixture), [sent(BridgeCandidateEditField::PressingYear, "2001")]);
    fixture.finish();
}
