use std::{cell::RefCell, io::Cursor, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    bridge_discogs_data_notice, diagnostics::BugReports, theme::GpuiWindowTheme, BridgeError,
    BridgeErrorCategory, BridgeFetchedSource, BridgePersonPicture, BridgePersonPictures,
    BridgePersonSourcePictures, BridgePictureSection, BridgePictureSectionState,
    BridgeSourcePicture, BugReporter, ErrorFields, PanicDetails,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_components::OpenWebPage;
use bae_gpui_fake_core::{
    FakeBridgeHost, FakeImages, FakePeople, FakePeopleFixtures, RecordedCall,
};
use bae_gpui_picture_gallery::{
    GpuiPictureSections, KeptPictures, PictureChosen, PictureDialog, PictureServices,
};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use bae_gpui_work_budgets::{picture_action, picture_main, picture_pick};
use gpui::{div, px, size, AppContext, Entity, IntoElement, TestAppContext, WindowId};
use serde_json::Value;

use crate::{
    component_window::takes_clicks,
    stage::{close, stage, theme},
    test_strings::english,
    FakeApp,
};

const PERSON: &str = "person";
const COMMONS: &str = "https://commons.example/1.jpg";
const DISCOGS: &str = "https://discogs.example/1.jpg";
const FIRST_TILE: &str = "kept-picture:first";
const SECOND_TILE: &str = "kept-picture:second";
const COMMONS_TILE: &str = "source-picture:Wikimedia Commons:https://commons.example/1.jpg";
const DISCOGS_TILE: &str = "source-picture:Discogs:https://discogs.example/1.jpg";

type Sheet = GpuiPictureSections<FakePeople, FakeImages>;
type Chosen = Rc<RefCell<Option<PictureChosen>>>;
/// The pages the sheet asked the browser to open.
type Opened = Rc<RefCell<Vec<String>>>;

struct NoBugs;

impl BugReporter for NoBugs {
    fn report(&self, operation: &str, _: &str, _: &ErrorFields) {
        panic!("The gallery reported a bug: {operation}");
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

fn picture(id: &str, is_main: bool) -> BridgePersonPicture {
    BridgePersonPicture {
        picture_id: id.into(),
        image: None,
        is_main,
        origin_url: None,
        discogs_page: None,
    }
}

fn pictures(listed: &[(&str, bool)]) -> BridgePersonPictures {
    BridgePersonPictures {
        pictures: listed.iter().map(|(id, is_main)| picture(id, *is_main)).collect(),
        count: listed.len() as u32,
    }
}

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(2, 2, image::Rgba([1, 2, 3, 255]))
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .expect("a PNG writes to memory");
    bytes
}

fn section(source: BridgeFetchedSource, url: &str) -> BridgePictureSection {
    let pictures = vec![BridgeSourcePicture { url: url.into(), kept: false }];
    BridgePictureSection {
        source,
        state: BridgePictureSectionState::Pictures { pictures, count: 1, discogs_page: None },
    }
}

fn fixtures() -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    let editor = &mut fixtures.editor;
    let kept = pictures(&[("first", true), ("second", false)]);
    editor.pictures.set(PERSON.into(), vec![Ok(kept)]);
    let sections = BridgePersonSourcePictures {
        sections: vec![
            section(BridgeFetchedSource::Commons, COMMONS),
            section(BridgeFetchedSource::Discogs, DISCOGS),
        ],
        asking: None,
        unreachable: None,
    };
    editor.source_pictures.set(PERSON.into(), vec![Ok(sections)]);
    for url in [COMMONS, DISCOGS] {
        editor.picture_bytes.set(url.into(), vec![Ok(png())]);
        editor.kept.set((PERSON.into(), url.into()), vec![Ok(false)]);
    }
    for (id, is_main) in [("first", true), ("second", false)] {
        let answer = vec![Ok(Some(picture(id, is_main)))];
        editor.picture.set((PERSON.into(), id.into()), answer);
    }
    fixtures
}

/// The pictures sheet in a window over the fake core.
struct Gallery {
    app: FakeApp,
    window: HarnessWindow,
    window_id: WindowId,
    people: Arc<FakePeople>,
    kept: Entity<KeptPictures>,
    sheet: Rc<RefCell<Option<Entity<Sheet>>>>,
    alert: Entity<AppErrorAlert>,
    chosen: Chosen,
    opened: Opened,
}

impl Gallery {
    async fn open(fixtures: FakePeopleFixtures) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let line = app.host.line.clone();
        let people = Arc::new(FakePeople::new(line.clone(), Arc::new(fixtures)));
        let sheet: Rc<RefCell<Option<Entity<Sheet>>>> = Rc::default();
        let shown = sheet.clone();
        let mut window = stage(&app, move |_, _| match shown.borrow().clone() {
            Some(sheet) => sheet.into_any_element(),
            None => div().into_any_element(),
        })
        .await;
        window.resize(size(px(1100.), px(760.)));
        let chosen: Chosen = Rc::default();
        let opened_pages = Opened::default();
        let open_web_page: OpenWebPage = {
            let opened = opened_pages.clone();
            Rc::new(move |url, _, _| opened.borrow_mut().push(url.into()))
        };
        let dialog: PictureDialog = {
            let chosen = chosen.clone();
            Rc::new(move |answer, _, _| {
                chosen.replace(Some(answer));
                Ok(())
            })
        };
        let service = people.clone();
        let slot = sheet.clone();
        let images = ImageStore::new(Arc::new(FakeImages::new(line)), app.cx.executor());
        let decoding = images.clone();
        app.also_await(move |_| decoding.unanswered_images());
        let (window_id, alert, kept) = window.visual.update(|window, cx| {
            let alert = cx.new(AppErrorAlert::new);
            let services = PictureServices::new(
                service,
                images,
                cx.new(|cx| UiStore::new(alert.clone(), cx)),
                english().into_entity(cx),
                GpuiWindowTheme::fixed(theme(), cx),
                BugReports::new(Arc::new(NoBugs)),
                Rc::new(|error| panic!("A read did not cancel: {error}")),
                UnansweredCount::default(),
            );
            let kept = cx.new(|cx| KeptPictures::new(&services, PERSON, window, cx));
            let closed = slot.clone();
            let shown_kept = kept.clone();
            let opened = cx.new(|cx| {
                GpuiPictureSections::new(
                    services,
                    shown_kept,
                    PERSON.into(),
                    "Juno Vale".into(),
                    dialog,
                    open_web_page,
                    move |window, _| {
                        closed.replace(None);
                        window.refresh();
                    },
                    window,
                    cx,
                )
            });
            slot.replace(Some(opened));
            window.refresh();
            let window_id = window.window_handle().window_id();
            // As the window's error box does, so the alert gives the window its errors.
            alert.update(cx, |alert, cx| alert.place_pending(window_id, cx));
            (window_id, alert, kept)
        });
        app.settle().expect("the sheet opens");
        let opened = opened_pages;
        Self { app, window, window_id, people, kept, sheet, alert, chosen, opened }
    }

    fn click(&mut self, budget: bae_gpui_work_budgets::WorkBudget, id: &'static str) {
        let window = &mut self.window;
        self.app.counted(budget, |_| window.click(id));
    }

    /// Answer the dialog that Add picture… opened.
    fn choose(&mut self, file: Option<Vec<u8>>) {
        let answer = self.chosen.borrow_mut().take().expect("the dialog is open");
        self.window.visual.update(|window, cx| answer(Ok(file), window, cx));
        self.app.settle().expect("the choice finishes");
    }

    fn called(&self, name: &str) -> Vec<RecordedCall> {
        self.app.host.line.calls_of(name)
    }

    fn shown_error(&mut self) -> Option<String> {
        let (alert, window_id) = (self.alert.clone(), self.window_id);
        self.window
            .visual
            .update(|_, cx| alert.read(cx).shown_error(window_id).map(|error| error.line.clone()))
    }

    fn kept_ids(&mut self) -> Vec<String> {
        let kept = self.kept.clone();
        self.window.visual.update(|_, cx| {
            let pictures = kept.read(cx).pictures().expect("the kept pictures answered");
            pictures.pictures.iter().map(|picture| picture.picture_id.clone()).collect()
        })
    }

    /// Whether each tile named `label` says it is picked, the main picture's tile first.
    fn picked(&mut self, label: &str) -> Vec<bool> {
        let mut tiles = self.nodes("Button", label);
        tiles.sort_by_key(|tile| tile["aria"]["value"] != "Main");
        tiles.iter().map(|tile| tile["aria"]["selected"] == true).collect()
    }

    /// The accessibility nodes named `label`, in tree order of their rows.
    fn nodes(&mut self, role: &str, label: &str) -> Vec<Value> {
        if !self.window.visual.update(|window, _| window.is_a11y_active()) {
            self.window.activate_accessibility();
            self.app.settle().expect("the tree draws");
        }
        let tree = self.window.tree();
        tree["nodes"]
            .as_object()
            .expect("GPUI reports nodes")
            .values()
            .filter(|node| node["aria"]["role"] == role && node["aria"]["label"] == label)
            .cloned()
            .collect()
    }

    /// The names of the window's buttons, in the order a screen reader walks them.
    fn buttons(&mut self) -> Vec<String> {
        self.window
            .read_in_order()
            .iter()
            .filter(|node| node["aria"]["role"] == "Button")
            .map(|node| node["aria"]["label"].as_str().expect("a button is named").to_owned())
            .collect()
    }

    fn finish(self) {
        let Self { app, window, kept, sheet, .. } = self;
        sheet.borrow_mut().take();
        close(window);
        app.cx.update(|_| drop(kept));
        app.cx.run_until_parked();
        app.finish();
    }
}

