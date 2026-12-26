//! A saved release's editor in its sheet, over fake core.

use std::{rc::Rc, sync::Arc};

pub(super) use bae_gpui_app_host::editor_fixtures::{saved, Galleries};
use bae_gpui_app_host::{editor_fixtures::saved_release_parts, release_gallery, stage::theme};
use bae_gpui_bae_kit::{
    bridge_validation_reason_key, bridge_words::LocalizedFailure, theme::GpuiWindowTheme,
    BridgeCandidateEditField, BridgeCoverImageSource, BridgeError, BridgeLabelChange,
    BridgeMessage, BridgePictureFit, BridgeValidationReason,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, ReleaseEditing, ReleaseFormChange};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeCandidateSearch, FakeImages, FakePeopleFixtures, FakeReleaseEdit,
    FakeReleaseEditSnapshot, FakeReleaseEditing,
};
use bae_gpui_release_editing::{EditorPictures, GpuiAlbumEdit, GpuiReleaseEditorView};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AnyView, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, Styled, Task, Window,
};

use super::release_editor_interaction_tests_pressing::{change_rows, field_values};
use crate::{component_window::ComponentWindow, pictures::png, test_strings::english, FakeApp};

pub(super) use release_gallery::RELEASE;

pub(super) const ALBUM: &str = "album";
/// The action bar's buttons.
pub(super) const SAVE: &str = "release-editor-identify-save";
pub(super) const CANCEL: &str = "release-editor-identify-cancel";
/// The buttons of the question before a save deletes track data.
pub(super) const ALERT_SAVE: &str = "alert-answer-0";
pub(super) const ALERT_CANCEL: &str = "alert-answer-1";

/// The line that states why a form can't be saved.
pub(super) fn reason_line(reason: BridgeValidationReason) -> String {
    let key = bridge_validation_reason_key(reason);
    english().message(&BridgeMessage { key, args: Vec::new() }).into_owned()
}

/// The line that states `error`.
pub(super) fn error_line(error: &BridgeError) -> String {
    error.localized_line(&english()).expect("a failure the editor states has a line")
}

/// What a change makes of a form that a test gives no rule for: it differs from the saved one,
/// with the text that fields send as core holds it. Its rows stay, so that a test finds the same
/// card after each press.
pub(super) fn changed(
    before: &FakeReleaseEditSnapshot,
    edit: &FakeReleaseEdit,
) -> Result<FakeReleaseEditSnapshot, BridgeError> {
    let mut after = before.clone();
    after.changed = true;
    match edit {
        FakeReleaseEdit::Change(ReleaseFormChange::Field { field, value }) => {
            let values = &mut after.values;
            let stored = match field {
                BridgeCandidateEditField::AlbumTitle => &mut values.album_title,
                BridgeCandidateEditField::AlbumYear => &mut values.album_year,
                BridgeCandidateEditField::PressingYear => &mut values.pressing.year,
            };
            stored.clone_from(value);
        }
        FakeReleaseEdit::Change(change @ ReleaseFormChange::Labels(rows))
            if rows.iter().all(|row| {
                matches!(
                    row,
                    BridgeLabelChange::Name { .. } | BridgeLabelChange::CatalogNumber { .. }
                )
            }) =>
        {
            change_rows(&mut after, change)
        }
        _ => {}
    }
    Ok(after)
}

pub(super) struct SavedRoot {
    stack: Entity<Presentations>,
    root: FocusHandle,
    /// The read that opens the sheet.
    _opening: Option<Task<()>>,
    /// The editor in the window itself, as a pane shows it.
    pane: Option<AnyView>,
}

impl Render for SavedRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().children(self.pane.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The window with the sheet, and the fake core it reads and calls.
pub(super) struct SavedEditor {
    pub(super) window: ComponentWindow<SavedRoot>,
    pub(super) editing: Rc<FakeReleaseEditing>,
    pub(super) search: Rc<FakeCandidateSearch>,
    pub(super) alert: Entity<AppErrorAlert>,
    /// Answers the reads of the release's cover gallery.
    pub(super) galleries: Galleries,
    /// Answers the pictures' reads.
    pub(super) images: Arc<FakeImages>,
}

/// What the window's people pickers and pictures read, beside the form.
#[derive(Default)]
pub(super) struct Fixtures {
    pub(super) people: FakePeopleFixtures,
    /// The pictures that have bytes to read.
    pub(super) pictures: Vec<BridgeCoverImageSource>,
    /// Pictures that each read their own bytes at every size.
    pub(super) covers: Vec<(BridgeCoverImageSource, Vec<u8>)>,
}

/// Where the editor shows.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Shown {
    Sheet,
    /// In the window itself, which keeps it open after a save.
    Pane,
}

