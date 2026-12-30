//! A found folder's pane in a window of its own over a fake core, with the candidates it shows.

use std::{cell::RefCell, collections::BTreeSet, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeCandidateDraftSummary, BridgeCoverGallery, BridgeCoverGalleryRequest,
    BridgeCoverImageSource, BridgeError, BridgeMetadataPresentation, BridgePictureFit,
};
use bae_gpui_bae_kit_services::{ConfigStore, ImageStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeBridgeHost, FakeCandidateSearch, FakeImages,
    FakeImportCandidateQueries, FakeImportPictures, FakeImporter, FakePeople, FakePeopleFixtures,
    FakePictureText, FakePreviewAudio, RecordedCall,
};
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_release_editing::{
    FindOnlineBrowserParts, FindOnlineWindow, GpuiImportFolder, ImportFolderHost,
    ImportFolderParts, ImportFolderPlaces, ImportMappingServices,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_picks::{follow_picks, CandidatePicks},
    desktop_subscriptions::ImportSelectionObservation,
    importer::ImporterWrites,
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, size, App, AppContext, Entity, Task};

use super::{host::people_services, release_editor_stage::album_services};
use crate::{
    component_window::{self, dark_theme, ComponentWindow, PaneHost},
    pictures,
    test_strings::strings_in,
    FakeApp,
};

pub(super) use bae_gpui_app_host::folder_fixtures::{
    owe_identify, picture_of, Reads, FIRST, SECOND,
};

pub(super) type Folder = GpuiImportFolder<FakeImporter, FakePreviewAudio, FakePeople, FakeImages>;

pub(super) struct FolderStage {
    pub(super) window: ComponentWindow<PaneHost<Folder>>,
    pub(super) importer: Arc<FakeImporter>,
    pub(super) identify: Rc<FakeCandidateSearch>,
    pub(super) candidates: Arc<FakeImportCandidateQueries>,
    pub(super) cover_reads: Rc<FakeImportPictures>,
    pub(super) pane: Entity<ImportSelectionObservation>,
    pub(super) picks: Entity<CandidatePicks<FakeImporter>>,
    /// The lines of the errors the person was told of.
    pub(super) errors: Rc<RefCell<Vec<String>>>,
    /// The keys of the folders the pane asked to import.
    pub(super) imported: Rc<RefCell<Vec<Vec<u8>>>>,
    /// The paths the pane showed in the file manager.
    pub(super) shown: Rc<RefCell<Vec<Vec<u8>>>>,
    /// The pictures the pane asked to open, by file id.
    pub(super) opened: Rc<RefCell<Vec<String>>>,
    /// The web pages the pane opened.
    pub(super) opened_pages: Rc<RefCell<Vec<String>>>,
}

/// What the window's build hands back to the stage.
type Built = (Entity<ImportSelectionObservation>, Entity<CandidatePicks<FakeImporter>>);

