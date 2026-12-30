//! The Import section in a window of its own over a fake core.

use std::{cell::RefCell, path::Path, rc::Rc, sync::Arc};

use bae_gpui_app_host::{
    component_window,
    editor_fixtures::{album_services, opening, people_services, saved_release_parts, Galleries},
    folder_fixtures::{picture_of, Reads, FIRST, SECOND},
    import_fixtures::{folder_row, live, request},
    list_parts::{self, ListParts},
    pictures, release_gallery, stage, FakeApp,
};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings, BridgeCandidateAction, BridgeCandidateActionGroup, BridgeCandidateImages,
    BridgeCatalog, BridgeCoverImageSource, BridgeError, BridgeErrorCategory,
    BridgeFolderImageFocus, BridgeFolderImages, BridgeFolderImagesRequest,
    BridgeFolderImagesSnapshot, BridgeImportListCount, BridgeImportListItem,
    BridgeImportListRequest, BridgeImportListReveal, BridgeImportQueueSummary,
    BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeInvalidReason, BridgeMappingImage,
    BridgeMetadataPresentation, BridgePictureFit, BridgeReleaseEditHead, BridgeReleaseRecord,
    BridgeSelectionActionFailure, BridgeSelectionOffer, BridgeSelectionSummary,
    BridgeSingleSelection, BridgeTriageListLiveState, BridgeTriageRow, BridgeTriageTab,
    BridgeTriageTabCounts,
};
use bae_gpui_bae_kit_services::{ConfigStore, ImageContent, ImageStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::{EditingCommitCommands, ErrorAlert};
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeBridgeHost, FakeCandidateSearch, FakeImages,
    FakeImportCandidateQueries, FakeImportListFixtures, FakeImportListPage, FakeImportPictures,
    FakeImporter, FakeInvalidCandidateQueries, FakePeopleFixtures, FakePictureText,
    FakePreviewAudio, FakeReleaseEditing,
};
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_import_window::{GpuiImportWindow, GpuiImportWindowParts, ImportWindowHost};
use bae_gpui_release_editing::{FindOnlineBrowserParts, FindOnlineWindow};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_picks::{follow_picks, CandidatePicks},
    commit_fields::CommitFields,
    desktop_subscriptions::{
        follow_selected_row, ImportSelectionObservation, InvalidCandidateSelectionObservation,
    },
    import_folder_entry::ImportFolderEntry,
    import_list_slot::ImportListSlot,
    import_selection::ImportSelection,
    importer::ImporterWrites,
    settings_navigation::SettingsNavigation,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AppContext, Entity, IntoElement, Modifiers, MouseButton, ParentElement, Styled,
    Subscription, Task,
};
use tempfile::TempDir;

/// The key of the folder that failed the scan's checks.
pub(super) const BROKEN: &[u8] = b"broken";
pub(super) const RELEASE: &str = "release";
pub(super) const ALBUM: &str = "album";

/// The folder at [`BROKEN`] as the scan found it.
fn broken_folder() -> BridgeInvalidCandidate {
    BridgeInvalidCandidate {
        candidate_key: BROKEN.to_vec(),
        folder_path: BROKEN.to_vec(),
        source_folder_name: "Broken Folder".into(),
        watched_folder_path: b"/watch".to_vec(),
        separable: false,
        reason: BridgeInvalidReason::SameName { name: "01.flac".into() },
        tags: None,
        cover: None,
    }
}

pub(super) type Section = GpuiImportWindow<FakeImages>;

type Mounted = Rc<RefCell<Option<Entity<Section>>>>;

