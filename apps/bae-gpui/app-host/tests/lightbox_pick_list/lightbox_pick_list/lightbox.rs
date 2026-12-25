//! The lightbox over its window answers the person, and shows why a picture did not load.

use std::{cell::RefCell, collections::HashMap, rc::Rc, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, ThemeRadius},
    BridgeError, BridgeErrorCategory, BridgePictureFit, BridgePictureTiles, BridgeTileLevel,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, PictureTileKey};
use bae_gpui_bae_kit_views::{
    focus,
    view_work_counter::{ViewWorkCounter, WindowWork},
    PresentationId, Presentations, SheetFace, SheetRequest,
};
use bae_gpui_components::{FailingPicturePaint, GpuiLightbox};
use bae_gpui_fake_core::{FakeImages, FakePictureText};
use bae_gpui_services::lightbox_place::{LightboxItem, LightboxNeighbors, LightboxPlace};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, Bounds, Context, Corners, Decorations, Entity, FocusHandle, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, PinchEvent, Pixels, Point,
    Render, ScrollDelta, ScrollEvent, Styled, TestAppContext, Tiling, TouchPhase, Window, WindowId,
};

use crate::{
    component_window::{apart, dark_theme, off_middle, ComponentWindow},
    layer_window::{LayerParts, LayerWindow},
    pictures::cover,
};

use super::picture;

mod picture_text;

/// The window is 800 wide, its stage's longer side.
const STAGE: f32 = 800.;
/// The strip asks for each picture at twice its height.
const THUMBNAIL: f32 = 112.;

struct Fixture {
    root: FocusHandle,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    images: Option<ImageStore<FakeImages>>,
    ids: &'static [&'static str],
    current: String,
    lightbox: FocusHandle,
    /// The sheet the lightbox is over, when one is open, and the lightbox's own.
    sheet: Option<PresentationId>,
    open: Option<PresentationId>,
    /// How many times the lightbox asked to be closed.
    dismissed: usize,
    /// The titles of the failures the person asked to see the causes of.
    causes: Vec<String>,
    /// The bugs the lightbox reported.
    bugs: Rc<RefCell<Vec<String>>>,
    text_reader: Arc<FakePictureText>,
}

impl Fixture {
    fn lightbox(&self, cx: &mut Context<Self>) -> GpuiLightbox<LightboxItem, FakeImages> {
        let items: Vec<_> = self
            .ids
            .iter()
            .map(|id| LightboxItem {
                id: (*id).to_owned(),
                label: format!("{id}.jpg"),
                image: cover(id, "1"),
            })
            .collect();
        let count = items.len();
        let at = items.iter().position(|item| item.id == self.current).expect("a listed picture");
        let neighbors = (count > 1).then(|| LightboxNeighbors {
            previous: items[(at + count - 1) % count].id.clone(),
            next: items[(at + 1) % count].id.clone(),
        });
        let current = items[at].clone();
        let place = LightboxPlace::of_images(items, current, neighbors, self.strings.read(cx));
        let (select, dismiss, causes) = (cx.weak_entity(), cx.weak_entity(), cx.weak_entity());
        let bugs = self.bugs.clone();
        GpuiLightbox::new(
            place,
            self.images.clone().expect("the pictures open before the lightbox"),
            self.strings.clone(),
            dark_theme(AccentChoice::Mint),
            self.lightbox.clone(),
            move |id, _, cx| {
                select
                    .update(cx, |fixture, cx| {
                        fixture.current = id;
                        cx.notify();
                    })
                    .unwrap();
            },
            move |window, cx| {
                dismiss.update(cx, |fixture, cx| fixture.close(window, cx)).unwrap();
            },
            move |title, _, _, cx| {
                causes.update(cx, |fixture, _| fixture.causes.push(title.to_string())).unwrap();
            },
            move |bug| bugs.borrow_mut().push(bug.to_owned()),
            self.text_reader.clone(),
        )
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let fixture = cx.weak_entity();
        let face: SheetFace = Rc::new(move |_, window, cx| {
            let fixture = fixture.upgrade().expect("the window draws its fixture");
            let lightbox = fixture.update(cx, |fixture, cx| fixture.lightbox(cx));
            lightbox.element("lightbox", window, cx)
        });
        let focus = self.lightbox.clone();
        self.open = Some(self.stack.update(cx, |stack, cx| {
            let request =
                SheetRequest { face, focus, cancel: None, scrim: false, independent: false };
            stack.open_sheet(request, window, cx)
        }));
    }

