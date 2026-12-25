//! The lightbox's strip keeps the shown picture's thumbnail at its middle.

use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{strings::Strings, theme::AccentChoice, BridgeError, BridgePictureFit};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiThumbnailStrip;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_services::lightbox_place::{LightboxGroup, LightboxItem};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    point, px, size, AppContext, Context, InputEvent, IntoElement, Modifiers, ParentElement,
    Render, ScrollDelta, ScrollEvent, Styled, TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    painted_scene::{Painter, SCALE},
    pictures::cover,
    test_strings::{english, strings_in},
};

use super::picture;

const CALL: &str = "fetch_library_image_bytes";

struct StripFixture {
    images: Option<ImageStore<FakeImages>>,
    groups: Vec<LightboxGroup<LightboxItem>>,
    current: String,
    /// How many clicks landed beside the thumbnails.
    beside: usize,
    strings: Strings,
}

impl StripFixture {
    fn empty() -> Self {
        Self {
            images: None,
            groups: Vec::new(),
            current: "shown".to_owned(),
            beside: 0,
            strings: english(),
        }
    }
}

impl Render for StripFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (selecting, beside) = (cx.weak_entity(), cx.weak_entity());
        // A lightbox draws its strip once it has pictures to list.
        let strip = self.images.clone().filter(|_| !self.groups.is_empty()).map(|images| {
            GpuiThumbnailStrip::new(
                self.groups.clone(),
                self.current.clone(),
                images,
                dark_theme(AccentChoice::Mint),
                move |id, _, cx| {
                    selecting
                        .update(cx, |fixture, cx| {
                            fixture.current = id;
                            cx.notify();
                        })
                        .unwrap();
                },
                move |_, cx| {
                    beside
                        .update(cx, |fixture, cx| {
                            fixture.beside += 1;
                            cx.notify();
                        })
                        .unwrap();
                },
            )
            .element("strip", &self.strings, window, cx)
        });
        ViewWorkCounter::root(gpui::div().size_full().children(strip), cx)
    }
}

fn item(id: &str) -> LightboxItem {
    LightboxItem { id: id.to_owned(), label: id.to_owned(), image: cover(id, "1") }
}

fn group(title: &str, ids: &[&str], waiting: bool) -> LightboxGroup<LightboxItem> {
    LightboxGroup {
        title: title.to_owned(),
        items: ids.iter().map(|id| item(id)).collect(),
        waiting,
    }
}

/// A strip on the library's pictures, which `answers` gives each a width and a height.
struct StripWindow {
    component: ComponentWindow<StripFixture>,
    fake: Arc<FakeImages>,
    images: ImageStore<FakeImages>,
    settling: Settling,
}

impl StripWindow {
    async fn open(answers: &[(&str, u32, u32)]) -> Self {
        let component = ComponentWindow::open(|_, _| StripFixture::empty()).await;
        let fake = Arc::new(FakeImages::new(component.app.host.line.clone()));
        // The strip asks for each picture at twice its height.
        let pixels = ImageStore::<FakeImages>::pixel_width(112., 1.);
        for (id, width, height) in answers {
            fake.answer_image(
                &cover(id, "1"),
                pixels,
                BridgePictureFit::Contain,
                Ok(Some(picture(*width, *height))),
            );
        }
        let images = ImageStore::new(fake.clone(), component.app.cx.executor());
        let line = component.app.host.line.clone();
        let settling = component.app.cx.update(|cx| Settling::install(cx, line));
        let shown = images.clone();
        component
            .app
            .cx
            .update(|cx| {
                component.window.update(cx, |fixture, _, cx| {
                    fixture.images = Some(shown);
                    cx.notify();
                })
            })
            .unwrap();
        Self { component, fake, images, settling }
    }

    fn show(&mut self, groups: Vec<LightboxGroup<LightboxItem>>) {
        let window = self.component.window;
        self.component
            .app
            .cx
            .update(|cx| {
                window.update(cx, |fixture, _, cx| {
                    fixture.groups = groups;
                    cx.notify();
                })
            })
            .unwrap();
        // A held picture stays owed, so this waits for the strip and not for its pictures.
        self.component.app.cx.run_until_parked();
    }