impl FolderStage {
    /// The pane with no folder selected.
    pub(super) async fn open() -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let importer = FakeImporter::new(line.clone());
        let identify = Rc::new(FakeCandidateSearch::new(line.clone()));
        let candidates = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let pictured = Arc::new(FakeImages::new(line.clone()));
        for key in [FIRST, SECOND] {
            let source = BridgeCoverImageSource::Local { file: picture_of(key) };
            pictured.answer_picture(source, 128, BridgePictureFit::Cover, Ok(pictures::png()));
        }
        let images = ImageStore::new(pictured, app.cx.executor());
        let decoding = images.clone();
        app.also_await(move |_| decoding.unanswered_images());
        let errors: Rc<RefCell<Vec<String>>> = Rc::default();
        let imported: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
        let shown_folders: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
        let showing = shown_folders.clone();
        let opened: Rc<RefCell<Vec<String>>> = Rc::default();
        let opening = opened.clone();
        let opened_pages: Rc<RefCell<Vec<String>>> = Rc::default();
        let pages = opened_pages.clone();
        let built: Rc<RefCell<Option<Built>>> = Rc::default();
        let (commands, reads, queries) = (importer.clone(), identify.clone(), candidates.clone());
        let (told, started, made) = (errors.clone(), imported.clone(), built.clone());
        let preview = Arc::new(FakePreviewAudio { line: line.clone(), play: Some(Ok(())) });
        let asked = line.clone();
        let cover_reads = Rc::new(FakeImportPictures::new(line.clone()));
        let asked_covers = cover_reads.clone();
        let window = ComponentWindow::open_in(app, move |window, cx| {
            let strings = strings_in("en-US").into_entity(cx);
            let root = cx.focus_handle();
            root.focus(window, cx);
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let unanswered = UnansweredCount::default();
            let pane = cx.new(|_| {
                ImportSelectionObservation::new(
                    queries,
                    unanswered.clone(),
                    |error, _| panic!("{error}"),
                    |error| panic!("{error}"),
                )
            });
            let shown = told.clone();
            let picks = cx.new(|_| {
                CandidatePicks::new(
                    commands.clone(),
                    strings.clone(),
                    unanswered.clone(),
                    Rc::new(move |error, _| shown.borrow_mut().push(format!("{error}"))),
                    |error| panic!("{error}"),
                )
            });
            let shown = told.clone();
            let refused = move |error: DisplayError, _: &mut App| {
                shown.borrow_mut().push(error.line);
            };
            let following = follow_picks(&picks, &pane, refused, cx);
            let editing = EditingCommitCommands::new(cx);
            let fields = editing.clone();
            let commit: bae_gpui_services::commit_fields::CommitFields =
                Rc::new(move |cx| fields.commit_active_edits(cx));
            let shown = told.clone();
            let writes = ImporterWrites::default();
            let mapping = Rc::new(ImportMappingServices::new(
                commands.clone(),
                pane.clone(),
                picks.clone(),
                commit.clone(),
                writes.clone(),
                preview,
                Rc::new(|_, name, _, _, _| panic!("nothing opens {name}")),
                Rc::new(move |_, file, _, _| opening.borrow_mut().push(file)),
                Rc::new(move |error, _| shown.borrow_mut().push(error.line.clone())),
                strings.clone(),
                unanswered.clone(),
            ));
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let mut config = fake_config("library");
            config.discogs_key_needed = false;
            let seed = fake_seed();
            let store = ConfigStore::new(config, seed.saving, seed.recorded_storage, cx);
            let shown = told.clone();
            let browser = FindOnlineBrowserParts::new(
                commands,
                unanswered.clone(),
                reads,
                pane.clone(),
                picks.clone(),
                commit,
                store.config().clone(),
                FindOnlineWindow::new(
                    images.clone(),
                    strings.clone(),
                    theme.clone(),
                    stack.clone(),
                    cx.new(|_| SettingsNavigation::default()),
                    ui.clone(),
                ),
                Rc::new(|_, _| panic!("Settings does not open")),
                Rc::new(|url, _, _| panic!("nothing opens {url}")),
                Rc::new(move |error: BridgeError, _| shown.borrow_mut().push(format!("{error}"))),
                Rc::new(|error| panic!("{error}")),
            );
            let host = ImportFolderHost {
                places: ImportFolderPlaces {
                    show_in_queue: Rc::new(|_, _, _| panic!("nothing shows the queue")),
                    show_folder: Rc::new(move |folder, _, _| {
                        showing.borrow_mut().push(folder);
                        Task::ready(Ok(()))
                    }),
                    report: Rc::new(|error, _, _| panic!("{error:?}")),
                },
                view_in_library: Rc::new(|_, _, _| panic!("nothing shows the library")),
                open_web_page: Rc::new(move |url, _, _| pages.borrow_mut().push(url.to_string())),
                select_destination: Rc::new(|_, _, _| panic!("nothing picks a destination")),
                import: Rc::new(move |key, _, _| started.borrow_mut().push(key)),
            };
            let line = asked;
            let people = people_services(
                line.clone(),
                images.clone(),
                theme.clone(),
                strings.clone(),
                unanswered.clone(),
                FakePeopleFixtures::default(),
                cx,
            );
            let albums =
                album_services(line.clone(), theme.clone(), strings.clone(), unanswered.clone());
            let covers = CoverServices::new(
                images.clone(),
                ui,
                strings.clone(),
                theme.clone(),
                unanswered,
                Rc::new(|error| panic!("{error}")),
                Arc::new(FakePictureText::default()),
                Rc::new(|bug| panic!("The lightbox found a bug: {bug}")),
                Rc::new(|url, _, _| panic!("nothing opens {url}")),
            );
            let parts = ImportFolderParts::new(
                host,
                mapping,
                writes,
                browser,
                editing,
                people,
                albums,
                images,
                covers,
                asked_covers,
                store,
                stack.clone(),
                strings,
                theme,
            );
            let folder = cx.new(|cx| GpuiImportFolder::new(parts, window, cx));
            *made.borrow_mut() = Some((pane, picks));
            PaneHost { pane: folder, stack, root, following: following.into() }
        })
        .await;
        window.input.visual.simulate_resize(size(px(900.), px(1600.)));
        window.app.settle().unwrap();
        let (pane, picks) = built.borrow_mut().take().expect("the window was built");
        Self {
            window,
            importer,
            identify,
            candidates,
            cover_reads,
            pane,
            picks,
            errors,
            imported,
            shown: shown_folders,
            opened,
            opened_pages,
        }
    }

    /// The pane showing the folder at [`FIRST`], whose draft the pane opens on.
    pub(super) async fn showing_a_draft() -> Self {
        let mut stage = Self::open().await;
        stage.select(FIRST);
        stage.answer(Reads::draft(FIRST, "Northern Sound", BridgeMetadataPresentation::Draft));
        stage
    }

    pub(super) fn select(&mut self, key: &[u8]) {
        let (pane, key) = (self.pane.clone(), key.to_vec());
        self.window.app.cx.update(|cx| {
            let keys = BTreeSet::from([key.clone()]);
            pane.update(cx, |pane, cx| pane.take_selection(&keys, Some(key), cx));
        });
        self.window.app.settle().unwrap();
    }

    /// Answers each read of the selected folder but the one of its left out audio, without
    /// whose answer the pane goes on showing what it showed.
    pub(super) fn answer_all_but_left_out(&mut self, reads: Reads) {
        reads.answer_all_but_left_out(&self.candidates);
        self.window.app.settle().unwrap();
    }

    /// Answers each read of the selected folder.
    pub(super) fn answer(&mut self, reads: Reads) {
        let (key, finds) = (reads.head.candidate.candidate_key.clone(), reads.finds);
        self.answer_all_but_left_out(reads);
        self.candidates.left_out.answer(key, None);
        self.window.app.settle().unwrap();
        // Find online reads the folder's matches once the pane has opened on it.
        if finds {
            owe_identify(&self.identify);
            self.window.app.settle().unwrap();
        }
    }

    /// Presses the control at `id`, which opens Find online, and hands on what it reads.
    pub(super) fn open_find_online(&mut self, interaction: &'static str, id: &'static str) {
        let identify = self.identify.clone();
        let budget = WorkBudget::discrete(interaction)
            .allow_draws(7, "GPUI draws the press, the release and each of core's five answers");
        self.window.counted(budget, |input| {
            input.click(id);
            input.visual.run_until_parked();
            owe_identify(&identify);
        });
    }

    /// Clicks the cover, and answers the sheet's read of its pictures with none, `catalog_linked`
    /// saying whether a catalog links the folder.
    pub(super) fn open_cover_sheet(&mut self, catalog_linked: bool) {
        let opening = WorkBudget::discrete("Change cover")
            .allow_draws(3, "GPUI draws the press, the release and the sheet");
        self.window.counted(opening, |input| input.click("release-editor-cover"));
        let request = BridgeCoverGalleryRequest { candidate_key: FIRST.to_vec(), focus: None };
        let gallery = BridgeCoverGallery {
            catalog_linked,
            groups: Vec::new(),
            shows_strip: false,
            keeps_discogs_line: false,
            shown: None,
        };
        let answering = WorkBudget::discrete("The sheet's pictures answer")
            .allow_draws(2, "GPUI draws the answer and the sheet's height for it");
        self.window.app.counted(answering, |_| {
            self.cover_reads.galleries.answer(request, Some(gallery));
        });
    }

    /// The text of each field the window shows, as a screen reader reads it.
    pub(super) fn values(&mut self) -> Vec<String> {
        component_window::field_values(&mut self.window.app, &mut self.window.input)
    }

    /// Whether a field shows `text`.
    pub(super) fn fills(&mut self, text: &str) -> bool {
        self.values().iter().any(|value| value == text)
    }

    /// Confirms the alert that asks before the draft's metadata is replaced.
    pub(super) fn confirm(&mut self) {
        let budget = WorkBudget::discrete("Confirm")
            .allow_draws(3, "GPUI draws the press, the release and the alert's leaving");
        self.window.counted(budget, |input| input.click("alert-answer-0"));
    }

    /// Picks the first of the two pressings Find online lists.
    pub(super) fn pick_a_pressing(&mut self) {
        let budget = WorkBudget::discrete("Pick a pressing").allow_draws(
            4,
            "GPUI draws the press, the release, the row's spinner and core's answer to the pick",
        );
        self.window.counted(budget, |input| input.click("pressing:MusicBrainz:hr-1042-mb"));
    }

    /// Has core store `summary` as it makes the next write named `name`, so that the draft's
    /// read delivers it before the write answers, as a save does.
    pub(super) fn core_stores_next(&self, name: &str, summary: BridgeCandidateDraftSummary) {
        let candidates = self.candidates.clone();
        self.window.app.host.line.change_on_next_write(name, move || {
            candidates.summary.answer(FIRST.to_vec(), Some(summary));
        });
    }

    /// Types `text` into the field with the focus, each character its own input.
    pub(super) fn type_text(&mut self, text: &str) {
        self.window.type_keys("Type a character", text);
    }

    pub(super) fn calls(&self, name: &str) -> Vec<RecordedCall> {
        self.window.app.host.line.calls_of(name)
    }

    /// Leave the folder, which ends its reads, and close the window.
    pub(super) fn finish(self) {
        let pane = self.pane.clone();
        self.window.app.cx.update(|cx| {
            pane.update(cx, |pane, cx| pane.selection_changed(None, cx));
        });
        self.window.app.settle().unwrap();
        self.window.finish();
    }
}
