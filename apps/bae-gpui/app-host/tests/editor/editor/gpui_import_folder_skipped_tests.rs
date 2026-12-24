//! What a person does in a skipped folder's pane, over a fake core.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeCandidateImages, BridgeFileAudition, BridgeFileVersion, BridgeInvalidCandidate,
    BridgeInvalidCandidateFiles, BridgeInvalidReason, BridgeMappingFile, BridgeMappingImage,
    BridgeMappingRole, BridgePreviewTarget,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeImages, FakeImportCandidateQueries, FakeImporter,
    FakeInvalidCandidateQueries, FakePreviewAudio,
};
use bae_gpui_release_editing::{
    GpuiImportFolderSkipped, ImportFolderPlaces, ImportFolderSkippedParts, ImportMappingServices,
};
use bae_gpui_services::{
    candidate_picks::CandidatePicks,
    desktop_subscriptions::{ImportSelectionObservation, InvalidCandidateSelectionObservation},
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    Styled, TestAppContext, Window,
};

use super::release_table_fixtures::{assert_focus_order, named, owned};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    pictures,
    test_strings::strings_in,
    FakeApp,
};

const FIRST: &[u8] = b"first";
const SECOND: &[u8] = b"second";

type Pane = GpuiImportFolderSkipped<FakeImporter, FakePreviewAudio, FakeImages>;

struct Host {
    pane: Entity<Pane>,
    stack: Entity<Presentations>,
    root: FocusHandle,
}

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content =
            div().size_full().relative().child(self.pane.clone()).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

fn picture_of(key: &[u8]) -> BridgeFileVersion {
    BridgeFileVersion { path: key.to_vec(), size: 1, modified_at_ns: 0 }
}

fn folder(key: &[u8], name: &str) -> BridgeInvalidCandidate {
    BridgeInvalidCandidate {
        candidate_key: key.to_vec(),
        folder_path: key.to_vec(),
        source_folder_name: name.into(),
        watched_folder_path: b"/watch".to_vec(),
        separable: false,
        reason: BridgeInvalidReason::NoValidAudio,
        tags: None,
        cover: None,
    }
}

fn file(id: &str, role: BridgeMappingRole) -> BridgeMappingFile {
    BridgeMappingFile { file_id: id.into(), name: id.into(), size: 4_000, audition: None, role }
}

/// The folder's files: one that plays and one document.
fn files() -> BridgeInvalidCandidateFiles {
    let target = BridgePreviewTarget {
        path: b"loose.flac".to_vec(),
        name: "loose.flac".into(),
        start_sample: 0,
        end_sample: None,
    };
    let mut audio = file("loose.flac", BridgeMappingRole::Audio);
    audio.audition = Some(BridgeFileAudition { target, previewing: false });
    BridgeInvalidCandidateFiles {
        files: vec![audio, file("notes.log", BridgeMappingRole::Document)],
    }
}

/// Each file the pane asked to open: the folder's key, then the file.
type Opened = Rc<RefCell<Vec<(Vec<u8>, String)>>>;

struct Stage {
    window: ComponentWindow<Host>,
    reads: Arc<FakeInvalidCandidateQueries>,
    observation: Entity<InvalidCandidateSelectionObservation>,
    opened: Opened,
}

impl Stage {
    async fn open() -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let importer = FakeImporter::new(line.clone());
        let candidates = Arc::new(FakeImportCandidateQueries::new(line.clone()));
        let reads = Arc::new(FakeInvalidCandidateQueries::new(line.clone()));
        let pictured = Arc::new(FakeImages::new(line.clone()));
        for key in [FIRST, SECOND] {
            let source = bae_gpui_bae_kit::BridgeCoverImageSource::Local { file: picture_of(key) };
            pictured.answer_picture(source, 128, Ok(pictures::png()));
        }
        let images = ImageStore::new(pictured, app.cx.executor());
        let decoding = images.clone();
        app.also_await(move |_| decoding.unanswered_images());
        let opened = Opened::default();
        let built: Rc<RefCell<Option<Entity<InvalidCandidateSelectionObservation>>>> =
            Rc::default();
        let (queries, documents, shown_images, made) =
            (reads.clone(), opened.clone(), opened.clone(), built.clone());
        let preview = Arc::new(FakePreviewAudio { line, play: Some(Ok(())) });
        let window = ComponentWindow::open_in(app, move |window, cx| {
            let strings = cx.new(|_| strings_in("en-US"));
            let root = cx.focus_handle();
            root.focus(window, cx);
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            let unanswered = UnansweredCount::default();
            let observation = cx.new(|_| {
                InvalidCandidateSelectionObservation::new(
                    queries,
                    unanswered.clone(),
                    |error, _| panic!("{error}"),
                    |error| panic!("{error}"),
                )
            });
            // The skipped folder's pane changes nothing, so its mapping's draft is never read.
            let draft = cx.new(|_| {
                ImportSelectionObservation::new(
                    candidates,
                    unanswered.clone(),
                    |error, _| panic!("{error}"),
                    |error| panic!("{error}"),
                )
            });
            let picks = cx.new(|_| {
                CandidatePicks::new(
                    importer.clone(),
                    strings.clone(),
                    unanswered.clone(),
                    Rc::new(|error, _| panic!("{error}")),
                    |error| panic!("{error}"),
                )
            });
            let mapping = Rc::new(ImportMappingServices::new(
                importer,
                draft,
                picks,
                Rc::new(|_| panic!("the pane has no field to commit")),
                preview,
                Rc::new(move |key, _, file, _, _| documents.borrow_mut().push((key, file))),
                Rc::new(move |key, file, _, _| shown_images.borrow_mut().push((key, file))),
                Rc::new(|error, _| panic!("{}", error.line)),
                strings.clone(),
                unanswered,
            ));
            let parts = ImportFolderSkippedParts::new(
                mapping,
                observation.clone(),
                ImportFolderPlaces {
                    show_in_queue: Rc::new(|_, _, _| panic!("nothing shows the queue")),
                    show_folder: Rc::new(|_, _, _| panic!("nothing shows the folder")),
                    report: Rc::new(|error, _, _| panic!("{error:?}")),
                },
                images,
                stack.clone(),
                strings,
                theme,
            );
            let pane = cx.new(|cx| GpuiImportFolderSkipped::new(parts, cx));
            *made.borrow_mut() = Some(observation);
            Host { pane, stack, root }
        })
        .await;
        window.input.visual.simulate_resize(size(px(900.), px(1200.)));
        window.app.settle().unwrap();
        let observation = built.borrow_mut().take().expect("the window was built");
        Self { window, reads, observation, opened }
    }

    fn select(&mut self, key: Option<&[u8]>) {
        let (observation, key) = (self.observation.clone(), key.map(<[u8]>::to_vec));
        self.window.app.cx.update(|cx| {
            observation.update(cx, |observation, cx| observation.selection_changed(key, cx));
        });
        self.window.app.settle().unwrap();
    }

    /// Answers each read of the selected folder.
    fn answer(&mut self, key: &[u8], name: &str) {
        let picture = BridgeMappingImage {
            file_id: "back.jpg".into(),
            name: "back.jpg".into(),
            file: picture_of(key),
        };
        self.reads.head.answer(key.to_vec(), Some(folder(key, name)));
        self.reads
            .images
            .answer(key.to_vec(), Some(BridgeCandidateImages { images: vec![picture] }));
        self.reads.files.answer(key.to_vec(), Some(files()));
        self.window.app.settle().unwrap();
    }

    async fn showing_a_folder() -> Self {
        let mut stage = Self::open().await;
        stage.select(Some(FIRST));
        stage.answer(FIRST, "Loose Takes");
        stage
    }

    fn has(&mut self, id: &'static str) -> bool {
        self.window.input.visual.debug_bounds(id).is_some()
    }

    fn paints(&mut self, words: &str) -> bool {
        let painted = self.window.input.painted_words().into_iter();
        painted.map(|painted| painted.replace('\u{a0}', " ")).any(|painted| painted == words)
    }

    /// Leave the folder, which ends its reads, and close the window.
    fn finish(mut self) {
        self.select(None);
        self.window.finish();
    }
}

