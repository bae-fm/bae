//! A window that shows one part of the release editor over a fake form, which takes each change
//! the part sends and shows the part what it gets back.

use std::collections::VecDeque;

use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeBarcodeRow, BridgeLabelRow, BridgeListPlace, BridgeMediaCount, BridgeMedium,
    BridgePackaging, BridgePressingFacts, BridgePressingOffers, BridgeRawLabelEdit,
    BridgeRawPressingEdit, BridgeRawReleaseEdit, BridgeReleaseArea, BridgeReleaseStatus,
};
use bae_gpui_bae_kit_services::{ReleaseEditForm, ReleaseEditing, ReleaseFormChange};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeReleaseEdit, FakeReleaseEditForm, FakeReleaseEditSnapshot,
    FakeReleaseEditing,
};
use bae_gpui_release_editing::ReleaseFieldWriter;
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    FakeApp,
};

/// What a part is built from.
pub(super) struct PartSetup {
    pub(super) values: BridgeRawReleaseEdit,
    pub(super) writer: ReleaseFieldWriter,
    pub(super) commands: EditingCommitCommands,
    pub(super) theme: Entity<GpuiWindowTheme>,
}

/// Shows a part the form that a change returned.
type Show<Part> = fn(&mut Part, &FakeReleaseEditForm, &mut Window, &mut Context<Part>);

pub(super) struct EditorHost<Part: Render> {
    pub(super) form: FakeReleaseEditForm,
    pub(super) part: Entity<Part>,
    pub(super) commands: EditingCommitCommands,
    show: Show<Part>,
    /// The next change is applied once the first of these has a value, so that a test decides
    /// when the form answers. With none left, a change is applied at once.
    pub(super) held: VecDeque<async_channel::Receiver<()>>,
    /// Takes the focus from a field.
    pub(super) root: FocusHandle,
}

impl<Part: Render> EditorHost<Part> {
    /// Opens a window on the part that `build` makes over `opening`. `change` is what the fake
    /// form makes of each change.
    pub(super) async fn open(
        opening: FakeReleaseEditSnapshot,
        change: fn(&mut FakeReleaseEditSnapshot, &ReleaseFormChange),
        build: fn(PartSetup, &mut Window, &mut Context<Part>) -> Part,
        show: Show<Part>,
    ) -> ComponentWindow<Self> {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let editing = FakeReleaseEditing::new(
            app.host.line.clone(),
            "release".into(),
            opening,
            move |before, edit| {
                let FakeReleaseEdit::Change(edit) = edit else {
                    panic!("the parts send changes alone, not {edit:?}");
                };
                let mut after = before.clone();
                change(&mut after, edit);
                Ok(after)
            },
        );
        let answer = editing.open("release".into());
        let answer = app.cx.update(|cx| cx.spawn(async move |_| answer.await));
        app.settle().unwrap();
        let form = answer.await.expect("the fake opens the form it was given");
        ComponentWindow::open_in(app, move |window, cx| {
            let root = cx.focus_handle();
            root.focus(window, cx);
            let host = cx.weak_entity();
            let writer = ReleaseFieldWriter::new(move |change, window, cx| {
                let host = host.clone();
                let held = host.update(cx, |host: &mut Self, _| host.held.pop_front());
                let held = held.expect("the host's window is open");
                window.spawn(cx, async move |cx| {
                    if let Some(held) = held {
                        held.recv().await.expect("the test answers each held change");
                    }
                    cx.update(|window, cx| {
                        host.update(cx, |host, cx| host.apply(change, window, cx))
                            .expect("the host's window is open");
                    })
                    .expect("the host's window is open");
                })
            });
            let commands = EditingCommitCommands::new(cx);
            let setup = PartSetup {
                values: form.edit(),
                writer,
                commands: commands.clone(),
                theme: GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx),
            };
            let part = cx.new(|cx| build(setup, window, cx));
            Self { form, part, commands, show, held: VecDeque::new(), root }
        })
        .await
    }

    fn apply(&mut self, change: ReleaseFormChange, window: &mut Window, cx: &mut Context<Self>) {
        self.form = self.form.changing(change).expect("the fake form takes the change");
        let (form, show) = (&self.form, self.show);
        self.part.update(cx, |part, cx| show(part, form, window, cx));
    }
}

impl<Part: Render> Render for EditorHost<Part> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let window_root = div()
            .size_full()
            .p(px(20.))
            .track_focus(&self.root)
            .child(div().w(px(560.)).child(self.part.clone()));
        ViewWorkCounter::root(window_root, cx)
    }
}

/// The form a test opens on: a pressing that names each of its facts once.
pub(super) fn opening() -> FakeReleaseEditSnapshot {
    let values = BridgeRawReleaseEdit {
        album_title: "Northern Sound".into(),
        album_person_assignments: Vec::new(),
        album_year: "1991".into(),
        pressing: BridgeRawPressingEdit {
            year: "1997".into(),
            labels: vec![BridgeLabelRow {
                label: BridgeRawLabelEdit {
                    name: "Harbor Records".into(),
                    catalog_number: "HR-1042".into(),
                },
                place: BridgeListPlace { labelled: true, adds_row: true },
                removal_name: "Harbor Records".into(),
            }],
            barcodes: vec![BridgeBarcodeRow {
                barcode: "000000000000".into(),
                place: BridgeListPlace { labelled: true, adds_row: true },
            }],
            facts: BridgePressingFacts {
                area: Some(BridgeReleaseArea::Country { code: "US".into() }),
                media: vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }],
                status: Some(BridgeReleaseStatus::Official),
                packaging: Some(BridgePackaging::JewelCase),
                discogs_details: Vec::new(),
            },
            media_is_empty: false,
            discogs_details_are_empty: true,
        },
    };
    let offers =
        BridgePressingOffers { media: vec![BridgeMedium::Cassette], discogs_details: Vec::new() };
    FakeReleaseEditSnapshot::new(values, offers)
}