    /// Open a sheet with nothing in it, which the lightbox then opens over.
    fn open_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let face: SheetFace = Rc::new(|_, _, _| div().size(px(400.)).into_any_element());
        let focus = cx.focus_handle();
        self.sheet = Some(self.stack.update(cx, |stack, cx| {
            let request =
                SheetRequest { face, focus, cancel: None, scrim: true, independent: false };
            stack.open_sheet(request, window, cx)
        }));
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.dismissed += 1;
        if let Some(open) = self.open.take() {
            self.stack.update(cx, |stack, cx| stack.withdraw(open, window, cx));
        }
        cx.notify();
    }
}

impl Render for Fixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let window_root = focus::window_root(div().size_full(), &self.root);
        ViewWorkCounter::root(window_root.child(self.stack.clone()), cx)
    }
}

/// What the library answers for one picture at the stage's size.
type Answer = Result<Vec<u8>, BridgeError>;

struct Stage {
    layer: LayerWindow<Fixture>,
    fake: Arc<FakeImages>,
    images: ImageStore<FakeImages>,
    settling: Settling,
}

impl Stage {
    /// A window whose library has `ids`, showing the first. Each picture loads at both sizes
    /// unless `stage` says what the library answers for the first one at the stage's.
    async fn window(ids: &'static [&'static str], stage: Option<Answer>) -> Self {
        let layer = LayerWindow::open("en", move |parts: LayerParts, _, cx| Fixture {
            root: parts.root,
            stack: parts.stack,
            strings: parts.strings,
            images: None,
            ids,
            current: ids[0].to_owned(),
            lightbox: cx.focus_handle(),
            sheet: None,
            open: None,
            dismissed: 0,
            causes: Vec::new(),
            bugs: Rc::default(),
            text_reader: Arc::default(),
        })
        .await;
        let line = layer.component.app.host.line.clone();
        let fake = Arc::new(FakeImages::new(line.clone()));
        for id in ids {
            for side in [STAGE, THUMBNAIL] {
                let pixels = ImageStore::<FakeImages>::pixel_width(side, 1.);
                fake.answer_image(
                    &cover(id, "1"),
                    pixels,
                    BridgePictureFit::Contain,
                    Ok(Some(picture(64, 64))),
                );
            }
        }
        let images = ImageStore::new(fake.clone(), layer.component.app.cx.executor());
        let settling = layer.component.app.cx.update(|cx| Settling::install(cx, line));
        let shown = images.clone();
        layer.component.app.cx.update(|cx| {
            layer.view.update(cx, |fixture, _| fixture.images = Some(shown));
        });
        let stage_answer = stage;
        let this = Self { layer, fake, images, settling };
        if let Some(answer) = stage_answer {
            this.answer(ids[0], answer);
        }
        this
    }

    async fn open(ids: &'static [&'static str]) -> Self {
        let mut stage = Self::window(ids, None).await;
        stage.change(Fixture::open);
        stage
    }

    async fn failing(answer: Answer) -> Self {
        let mut stage = Self::window(&["front"], Some(answer)).await;
        stage.change(Fixture::open);
        stage
    }

    fn answer(&self, id: &str, answer: Answer) {
        let pixels = ImageStore::<FakeImages>::pixel_width(STAGE, 1.);
        self.fake.answer_image(
            &cover(id, "1"),
            pixels,
            BridgePictureFit::Contain,
            answer.map(Some),
        );
    }

    fn settle(&self) {
        let images = &self.images;
        self.settling.wait(&self.layer.component.app.cx, |_| images.unanswered_images()).unwrap();
    }

    fn change(&mut self, change: impl FnOnce(&mut Fixture, &mut Window, &mut Context<Fixture>)) {
        let view = self.layer.view.clone();
        self.layer.component.input.visual.update(|window, cx| {
            view.update(cx, |fixture, cx| {
                change(fixture, window, cx);
                cx.notify();
            })
        });
        self.settle();
    }

    /// Send the person's input, which takes at most `draws` draws, for the reason `why`.
    fn input(
        &mut self,
        name: &'static str,
        draws: usize,
        why: &'static str,
        input: impl FnOnce(&mut bae_gpui_app_test_support::HarnessWindow),
    ) -> HashMap<WindowId, WindowWork> {
        self.settle();
        let budget = WorkBudget::discrete(name).allow_draws(draws, why);
        let (settling, images) = (&self.settling, &self.images);
        let ComponentWindow { app, input: window, .. } = &mut self.layer.component;
        app.counted(budget, |app| {
            input(window);
            settling.wait(&app.cx, |_| images.unanswered_images()).unwrap();
        })
    }

    fn click_at(&mut self, name: &'static str, at: Point<Pixels>) {
        self.input(name, 2, "GPUI handles the press and the release", |window| {
            window.visual.simulate_click(at, Modifiers::none());
        });
    }

    fn texts(&mut self) -> Vec<String> {
        self.layer.component.input.painted_texts().into_iter().map(|(text, _)| text).collect()
    }

    fn center_of(&mut self, words: &str) -> Point<Pixels> {
        let painted = self.layer.component.input.painted_texts();
        let found = painted.iter().find(|(text, _)| text == words);
        found.unwrap_or_else(|| panic!("The window shows no {words}: {painted:?}")).1.center()
    }

    fn has(&mut self, id: &'static str) -> bool {
        self.layer.component.input.visual.debug_bounds(id).is_some()
    }

    fn told(&self) -> (String, usize, Vec<String>) {
        self.layer.component.app.cx.read(|cx| {
            let fixture = self.layer.view.read(cx);
            (fixture.current.clone(), fixture.dismissed, fixture.causes.clone())
        })
    }

    /// Whether the lightbox is still over the window.
    fn open_now(&self) -> bool {
        self.layer.component.app.cx.read(|cx| {
            let fixture = self.layer.view.read(cx);
            fixture.open.is_some_and(|open| fixture.stack.read(cx).is_open(open))
        })
    }

    /// The name of the control that has the keys. The accessibility tree is active.
    fn focused(&mut self) -> String {
        let aria = self.layer.component.input.focused_aria();
        aria["label"].as_str().unwrap_or_default().to_owned()
    }

    fn tab(&mut self) {
        self.input("Press Tab", 2, "the keys moving to the next control", |window| {
            window.shortcut("tab");
        });
    }

    /// Tab round the lightbox twice and check that the keys stay on its controls.
    fn assert_tab_stays_inside(&mut self) {
        self.layer.component.input.activate_accessibility();
        self.settle();
        let mut reached = Vec::new();
        for _ in 0..10 {
            self.tab();
            reached.push(self.focused());
        }
        let inside = ["Close", "Previous", "Next", "front.jpg", "back.jpg"];
        assert!(reached.iter().all(|name| inside.contains(&name.as_str())), "{reached:?}");
        for name in inside {
            assert!(reached.iter().any(|reached| reached == name), "{name}: {reached:?}");
        }
    }

    fn text_reader(&self) -> Arc<FakePictureText> {
        self.layer.component.app.cx.read(|cx| self.layer.view.read(cx).text_reader.clone())
    }

    /// The bugs reported since the last call.
    fn bugs(&self) -> Vec<String> {
        self.layer.component.app.cx.read(|cx| self.layer.view.read(cx).bugs.take())
    }

    fn finish(self) {
        assert_eq!(self.bugs(), Vec::<String>::new(), "bugs no test expected");
        self.layer.close();
    }
}

