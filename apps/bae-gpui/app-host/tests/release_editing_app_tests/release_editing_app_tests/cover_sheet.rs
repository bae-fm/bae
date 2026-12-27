//! The Change cover sheet of a library release, in a window over the fake core.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_host::release_gallery::PIXELS;
pub(super) use bae_gpui_app_host::release_gallery::{
    discogs, file, gallery, request, Sample, RELEASE,
};
use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError, theme::GpuiWindowTheme, BridgeCoverChoice, BridgeCoverGallery,
    BridgeCoverGalleryRequest, BridgeCoverImageSource, BridgeCoverKey, BridgeCoverSelection,
    BridgeError, BridgePictureFit, BridgeReleaseGallery, BridgeReleaseGalleryRequest,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, ImportAnswer};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_components::ErrorAlert;
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeDetailAnswers, FakeImages, FakePictureText, RecordedCall,
};
use bae_gpui_import_confirmation::{CoverServices, CoverSheetParts, GpuiAlbumChangeCover};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert, cover_gallery_state::CoverGalleryOwner, ui_store::UiStore,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, App, AppContext, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, Window, WindowId,
};

use crate::{
    pictures::png,
    stage::{close, stacked, theme},
    test_strings::{english, strings_in},
    FakeApp,
};

/// What saving the picture of `sample`, which isn't the cover, selects.
pub(super) fn selects(sample: &Sample) -> BridgeCoverSelection {
    match &sample.picture.choice {
        BridgeCoverChoice::Offered { selection } => selection.clone(),
        BridgeCoverChoice::Cover => panic!("the picture is the cover already"),
    }
}

/// The answering ends of the lookups or saves that started.
pub(super) type Calls = Rc<RefCell<Vec<async_channel::Sender<Result<(), BridgeError>>>>>;

/// The answer of one more call in `calls`, which arrives when the test gives it.
fn held(calls: &Calls) -> ImportAnswer<()> {
    let (answer, answered) = async_channel::bounded(1);
    calls.borrow_mut().push(answer);
    Box::pin(async move { answered.recv().await.expect("the test answers") })
}

/// Answer the lookup of the catalogs' pictures that runs in `lookups`.
pub(super) fn end_lookup(app: &mut FakeApp, lookups: &Calls) {
    let answer = lookups.borrow_mut().pop().expect("a lookup runs");
    answer.try_send(Ok(())).expect("the sheet waits for the lookup");
    app.settle().expect("the lookup ends");
}

/// A Change cover sheet in a window of its own, and what a test reaches it through.
pub(super) struct OpenSheet {
    pub(super) window: HarnessWindow,
    /// Where the sheet and its alerts present.
    stack: Entity<Presentations>,
    /// Shows the sheet's failures.
    alert: Entity<AppErrorAlert>,
    window_id: WindowId,
    /// Reads the text of the pictures the lightbox shows.
    pub(super) text: Arc<FakePictureText>,
    /// Answers the pictures' reads.
    pub(super) images: Arc<FakeImages>,
    /// The web pages the sheet and its lightbox opened.
    pub(super) opened_pages: Rc<RefCell<Vec<String>>>,
}

/// The sheet of `parts` in `language`, in a window of its own, over `app`'s fake core, which
/// answers each of `pictures`.
async fn open_sheet(
    app: &mut FakeApp,
    language: &str,
    pictures: Vec<BridgeCoverImageSource>,
    parts: CoverSheetParts,
) -> OpenSheet {
    let core = Arc::new(FakeImages::new(app.host.line.clone()));
    for picture in pictures {
        let content = ImageContent::from(picture);
        for side in PIXELS {
            core.answer_image(&content, side as u32, BridgePictureFit::Contain, Ok(Some(png())));
        }
    }
    let answers = core.clone();
    let images = ImageStore::new(core, app.cx.executor());
    let decoding = images.clone();
    app.also_await(move |_| decoding.unanswered_images());
    let (mut window, stack) = stacked(app, |_, _, _| div().into_any_element()).await;
    window.resize(size(px(1200.), px(900.)));
    let text = Arc::new(FakePictureText::default());
    let reader = text.clone();
    let opened_pages: Rc<RefCell<Vec<String>>> = Rc::default();
    let pages = opened_pages.clone();
    let (alert, window_id) = window.visual.update(|window, cx| {
        let alert = cx.new(AppErrorAlert::new);
        let services = CoverServices::new(
            images,
            cx.new(|cx| UiStore::new(alert.clone(), cx)),
            strings_in(language).into_entity(cx),
            GpuiWindowTheme::fixed(theme(), cx),
            UnansweredCount::default(),
            Rc::new(|error| panic!("A read did not cancel: {error}")),
            reader,
            Rc::new(|bug| panic!("The lightbox found a bug: {bug}")),
            Rc::new(move |url, _, _| pages.borrow_mut().push(url.to_string())),
        );
        GpuiAlbumChangeCover::open(&stack, services, parts, window, cx);
        let window_id = window.window_handle().window_id();
        alert.update(cx, |alert, cx| alert.place_pending(window_id, cx));
        (alert, window_id)
    });
    OpenSheet { window, stack, alert, window_id, text, images: answers, opened_pages }
}