/// What the window's build hands back to the test.
struct Built {
    alert: Entity<AppErrorAlert>,
}

fn image_store(app: &mut FakeApp, core: Arc<FakeImages>) -> ImageStore<FakeImages> {
    let images = ImageStore::new(core, app.cx.executor());
    let decoding = images.clone();
    app.also_await(move |_| decoding.unanswered_images());
    images
}

impl SavedEditor {
    /// The sheet of the release over `form`, once its reads have answered. `change` is what the
    /// fake form makes of each change.
    pub(super) async fn open(
        form: FakeReleaseEditSnapshot,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
    ) -> Self {
        Self::open_answering(form, change, |_| {}).await
    }

    /// [`Self::open`] with the fake editing set up by `prepare` before the sheet opens.
    pub(super) async fn open_answering(
        form: FakeReleaseEditSnapshot,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
        prepare: impl FnOnce(&FakeReleaseEditing),
    ) -> Self {
        Self::open_in(Shown::Sheet, form, change, prepare).await
    }

    pub(super) async fn open_in(
        shown: Shown,
        form: FakeReleaseEditSnapshot,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
        prepare: impl FnOnce(&FakeReleaseEditing),
    ) -> Self {
        Self::open_over(shown, form, Fixtures::default(), change, prepare).await
    }

    /// The sheet over `form`, whose people pickers and pictures read `fixtures`.
    pub(super) async fn open_with(
        form: FakeReleaseEditSnapshot,
        fixtures: Fixtures,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
        prepare: impl FnOnce(&FakeReleaseEditing),
    ) -> Self {
        Self::open_over(Shown::Sheet, form, fixtures, change, prepare).await
    }

    async fn open_over(
        shown: Shown,
        form: FakeReleaseEditSnapshot,
        fixtures: Fixtures,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
        prepare: impl FnOnce(&FakeReleaseEditing),
    ) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let editing = FakeReleaseEditing::new(line.clone(), RELEASE.into(), form, change);
        prepare(&editing);
        let search = Rc::new(FakeCandidateSearch::new(line.clone()));
        let galleries = Galleries::default();
        let fake_images = Arc::new(FakeImages::new(line.clone()));
        let Fixtures { people: people_fixtures, pictures, covers } = fixtures;
        for (cover, bytes) in covers {
            fake_images.answer_picture_at_every_size(&cover, Ok(Some(bytes)));
        }
        for picture in pictures {
            let content = ImageContent::from(picture);
            // The sides the sheet, its lightbox and the Images section ask for in a window at
            // scale 1.
            let thumbnail = ImageStore::<FakeImages>::pixel_width(128., 1.);
            fake_images.answer_image(&content, thumbnail, BridgePictureFit::Cover, Ok(Some(png())));
            for side in release_gallery::PIXELS {
                let fit = BridgePictureFit::Contain;
                fake_images.answer_image(&content, side as u32, fit, Ok(Some(png())));
            }
        }
        let images = image_store(&mut app, fake_images.clone());
        let opened = editing.open(RELEASE.into());
        let opened = match shown {
            Shown::Sheet => None,
            Shown::Pane => {
                let answer = app.cx.update(|cx| cx.spawn(async move |_| opened.await));
                app.settle().unwrap();
                Some(answer.await.expect("the fake opens the form it was given"))
            }
        };