const PAIR: &[&str] = &["front", "back"];
/// A failure that the lightbox offers to Retry.
fn busy() -> BridgeError {
    BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "busy".to_owned(),
    }
}

/// A point of the stage beside a square picture.
fn beside_the_picture() -> Point<Pixels> {
    point(px(120.), px(200.))
}

#[gpui::test]
async fn an_arrow_shows_the_picture_beside(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    assert!(stage.texts().contains(&"front.jpg".to_owned()));
    stage.input("Press Next", 3, "the new name, its picture and the strip", |window| {
        window.click("lightbox-next");
    });
    assert_eq!(stage.told().0, "back");
    assert!(stage.texts().contains(&"back.jpg".to_owned()));
    assert_eq!(stage.told().1, 0, "an arrow is not a click beside the picture");
    stage.finish();
}

/// Show the other picture of the pair, then take a frame of the strip's glide to it, and give
/// the views each of the two drew.
fn glide_to_the_other_picture(stage: &mut Stage) -> [HashMap<WindowId, WindowWork>; 2] {
    stage.layer.component.app.cx.update(|cx| cx.set_reduce_motion(false));
    // Settling leaves the clock where it is, so the strip's glide is still at its start.
    let shown = stage.input("Press Right", 3, "the new picture and the strip", |window| {
        window.shortcut("right");
    });
    let frame = stage.input("A frame of the glide", 2, "the strip's next place", |window| {
        window.visual.executor().advance_clock(Duration::from_millis(100));
        window.visual.update(|window, cx| window.simulate_next_frame(cx));
    });
    [shown, frame]
}