#[gpui::test]
async fn a_file_that_is_no_picture_is_refused(_cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let bytes = b"not an image".to_vec();
    let refused = BridgeError::diagnostic(BridgeErrorCategory::UnreadablePicture, "not an image");
    fixtures.editor.keep_picture.set((PERSON.into(), bytes.clone()), vec![Err(refused)]);
    let mut gallery = Gallery::open(fixtures).await;

    gallery.click(picture_action("add a picture"), "pictures-add");
    gallery.choose(Some(bytes));

    assert_eq!(gallery.called("keep_person_picture").len(), 1);
    assert_eq!(gallery.shown_error().as_deref(), Some("Could not read that picture."));
    assert_eq!(gallery.kept_ids(), ["first", "second"]);
    gallery.finish();
}

#[gpui::test]
async fn picking_another_picture_moves_one_read(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(fixtures()).await;
    assert_eq!(gallery.picked("Discogs"), [false]);
    gallery.click(picture_pick("pick a source picture"), DISCOGS_TILE);
    assert_eq!(gallery.picked("Discogs"), [true]);
    assert_eq!(
        gallery.called("subscribe_source_picture_kept"),
        [RecordedCall::new("subscribe_source_picture_kept", &format!("{:?}", (PERSON, DISCOGS)))]
    );
    gallery.nodes("Button", "Keep");
    assert_eq!(gallery.picked("Kept in your library"), [false, false]);

    // Before the next answer arrives, the earlier picture stays with its flag.
    gallery.window.click(FIRST_TILE);
    gallery.app.cx.run_until_parked();
    assert_eq!(gallery.nodes("Button", "Keep").len(), 1);
    assert!(gallery.nodes("Button", "Use as main").is_empty());

    gallery.app.settle().expect("the new pick answers");
    assert!(gallery.nodes("Button", "Keep").is_empty());
    assert_eq!(gallery.nodes("Button", "Use as main").len(), 1);
    assert_eq!(gallery.picked("Discogs"), [false]);
    assert_eq!(gallery.picked("Kept in your library"), [true, false]);
    assert_eq!(
        gallery.called("subscribe_person_picture"),
        [RecordedCall::new("subscribe_person_picture", &format!("{:?}", (PERSON, "first")))]
    );
    let open: Vec<_> = gallery
        .app
        .host
        .line
        .snapshot()
        .open_reads
        .into_iter()
        .map(|read| read.subscription.name)
        .filter(|name| name.starts_with("subscribe_person_picture") || name.contains("source"))
        .collect();
    assert_eq!(
        open,
        ["subscribe_person_pictures", "subscribe_source_pictures", "subscribe_person_picture"]
    );
    gallery.finish();
}