        let (built, built_parts) = std::sync::mpsc::channel::<Built>();
        let build = {
            let (editing, search, line) = (editing.clone(), search.clone(), line.clone());
            let galleries = galleries.clone();
            move |window: &mut Window, cx: &mut Context<SavedRoot>| {
                let root = cx.focus_handle();
                let theme = GpuiWindowTheme::fixed(theme(), cx);
                let strings = english().into_entity(cx);
                let stack = cx.new(|cx| {
                    Presentations::new(
                        root.clone(),
                        theme.clone(),
                        strings.clone(),
                        true,
                        window,
                        cx,
                    )
                });
                let alert = cx.new(AppErrorAlert::new);
                let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
                let parts = saved_release_parts(
                    line.clone(),
                    editing,
                    search,
                    galleries,
                    images,
                    people_fixtures,
                    ui,
                    stack.clone(),
                    theme,
                    strings,
                    cx,
                );
                let (opening, pane) = match opened {
                    Some(form) => {
                        let view = cx.new(|cx| {
                            let pictures = EditorPictures::Release;
                            GpuiReleaseEditorView::new(
                                parts,
                                RELEASE.into(),
                                form,
                                pictures,
                                window,
                                cx,
                            )
                        });
                        (None, Some(AnyView::from(view)))
                    }
                    None => {
                        let opening = GpuiAlbumEdit::open(
                            parts,
                            RELEASE.into(),
                            "Harbor Songs".into(),
                            ALBUM.into(),
                            |_, _| {},
                            window,
                            cx,
                        );
                        (Some(opening), None)
                    }
                };
                built.send(Built { alert }).expect("the test waits for the window");
                SavedRoot { stack, root, _opening: opening, pane }
            }
        };
        let mut window = ComponentWindow::open_in(app, build).await;
        window.input.resize(size(px(1200.), px(1100.)));
        window.app.settle().unwrap();
        let Built { alert } = built_parts.recv().expect("the window was built");
        Self { window, editing, search, alert, galleries, images: fake_images }
    }

    /// Whether the sheet shows.
    pub(super) fn is_open(&mut self) -> bool {
        self.window.shows("release-edit-close")
    }

    /// Put `text` in place of the album's title, which the field sends as it loses the focus.
    pub(super) fn retitle(&mut self, text: &str) {
        self.window.input("Focus the album's title", |window| window.click("album-title"));
        self.window.input.shortcut("cmd-a");
        self.window.input.shortcut("ctrl-a");
        self.window.input.type_text(text);
        self.window.app.settle().unwrap();
    }

    /// Press `id`, held to a discrete input's budget.
    pub(super) fn press(&mut self, interaction: &'static str, id: &'static str) {
        self.press_answering(interaction, id, 0);
    }

    /// [`Self::press`] for a press whose `answers` each show in a draw of their own.
    pub(super) fn press_answering(
        &mut self,
        interaction: &'static str,
        id: &'static str,
        answers: usize,
    ) {
        let budget = WorkBudget::discrete(interaction)
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.window.counted(budget, |input| input.click(id));
    }

    /// Pick the line `line` of the Metadata menu, then accept what it asks.
    pub(super) fn run_metadata_command(&mut self, line: &'static str, answers: usize) {
        self.ask_metadata_command(line);
        self.accept_metadata_command(answers);
    }

    /// Pick the line `line` of the Metadata menu, which asks before it runs.
    pub(super) fn ask_metadata_command(&mut self, line: &'static str) {
        self.press("Open the Metadata menu", "release-editor-identify-metadata");
        self.press("Pick the command", line);
    }

    /// Accept what the picked command asks.
    pub(super) fn accept_metadata_command(&mut self, answers: usize) {
        self.press_answering("Accept the question", ALERT_SAVE, answers);
    }

    /// The error that the window's alert states.
    pub(super) fn alert_message(&mut self) -> Option<String> {
        let (alert, id) = (self.alert.clone(), self.window.window.window_id());
        self.window.app.cx.update(|cx| alert.update(cx, |alert, cx| alert.place_pending(id, cx)));
        self.window.app.settle().unwrap();
        self.window.shown_error(&self.alert)
    }

    /// Whether one of the editor's fields reads `text`.
    pub(super) fn field_reads(&mut self, text: &str) -> bool {
        field_values(&mut self.window).iter().any(|value| value == text)
    }

    /// Leave the title's field, which sends what was typed into it.
    pub(super) fn leave_title(&mut self) {
        self.press_answering("Leave the title", "album-year", 1);
    }

    /// Whether the window paints a line that contains `words`.
    pub(super) fn paints(&mut self, words: &str) -> bool {
        self.window.input.painted_words().iter().any(|line| line.contains(words))
    }

    /// How many lines the window paints that read `words`.
    pub(super) fn painted(&mut self, words: &str) -> usize {
        self.window.input.painted_words().iter().filter(|line| *line == words).count()
    }

    /// How many spinners a screen reader hears.
    pub(super) fn spinners(&mut self) -> usize {
        self.window.input.activate_accessibility();
        let nodes = self.window.input.read_in_order().into_iter();
        nodes.filter(|node| node["aria"]["role"] == "ProgressIndicator").count()
    }

    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        self.window.calls(name)
    }

    pub(super) fn finish(self) {
        self.window.finish();
    }
}
