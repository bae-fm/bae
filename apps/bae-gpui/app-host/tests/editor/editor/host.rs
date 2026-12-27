//! A window that shows one part of the release editor over a fake form, which takes each change
//! the part sends and shows the part what it gets back.

use std::{collections::VecDeque, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeCandidateEditField, BridgeCredited, BridgePressingOffers, BridgeRawReleaseEdit,
};
use bae_gpui_bae_kit_services::{ImageStore, ReleaseEditForm, ReleaseEditing, ReleaseFormChange};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::{EditingCommitCommands, OpenWebPage};
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeImages, FakePeople, FakePeopleFixtures, FakeReleaseEdit,
    FakeReleaseEditForm, FakeReleaseEditSnapshot, FakeReleaseEditing, OwedAnswers,
};
use bae_gpui_release_editing::{CreditsEditAction, PeoplePickerServices, ReleaseFieldWriter};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::strings_in,
    FakeApp,
};
pub(super) use bae_gpui_app_host::editor_fixtures::{
    change_album_people, opening, people_services, people_services_over,
};

/// Writes `value` into the field of `form` that `field` names, as core stores a field's text.
pub(super) fn set_field(
    form: &mut FakeReleaseEditSnapshot,
    field: BridgeCandidateEditField,
    value: &str,
) {
    let values = &mut form.values;
    let stored = match field {
        BridgeCandidateEditField::AlbumTitle => &mut values.album_title,
        BridgeCandidateEditField::AlbumYear => &mut values.album_year,
        BridgeCandidateEditField::PressingYear => &mut values.pressing.year,
    };
    value.clone_into(stored);
}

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
    pub(super) line: OwedAnswers,
    /// The window's pictures, whose decodes a settle waits for.
    pub(super) images: ImageStore<FakeImages>,
    /// What answers each picture that `images` asks for.
    pub(super) fake_images: Arc<FakeImages>,
    pub(super) unanswered: UnansweredCount,
}

impl PartSetup {
    /// Sends each edit of the album's credits to the form.
    pub(super) fn album_credits_edit(&self) -> CreditsEditAction {
        let writer = self.writer.clone();
        Rc::new(move |edit, window, cx| {
            drop(writer.send(move |_| ReleaseFormChange::AlbumPeople(edit), window, cx));
        })
    }

    /// What a people picker reads with, over `fixtures`.
    pub(super) fn people_services(
        &self,
        fixtures: FakePeopleFixtures,
        cx: &mut App,
    ) -> PeoplePickerServices<FakePeople, FakeImages> {
        let open: OpenWebPage = Rc::new(|page, _, _| panic!("no test opens {page}"));
        self.people_services_keeping(fixtures, open, cx).0
    }

    /// What a people picker reads with, over the fake core of `fixtures`, which the test keeps
    /// to change.
    pub(super) fn people_services_keeping(
        &self,
        fixtures: FakePeopleFixtures,
        open_web_page: OpenWebPage,
        cx: &mut App,
    ) -> (PeoplePickerServices<FakePeople, FakeImages>, Arc<FakePeople>) {
        let people = Arc::new(FakePeople::new(self.line.clone(), Arc::new(fixtures)));
        let (theme, strings) = (self.theme.clone(), self.strings.clone());
        let (images, unanswered) = (self.images.clone(), self.unanswered.clone());
        let services = people_services_over(
            people.clone(),
            images,
            theme,
            strings,
            unanswered,
            open_web_page,
            cx,
        );
        (services, people)
    }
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
        Self::open_in("en-US", opening, change, build, show).await
    }

    /// Opens the window as [`Self::open`] does, in `language`.
    pub(super) async fn open_in(
        language: &'static str,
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
            let strings = strings_in(language).into_entity(cx);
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
            let setup = PartSetup {
                values: form.edit(),
                offers: form.pressing_offers(),
                writer,
                commands: commands.clone(),
                theme: window_theme.clone(),
                form: form.clone(),
                stack: stack.clone(),
                strings: strings.clone(),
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