    /// Draw the strip in `language` from here on.
    fn translate(&mut self, language: &str) {
        let strings = strings_in(language);
        let window = self.component.window;
        self.component
            .app
            .cx
            .update(|cx| {
                strings.set_layout_direction(cx);
                window.update(cx, |fixture, _, cx| {
                    fixture.strings = strings;
                    cx.notify();
                })
            })
            .unwrap();
    }

    fn settle(&self) {
        let images = &self.images;
        self.settling.wait(&self.component.app.cx, |_| images.unanswered_images()).unwrap();
    }

    /// The shown picture and the clicks beside the thumbnails, as the caller has them.
    fn told(&mut self) -> (String, usize) {
        let window = self.component.window;
        self.component
            .app
            .cx
            .update(|cx| {
                window.update(cx, |fixture, _, _| (fixture.current.clone(), fixture.beside))
            })
            .unwrap()
    }

    fn click(&mut self, at: gpui::Point<gpui::Pixels>) {
        self.component
            .input("Click the strip", |input| input.visual.simulate_click(at, Modifiers::none()));
    }

    /// Show `id` and take the frames of a glide `frame` apart, within `draws` draws.
    fn glide(&mut self, id: &'static str, frame: Duration, draws: usize) {
        let ComponentWindow { app, input, window } = &mut self.component;
        let budget = WorkBudget::discrete("A newly shown thumbnail glides")
            .allow_draws(draws, "a 200 ms glide and its last frame");
        app.counted(budget, |app| {
            app.cx
                .update(|cx| {
                    window.update(cx, |fixture, _, cx| {
                        fixture.current = id.to_owned();
                        cx.notify();
                    })
                })
                .unwrap();
            app.cx.run_until_parked();
            let mut elapsed = Duration::ZERO;
            while elapsed < Duration::from_millis(200) {
                app.cx.executor().advance_clock(frame);
                input.visual.update(|window, cx| window.simulate_next_frame(cx));
                app.cx.run_until_parked();
                elapsed += frame;
            }
        });
    }

    fn select(&mut self, id: &'static str) {
        let window = self.component.window;
        self.component
            .app
            .cx
            .update(|cx| {
                window.update(cx, |fixture, _, cx| {
                    fixture.current = id.to_owned();
                    cx.notify();
                })
            })
            .unwrap();
        // Runs what the change queued and leaves the clock where it is, so that a glide
        // is at its start.
        self.component.app.cx.run_until_parked();
    }

    fn frame(&mut self, elapsed: Duration) {
        self.component.app.cx.executor().advance_clock(elapsed);
        self.component.input.visual.update(|window, cx| window.simulate_next_frame(cx));
        self.component.app.cx.run_until_parked();
    }

    /// The thumbnail that the strip listed `nth`, counted from one.
    fn thumbnail(&mut self, nth: &'static str) -> gpui::Bounds<gpui::Pixels> {
        self.component.input.visual.debug_bounds(nth).expect("the strip lists the thumbnail")
    }
}

#[gpui::test]
async fn holds_still_while_an_earlier_source_loads(_cx: &mut TestAppContext) {
    let mut strip = StripWindow::open(&[
        ("early-one", 64, 64),
        ("early-two", 64, 64),
        ("later-one", 64, 64),
        ("shown", 64, 64),
        ("later-two", 64, 64),
    ])
    .await;
    let later = group("Later", &["later-one", "shown", "later-two"], false);

    strip.show(vec![group("Earlier", &[], true), later.clone()]);
    strip.settle();
    assert_eq!(strip.thumbnail("thumbnail-2").center().x, px(400.));

    strip.show(vec![group("Earlier", &["early-one", "early-two"], false), later]);
    strip.settle();
    assert_eq!(strip.thumbnail("thumbnail-2").center().x, px(400.));
    strip.component.finish();
}

#[gpui::test]
async fn holds_still_while_an_earlier_thumbnail_widens(_cx: &mut TestAppContext) {
    let mut strip = StripWindow::open(&[("early", 128, 64), ("shown", 64, 64)]).await;
    strip.component.app.host.line.hold(CALL);
    strip.show(vec![group("Pictures", &["early", "shown"], false)]);
    assert_eq!(strip.thumbnail("thumbnail-1").size.width, px(56.));
    assert_eq!(strip.thumbnail("thumbnail-2").center().x, px(400.));

    strip.component.app.host.line.release(CALL);
    strip.settle();
    assert_eq!(strip.thumbnail("thumbnail-1").size.width, px(112.));
    assert_eq!(strip.thumbnail("thumbnail-2").center().x, px(400.));
    strip.component.finish();
}

