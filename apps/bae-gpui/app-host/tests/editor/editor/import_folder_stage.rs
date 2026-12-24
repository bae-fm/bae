//! A found folder's pane in a window of its own over a fake core, with the candidates it shows.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeCandidateCards, BridgeCandidateDraftSummary, BridgeCandidateImages,
    BridgeCandidateRuntimeSnapshot, BridgeCandidateTracks, BridgeCoverImageSource, BridgeError,
    BridgeFileVersion, BridgeIdentifyState, BridgeImportCandidateHead, BridgeMappingImage,
    BridgeMetadataPresentation, BridgeSearchCards, BridgeSearchHead, BridgeSearchSources,
    BridgeShownIdentifyState,
};
use bae_gpui_bae_kit_services::{ConfigStore, ImageStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeBridgeHost, FakeCandidateSearch, FakeImages,
    FakeImportCandidateQueries, FakeImportPictures, FakeImporter, FakePeople, FakePeopleFixtures,
    FakePictureText, FakePreviewAudio, RecordedCall,
};
use bae_gpui_fixtures::pressings;
use bae_gpui_import_confirmation::CoverServices;
use bae_gpui_release_editing::{
    FindOnlineBrowserParts, FindOnlineWindow, GpuiImportFolder, ImportFolderHost,
    ImportFolderParts, ImportFolderPlaces, ImportMappingServices,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_picks::{follow_picks, CandidatePicks},
    desktop_subscriptions::ImportSelectionObservation,
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    Styled, Subscription, Task, Window,
};

use super::{
    host::people_services,
    release_editor_stage::album_services,
    release_table_fixtures::{one_side, track_row},
};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    import_fixtures::{candidate_head, candidate_summary},
    pictures,
    test_strings::strings_in,
    FakeApp,
};

/// The two folders the tests select between.
pub(super) const FIRST: &[u8] = b"first";
pub(super) const SECOND: &[u8] = b"second";

pub(super) type Folder = GpuiImportFolder<FakeImporter, FakePreviewAudio, FakePeople, FakeImages>;

pub(super) struct Host {
    pub(super) folder: Entity<Folder>,
    stack: Entity<Presentations>,
    root: FocusHandle,
    _following: [Subscription; 2],
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.folder.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The folder's one picture file.
fn picture_of(key: &[u8]) -> BridgeFileVersion {
    BridgeFileVersion { path: key.to_vec(), size: 1, modified_at_ns: 0 }
}

/// One folder as each of its reads answers it.
pub(super) struct Reads {
    pub(super) head: BridgeImportCandidateHead,
    pub(super) summary: Option<BridgeCandidateDraftSummary>,
    pub(super) tracks: Option<BridgeCandidateTracks>,
    pub(super) images: Option<BridgeCandidateImages>,
    /// Whether the pane opens on Find online, which then reads the folder's matches.
    finds: bool,
}

impl Reads {
    /// A draft of two tracks beside one picture, whose pane opens where `opens_on` says.
    pub(super) fn draft(key: &[u8], title: &str, opens_on: BridgeMetadataPresentation) -> Self {
        let picture = BridgeMappingImage {
            file_id: "cover.jpg".into(),
            name: "cover.jpg".into(),
            file: picture_of(key),
        };
        Self {
            finds: matches!(opens_on, BridgeMetadataPresentation::FindOnline),
            head: candidate_head(key, "audio", opens_on),
            summary: Some(candidate_summary(title, "1987")),
            tracks: Some(BridgeCandidateTracks {
                sides: one_side(vec![track_row(1), track_row(2)]),
            }),
            // A pane that opens on Find online shows no picture.
            images: (!matches!(opens_on, BridgeMetadataPresentation::FindOnline))
                .then(|| BridgeCandidateImages { images: vec![picture] }),
        }
    }
}

/// Owes what Find online reads of the folder once it opens: one album of two pressings.
fn owe_identify(identify: &FakeCandidateSearch) {
    let second = pressings::Listed { id: "hr-1043", catalog: "HR-1043", ..pressings::cd() };
    let rows = vec![pressings::pressing(pressings::cd()), pressings::pressing(second)];
    let groups = vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)];
    let state = BridgeIdentifyState::Found {
        run: None,
        track_count: 2,
        narrowed_out_count: 0,
        folder_check: None,
        offers_shared_album: false,
    };
    identify.owe_runtime(BridgeCandidateRuntimeSnapshot {
        identify_state: BridgeShownIdentifyState::State { state },
        has_groups: true,
    });
    identify.owe_cards(BridgeCandidateCards { groups });
    identify.owe_search_head(BridgeSearchHead { typed: None, signals: None });
    identify.owe_search_sources(BridgeSearchSources { sources: Vec::new() });
    identify.owe_search_cards(BridgeSearchCards { groups: Vec::new() });
}