#[gpui::test]
async fn keeping_a_source_picture_turns_keep_off(_cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let refused = BridgeError::internal("the library refused the write");
    let keep = &mut fixtures.editor.keep_source_picture;
    keep.set((PERSON.into(), COMMONS.into()), vec![Err(refused)]);
    keep.set((PERSON.into(), DISCOGS.into()), vec![Ok("third".into())]);
    let mut gallery = Gallery::open(fixtures).await;

    gallery.click(picture_pick("pick a source picture"), COMMONS_TILE);
    gallery.click(picture_action("keep a picture"), "picture-keep");
    assert!(gallery.shown_error().is_some());
    let keep = gallery.nodes("Button", "Keep");
    assert!(takes_clicks(&keep[0]), "{keep:?}");

    gallery.window.click(DISCOGS_TILE);
    gallery.app.settle().expect("the pick answers");
    let people = gallery.people.clone();
    gallery.app.counted(picture_action("keep a picture"), |_| {
        gallery.window.click("picture-keep");
        people.answer_kept(PERSON, DISCOGS, true);
    });

    assert_eq!(
        gallery.called("keep_person_source_picture"),
        [COMMONS, DISCOGS].map(|url| RecordedCall::new(
            "keep_person_source_picture",
            &format!("{:?}", (PERSON, url))
        ))
    );
    let kept = gallery.nodes("Button", "Kept");
    assert!(!takes_clicks(&kept[0]), "{kept:?}");
    assert!(gallery.nodes("Button", "Keep").is_empty());
    gallery.finish();
}

