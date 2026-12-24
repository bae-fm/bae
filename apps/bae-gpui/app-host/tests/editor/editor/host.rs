//! A window that shows one part of the release editor over a fake form, which takes each change
//! the part sends and shows the part what it gets back.

use std::{collections::VecDeque, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeBarcodeRow, BridgeCredited, BridgeDiscogsDetail, BridgeLabelRow, BridgeListPlace,
    BridgeMediaCount, BridgeMedium, BridgePressingFacts, BridgePressingOffers, BridgeRawLabelEdit,
    BridgeRawPressingEdit, BridgeRawReleaseEdit, BridgeReleaseArea, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    ImageStore, PersonReads, ReleaseEditForm, ReleaseEditing, ReleaseFormChange,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeImages, FakePeople, FakePeopleFixtures, FakeReleaseEdit,
    FakeReleaseEditForm, FakeReleaseEditSnapshot, FakeReleaseEditing, OwedAnswers,
};
use bae_gpui_picture_gallery::PictureServices;
use bae_gpui_release_editing::{CreditsEditAction, PeoplePickerServices, ReleaseFieldWriter};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window,
};

use super::people_fixtures::field_of;
use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::strings_in,
    FakeApp,
};

/// Reads the album's credits as the form has them.
pub(super) type AlbumCredits = Rc<dyn Fn(&App) -> Vec<BridgeCredited>>;

/// The album's credits, as `form`'s artist field lists them.
pub(super) fn album_credits_of(form: &FakeReleaseEditForm) -> Vec<BridgeCredited> {
    let fields = form.snapshot().album_artists.iter();
    fields.flat_map(|field| &field.credits).map(|credit| credit.credited.clone()).collect()
}

/// What a part is built from.
pub(super) struct PartSetup {
    pub(super) values: BridgeRawReleaseEdit,
    pub(super) offers: BridgePressingOffers,
    pub(super) writer: ReleaseFieldWriter,
    pub(super) commands: EditingCommitCommands,
    pub(super) theme: Entity<GpuiWindowTheme>,
    /// The form the editor opened on.
    pub(super) form: FakeReleaseEditForm,
    /// The window's menus and layers.
    pub(super) stack: Entity<Presentations>,
    /// The window's strings, which a part follows to a new language.
    pub(super) strings: Entity<Strings>,
    pub(super) credits: AlbumCredits,
    pub(super) line: OwedAnswers,
    /// The window's pictures, whose decodes a settle waits for.
    pub(super) images: ImageStore<FakeImages>,
    /// What answers each picture that `images` asks for.
    pub(super) fake_images: Arc<FakeImages>,
    pub(super) unanswered: UnansweredCount,
}

/// The change that the album's people pickers send, which the form takes.
pub(super) fn change_album_people(form: &mut FakeReleaseEditSnapshot, change: &ReleaseFormChange) {
    match change {
        ReleaseFormChange::AlbumPeople(people) => form.album_artists = field_of(people),
        other => panic!("the picker sends the album's people, not {other:?}"),
    }
}

impl PartSetup {
    /// Sends each edit of the album's credits to the form, made of the credits it has then.
    pub(super) fn album_credits_edit(&self) -> CreditsEditAction {
        let (writer, latest) = (self.writer.clone(), self.credits.clone());
        Rc::new(move |edit, window, cx| {
            let latest = latest.clone();
            let change = move |cx: &mut App| {
                let mut people = latest(cx);
                edit.apply(&mut people);
                ReleaseFormChange::AlbumPeople(people)
            };
            drop(writer.send(change, window, cx));
        })
    }

    /// What a people picker reads with, over `fixtures`.
    pub(super) fn people_services(
        &self,
        fixtures: FakePeopleFixtures,
        cx: &mut App,
    ) -> PeoplePickerServices<FakePeople, FakeImages> {
        let (theme, strings) = (self.theme.clone(), self.strings.clone());
        let (line, images) = (self.line.clone(), self.images.clone());
        people_services(line, images, theme, strings, self.unanswered.clone(), fixtures, cx)
    }
}

/// What a people picker reads with, over `fixtures`.
pub(super) fn people_services(
    line: OwedAnswers,
    images: ImageStore<FakeImages>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
    fixtures: FakePeopleFixtures,
    cx: &mut App,
) -> PeoplePickerServices<FakePeople, FakeImages> {
    let people = Arc::new(FakePeople::new(line, Arc::new(fixtures)));
    let alert = cx.new(AppErrorAlert::new);
    let pictures = PictureServices::new(
        people.clone(),
        images.clone(),
        cx.new(|cx| UiStore::new(alert, cx)),
        strings,
        theme,
        Arc::new(RecordingBugReporter::default()),
        Rc::new(|error| panic!("A read did not cancel: {error}")),
        unanswered.clone(),
    );
    let artist_search = Rc::new(move |text| {
        people.clone().artist_search(text, Arc::new(RecordingBugReporter::default()))
    });
    PeoplePickerServices::new(pictures, images, unanswered, artist_search)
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
    held: VecDeque<async_channel::Receiver<()>>,
    /// Takes the focus from a field.
    pub(super) root: FocusHandle,
    stack: Entity<Presentations>,
    /// The window's strings, which a test gives a new language.
    pub(super) strings: Entity<Strings>,
}