/// Whether a window drew the view whose type name ends with `view`.
fn rendered(counts: &HashMap<WindowId, WindowWork>, view: &str) -> bool {
    counts.values().any(|window| window.renders.keys().any(|name| name.ends_with(view)))
}

#[gpui::test]
async fn a_frame_of_the_strips_glide_leaves_the_stage_as_it_is(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    let [shown, frame] = glide_to_the_other_picture(&mut stage);
    assert!(rendered(&shown, "::stage::Stage"), "the new picture draws the stage");
    assert!(rendered(&frame, "::thumbnail_strip::Strip"), "the strip glides");
    assert!(!rendered(&frame, "::stage::Stage"), "the glide is the strip's alone");
    stage.finish();
}

#[gpui::test]
async fn a_pan_draws_the_pictures_pixels_and_leaves_the_stage_and_the_strip(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::open(PAIR).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    stage.double_click(middle);

    let pan = stage.scroll(middle, point(px(-30.), px(-20.)), Modifiers::none(), 1);
    assert!(rendered(&pan, "::shown_picture::PictureView"), "the picture moves");
    let strip = ["::thumbnail_strip::Strip", "::thumbnail_strip::StripView"];
    for view in ["::stage::Stage"].into_iter().chain(strip) {
        assert!(!rendered(&pan, view), "a pan is the picture's alone: {view}");
    }
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_keeps_the_stage_through_a_glide(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.layer.component.input.activate_accessibility();
    stage.settle();
    let [_, frame] = glide_to_the_other_picture(&mut stage);
    assert!(!rendered(&frame, "::stage::Stage"), "the glide is the strip's alone");
    let tree = stage.layer.component.input.tree();
    let nodes = tree["nodes"].as_object().expect("the tree lists its nodes");
    let names: Vec<_> = nodes.values().filter_map(|node| node["aria"]["label"].as_str()).collect();
    for name in ["Close", "Previous", "Next", "front.jpg", "back.jpg"] {
        assert!(names.contains(&name), "{name}: {names:?}");
    }
    stage.finish();
}

#[gpui::test]
async fn an_arrow_key_shows_the_picture_beside(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.input("Press Left", 3, "the new name, its picture and the strip", |window| {
        window.shortcut("left");
    });
    assert_eq!(stage.told().0, "back");
    stage.input("Press Right", 3, "the new name, its picture and the strip", |window| {
        window.shortcut("right");
    });
    assert_eq!(stage.told().0, "front");
    stage.finish();
}

#[gpui::test]
async fn close_closes_the_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.input("Press Close", 2, "the lightbox leaving", |window| {
        window.click("lightbox-close");
    });
    assert_eq!(stage.told().1, 1);
    assert!(!stage.open_now());
    stage.finish();
}

#[gpui::test]
async fn escape_closes_the_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.input("Press Escape", 2, "the lightbox leaving", |window| window.shortcut("escape"));
    assert_eq!(stage.told().1, 1);
    assert!(!stage.open_now());
    stage.finish();
}

#[gpui::test]
async fn a_click_beside_the_picture_closes_the_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    let picture = stage.layer.component.input.visual.debug_bounds("lightbox-picture").unwrap();
    stage.click_at("Click the picture", picture.center());
    assert_eq!(stage.told().1, 0);
    stage.click_at("Click beside the picture", beside_the_picture());
    assert_eq!(stage.told().1, 1);
    assert!(!stage.open_now());
    stage.finish();
}

#[gpui::test]
async fn space_on_the_lightbox_leaves_it_open(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.input("Press Space", 2, "GPUI handles the press and the release", |window| {
        window.press_space();
    });
    assert_eq!(stage.told().1, 0);
    assert!(stage.open_now());
    stage.finish();
}

#[gpui::test]
async fn a_click_beside_the_thumbnails_closes_the_lightbox_once(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.click_at("Click beside the thumbnails", point(px(20.), px(560.)));
    assert_eq!(stage.told().1, 1);
    stage.finish();
}

#[gpui::test]
async fn a_lone_picture_has_no_arrows_or_strip(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    assert!(stage.has("lightbox-picture"));
    assert!(!stage.has("lightbox-previous") && !stage.has("lightbox-next"));
    let texts = stage.texts();
    assert_eq!(texts, ["front.jpg"], "no strip names its source");
    stage.finish();
}

