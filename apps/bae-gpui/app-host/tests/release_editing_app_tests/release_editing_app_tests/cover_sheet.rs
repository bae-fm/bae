//! The Change cover sheet of a library release, in a window over the fake core.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError, theme::GpuiWindowTheme, BridgeCatalog, BridgeCoverImageSource,
    BridgeCoverImageType, BridgeCoverKey, BridgeCoverLabel, BridgeCoverSelection, BridgeError,
    BridgeGalleryGroupKind, BridgeGalleryNeighbours, BridgeGallerySource, BridgePictureName,
    BridgeReleaseGallery, BridgeReleaseGalleryRequest, BridgeReleasePicture,
    BridgeReleasePictureGroup, BridgeReleaseShown, BridgeRemoteCoverSelection,
    BridgeRemoteImageSet,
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
    div, px, size, AppContext, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, WindowId,
};

use crate::{
    pictures::png,
    stage::{close, stacked, theme},
    test_strings::english,
    FakeApp,
};

pub(super) const RELEASE: &str = "release-test";
/// The sides a picture is asked for at in a window at scale 1: the lightbox's thumbnail, the
/// tile, the preview and the lightbox's own.
const PIXELS: [f32; 4] = [112., 224., 600., 1200.];

/// One picture of the sample release.
#[derive(Clone)]
pub(super) struct Sample {
    pub(super) picture: BridgeReleasePicture,
    pub(super) group: BridgeGalleryGroupKind,
}

/// The release file `id`, which the library shows under its filename.
pub(super) fn file(id: &str, is_cover: bool) -> Sample {
    let picture = BridgeReleasePicture {
        key: BridgeCoverKey::File { file_id: id.into() },
        image: BridgeCoverImageSource::ReleaseImage {
            release_id: RELEASE.into(),
            source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
        },
        name: BridgePictureName::File { name: format!("{id}.png") },
        selection: (!is_cover).then(|| BridgeCoverSelection::ReleaseImage { file_id: id.into() }),
        is_cover,
    };
    Sample { picture, group: BridgeGalleryGroupKind::ReleaseFiles }
}

/// A picture Discogs offers, showing `picture_type`.
pub(super) fn discogs(name: &str, picture_type: BridgeCoverImageType) -> Sample {
    let url = format!("https://images.example/{name}.png");
    let image = BridgeRemoteImageSet { url: url.clone(), downscaled: Vec::new() };
    let selection =
        BridgeRemoteCoverSelection { image: image.clone(), source: BridgeCatalog::Discogs };
    let picture = BridgeReleasePicture {
        key: BridgeCoverKey::Remote { url },
        image: BridgeCoverImageSource::Remote { image },
        name: BridgePictureName::Catalog {
            label: BridgeCoverLabel::Lead { release_group: false, picture_type },
        },
        selection: Some(BridgeCoverSelection::RemoteCover { selection }),
        is_cover: false,
    };
    let group = BridgeGalleryGroupKind::Catalog { source_name: "Discogs".into() };
    Sample { picture, group }
}

/// The gallery core reads for `samples`, showing the one `focus` names.
pub(super) fn gallery(samples: &[Sample], focus: &BridgeCoverKey) -> BridgeReleaseGallery {
    let at = samples
        .iter()
        .position(|sample| sample.picture.key == *focus)
        .expect("the focused picture is listed");
    let around = |step: usize| samples[(at + step) % samples.len()].picture.key.clone();
    let mut groups: Vec<BridgeReleasePictureGroup> = Vec::new();
    for sample in samples {
        match groups.iter_mut().find(|group| group.kind == sample.group) {
            Some(group) => {
                group.count += 1;
                group.pictures.push(sample.picture.clone());
            }
            None => groups.push(BridgeReleasePictureGroup {
                kind: sample.group.clone(),
                count: 1,
                waiting: false,
                pictures: vec![sample.picture.clone()],
            }),
        }
    }
    let cover = samples.iter().find(|sample| sample.picture.is_cover);
    BridgeReleaseGallery {
        groups,
        pending: Vec::new(),
        catalog_linked: true,
        waiting: false,
        cover: cover.map(|sample| sample.picture.key.clone()),
        shows_strip: samples.len() > 1,
        shown: Some(BridgeReleaseShown {
            picture: samples[at].picture.clone(),
            group: samples[at].group.clone(),
            position: at as u32,
            total: samples.len() as u32,
            neighbours: (samples.len() > 1).then(|| BridgeGalleryNeighbours {
                previous: around(samples.len() - 1),
                next: around(1),
            }),
        }),
    }
}

pub(super) fn request(focus: Option<BridgeCoverKey>) -> BridgeReleaseGalleryRequest {
    BridgeReleaseGalleryRequest { release_id: RELEASE.into(), focus }
}

/// The answering ends of the lookups or saves that started.
pub(super) type Calls = Rc<RefCell<Vec<async_channel::Sender<Result<(), BridgeError>>>>>;

/// The answer of one more call in `calls`, which arrives when the test gives it.
pub(super) fn held(calls: &Calls) -> ImportAnswer<()> {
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
    text: Arc<FakePictureText>,
    /// Answers the pictures' reads.
    images: Arc<FakeImages>,
}