pub(super) struct FolderStage {
    pub(super) window: ComponentWindow<Host>,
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
            pictured.answer_picture(source, 128, Ok(pictures::png()));
        }
        let images = ImageStore::new(pictured, app.cx.executor());
        let decoding = images.clone();
        app.also_await(move |_| decoding.unanswered_images());
        let errors: Rc<RefCell<Vec<String>>> = Rc::default();
        let imported: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
        let shown_folders: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
        let showing = shown_folders.clone();
        let built: Rc<RefCell<Option<Built>>> = Rc::default();
        let (commands, reads, queries) = (importer.clone(), identify.clone(), candidates.clone());
        let (told, started, made) = (errors.clone(), imported.clone(), built.clone());
        let preview = Arc::new(FakePreviewAudio { line: line.clone(), play: Some(Ok(())) });
        let asked = line.clone();
        let cover_reads = Rc::new(FakeImportPictures::new(line.clone()));
        let asked_covers = cover_reads.clone();
        let window = ComponentWindow::open_in(app, move |window, cx| {
            let strings = cx.new(|_| strings_in("en-US"));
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
            let following = follow_picks(&picks, &pane, cx);
            let editing = EditingCommitCommands::new(cx);
            let fields = editing.clone();
            let commit: bae_gpui_services::commit_fields::CommitFields =
                Rc::new(move |cx| fields.commit_active_edits(cx));
            let shown = told.clone();
            let mapping = Rc::new(ImportMappingServices::new(
                commands.clone(),
                pane.clone(),
                picks.clone(),
                commit.clone(),
                preview,
                Rc::new(|_, name, _, _, _| panic!("nothing opens {name}")),
                Rc::new(|_, file, _, _| panic!("nothing opens {file}")),
                Rc::new(move |error, _| shown.borrow_mut().push(error.line.clone())),
                strings.clone(),
                unanswered.clone(),
            ));
            let alert = cx.new(AppErrorAlert::new);
            let ui = cx.new(|cx| UiStore::new(alert, cx));
            let mut config = fake_config("library");
            config.discogs_usable = true;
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
                open_record: Rc::new(|_, _, _| panic!("nothing opens a record")),
                select_destination: Rc::new(|_, _, _| panic!("nothing picks a destination")),
                import: Rc::new(move |key, _, _| started.borrow_mut().push(key)),
            };
            let line = asked;
            let people = people_services(
                line.clone(),
                images.clone(),
                theme.clone(),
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
            );
            let parts = ImportFolderParts::new(
                host,
                mapping,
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
                Rc::new(strings_in("en-US")),
                theme,
            );
            let folder = cx.new(|cx| GpuiImportFolder::new(parts, window, cx));
            *made.borrow_mut() = Some((pane, picks));
            Host { folder, stack, root, _following: following }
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
            pane.update(cx, |pane, cx| pane.selection_changed(Some(key), cx));
        });
        self.window.app.settle().unwrap();
    }

    /// Answers each read of the selected folder but the one of its left out audio, without
    /// whose answer the pane goes on showing what it showed.
    pub(super) fn answer_all_but_left_out(&mut self, reads: Reads) {
        let key = reads.head.candidate.candidate_key.clone();
        self.candidates.head.answer(key.clone(), Some(reads.head));
        self.candidates.summary.answer(key.clone(), reads.summary);
        self.candidates.album_artists.answer(key.clone(), None);
        self.candidates.tracks.answer(key.clone(), reads.tracks);
        self.candidates.files.answer(key.clone(), None);
        self.candidates.images.answer(key.clone(), reads.images);
        self.candidates.filed_album.answer(key, None);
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

    /// The text of each field the window shows, as a screen reader reads it.
    pub(super) fn values(&mut self) -> Vec<String> {
        self.window.input.activate_accessibility();
        self.window.app.settle().unwrap();
        let nodes = self.window.input.read_in_order().into_iter();
        nodes.filter_map(|node| node["aria"]["value"].as_str().map(str::to_owned)).collect()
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

    /// Types `text` into the field with the focus, each character its own input.
    pub(super) fn type_text(&mut self, text: &str) {
        for character in text.chars() {
            let typed = character.to_string();
            self.window.input("Type a character", |input| input.type_text(&typed));
        }
    }

    pub(super) fn calls(&self, name: &str) -> Vec<RecordedCall> {
        let calls = self.window.app.host.line.calls();
        calls.into_iter().filter(|call| call.name == name).collect()
    }

    pub(super) fn has(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    /// Whether `words` are painted anywhere in the window.
    pub(super) fn paints(&mut self, words: &str) -> bool {
        let painted = self.window.input.painted_words().into_iter();
        // A block of text ties its last words together with a space that does not break.
        painted.map(|painted| painted.replace('\u{a0}', " ")).any(|painted| painted == words)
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