#[gpui::test]
async fn holds_still_while_a_thumbnail_widens_under_a_longer_title(_cx: &mut TestAppContext) {
    let mut strip = StripWindow::open(&[("shown", 128, 64)]).await;
    strip.component.app.host.line.hold(CALL);
    strip.show(vec![group("A catalog with a very long name", &["shown"], false)]);
    let waiting = strip.thumbnail("thumbnail-1");
    assert_eq!((waiting.size.width, waiting.center().x), (px(56.), px(400.)));

    strip.component.app.host.line.release(CALL);
    strip.settle();
    let arrived = strip.thumbnail("thumbnail-1");
    assert_eq!((arrived.size.width, arrived.center().x), (px(112.), px(400.)));
    strip.component.finish();
}

#[gpui::test]
async fn a_click_selects_a_thumbnail_and_one_beside_it_does_not(_cx: &mut TestAppContext) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();

    let first = strip.thumbnail("thumbnail-1");
    strip.click(point(px(50.), first.center().y));
    assert_eq!(strip.told(), ("shown".to_owned(), 1));

    strip.click(first.center());
    assert_eq!(strip.told(), ("one".to_owned(), 1));
    assert_eq!(strip.thumbnail("thumbnail-1").center().x, px(400.));
    strip.component.finish();
}

#[gpui::test]
async fn thumbnails_keep_their_pictures_shapes(_cx: &mut TestAppContext) {
    let mut strip = StripWindow::open(&[("shown", 64, 64), ("spread", 128, 64)]).await;
    strip.show(vec![group("Pictures", &["shown", "spread"], false)]);
    strip.settle();

    assert_eq!(strip.thumbnail("thumbnail-1").size, size(px(56.), px(56.)));
    assert_eq!(strip.thumbnail("thumbnail-2").size, size(px(112.), px(56.)));
    strip.component.finish();
}

#[gpui::test]
async fn thumbnails_stay_until_their_new_scale_arrives(_cx: &mut TestAppContext) {
    let pictures = [("shown", 64, 64), ("spread", 128, 64)];
    let mut strip = StripWindow::open(&pictures).await;
    strip.show(vec![group("Pictures", &["shown", "spread"], false)]);
    strip.settle();
    assert_eq!(strip.component.input.painted_pictures().len(), 2);
    strip.component.app.host.line.hold(CALL);

    strip.component.input("Move to a screen of twice the scale", |input| input.scale(2.));

    let owed = strip.component.app.host.line.snapshot().pending_calls;
    let owed: Vec<_> = owed.iter().map(|call| call.name.as_str()).collect();
    assert_eq!(owed, [CALL, CALL], "both pictures of the new size are yet to arrive");
    assert_eq!(strip.component.input.painted_pictures().len(), 2);
    assert_eq!(strip.thumbnail("thumbnail-2").size, size(px(112.), px(56.)));
    let pixels = ImageStore::<FakeImages>::pixel_width(112., 2.);
    for (id, width, height) in pictures {
        let answer = Ok(Some(picture(width, height)));
        strip.fake.answer_image(&cover(id, "1"), pixels, BridgePictureFit::Contain, answer);
    }
    strip.component.app.host.line.release(CALL);
    strip.settle();
    assert_eq!(strip.component.input.painted_pictures().len(), 2);
    strip.component.finish();
}

#[gpui::test]
async fn resize_builds_no_thumbnail(_cx: &mut TestAppContext) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();
    let asked = strip.component.app.host.line.calls().len();

    strip.component.counted(WorkBudget::resize("Narrow the window"), |input| {
        input.resize(size(px(500.), px(600.)));
    });

    assert_eq!(strip.component.app.host.line.calls().len(), asked);
    assert_eq!(strip.thumbnail("thumbnail-3").center().x, px(250.));
    strip.component.finish();
}