#[gpui::test]
async fn a_folder_file_plays_and_its_documents_and_pictures_open(_cx: &mut TestAppContext) {
    let mut stage = Stage::showing_a_folder().await;

    stage.window.input("Play the file", |input| input.click("release-file-loose.flac-audition"));
    let calls = stage.window.app.host.line.calls();
    let played: Vec<_> = calls.iter().filter(|call| call.name == "preview_play").collect();
    assert_eq!(played.len(), 1);
    assert!(played[0].arguments.contains("name: \"loose.flac\""), "{}", played[0].arguments);

    stage.window.input("Open the document", |input| input.click("release-file-notes.log"));
    stage.window.input("Open the picture", |input| input.click("import-image-button-back.jpg"));
    let opened = [(FIRST.to_vec(), "notes.log".into()), (FIRST.to_vec(), "back.jpg".into())];
    assert_eq!(*stage.opened.borrow(), opened);
    stage.finish();
}

#[gpui::test]
async fn the_earlier_folder_stays_until_the_next_one_answers_whole(_cx: &mut TestAppContext) {
    let mut stage = Stage::showing_a_folder().await;

    let observation = stage.observation.clone();
    stage.window.app.counted(WorkBudget::discrete("Another folder is selected"), |app| {
        app.cx.update(|cx| {
            observation.update(cx, |observation, cx| {
                observation.selection_changed(Some(SECOND.to_vec()), cx)
            });
        });
    });
    stage.reads.head.answer(SECOND.to_vec(), Some(folder(SECOND, "Spare Reels")));
    stage.window.app.settle().unwrap();
    assert!(stage.paints("Loose Takes"));
    assert!(!stage.paints("Spare Reels"));

    stage.reads.images.answer(SECOND.to_vec(), None);
    stage.window.app.settle().unwrap();
    let reads = stage.reads.clone();
    stage.window.app.counted(WorkBudget::discrete("The last read answers"), |_| {
        reads.files.answer(SECOND.to_vec(), Some(files()));
    });
    assert!(stage.paints("Spare Reels"));
    assert!(!stage.paints("Loose Takes"));
    stage.finish();
}

#[gpui::test]
async fn a_folder_that_leaves_the_list_clears_the_pane(_cx: &mut TestAppContext) {
    let mut stage = Stage::showing_a_folder().await;
    assert!(stage.has("release-file-notes.log"));

    let reads = stage.reads.clone();
    stage.window.counted(WorkBudget::discrete("The folder leaves"), |_| {
        reads.head.answer(FIRST.to_vec(), None);
    });

    assert!(!stage.has("release-file-notes.log"));
    assert!(!stage.paints("Loose Takes"));
    stage.finish();
}

#[gpui::test]
async fn the_pane_names_its_controls_in_order(_cx: &mut TestAppContext) {
    let mut stage = Stage::showing_a_folder().await;
    stage.window.input.activate_accessibility();
    stage.window.app.settle().unwrap();

    let controls = [
        ("Button", "Skipped"),
        ("Button", "Show in file manager"),
        ("Button", "back.jpg"),
        ("Button", "Play"),
        ("Button", "notes.log"),
    ];
    assert_eq!(named(&mut stage.window), owned(&controls));
    assert_focus_order(&mut stage.window, &controls);
    stage.finish();
}