/// A candidate's Change cover sheet, in a window of its own, and what answers its reads and
/// lookups.
pub(super) struct CandidateSheet {
    pub(super) window: HarnessWindow,
    pub(super) reads: Rc<FakeDetailAnswers<BridgeCoverGalleryRequest, BridgeCoverGallery>>,
    pub(super) lookups: Calls,
}

/// The read of the candidate's pictures that focuses `focus`.
pub(super) fn candidate_request(focus: Option<BridgeCoverKey>) -> BridgeCoverGalleryRequest {
    BridgeCoverGalleryRequest { candidate_key: b"candidate".to_vec(), focus }
}

/// The sheet of a candidate whose gallery's pictures are among `pictures`.
pub(super) async fn open_candidate_sheet(
    app: &mut FakeApp,
    pictures: Vec<BridgeCoverImageSource>,
) -> CandidateSheet {
    let line = app.host.line.clone();
    let reads = Rc::new(FakeDetailAnswers::default());
    let open = {
        let reads = reads.clone();
        move |request| reads.open(&line, "subscribe_cover_gallery", request)
    };
    let lookups = Calls::default();
    let refresh = {
        let lookups = lookups.clone();
        move || held(&lookups)
    };
    let parts = CoverSheetParts {
        owner: CoverGalleryOwner::Candidate {
            key: candidate_request(None).candidate_key,
            open: Rc::new(open),
        },
        refresh: Rc::new(refresh),
        find_release: None,
        opens_on: None,
        save: Rc::new(|_, _, _| unreachable!("Use as cover is not pressed")),
    };
    let window = open_sheet(app, "en-US", pictures, parts).await.window;
    CandidateSheet { window, reads, lookups }
}

pub(super) struct CoverSheet {
    pub(super) app: FakeApp,
    pub(super) opened: OpenSheet,
    pub(super) reads: Rc<FakeDetailAnswers<BridgeReleaseGalleryRequest, BridgeReleaseGallery>>,
    pub(super) samples: Vec<Sample>,
    pub(super) saved: Rc<RefCell<Vec<BridgeCoverSelection>>>,
    /// The lookups of the catalogs' pictures that started, each still to answer.
    pub(super) lookups: Calls,
    /// The saves that started, each still to answer.
    saves: Calls,
}

impl CoverSheet {
    /// The sheet over `samples`, showing the first, once its gallery and pictures arrived and
    /// its lookup answered.
    pub(super) async fn open(samples: Vec<Sample>) -> Self {
        Self::open_in("en-US", samples).await
    }

    /// [`Self::open`] in `language`.
    pub(super) async fn open_in(language: &str, samples: Vec<Sample>) -> Self {
        let mut sheet = Self::start_in(language, samples, None).await;
        sheet.answer(None);
        sheet.answer_lookup();
        sheet
    }

    /// The sheet with its lookup of the catalogs' pictures still running.
    pub(super) async fn open_looking_up(samples: Vec<Sample>) -> Self {
        let mut sheet = Self::open_reading(samples).await;
        sheet.answer(None);
        sheet
    }

    /// The sheet with its first read of the gallery and its lookup still running.
    pub(super) async fn open_reading(samples: Vec<Sample>) -> Self {
        Self::start(samples, None).await
    }

    /// The sheet asked to open on the picture `focus` names, with the lightbox up, with its
    /// first read of the gallery and its lookup still running.
    pub(super) async fn start(samples: Vec<Sample>, focus: Option<BridgeCoverKey>) -> Self {
        Self::start_in("en-US", samples, focus).await
    }