#[gpui::test]
async fn core_failures_keep_their_error(_cx: &mut TestAppContext) {
    let failure = BridgeError::Diagnostic {
        category: BridgeErrorCategory::Internal,
        detail: "no".to_owned(),
    };
    let mut stage = Stage::failing(Err(failure)).await;
    assert!(stage.texts().contains(&"Could not load the image".to_owned()));
    assert!(!stage.has("lightbox-retry"));
    let details = stage.center_of("Details");
    stage.click_at("Press Details", details);
    assert_eq!(stage.told().2, ["Could not load the image"]);
    assert_eq!(stage.told().1, 0, "Details is not a click beside the picture");
    stage.finish();
}

#[gpui::test]
async fn undecodable_bytes_offer_no_retry(_cx: &mut TestAppContext) {
    let mut stage = Stage::failing(Ok(b"not a picture".to_vec())).await;
    let texts = stage.texts();
    assert!(texts.contains(&"Could not load the image".to_owned()));
    assert!(!texts.contains(&"Details".to_owned()), "{texts:?}");
    assert!(!stage.has("lightbox-retry"));
    stage.finish();
}

#[gpui::test]
async fn other_errors_are_bugs(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(&["front"], None).await;
    stage.layer.component.app.cx.update(|cx| cx.set_global(FailingPicturePaint));
    stage.change(Fixture::open);
    assert!(stage.texts().contains(&"Could not load the image".to_owned()));
    assert!(!stage.has("lightbox-retry") && !stage.has("lightbox-picture"));
    let bug = "The lightbox could not paint its picture (a test failed the paint)";
    assert_eq!(stage.bugs(), [bug]);
    stage.finish();
}

#[gpui::test]
async fn retry_loads_the_picture_again(_cx: &mut TestAppContext) {
    let mut stage = Stage::failing(Err(busy())).await;
    stage.answer("front", Ok(picture(64, 64)));
    stage.input("Press Retry", 3, "the spinner and then the picture", |window| {
        window.click("lightbox-retry");
    });
    assert!(stage.has("lightbox-picture"));
    assert_eq!(stage.told().1, 0, "Retry is not a click beside the picture");
    stage.input("Press Escape", 2, "the lightbox leaving", |window| window.shortcut("escape"));
    assert_eq!(stage.told().1, 1, "the lightbox takes its keys back after Retry");
    stage.finish();
}

/// The pixels of each side of the picture whose levels the zoom tests answer with.
const PIXELS: u32 = 3000;

/// One tile holds each level of a picture `pixels` square.
fn levels(pixels: u32) -> BridgePictureTiles {
    let level = |side| BridgeTileLevel { width: side, height: side, columns: 1, rows: 1 };
    let halved = [pixels, pixels / 2, pixels / 4, pixels / 8];
    BridgePictureTiles { tile_edge: 4096, levels: halved.map(level).to_vec() }
}

impl Stage {
    /// Answer the front picture's levels, those of a picture `pixels` square, and its one tile at
    /// each level with `tile`.
    fn answer_tiles(&self, pixels: u32, tile: impl Fn() -> Result<Vec<u8>, BridgeError>) {
        let ImageContent::Picture(front) = cover("front", "1") else { panic!("a cover") };
        self.fake.answer_levels(&front, Ok(levels(pixels)));
        for level in 0..4 {
            self.fake.answer_tile(&front, PictureTileKey { level, x: 0, y: 0 }, tile());
        }
    }

    fn bounds(&mut self, id: &'static str) -> Bounds<Pixels> {
        let bounds = self.layer.component.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("The window has no {id}"))
    }

    fn double_click(&mut self, at: Point<Pixels>) {
        let why = "two presses, two releases, the levels and the tile";
        self.input("Double-click the picture", 6, why, |window| presses(window, at));
    }

    /// The reads of levels and tiles that the library was asked for.
    fn tile_reads(&self) -> Vec<String> {
        let calls = self.layer.component.app.host.line.calls().into_iter();
        let reads = calls.filter(|call| call.name.starts_with("picture_tile"));
        reads.map(|call| format!("{} {}", call.name, call.arguments)).collect()
    }

    /// Zoom by `delta` with two fingers about `at`.
    fn pinch(&mut self, at: Point<Pixels>, delta: f32, draws: usize) {
        self.input("Pinch the picture", draws, "the zoom and its reads", |window| {
            window.visual.simulate_event(PinchEvent {
                position: at,
                delta,
                modifiers: Modifiers::none(),
                phase: TouchPhase::Moved,
            });
        });
    }

    /// Have the library keep its answers to the levels, send the person's input as
    /// [`Self::input`] does, then let the levels go.
    fn before_levels(
        &mut self,
        name: &'static str,
        draws: usize,
        why: &'static str,
        input: impl FnOnce(&mut bae_gpui_app_test_support::HarnessWindow),
    ) {
        let line = self.layer.component.app.host.line.clone();
        self.input(name, draws, why, |window| {
            line.hold("picture_tiles");
            input(window);
            window.visual.run_until_parked();
            line.release("picture_tiles");
        });
    }

    fn drag(&mut self, from: Point<Pixels>, to: Point<Pixels>) {
        self.input("Drag the picture", 3, "the press, the pan and the release", |window| {
            window.visual.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
            window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
            window.visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        });
    }

    /// Turn the wheel, which draws once, and once more for each of the levels and the tile the
    /// first zoom reads.
    fn scroll(
        &mut self,
        at: Point<Pixels>,
        by: Point<Pixels>,
        modifiers: Modifiers,
        draws: usize,
    ) -> HashMap<WindowId, WindowWork> {
        self.input("Turn the wheel", draws, "the zoom or the pan and its reads", |window| {
            window.visual.simulate_event(ScrollEvent {
                position: at,
                delta: ScrollDelta::Pixels(by),
                modifiers,
                ..Default::default()
            });
        })
    }
}