#[gpui::test]
async fn removing_the_main_picture_shows_the_next_main(_cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    fixtures.editor.remove_picture.set((PERSON.into(), "first".into()), vec![Ok(())]);
    let mut gallery = Gallery::open(fixtures).await;

    gallery.click(picture_pick("pick a kept picture"), FIRST_TILE);
    let people = gallery.people.clone();
    gallery.app.counted(picture_action("remove a picture"), |_| {
        gallery.window.click("picture-remove");
        people.answer_pictures(PERSON, pictures(&[("second", true)]));
    });

    assert_eq!(
        gallery.called("remove_person_picture"),
        [RecordedCall::new("remove_person_picture", &format!("{:?}", (PERSON, "first")))]
    );
    let kept = gallery.nodes("Button", "Kept in your library");
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0]["aria"]["value"], "Main");
    assert!(gallery.nodes("Button", "Remove").is_empty());
    gallery.finish();
}

#[gpui::test]
async fn using_a_picture_as_main_moves_the_mark(_cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    fixtures.editor.set_main_picture.set((PERSON.into(), "second".into()), vec![Ok(())]);
    let mut gallery = Gallery::open(fixtures).await;

    gallery.click(picture_pick("pick a kept picture"), SECOND_TILE);
    let people = gallery.people.clone();
    gallery.app.counted(picture_main("use a picture as main"), |_| {
        gallery.window.click("picture-use-as-main");
        people.answer_pictures(PERSON, pictures(&[("first", false), ("second", true)]));
        people.answer_picture(PERSON, "second", Some(picture("second", true)));
    });

    assert_eq!(
        gallery.called("set_main_person_picture"),
        [RecordedCall::new("set_main_person_picture", &format!("{:?}", (PERSON, "second")))]
    );
    let use_as_main = gallery.nodes("Button", "Use as main");
    assert!(!takes_clicks(&use_as_main[0]), "{use_as_main:?}");
    let tiles = gallery.nodes("Button", "Kept in your library");
    let main: Vec<_> = tiles.iter().filter(|node| node["aria"]["value"] == "Main").collect();
    assert_eq!(main.len(), 1);
    assert_eq!(main[0]["aria"]["selected"], true);
    gallery.finish();
}

#[gpui::test]
async fn a_cancelled_add_picture_writes_nothing(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(fixtures()).await;
    gallery.click(picture_action("add a picture"), "pictures-add");
    gallery.choose(None);
    assert!(gallery.called("keep_person_picture").is_empty());
    assert_eq!(gallery.shown_error(), None);
    gallery.finish();
}