pub(super) struct SectionStage {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    mounted: Mounted,
    pub(super) candidates: Arc<FakeImportCandidateQueries>,
    pub(super) invalid: Arc<FakeInvalidCandidateQueries>,
    pub(super) identify: Rc<FakeCandidateSearch>,
    pub(super) cover_reads: Rc<FakeImportPictures>,
    pub(super) selection: Entity<ImportSelection>,
    /// The editor of the release an import made.
    pub(super) editing: Rc<FakeReleaseEditing>,
    /// The catalog search of the imported release's editor.
    pub(super) release_search: Rc<FakeCandidateSearch>,
    /// The galleries of the imported release's cover sheet.
    pub(super) galleries: Galleries,
    alert: Entity<AppErrorAlert>,
    menus: Entity<Presentations>,
    strings: Entity<Strings>,
    /// Opens the window's alerts, in a test that draws them.
    raising: Option<Entity<ErrorAlert>>,
    slot: Entity<ImportListSlot>,
    /// What the section asked of the window around it, in order.
    pub(super) asked: Rc<RefCell<Vec<String>>>,
    _following: Vec<Subscription>,
    _directory: TempDir,
}

fn summary(count: u64, single: Option<BridgeSingleSelection>) -> BridgeSelectionSummary {
    BridgeSelectionSummary { count, single, offers: Vec::new() }
}

/// The offer to run `action` over `count` folders.
fn offer(action: BridgeCandidateAction, count: u64) -> BridgeSelectionOffer {
    let group = match action {
        BridgeCandidateAction::ClearMetadata => BridgeCandidateActionGroup::Metadata,
        BridgeCandidateAction::Skip => BridgeCandidateActionGroup::Placement,
        _ => BridgeCandidateActionGroup::Importing,
    };
    BridgeSelectionOffer { action, count, enabled: true, group }
}

/// The offer to clear the metadata of `count` folders.
fn clear_offers(count: u64) -> Vec<BridgeSelectionOffer> {
    vec![offer(BridgeCandidateAction::ClearMetadata, count)]
}

/// Two folders selected, whose metadata the person can clear.
fn both() -> BridgeSelectionSummary {
    BridgeSelectionSummary { offers: clear_offers(2), ..summary(2, None) }
}

/// An import list of a library that watches a folder, or none, and lists no row, whose
/// selection answers for each set of folders the tests select.
fn fixtures(has_watched_folders: bool) -> FakeImportListFixtures {
    let mut fixtures = FakeImportListFixtures {
        summary: Some(BridgeImportQueueSummary { has_watched_folders, has_groups: false }),
        filters: Some(Vec::new()),
        ..Default::default()
    };
    let candidate = |key: &[u8]| Some(BridgeSingleSelection::Candidate { key: key.to_vec() });
    let selections = [
        (vec![], summary(0, None)),
        (vec![FIRST.to_vec()], summary(1, candidate(FIRST))),
        (vec![SECOND.to_vec()], summary(1, candidate(SECOND))),
        (vec![FIRST.to_vec(), SECOND.to_vec()], both()),
        (
            vec![BROKEN.to_vec()],
            summary(1, Some(BridgeSingleSelection::InvalidCandidate { key: BROKEN.to_vec() })),
        ),
    ];
    for (keys, answer) in selections {
        fixtures.selection.set(keys, vec![Ok(answer)]);
    }
    let count = BridgeImportListCount {
        rows: 0,
        narrowed: None,
        tabs: BridgeTriageTabCounts { pending: 0, done: 0, skipped: 0 },
    };
    fixtures.pages.set(request(), vec![Ok(FakeImportListPage { rows: Vec::new(), count })]);
    let keys = vec![FIRST.to_vec(), SECOND.to_vec()];
    let clear = (request(), BridgeCandidateAction::ClearMetadata, keys.clone());
    fixtures.action.set(clear, vec![Ok(Vec::new())]);
    // Combining both folders makes one release, which core names by the first folder.
    fixtures.combine.set((request(), keys.clone()), vec![Ok(FIRST.to_vec())]);
    // Separating the first folder makes two releases of it, which are then selected.
    fixtures.separate.set((request(), vec![FIRST.to_vec()]), vec![Ok(keys)]);
    fixtures
}