#[gpui::test]
async fn a_wheel_scrolls_the_strip_and_a_resize_puts_the_shown_thumbnail_back(
    _cx: &mut TestAppContext,
) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();
    let over = strip.thumbnail("thumbnail-3").center();

    // A wheel that only turns up and down moves along the row.
    strip.component.input("Scroll the strip", |input| {
        input.visual.simulate_event(ScrollEvent {
            position: over,
            delta: ScrollDelta::Pixels(point(px(0.), px(-50.))),
            ..Default::default()
        })
    });
    assert_eq!(strip.thumbnail("thumbnail-3").center().x, px(350.));

    // Two turns that arrive before the strip draws both move it.
    strip.component.input("Scroll the strip twice", |input| {
        input.visual.update(|window, cx| {
            for _ in 0..2 {
                let turn = ScrollEvent {
                    position: over,
                    delta: ScrollDelta::Pixels(point(px(-20.), px(0.))),
                    ..Default::default()
                };
                window.dispatch_event(turn.to_platform_input(), cx);
            }
        })
    });
    assert_eq!(strip.thumbnail("thumbnail-3").center().x, px(310.));

    strip.component.counted(WorkBudget::resize("Narrow the window"), |input| {
        input.resize(size(px(500.), px(600.)));
    });
    assert_eq!(strip.thumbnail("thumbnail-3").center().x, px(250.));
    strip.component.finish();
}

#[gpui::test]
async fn a_newly_shown_thumbnail_glides_to_the_middle(_cx: &mut TestAppContext) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.component.app.cx.update(|cx| cx.set_reduce_motion(false));
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();

    strip.select("one");
    // The glide starts from where the strip stood, 128 points short of the new middle.
    let started = strip.thumbnail("thumbnail-1").center().x;
    assert!(started < px(300.), "{started:?}");
    strip.frame(Duration::from_millis(100));
    let halfway = strip.thumbnail("thumbnail-1").center().x;
    assert!(started < halfway && halfway < px(400.), "{halfway:?}");
    strip.frame(Duration::from_millis(100));
    assert_eq!(strip.thumbnail("thumbnail-1").center().x, px(400.));

    // The change of picture, then one draw for each frame.
    strip.glide("four", Duration::from_micros(16_667), 13);
    assert_eq!(strip.thumbnail("thumbnail-4").center().x, px(400.));
    strip.glide("one", Duration::from_micros(8_334), 25);
    assert_eq!(strip.thumbnail("thumbnail-1").center().x, px(400.));
    strip.component.finish();
}

#[gpui::test]
async fn a_frame_of_a_glide_builds_the_thumbnails_in_view(_cx: &mut TestAppContext) {
    // Twenty thumbnails are wider than the window.
    let ids = [
        "shown", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q",
        "r", "s", "t",
    ];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.component.app.cx.update(|cx| cx.set_reduce_motion(false));
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();

    strip.select("t");
    assert!(strip.component.input.visual.debug_bounds("thumbnail-20").is_none());
    strip.frame(Duration::from_millis(200));
    assert_eq!(strip.thumbnail("thumbnail-20").center().x, px(400.));
    // At rest the thumbnails outside the window are built too.
    assert!(strip.thumbnail("thumbnail-1").right() < px(0.));
    strip.component.finish();
}

#[gpui::test]
async fn a_newly_shown_thumbnail_jumps_there_with_reduced_motion(_cx: &mut TestAppContext) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();

    strip.component.update("Show the first picture", |fixture, _, cx| {
        fixture.current = "one".to_owned();
        cx.notify();
    });
    assert_eq!(strip.thumbnail("thumbnail-1").center().x, px(400.));
    strip.component.finish();
}