#[gpui::test]
async fn closing_the_pictures_ends_their_reads_and_writes(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(fixtures()).await;
    gallery.click(picture_pick("pick a source picture"), DISCOGS_TILE);
    gallery.app.host.line.hold("keep_person_source_picture");
    gallery.window.click("picture-keep");
    gallery.app.cx.run_until_parked();
    let pending = gallery.app.host.line.snapshot().pending_calls;
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].name, "keep_person_source_picture");

    gallery.click(picture_action("close the pictures"), "pictures-done");

    assert!(gallery.sheet.borrow().is_none());
    let left = gallery.app.host.line.snapshot();
    assert_eq!(left.pending_calls, []);
    let open: Vec<_> = left
        .open_reads
        .into_iter()
        .map(|read| read.subscription.name)
        .filter(|name| name.contains("picture"))
        .collect();
    // The caller's read of the kept pictures is not the sheet's.
    assert_eq!(open, ["subscribe_person_pictures"]);
    gallery.app.host.line.release("keep_person_source_picture");
    gallery.finish();
}

#[gpui::test]
async fn a_source_picture_stays_until_its_new_scale_arrives(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(fixtures()).await;
    let paints = |gallery: &mut Gallery| {
        let tile = gallery.window.visual.debug_bounds(COMMONS_TILE).expect("the tile is drawn");
        let pictures = gallery.window.painted_pictures();
        pictures.iter().any(|(bounds, _, _)| tile.contains(&bounds.center()))
    };
    assert!(paints(&mut gallery));
    gallery.app.host.line.hold("source_picture_bytes");

    let window = &mut gallery.window;
    let budget = bae_gpui_work_budgets::WorkBudget::discrete(
        "Move the pictures sheet to a screen of another scale",
    );
    gallery.app.counted(budget, |_| window.scale(1.25));

    assert_eq!(
        gallery.app.host.line.snapshot().pending_calls,
        [COMMONS, DISCOGS].map(|url| RecordedCall::new("source_picture_bytes", url)),
        "both pictures of the new size are yet to arrive"
    );
    assert!(paints(&mut gallery));
    gallery.app.host.line.release("source_picture_bytes");
    gallery.app.settle().expect("the pictures of the new size arrive");
    assert!(paints(&mut gallery));
    gallery.finish();
}

#[gpui::test]
async fn a_late_source_picture_is_dropped(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(fixtures()).await;
    gallery.app.host.line.hold("source_picture_bytes");
    gallery.window.click(COMMONS_TILE);
    gallery.app.settle().expect("the first pick's flag answers");
    let waiting = |gallery: &Gallery| {
        let calls = gallery.app.host.line.snapshot().pending_calls;
        calls.into_iter().map(|call| call.arguments).collect::<Vec<_>>()
    };
    assert_eq!(waiting(&gallery), [COMMONS]);

    gallery.window.click(DISCOGS_TILE);
    gallery.app.settle().expect("the second pick's flag answers");
    assert_eq!(waiting(&gallery), [DISCOGS]);

    gallery.app.host.line.release("source_picture_bytes");
    gallery.app.settle().expect("the picked picture arrives");
    assert_eq!(gallery.shown_error(), None);
    gallery.finish();
}