/// The sheet of `parts` in a window of its own, over `app`'s fake core, which answers each of
/// `pictures`.
pub(super) async fn open_sheet(
    app: &mut FakeApp,
    pictures: Vec<BridgeCoverImageSource>,
    parts: CoverSheetParts,
) -> OpenSheet {
    let core = Arc::new(FakeImages::new(app.host.line.clone()));
    for picture in pictures {
        let content = ImageContent::from(picture);
        for side in PIXELS {
            core.answer_image(&content, side as u32, Ok(Some(png())));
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
    let (alert, window_id) = window.visual.update(|window, cx| {
        let alert = cx.new(AppErrorAlert::new);
        let services = CoverServices::new(
            images,
            cx.new(|cx| UiStore::new(alert.clone(), cx)),
            cx.new(|_| english()),
            GpuiWindowTheme::fixed(theme(), cx),
            UnansweredCount::default(),
            Rc::new(|error| panic!("A read did not cancel: {error}")),
            reader,
            Rc::new(|bug| panic!("The lightbox found a bug: {bug}")),
        );
        GpuiAlbumChangeCover::open(&stack, services, parts, window, cx);
        let window_id = window.window_handle().window_id();
        alert.update(cx, |alert, cx| alert.place_pending(window_id, cx));
        (alert, window_id)
    });
    OpenSheet { window, stack, alert, window_id, text, images: answers }
}

pub(super) struct CoverSheet {
    pub(super) app: FakeApp,
    pub(super) window: HarnessWindow,
    pub(super) reads: Rc<FakeDetailAnswers<BridgeReleaseGalleryRequest, BridgeReleaseGallery>>,
    pub(super) samples: Vec<Sample>,
    pub(super) saved: Rc<RefCell<Vec<BridgeCoverSelection>>>,
    /// The lookups of the catalogs' pictures that started, each still to answer.
    pub(super) lookups: Calls,
    /// The saves that started, each still to answer.
    saves: Calls,
    stack: Entity<Presentations>,
    alert: Entity<AppErrorAlert>,
    window_id: WindowId,
    /// Reads the text of the pictures the lightbox shows.
    pub(super) text: Arc<FakePictureText>,
    /// Answers the pictures' reads.
    pub(super) images: Arc<FakeImages>,
}

impl CoverSheet {
    /// The sheet over `samples`, showing the first, once its gallery and pictures arrived and
    /// its lookup answered.
    pub(super) async fn open(samples: Vec<Sample>) -> Self {
        let mut sheet = Self::open_looking_up(samples).await;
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
            move |selection| {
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
        let OpenSheet { window, stack, alert, window_id, text, images } =
            open_sheet(&mut app, images, parts).await;
        Self {
            app,
            window,
            reads,
            samples,
            saved,
            lookups,
            saves,
            stack,
            alert,
            window_id,
            text,
            images,
        }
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
        let window = &mut self.window;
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
        let window = &mut self.window;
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
        let window = &mut self.window;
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
        let window = &mut self.window;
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
        let tree = self.window.tree();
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
        let window = &mut self.window.visual;
        window.debug_bounds("lightbox-picture").is_some()
            || window.debug_bounds("cover-lightbox-done").is_some()
    }

    /// Do `input` in the sheet's window, whose work `budget` bounds.
    pub(super) fn counted(&mut self, budget: WorkBudget, input: impl FnOnce(&mut HarnessWindow)) {
        let window = &mut self.window;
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
        self.window.visual.debug_bounds(id).is_some()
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
        let calls = self.app.host.line.calls().into_iter();
        calls.filter(|call| call.name == name).map(|call| call.arguments).collect()
    }

    /// The names of the calls that went to core.
    pub(super) fn calls(&self) -> Vec<String> {
        self.app.host.line.calls().into_iter().map(|call| call.name.to_string()).collect()
    }

    /// Where the sheet draws the tile of the picture `key` names.
    pub(super) fn tile_bounds(&mut self, key: &BridgeCoverKey) -> gpui::Bounds<gpui::Pixels> {
        let id = format!("cover-tile:{key:?}").leak();
        self.window.visual.debug_bounds(id).expect("the tile is drawn")
    }

    /// The image reads of the release's files, in the order they started.
    pub(super) fn image_reads(&self) -> Vec<RecordedCall> {
        let calls = self.app.host.line.calls();
        calls.into_iter().filter(|call| call.name == "fetch_release_image_bytes").collect()
    }

    pub(super) fn shows(&mut self, words: &str) -> bool {
        self.window.painted_words().iter().any(|painted| painted == words)
    }

    /// Whether a line of the screen starts with `words`.
    pub(super) fn says(&mut self, words: &str) -> bool {
        self.window.painted_words().iter().any(|painted| painted.starts_with(words))
    }

    pub(super) fn shown_error(&mut self) -> Option<String> {
        let (alert, window_id) = (self.alert.clone(), self.window_id);
        self.window
            .visual
            .update(|_, cx| alert.read(cx).shown(window_id).map(|shown| shown.error.line.clone()))
    }

    /// Report a failure to the app's alert, which opens over what the window shows. Answers the
    /// view that raises it, which the test keeps while the alert is up.
    pub(super) fn report_error(&mut self, line: &str) -> Entity<ErrorAlert> {
        let (alert, stack, window_id) = (self.alert.clone(), self.stack.clone(), self.window_id);
        let raises = self.window.visual.update(|window, cx| {
            let strings = cx.new(|_| english());
            let raises = cx.new(|cx| ErrorAlert::new(alert.clone(), stack, strings, window, cx));
            let error = DisplayError::new(line.to_owned());
            alert.update(cx, |alert, cx| alert.report(window_id, error, None, cx));
            raises
        });
        self.app.settle().expect("the alert opens");
        raises
    }

    pub(super) fn finish(self) {
        let Self { app, window, .. } = self;
        close(window);
        app.finish();
    }
}