impl SectionStage {
    /// The section of a library that watches a folder, with no folder selected.
    pub(super) async fn open() -> Self {
        Self::open_over(true).await
    }

    pub(super) async fn open_over(has_watched_folders: bool) -> Self {
        Self::open_with(fixtures(has_watched_folders)).await
    }

    /// The section over the import list `fixtures` answers.
    async fn open_with(fixtures: FakeImportListFixtures) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let mounted: Mounted = Rc::default();
        let drawn = mounted.clone();
        let (mut window, menus) = stage::stacked(&app, move |_, _, _| {
            div().size_full().children(drawn.borrow().clone()).into_any_element()
        })
        .await;
        window.resize(size(px(1100.), px(1600.)));
        let parts = ListParts::new(&mut app, menus.clone(), fixtures);
        let ListParts {
            slot,
            rows,
            store,
            ui,
            alert,
            selection,
            outbox,
            images,
            pictures: pictured,
            theme,
            strings,
            directory,
            ..
        } = parts;
        let line = app.host.line.clone();
        // The sides the pane's tiles and cover, the lightbox and its strip ask for in this window
        // at scale 1. A folder's picture is as many pixels across as the folder's place in
        // this list, so a painted picture tells whose it is.
        let thumbnail = ImageStore::<FakeImages>::pixel_width(128., 1.);
        let sides = release_gallery::PIXELS.map(|side| side as u32);
        for (pixels, key) in (1..).zip([FIRST, SECOND]) {
            let source = BridgeCoverImageSource::Local { file: picture_of(key) };
            let content = ImageContent::from(source);
            for side in sides.into_iter().chain([128, 132, thumbnail, 1556]) {
                for fit in [BridgePictureFit::Cover, BridgePictureFit::Contain] {
                    let png = pictures::blank_png(pixels, pixels);
                    pictured.answer_image(&content, side, fit, Ok(Some(png)));
                }
            }
        }
        let decoding = images.clone();
        app.also_await(move |_| decoding.unanswered_images());
        let importer = FakeImporter::new(line.clone());
        let candidates = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let invalid = Arc::new(FakeInvalidCandidateQueries::new(line.clone()));
        let identify = Rc::new(FakeCandidateSearch::new(line.clone()));
        let cover_reads = Rc::new(FakeImportPictures::new(line.clone()));
        let asked: Rc<RefCell<Vec<String>>> = Rc::default();
        let settings = app.cx.update(|cx| cx.new(|_| SettingsNavigation::default()));
        // The pane's reads, which the tests answer one at a time, as the settling does not.
        let unanswered = UnansweredCount::default();

        let mut form = opening();
        let record = BridgeReleaseRecord {
            catalog: BridgeCatalog::MusicBrainz,
            url: "https://example.com/release".parse().expect("a valid address"),
        };
        let records = Some(vec![record]);
        form.head = Some(BridgeReleaseEditHead {
            cover: None,
            source_audio: None,
            records,
            discogs_page: None,
        });
        form.tracks = Some(Vec::new());
        // Save is on from the start, with nothing to type first.
        form.changed = true;
        let (drawn_menus, drawn_strings) = (menus.clone(), strings.clone());
        let editing =
            FakeReleaseEditing::new(line.clone(), RELEASE.into(), form, |form, _| Ok(form.clone()));
        let opened = editing.clone();
        let release_search = Rc::new(FakeCandidateSearch::new(line.clone()));
        let galleries = Galleries::default();