    async fn start_in(language: &str, samples: Vec<Sample>, focus: Option<BridgeCoverKey>) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let reads = Rc::new(FakeDetailAnswers::default());
        let saved: Rc<RefCell<Vec<BridgeCoverSelection>>> = Rc::default();
        let lookups = Calls::default();
        let saves = Calls::default();
        let open = {
            let (reads, line) = (reads.clone(), line.clone());
            move |request| reads.open(&line, "subscribe_release_gallery", request)
        };
        let refresh = {
            let lookups = lookups.clone();
            move || held(&lookups)
        };
        let save = {
            let (saved, saves) = (saved.clone(), saves.clone());
            move |selection, _: &mut Window, _: &mut App| {
                saved.borrow_mut().push(selection);
                held(&saves)
            }
        };
        let parts = CoverSheetParts {
            owner: CoverGalleryOwner::Release { id: RELEASE.into(), open: Rc::new(open) },
            refresh: Rc::new(refresh),
            find_release: None,
            opens_on: focus,
            save: Rc::new(save),
        };
        let images = samples.iter().map(|sample| sample.picture.image.clone()).collect();
        let opened = open_sheet(&mut app, language, images, parts).await;
        Self { app, opened, reads, samples, saved, lookups, saves }
    }

    /// Answer the gallery asked for `focus`, which shows it, or the first picture.
    pub(super) fn answer(&mut self, focus: Option<BridgeCoverKey>) {
        let shown = focus.clone().unwrap_or_else(|| self.samples[0].picture.key.clone());
        self.reads.answer(request(focus), Some(gallery(&self.samples, &shown)));
        self.app.settle().expect("the gallery shows");
    }

    pub(super) fn answer_lookup(&mut self) {
        end_lookup(&mut self.app, &self.lookups);
    }

    /// Press `keys`, whose work `budget` bounds, and answer the gallery asked for `focus`.
    pub(super) fn browse(&mut self, budget: WorkBudget, keys: &str, focus: BridgeCoverKey) {
        let (reads, samples) = (self.reads.clone(), self.samples.clone());
        let window = &mut self.opened.window;
        self.app.counted(budget, |app| {
            window.shortcut(keys);
            reads.answer(request(Some(focus.clone())), Some(gallery(&samples, &focus)));
            app.settle().expect("the gallery shows the picture");
        });
    }

    pub(super) fn answer_save(&mut self, result: Result<(), BridgeError>) {
        let answer = self.saves.borrow_mut().pop().expect("a save runs");
        answer.try_send(result).expect("the sheet waits for the save");
        self.app.settle().expect("the save ends");
    }

    /// Press `keys`, which save the picture in view, and answer that the save went through,
    /// all of which `budget` bounds.
    pub(super) fn save(&mut self, budget: WorkBudget, keys: &str) {
        let saves = self.saves.clone();
        let window = &mut self.opened.window;
        self.app.counted(budget, |app| {
            window.shortcut(keys);
            let answer = saves.borrow_mut().pop().expect("a save runs");
            answer.try_send(Ok(())).expect("the sheet waits for the save");
            app.settle().expect("the save ends");
        });
    }

    /// Press the tile of the picture `focus` names and answer the gallery asked for it, all of
    /// which `budget` bounds.
    pub(super) fn press_tile(&mut self, budget: WorkBudget, focus: BridgeCoverKey) {
        let (reads, samples) = (self.reads.clone(), self.samples.clone());
        let window = &mut self.opened.window;
        self.app.counted(budget, |app| {
            window.click(format!("cover-tile:{focus:?}").leak());
            reads.answer(request(Some(focus.clone())), Some(gallery(&samples, &focus)));
            app.settle().expect("the gallery shows the picture");
        });
    }

    /// Press twice in a row on the tile of the picture `focus` names, which the preview shows,
    /// as a double-click does, all of which `budget` bounds.
    pub(super) fn double_press_tile(&mut self, budget: WorkBudget, focus: &BridgeCoverKey) {
        let tile: &'static str = format!("cover-tile:{focus:?}").leak();
        let window = &mut self.opened.window;
        let at = window.visual.debug_bounds(tile).expect("the tile is drawn").center();
        self.app.counted(budget, |app| {
            for click_count in [1, 2] {
                window.visual.simulate_event(MouseDownEvent {
                    position: at,
                    button: MouseButton::Left,
                    modifiers: Modifiers::none(),
                    click_count,
                    first_mouse: false,
                });
                window.visual.simulate_event(MouseUpEvent {
                    position: at,
                    button: MouseButton::Left,
                    modifiers: Modifiers::none(),
                    click_count,
                });
            }
            app.settle().expect("the lightbox opens");
        });
    }

    /// The name of the picture the lightbox shows, or none while it is closed. A screen reader's
    /// tree is active.
    pub(super) fn lightbox_shows(&mut self) -> Option<String> {
        let tree = self.opened.window.tree();
        let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
        let mut dialogs = nodes.values().filter(|node| {
            node["element_id"].as_str().is_some_and(|id| id.contains("lightbox"))
                && node["aria"]["role"] == "Dialog"
        });
        let shown = dialogs
            .next()
            .map(|node| node["aria"]["label"].as_str().unwrap_or_default().to_owned());
        assert!(dialogs.next().is_none(), "one lightbox is up at a time: {tree}");
        shown
    }

    /// Whether the lightbox is up, by its picture or its message.
    pub(super) fn lightbox_is_up(&mut self) -> bool {
        let window = &mut self.opened.window.visual;
        window.debug_bounds("lightbox-picture").is_some()
            || window.debug_bounds("cover-lightbox-done").is_some()
    }

    /// Do `input` in the sheet's window, whose work `budget` bounds.
    pub(super) fn counted(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        let window = &mut self.opened.window;
        self.app.counted(budget, |app| {
            input(window);
            app.settle().expect("the input is handled");
        });
    }

    /// Press `keys`, whose work `budget` bounds.
    pub(super) fn press(&mut self, budget: WorkBudget, keys: &str) {
        self.counted(budget, |window| window.shortcut(keys));
    }

    /// Click the control `id` names, whose work `budget` bounds.
    pub(super) fn click(&mut self, budget: WorkBudget, id: &'static str) {
        self.counted(budget, |window| window.click(id));
    }

    /// Whether the control `id` names is drawn.
    pub(super) fn has(&mut self, id: &'static str) -> bool {
        self.opened.window.visual.debug_bounds(id).is_some()
    }

    /// The image reads of the catalog's pictures, in the order they started.
    pub(super) fn remote_reads(&self) -> Vec<String> {
        self.arguments_of("fetch_remote_image_bytes")
    }

    /// The requests of the gallery's read that went to core, in order.
    pub(super) fn gallery_requests(&self) -> Vec<String> {
        self.arguments_of("subscribe_release_gallery.set_id")
    }

    fn arguments_of(&self, name: &str) -> Vec<String> {
        self.app.host.line.arguments(name)
    }

    /// The names of the calls that went to core.
    pub(super) fn calls(&self) -> Vec<String> {
        self.app.host.line.calls().into_iter().map(|call| call.name.to_string()).collect()
    }

    /// Where the sheet draws the tile of the picture `key` names.
    pub(super) fn tile_bounds(&mut self, key: &BridgeCoverKey) -> gpui::Bounds<gpui::Pixels> {
        let id = format!("cover-tile:{key:?}").leak();
        self.opened.window.visual.debug_bounds(id).expect("the tile is drawn")
    }

    /// The image reads of the release's files, in the order they started.
    pub(super) fn image_reads(&self) -> Vec<RecordedCall> {
        self.app.host.line.calls_of("fetch_release_image_bytes")
    }

    pub(super) fn shows(&mut self, words: &str) -> bool {
        self.opened.window.painted_words().iter().any(|painted| painted == words)
    }

    /// Whether a line of the screen starts with `words`.
    pub(super) fn says(&mut self, words: &str) -> bool {
        self.opened.window.painted_words().iter().any(|painted| painted.starts_with(words))
    }

    pub(super) fn shown_error(&mut self) -> Option<String> {
        let (alert, window_id) = (self.opened.alert.clone(), self.opened.window_id);
        self.opened
            .window
            .visual
            .update(|_, cx| alert.read(cx).shown_error(window_id).map(|error| error.line.clone()))
    }

    /// Report a failure to the app's alert, which opens over what the window shows. Answers the
    /// view that raises it, which the test keeps while the alert is up.
    pub(super) fn report_error(&mut self, line: &str) -> Entity<ErrorAlert> {
        let (alert, stack, window_id) =
            (self.opened.alert.clone(), self.opened.stack.clone(), self.opened.window_id);
        let raises = self.opened.window.visual.update(|window, cx| {
            let strings = english().into_entity(cx);
            let raises = cx.new(|cx| ErrorAlert::new(alert.clone(), stack, strings, window, cx));
            let error = DisplayError::new(line.to_owned());
            alert.update(cx, |alert, cx| alert.report(window_id, error, None, cx));
            raises
        });
        self.app.settle().expect("the alert opens");
        raises
    }

    pub(super) fn finish(self) {
        let Self { app, opened, .. } = self;
        close(opened.window);
        app.finish();
    }
}