#[gpui::test]
async fn a_tile_is_named_by_its_source_and_chip(_cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let sections = BridgePersonSourcePictures {
        sections: vec![BridgePictureSection {
            source: BridgeFetchedSource::Discogs,
            state: BridgePictureSectionState::Pictures {
                pictures: vec![BridgeSourcePicture { url: DISCOGS.into(), kept: true }],
                count: 1,
                discogs_page: None,
            },
        }],
        asking: None,
        unreachable: None,
    };
    fixtures.editor.source_pictures.set(PERSON.into(), vec![Ok(sections)]);
    fixtures.editor.keep_picture.set((PERSON.into(), png()), vec![Ok("third".into())]);
    let mut gallery = Gallery::open(fixtures).await;
    gallery.click(picture_action("add a picture"), "pictures-add");
    gallery.choose(Some(png()));
    gallery
        .people
        .answer_pictures(PERSON, pictures(&[("first", true), ("second", false), ("third", false)]));
    gallery.app.settle().expect("the added picture arrives");

    let mut values: Vec<_> = gallery
        .nodes("Button", "Kept in your library")
        .iter()
        .map(|node| node["aria"]["value"].as_str().unwrap_or_default().to_owned())
        .collect();
    values.sort();
    assert_eq!(values, ["", "From this computer", "Main"]);
    let source = gallery.nodes("Button", "Discogs");
    assert_eq!(source.len(), 1);
    assert_eq!(source[0]["aria"]["value"], "Kept");
    assert_eq!(
        gallery.buttons(),
        [
            "Add picture…",
            "Done",
            "Kept in your library",
            "Kept in your library",
            "Kept in your library",
            "Discogs",
        ]
    );
    gallery.finish();
}

const DISCOGS_PAGE: &str = "https://www.discogs.com/artist/1";

/// [`fixtures`], whose Discogs section names the page of the person's record.
fn paged_fixtures() -> FakePeopleFixtures {
    let mut fixtures = fixtures();
    let mut discogs = section(BridgeFetchedSource::Discogs, DISCOGS);
    let BridgePictureSectionState::Pictures { discogs_page, .. } = &mut discogs.state else {
        unreachable!("the section has pictures")
    };
    *discogs_page = Some(DISCOGS_PAGE.parse().expect("a valid address"));
    let sections = BridgePersonSourcePictures {
        sections: vec![section(BridgeFetchedSource::Commons, COMMONS), discogs],
        asking: None,
        unreachable: None,
    };
    fixtures.editor.source_pictures.set(PERSON.into(), vec![Ok(sections)]);
    fixtures
}

impl Gallery {
    /// How many times the sheet paints the words of Discogs' data notice.
    fn notices(&mut self) -> usize {
        let notice = bridge_discogs_data_notice();
        self.window.painted_words().iter().filter(|word| **word == notice).count()
    }
}

#[gpui::test]
async fn the_discogs_sections_notice_opens_the_page(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(paged_fixtures()).await;
    assert_eq!(gallery.notices(), 1);
    let budget = picture_action("open the page of the Discogs section");
    gallery.click(budget, "picture-sections-discogs-data-notice");
    assert_eq!(*gallery.opened.borrow(), [DISCOGS_PAGE]);
    gallery.finish();
}

#[gpui::test]
async fn a_picked_discogs_picture_shows_the_notice(_cx: &mut TestAppContext) {
    let mut gallery = Gallery::open(paged_fixtures()).await;
    gallery.click(picture_pick("pick a Discogs picture"), DISCOGS_TILE);

    // One under the section and one under the picked picture, which takes the place of the line
    // that says where it is from.
    assert_eq!(gallery.notices(), 2);
    let words = gallery.window.painted_words();
    assert!(!words.iter().any(|word| word == "From Discogs, not kept"), "{words:?}");
    let budget = picture_action("open the page of a picked picture");
    gallery.click(budget, "picture-viewer-discogs-data-notice");
    assert_eq!(*gallery.opened.borrow(), [DISCOGS_PAGE]);
    gallery.finish();
}

#[gpui::test]
async fn a_kept_discogs_picture_shows_the_notice(_cx: &mut TestAppContext) {
    let mut fixtures = fixtures();
    let mut copied = picture("second", false);
    copied.discogs_page = Some(DISCOGS_PAGE.parse().expect("a valid address"));
    let answer = vec![Ok(Some(copied))];
    fixtures.editor.picture.set((PERSON.into(), "second".into()), answer);
    let mut gallery = Gallery::open(fixtures).await;

    gallery.click(picture_pick("pick a picture not from Discogs"), FIRST_TILE);
    assert_eq!(gallery.notices(), 0);
    gallery.click(picture_pick("pick a picture copied from Discogs"), SECOND_TILE);
    assert_eq!(gallery.notices(), 1);
    let words = gallery.window.painted_words();
    assert!(words.iter().any(|word| word == "Kept in your library"), "{words:?}");
    gallery.finish();
}