/// Press the left button twice at `at`, as a double-click does.
fn presses(window: &mut bae_gpui_app_test_support::HarnessWindow, at: Point<Pixels>) {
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
}

#[gpui::test]
async fn a_double_click_zooms_to_the_pictures_own_pixels_and_back(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    assert_eq!(stage.tile_reads(), Vec::<String>::new(), "opening reads no tiles");

    stage.double_click(fitted.center());
    let ImageContent::Picture(front) = cover("front", "1") else { panic!("a cover") };
    let tile = PictureTileKey { level: 0, x: 0, y: 0 };
    let reads = [format!("picture_tiles {front:?}"), format!("picture_tile {front:?}, {tile:?}")];
    assert_eq!(stage.tile_reads(), reads, "the levels, and the tile of the picture's own pixels");
    let zoomed = stage.bounds("lightbox-drawn");
    assert_eq!(zoomed.size.width, px(3000.), "a picture pixel for each of the screen's");
    assert!(apart(zoomed.center(), fitted.center()) < 1., "about the pointer: {zoomed:?}");

    stage.double_click(fitted.center());
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    assert_eq!(stage.tile_reads(), reads, "the second double-click reads nothing again");
    assert_eq!(stage.told().1, 0, "no press on the picture is a click beside it");
    stage.finish();
}

#[gpui::test]
async fn double_tap_goes_to_twice_the_fit(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    // Its own pixels reach less than twice the fitted size.
    stage.answer_tiles(600, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");

    stage.double_click(fitted.center());

    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 2.);
    stage.finish();
}

#[gpui::test]
async fn pinch_stops_at_twice_the_pictures_pixels(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let pointer = stage.bounds("lightbox-picture").center();
    // The first pinch reads the levels, which say how far the pinch goes.
    stage.pinch(pointer, 0.5, 4);

    stage.pinch(pointer, 100., 2);

    assert_eq!(stage.bounds("lightbox-drawn").size.width, px(6000.));
    stage.finish();
}

#[gpui::test]
async fn pinch_stops_at_twice_the_fit(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    // Its own pixels reach less than the fitted size.
    stage.answer_tiles(300, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    assert!(fitted.size.width > px(300.), "{fitted:?}");
    let pointer = fitted.center();
    // The first pinch reads the levels, which say how far the pinch goes.
    stage.pinch(pointer, 0.5, 4);

    stage.pinch(pointer, 100., 1);

    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 2.);
    stage.finish();
}