#[gpui::test]
async fn a_failed_thumbnail_retries_and_the_rest_of_it_picks_its_picture(_cx: &mut TestAppContext) {
    let mut strip = StripWindow::open(&[("shown", 64, 64)]).await;
    let pixels = ImageStore::<FakeImages>::pixel_width(112., 1.);
    for id in ["retried", "picked"] {
        strip.fake.answer_image(
            &cover(id, "1"),
            pixels,
            BridgePictureFit::Contain,
            Err(BridgeError::internal("no picture")),
        );
    }
    strip.show(vec![group("Pictures", &["retried", "shown", "picked"], false)]);
    strip.settle();
    let asked = strip.component.app.host.line.calls().len();

    strip.fake.answer_image(
        &cover("retried", "1"),
        pixels,
        BridgePictureFit::Contain,
        Ok(Some(picture(128, 64))),
    );
    strip.component.app.host.line.hold(CALL);
    let retry = strip.component.input.visual.debug_bounds("thumbnail-retry-1");
    strip.click(retry.expect("the failed thumbnail offers a retry").center());
    strip.component.app.host.line.release(CALL);
    strip.settle();
    assert_eq!(strip.component.app.host.line.calls().len(), asked + 1);
    assert_eq!(strip.thumbnail("thumbnail-1").size.width, px(112.));
    assert_eq!(strip.told(), ("shown".to_owned(), 0));

    // A failed thumbnail's corner is outside its retry control.
    let failed = strip.thumbnail("thumbnail-3");
    strip.click(failed.origin + point(px(4.), px(4.)));
    assert_eq!(strip.told(), ("picked".to_owned(), 0));
    assert_eq!(strip.component.app.host.line.calls().len(), asked + 1);
    strip.component.finish();
}

/// A strip in Hebrew of two sources with two pictures each, the second source's first shown.
async fn hebrew_strip() -> StripWindow {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.translate("he");
    strip.show(vec![
        group("Earlier", &["one", "two"], false),
        group("Later", &["shown", "four"], false),
    ]);
    strip.settle();
    strip
}

#[gpui::test]
async fn the_first_thumbnail_is_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut strip = hebrew_strip().await;
    let [one, two, shown, four] = ["thumbnail-1", "thumbnail-2", "thumbnail-3", "thumbnail-4"]
        .map(|nth| strip.thumbnail(nth));
    assert_eq!(shown.center().x, px(400.));
    assert!(one.left() >= two.right(), "{one:?} {two:?}");
    assert!(two.left() >= shown.right(), "{two:?} {shown:?}");
    assert!(shown.left() >= four.right(), "{shown:?} {four:?}");
    strip.component.finish();
}

#[gpui::test]
async fn a_wheel_moves_the_strip_toward_its_later_pictures_in_hebrew(_cx: &mut TestAppContext) {
    let mut strip = hebrew_strip().await;
    let over = strip.thumbnail("thumbnail-3").center();
    let mut turn = |name: &'static str, x: f32, y: f32| {
        strip.component.input(name, |input| {
            input.visual.simulate_event(ScrollEvent {
                position: over,
                delta: ScrollDelta::Pixels(point(px(x), px(y))),
                ..Default::default()
            })
        });
        strip.thumbnail("thumbnail-3").center().x
    };

    // A wheel turned down goes to the later pictures, which are at the left.
    assert_eq!(turn("Turn the wheel down over the strip", 0., -50.), px(450.));
    // A sideways wheel moves the row the way it turns.
    assert_eq!(turn("Turn the wheel sideways over the strip", -20., 0.), px(430.));
    strip.component.finish();
}

/// Whether a strip whose one picture is downloading paints anything that moves once `change`
/// has run on the calls its core owes. The catalog answers the download with no picture.
fn moves_after(reduce_motion: bool, change: impl FnOnce(&OwedAnswers)) -> bool {
    let mut painter = Painter::new();
    let line = OwedAnswers::default();
    line.hold(CALL);
    let fake = Arc::new(FakeImages::new(line.clone()));
    let pixels = ImageStore::<FakeImages>::pixel_width(112., SCALE);
    fake.answer_image(&cover("shown", "1"), pixels, BridgePictureFit::Contain, Ok(None));
    let images = ImageStore::new(fake, painter.cx.background_executor().clone());
    painter.cx.update(|cx| cx.set_reduce_motion(reduce_motion));
    let painted = painter.paint_after(
        size(px(400.), px(300.)),
        |_, cx| {
            cx.new(|_| StripFixture {
                images: Some(images),
                groups: vec![group("Pictures", &["shown"], false)],
                ..StripFixture::empty()
            })
        },
        |_| change(&line),
    );
    painted.moves()
}

#[test]
fn downloading_thumbnail_pulses() {
    assert!(moves_after(false, |_| ()));
    assert!(!moves_after(false, |line| {
        line.release(CALL);
        assert!(line.hand_on(CALL), "the download's answer waits");
    }));
}

#[test]
fn downloading_thumbnail_rests_with_reduced_motion() {
    assert!(!moves_after(true, |_| ()));
}