impl<Part: Render> EditorHost<Part> {
    /// Opens a window on the part that `build` makes over `opening`. `change` is what the fake
    /// form makes of each change.
    pub(super) async fn open(
        opening: FakeReleaseEditSnapshot,
        change: impl Fn(&mut FakeReleaseEditSnapshot, &ReleaseFormChange) + Send + Sync + 'static,
        build: impl FnOnce(PartSetup, &mut Window, &mut Context<Part>) -> Part + 'static,
        show: Show<Part>,
    ) -> ComponentWindow<Self> {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let fake_images = Arc::new(FakeImages::new(line.clone()));
        let images = ImageStore::new(fake_images.clone(), app.cx.executor());
        let unanswered = UnansweredCount::default();
        let decoding = images.clone();
        app.also_await(move |_| decoding.unanswered_images());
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
                    Ok(())
                })
            });
            let commands = EditingCommitCommands::new(cx);
            let window_theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
            let strings = cx.new(|_| strings_in("en-US"));
            let stack = cx.new(|cx| {
                Presentations::new(
                    root.clone(),
                    window_theme.clone(),
                    strings.clone(),
                    true,
                    window,
                    cx,
                )
            });
            let host = cx.weak_entity();
            let credits = Rc::new(move |cx: &App| {
                let host = host.upgrade().expect("the host's window is open");
                album_credits_of(&host.read(cx).form)
            });
            let setup = PartSetup {
                values: form.edit(),
                offers: form.pressing_offers(),
                writer,
                commands: commands.clone(),
                theme: window_theme.clone(),
                form: form.clone(),
                stack: stack.clone(),
                strings: strings.clone(),
                credits,
                line,
                images,
                fake_images,
                unanswered,
            };
            let part = cx.new(|cx| build(setup, window, cx));
            Self { form, part, commands, show, held: VecDeque::new(), root, stack, strings }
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
            .relative()
            .p(px(20.))
            .track_focus(&self.root)
            .child(div().w(px(560.)).child(self.part.clone()))
            .child(self.stack.clone());
        ViewWorkCounter::root(window_root, cx)
    }
}

/// Has the form answer its next two changes only when the test sends on the returned channels.
pub(super) fn hold_answers<Part: Render>(
    fixture: &mut ComponentWindow<EditorHost<Part>>,
) -> [async_channel::Sender<()>; 2] {
    let (first, first_held) = async_channel::unbounded();
    let (second, second_held) = async_channel::unbounded();
    let view = fixture.window;
    fixture.app.cx.update(|cx| {
        view.update(cx, |host, _, _| host.held.extend([first_held, second_held])).unwrap();
    });
    [first, second]
}

/// Has the form answer the change whose channel is `held`.
pub(super) fn answer<Part: Render>(
    fixture: &mut ComponentWindow<EditorHost<Part>>,
    held: &async_channel::Sender<()>,
) {
    fixture.app.counted(WorkBudget::discrete("The form answers"), |_| {
        held.send_blocking(()).unwrap();
    });
}

/// The form a test opens on: a CD of two labels and one barcode, pressed in the US, whose status
/// and packaging nobody stated.
pub(super) fn opening() -> FakeReleaseEditSnapshot {
    let label = |name: &str, catalog_number: &str, labelled, adds_row| BridgeLabelRow {
        label: BridgeRawLabelEdit { name: name.into(), catalog_number: catalog_number.into() },
        place: BridgeListPlace { labelled, adds_row },
        removal_name: name.into(),
    };
    let values = BridgeRawReleaseEdit {
        album_title: "Northern Sound".into(),
        album_year: "1991".into(),
        pressing: BridgeRawPressingEdit {
            year: "1997".into(),
            labels: vec![
                label("Label A", "AB 100", true, false),
                label("Label B", "CL 719", false, true),
            ],
            barcodes: vec![BridgeBarcodeRow {
                barcode: "000000000000".into(),
                place: BridgeListPlace { labelled: true, adds_row: true },
            }],
            facts: BridgePressingFacts {
                area: Some(BridgeReleaseArea::Country { code: "US".into() }),
                media: vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }],
                status: None,
                packaging: None,
                discogs_details: Vec::new(),
            },
            media_is_empty: false,
            discogs_details_are_empty: true,
        },
    };
    let offers = BridgePressingOffers {
        media: vec![BridgeMedium::Vinyl, BridgeMedium::Cassette],
        discogs_details: vec![BridgeDiscogsDetail::Lp, BridgeDiscogsDetail::Remastered],
    };
    FakeReleaseEditSnapshot::new(values, offers)
}