#[gpui::test]
async fn a_zoomed_picture_pans_by_a_drag_and_a_wheel(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    stage.double_click(middle);
    let zoomed = stage.bounds("lightbox-drawn");

    stage.drag(middle, middle + point(px(30.), px(20.)));
    let dragged = stage.bounds("lightbox-drawn");
    assert!(apart(dragged.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{dragged:?}");

    stage.scroll(middle, point(px(-30.), px(-20.)), Modifiers::none(), 1);
    let scrolled = stage.bounds("lightbox-drawn");
    assert!(apart(scrolled.origin, zoomed.origin) < 1., "{scrolled:?}");
    stage.finish();
}

#[gpui::test]
async fn a_press_on_an_arrow_over_a_zoomed_picture_leaves_it_where_it_is(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    stage.double_click(middle);
    let zoomed = stage.bounds("lightbox-drawn");
    let arrow = stage.bounds("lightbox-next").center();
    assert!(stage.bounds("lightbox-picture").contains(&arrow), "the arrow lies over the picture");

    // The button stays down after the move, so that the arrow is not yet clicked.
    stage.input("Drag from the arrow", 3, "the press and the move", |window| {
        window.visual.simulate_mouse_down(arrow, MouseButton::Left, Modifiers::none());
        let to = arrow + point(px(30.), px(20.));
        window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
    });
    assert_eq!(stage.bounds("lightbox-drawn"), zoomed);
    stage.finish();
}

#[gpui::test]
async fn a_ctrl_wheel_zooms_about_the_pointer(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pointer = fitted.center();
    let control = Modifiers { control: true, ..Modifiers::none() };

    // 200 points of Ctrl-wheel zoom by a factor of e.
    stage.scroll(pointer, point(px(0.), px(200.)), control, 3);
    let zoomed = stage.bounds("lightbox-drawn");
    let times = zoomed.size.width / fitted.size.width;
    assert!((times - std::f32::consts::E).abs() < 0.01, "{times}");
    assert!(apart(zoomed.center(), pointer) < 1., "about the pointer: {zoomed:?}");

    stage.scroll(pointer, point(px(0.), px(-400.)), control, 1);
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    stage.finish();
}

#[gpui::test]
async fn a_pinch_zooms_about_the_pointer(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pointer = fitted.center();

    stage.pinch(pointer, 1., 3);
    let zoomed = stage.bounds("lightbox-drawn");
    assert_eq!(zoomed.size.width, fitted.size.width * 2.);
    assert!(apart(zoomed.center(), pointer) < 1., "about the pointer: {zoomed:?}");

    stage.pinch(pointer, -0.5, 1);
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    stage.finish();
}

#[gpui::test]
async fn a_drag_from_beside_the_picture_leaves_a_zoomed_picture_where_it_is(
    _cx: &mut TestAppContext,
) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let middle = stage.bounds("lightbox-picture").center();
    // Zoom no further than the stage stays beside it.
    stage.pinch(middle, 0.1, 3);
    let zoomed = stage.bounds("lightbox-drawn");

    // The button is still down after the moves, so that the press is not yet a click beside.
    stage.input("Drag from beside", 3, "the press and the moves", |window| {
        let beside = beside_the_picture();
        window.visual.simulate_mouse_down(beside, MouseButton::Left, Modifiers::none());
        for to in [middle, middle + point(px(30.), px(20.))] {
            window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        }
    });
    assert_eq!(stage.bounds("lightbox-drawn"), zoomed);
    stage.finish();
}

#[gpui::test]
async fn double_click_before_the_size_zooms_editor_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pressed = off_middle(fitted);
    let mut zoomed = None;
    let why = "two presses, two releases, the levels and the tile";
    stage.before_levels("Double-click before the levels", 6, why, |window| {
        presses(window, pressed);
        window.visual.run_until_parked();
        zoomed = window.visual.debug_bounds("lightbox-drawn");
    });

    let zoomed = zoomed.expect("a picture");
    assert_eq!(zoomed.size.width, fitted.size.width * 2.);
    assert!(apart(off_middle(zoomed), pressed) < 1., "{zoomed:?}");
    let grown = stage.bounds("lightbox-drawn");
    assert_eq!(grown.size.width, px(3000.));
    assert!(apart(off_middle(grown), pressed) < 1., "{grown:?}");
    stage.finish();
}

#[gpui::test]
async fn a_pan_before_the_levels_leaves_the_double_clicks_zoom_to_grow(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let middle = fitted.center();
    let (mut zoomed, mut dragged) = (None, None);
    let why = "the presses, the pan, the levels and the tile";
    stage.before_levels("Double-click and drag before the levels", 9, why, |window| {
        presses(window, middle);
        window.visual.run_until_parked();
        zoomed = window.visual.debug_bounds("lightbox-drawn");
        let to = middle + point(px(30.), px(20.));
        window.visual.simulate_mouse_down(middle, MouseButton::Left, Modifiers::none());
        window.visual.simulate_mouse_move(to, MouseButton::Left, Modifiers::none());
        window.visual.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
        window.visual.run_until_parked();
        dragged = window.visual.debug_bounds("lightbox-drawn");
    });
    let (zoomed, dragged) = (zoomed.expect("a picture"), dragged.expect("a picture"));
    assert_eq!(zoomed.size.width, fitted.size.width * 2.);
    assert!(apart(dragged.origin, zoomed.origin + point(px(30.), px(20.))) < 1., "{dragged:?}");
    assert_eq!(stage.bounds("lightbox-drawn").size.width, px(3000.));
    stage.finish();
}