        let (section_parts, following) = app.cx.update(|cx| {
            let observation = cx.new(|_| {
                ImportSelectionObservation::new(
                    candidates.clone(),
                    unanswered.clone(),
                    |error, _| panic!("{error}"),
                    |error| panic!("{error}"),
                )
            });
            let invalid_observation = cx.new(|_| {
                InvalidCandidateSelectionObservation::new(
                    invalid.clone(),
                    unanswered.clone(),
                    |error, _| panic!("{error}"),
                    |error| panic!("{error}"),
                )
            });
            let followed = follow_selected_row(
                &selection,
                observation.clone(),
                invalid_observation.clone(),
                cx,
            );
            let picks = cx.new(|_| {
                CandidatePicks::new(
                    importer.clone(),
                    strings.clone(),
                    unanswered.clone(),
                    Rc::new(|error, _| panic!("{error}")),
                    |error| panic!("{error}"),
                )
            });
            let picking =
                follow_picks(&picks, &observation, |error, _| panic!("{}", error.line), cx);
            let editing = EditingCommitCommands::new(cx);
            let commit: CommitFields = {
                let editing = editing.clone();
                Rc::new(move |cx| editing.commit_active_edits(cx))
            };
            let seed = fake_seed();
            let mut config = fake_config("library");
            config.discogs_key_needed = false;
            let config = ConfigStore::new(config, seed.saving, seed.recorded_storage, cx);
            let browser = FindOnlineBrowserParts::new(
                importer.clone(),
                unanswered.clone(),
                identify.clone(),
                observation.clone(),
                picks.clone(),
                commit,
                config.config().clone(),
                FindOnlineWindow::new(
                    images.clone(),
                    strings.clone(),
                    theme.clone(),
                    menus.clone(),
                    settings.clone(),
                    ui.clone(),
                ),
                Rc::new(|_, _| panic!("Settings does not open")),
                Rc::new(|url, _, _| panic!("nothing opens {url}")),
                Rc::new(|error: BridgeError, _| panic!("{error}")),
                Rc::new(|error| panic!("{error}")),
            );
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
                ui.clone(),
                strings.clone(),
                theme.clone(),
                unanswered.clone(),
                Rc::new(|error| panic!("{error}")),
                Arc::new(FakePictureText::default()),
                Rc::new(|bug| panic!("The lightbox found a bug: {bug}")),
                Rc::new(|url, _, _| panic!("nothing opens {url}")),
            );
            let editor = saved_release_parts(
                line.clone(),
                opened,
                release_search.clone(),
                galleries.clone(),
                images.clone(),
                FakePeopleFixtures::default(),
                ui.clone(),
                menus.clone(),
                theme.clone(),
                strings.clone(),
                Rc::new(|url, _, _| panic!("nothing opens {url}")),
                cx,
            );
            let folder_entry =
                Rc::new(ImportFolderEntry::new(importer.clone(), ui.clone(), strings.clone()));
            let (viewed, shown, revealed) = (asked.clone(), asked.clone(), asked.clone());
            let host = ImportWindowHost {
                file_panels: Rc::new(|_, _| panic!("no file picker opens")),
                show_folder: Rc::new(move |folder, _, _| {
                    let folder = String::from_utf8_lossy(&folder).into_owned();
                    shown.borrow_mut().push(format!("show {folder}"));
                    Task::ready(Ok(()))
                }),
                reveal: Rc::new(move |folder: &Path, _| {
                    revealed.borrow_mut().push(format!("reveal {}", folder.display()));
                }),
                report_file_manager: Rc::new(|error, _, _| panic!("{error:?}")),
                view_in_library: Rc::new(move |album, _, _| {
                    viewed.borrow_mut().push(format!("view {album}"));
                }),
                open_web_page: Rc::new(|url, _, _| panic!("nothing opens {url}")),
                open_settings: Rc::new(|_, _| panic!("Settings does not open")),
                report_bug: Rc::new(|bug| panic!("The section found a bug: {bug}")),
            };
            let section_parts = GpuiImportWindowParts::new(
                importer.clone(),
                ImporterWrites::default(),
                Arc::new(FakePreviewAudio { line: line.clone(), play: Some(Ok(())) }),
                store,
                slot.clone(),
                rows,
                selection.clone(),
                ui.clone(),
                settings,
                observation,
                invalid_observation,
                picks,
                theme.clone(),
                strings.clone(),
                menus.clone(),
                images.clone(),
                outbox,
                browser,
                editing,
                people,
                albums,
                covers,
                cover_reads.clone(),
                editor,
                config,
                folder_entry,
                host,
                unanswered.clone(),
            );
            (section_parts, [followed].into_iter().chain(picking).collect::<Vec<_>>())
        });

        slot.update(&mut app.cx, ImportListSlot::show);
        // The window has an alert, so an error it reports waits for it.
        let id = window.visual.update(|window, _| window.window_handle().window_id());
        alert.update(&mut app.cx, |alert, cx| alert.place_pending(id, cx));
        app.settle().unwrap();
        let section = window
            .visual
            .update(|window, cx| cx.new(|cx| GpuiImportWindow::new(section_parts, window, cx)));
        *mounted.borrow_mut() = Some(section);
        let mut stage = Self {
            app,
            window,
            mounted,
            candidates,
            invalid,
            identify,
            cover_reads,
            selection,
            editing,
            release_search,
            galleries,
            alert,
            menus: drawn_menus,
            strings: drawn_strings,
            raising: None,
            slot,
            asked,
            _following: following,
            _directory: directory,
        };
        stage.redraw();
        stage
    }

    pub(super) fn redraw(&mut self) {
        self.window.visual.update(|window, _| window.refresh());
        self.app.settle().unwrap();
    }

    pub(super) fn settle(&mut self) {
        self.app.settle().unwrap();
    }

    /// Run `action` within `budget`.
    pub(super) fn counted(&mut self, budget: WorkBudget, action: impl FnOnce(&mut Self)) {
        list_parts::counted(self, |stage| &mut stage.app, budget, action);
    }

    /// The section whose selection of both folders offers `actions`, which core answers with no
    /// failure.
    pub(super) async fn offering_both(actions: &[BridgeCandidateAction]) -> Self {
        let mut fixtures = fixtures(true);
        let keys = vec![FIRST.to_vec(), SECOND.to_vec()];
        let offers = actions.iter().map(|&action| offer(action, 2)).collect();
        let both = BridgeSelectionSummary { offers, ..summary(2, None) };
        fixtures.selection.set(keys.clone(), vec![Ok(both)]);
        for &action in actions {
            fixtures.action.set((request(), action, keys.clone()), vec![Ok(Vec::new())]);
        }
        Self::open_with(fixtures).await
    }

    /// The section of a library whose Found tab lists the folder at [`FIRST`], whose row offers
    /// *Clear metadata*, which core answers for each set of folders with a failure for each
    /// folder of `refused`.
    pub(super) async fn listing_first(refused: &[&[u8]]) -> Self {
        Self::listing_first_offering(BridgeCandidateAction::ClearMetadata, refused).await
    }

    /// Does what [`Self::listing_first`] does, where the row offers `action` alone.
    pub(super) async fn listing_first_offering(
        action: BridgeCandidateAction,
        refused: &[&[u8]],
    ) -> Self {
        let mut fixtures = fixtures(true);
        let row = BridgeTriageRow {
            candidate_key: FIRST.to_vec(),
            live: BridgeTriageListLiveState { offers: vec![offer(action, 1)], ..live(None) },
            ..folder_row("first")
        };
        let item = BridgeImportListItem::Candidate { stable_key: "row".into(), row, group: None };
        let count = BridgeImportListCount {
            rows: 1,
            narrowed: None,
            tabs: BridgeTriageTabCounts { pending: 1, done: 0, skipped: 0 },
        };
        fixtures.pages = Default::default();
        fixtures.pages.set(request(), vec![Ok(FakeImportListPage { rows: vec![item], count })]);
        for keys in [vec![FIRST.to_vec()], vec![FIRST.to_vec(), SECOND.to_vec()]] {
            let failures = refused
                .iter()
                .map(|key| BridgeSelectionActionFailure {
                    candidate_key: key.to_vec(),
                    name: "Folder".into(),
                    error: BridgeError::diagnostic(
                        BridgeErrorCategory::Import,
                        "the metadata would not clear",
                    ),
                })
                .collect();
            fixtures.action.set((request(), action, keys), vec![Ok(failures)]);
        }
        Self::open_with(fixtures).await
    }

    /// The section of a library whose Skipped tab lists the folder at [`BROKEN`], which core
    /// reveals there.
    pub(super) async fn skipping_the_broken_folder() -> Self {
        let mut fixtures = fixtures(true);
        let mut skipped = request();
        skipped.view.tab = BridgeTriageTab::Skipped;
        let item = BridgeImportListItem::Invalid {
            stable_key: "broken".into(),
            invalid_candidate: broken_folder(),
        };
        let count = BridgeImportListCount {
            rows: 1,
            narrowed: None,
            tabs: BridgeTriageTabCounts { pending: 0, done: 0, skipped: 1 },
        };
        fixtures
            .pages
            .set(skipped.clone(), vec![Ok(FakeImportListPage { rows: vec![item], count })]);
        let reveal = BridgeImportListReveal { request: skipped, position: 0 };
        fixtures.reveal.set((request(), BROKEN.to_vec()), vec![Ok(Some(reveal))]);
        Self::open_with(fixtures).await
    }

    /// Answers each read of the selected folder, the one at [`BROKEN`].
    pub(super) fn answer_broken_folder(&mut self) {
        let key = BROKEN.to_vec();
        self.invalid.head.answer(key.clone(), Some(broken_folder()));
        let files = BridgeInvalidCandidateFiles { files: Vec::new() };
        self.invalid.files.answer(key.clone(), Some(files));
        self.invalid.images.answer(key, Some(BridgeCandidateImages { images: Vec::new() }));
        self.app.settle().unwrap();
    }

    /// The request whose rows the list shows.
    pub(super) fn shown_request(&self) -> Option<BridgeImportListRequest> {
        self.slot.read_with(&self.app.cx, |slot, _| slot.request().cloned())
    }

    /// Opens the menu of the list's row and picks the action it offers.
    pub(super) fn pick_from_the_row_menu(&mut self) {
        let texts = self.window.painted_texts();
        let (_, bounds) =
            texts.into_iter().find(|(text, _)| text == "Release").expect("the folder's row");
        let at = bounds.center();
        self.window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        self.window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
        self.settle();
        self.window.click("menu-line-0");
        self.settle();
    }

    /// [`Self::pick_from_the_row_menu`] of a row that offers an action that asks before it
    /// runs, and confirms.
    pub(super) fn confirm_from_the_row_menu(&mut self) {
        self.pick_from_the_row_menu();
        self.click("Confirm", "alert-answer-0", 1);
    }

    /// Click the control `id`, held to a discrete input's budget with `answers` draws beyond
    /// the press's own.
    pub(super) fn click(&mut self, interaction: &'static str, id: &'static str, answers: usize) {
        let budget = WorkBudget::discrete(interaction)
            .allow_draws(2 + answers, "GPUI draws the press, the release and each answer");
        self.counted(budget, |stage| stage.window.click(id));
    }

    /// Makes `keys` the selected folders.
    pub(super) fn select(&mut self, keys: &[&[u8]]) {
        self.pick(keys);
        self.app.settle().unwrap();
    }

    /// Picks `keys` as the selected folders. core owes what they are until the stage settles.
    pub(super) fn pick(&mut self, keys: &[&[u8]]) {
        let keys = keys.iter().map(|key| key.to_vec()).collect();
        let selection = self.selection.clone();
        self.app.cx.update(|cx| {
            selection.update(cx, |selection, cx| assert!(selection.select_only(keys, cx)))
        });
    }

    /// Answers each read of the selected folder.
    pub(super) fn answer(&mut self, reads: Reads) {
        let key = reads.head.candidate.candidate_key.clone();
        reads.answer_all_but_left_out(&self.candidates);
        self.app.settle().unwrap();
        self.candidates.left_out.answer(key, None);
        self.app.settle().unwrap();
    }

    /// Whether a field shows `text`, as a screen reader reads it.
    pub(super) fn fills(&mut self, text: &str) -> bool {
        let values = component_window::field_values(&mut self.app, &mut self.window);
        values.iter().any(|value| value == text)
    }

    /// The section showing the draft of the folder at [`FIRST`], titled `title`.
    pub(super) async fn showing_a_draft(title: &str) -> Self {
        let mut stage = Self::open().await;
        stage.select(&[FIRST]);
        stage.answer(Reads::draft(FIRST, title, BridgeMetadataPresentation::Draft));
        stage
    }

    pub(super) fn paints(&mut self, words: &str) -> bool {
        self.window.painted_words().iter().any(|painted| painted.contains(words))
    }

    pub(super) fn shows(&mut self, id: &'static str) -> bool {
        self.window.visual.debug_bounds(id).is_some()
    }

    pub(super) fn calls(&self, name: &str) -> Vec<String> {
        self.app.host.line.arguments(name)
    }

    /// The line of the error the window's alert shows, if it shows one.
    pub(super) fn error(&mut self) -> Option<String> {
        let window = self.window.visual.update(|window, _| window.window_handle().window_id());
        self.alert.read_with(&self.app.cx, |alert, _| {
            alert.shown_error(window).map(|error| error.line.clone())
        })
    }

    /// Dismisses the error the window's alert shows, which has the next one show.
    pub(super) fn dismiss_error(&mut self) {
        let window = self.window.visual.update(|window, _| window.window_handle().window_id());
        self.alert.update(&mut self.app.cx, |alert, cx| {
            let id = alert.shown(window).expect("an alert shows").id;
            alert.dismiss(id, cx);
        });
        self.app.settle().unwrap();
    }

    /// Draws the window's alerts from here on, as the app's windows do.
    pub(super) fn draw_alerts(&mut self) {
        let (alert, menus, strings) =
            (self.alert.clone(), self.menus.clone(), self.strings.clone());
        let raising = self
            .window
            .visual
            .update(|window, cx| cx.new(|cx| ErrorAlert::new(alert, menus, strings, window, cx)));
        self.raising = Some(raising);
        self.app.settle().unwrap();
    }

    /// Takes the section out of the window, as closing its library does.
    pub(super) fn close_section(&mut self) {
        *self.mounted.borrow_mut() = None;
        self.redraw();
    }

    /// Hands the folder lightbox the images of the folder at `key`, showing its one image.
    pub(super) fn show_folder_images(&mut self, key: &[u8]) {
        let image = BridgeMappingImage {
            file_id: "cover.jpg".into(),
            name: "cover.jpg".into(),
            file: picture_of(key),
        };
        let images = BridgeFolderImages {
            images: vec![image.clone()],
            focus: Some(BridgeFolderImageFocus { image, neighbors: None }),
        };
        self.cover_reads.owe_folder_images(BridgeFolderImagesSnapshot {
            request: Some(BridgeFolderImagesRequest {
                candidate_key: key.to_vec(),
                focus: Some("cover.jpg".into()),
            }),
            images: Some(images),
        });
        self.app.settle().unwrap();
    }

    /// Leave the folder, which ends its reads, close the section and close the window.
    pub(super) fn finish(mut self) {
        self.select(&[]);
        self.close_section();
        self.window.visual.update(|window, _| window.remove_window());
        let ends = self.slot.update(&mut self.app.cx, |slot, cx| slot.suspend(cx));
        drop(ends);
        let selection = self.selection.clone();
        let end = selection.update(&mut self.app.cx, |selection, cx| selection.suspend(cx));
        drop(end);
        self.app.settle().unwrap();
        self.app.finish();
    }
}