#[gpui::test]
async fn the_levels_leave_a_zoom_past_their_limit(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    // A picture with few more pixels than the stage shows of it.
    stage.answer_tiles(600, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    let pointer = fitted.center();
    stage.before_levels(
        "Pinch before the levels",
        4,
        "the zoom, the levels and the tile",
        |window| {
            window.visual.simulate_event(PinchEvent {
                position: pointer,
                delta: 7.,
                modifiers: Modifiers::none(),
                phase: TouchPhase::Moved,
            });
        },
    );
    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 8.);

    stage.pinch(pointer, 0.5, 1);
    assert_eq!(stage.bounds("lightbox-drawn").size.width, fitted.size.width * 8.);
    stage.finish();
}

#[gpui::test]
async fn another_picture_is_fitted(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front", "back"]).await;
    stage.answer_tiles(PIXELS, || Ok(picture(64, 64)));
    let fitted = stage.bounds("lightbox-picture");
    stage.double_click(fitted.center());

    stage.input("Press Right", 3, "the new name, its picture and the strip", |window| {
        window.shortcut("right");
    });
    assert_eq!(stage.bounds("lightbox-drawn"), stage.bounds("lightbox-picture"));
    stage.finish();
}

#[gpui::test]
async fn a_failed_tile_shows_why_and_retry_fits_the_picture(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    stage.answer_tiles(PIXELS, || Err(busy()));
    let fitted = stage.bounds("lightbox-picture");
    stage.double_click(fitted.center());
    assert!(stage.has("lightbox-retry"));
    assert!(!stage.has("lightbox-picture"));

    stage.input("Press Retry", 3, "the spinner and then the picture", |window| {
        window.click("lightbox-retry");
    });
    assert_eq!(stage.bounds("lightbox-drawn"), fitted);
    stage.finish();
}

#[gpui::test]
async fn an_arrow_from_retry_keeps_the_keys(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(PAIR, Some(Err(busy()))).await;
    stage.change(Fixture::open);
    stage.layer.component.input.activate_accessibility();
    stage.settle();
    // Close, the arrow back, then Details and Retry in the failed picture's place.
    for _ in 0..4 {
        stage.tab();
    }
    assert_eq!(stage.focused(), "Retry");
    stage.input("Press Right", 3, "the new name, its picture and the strip", |window| {
        window.shortcut("right");
    });
    assert_eq!(stage.told().0, "back");
    stage.input("Press Escape", 2, "the lightbox leaving", |window| window.shortcut("escape"));
    assert_eq!(stage.told().1, 1, "the lightbox takes its keys back as Retry leaves");
    stage.finish();
}

#[gpui::test]
async fn folder_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(PAIR).await;
    stage.assert_tab_stays_inside();
    stage.finish();
}

#[gpui::test]
async fn change_cover_lightbox(_cx: &mut TestAppContext) {
    let mut stage = Stage::window(PAIR, None).await;
    stage.change(Fixture::open_sheet);
    stage.change(Fixture::open);
    stage.assert_tab_stays_inside();
    let dialog = stage.layer.component.input.accessible_node("Dialog", "front.jpg");
    assert_eq!(dialog["aria"]["modal"], true, "{dialog}");
    stage.change(|fixture, window, cx| {
        let sheet = fixture.sheet.expect("the sheet is open");
        fixture.stack.update(cx, |stack, cx| stack.withdraw(sheet, window, cx));
    });
    assert!(!stage.open_now(), "the lightbox closes with its sheet");
    stage.finish();
}

#[gpui::test]
async fn the_backdrop_rounds_the_corners_of_a_window_the_app_frames(_cx: &mut TestAppContext) {
    let mut stage = Stage::open(&["front"]).await;
    let ComponentWindow { app, input, .. } = &mut stage.layer.component;
    let window = input.visual.update(|window, _| window.window_handle());
    let client = Decorations::Client { tiling: Tiling::default() };
    app.cx.simulate_window_decorations_change(window, client);
    input.visual.update(|window, cx| {
        window.refresh();
        window.draw(cx).clear(cx);
    });

    let (corners, painted) = input.visual.update(|window, _| {
        let scale = window.scale_factor();
        let whole = Bounds::new(point(px(0.), px(0.)), window.viewport_size()).scale(scale);
        let painted: Vec<_> = window
            .painted_quads()
            .iter()
            .filter(|quad| quad.bounds == whole)
            .map(|quad| quad.corner_radii)
            .collect();
        (Corners::all(ThemeRadius::WINDOW.scale(scale)), painted)
    });
    assert!(painted.contains(&corners), "the window's whole quads have the corners {painted:?}");
}
