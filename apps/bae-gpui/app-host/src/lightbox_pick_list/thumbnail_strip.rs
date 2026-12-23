//! The lightbox's strip keeps the shown picture's thumbnail at its middle.

use std::{io::Cursor, sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings, theme::AccentChoice, BridgeCoverImageSource, BridgeImageRef,
    BridgeLibraryImageType,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiThumbnailStrip;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_services::lightbox_place::{LightboxGroup, LightboxItem};
use bae_gpui_test_support::Settling;
use gpui::{
    point, px, size, AppContext, Context, IntoElement, ParentElement, Render, ScrollDelta,
    ScrollEvent, SpriteAnimationId, Styled, TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    painted_scene::Painter,
    test_strings::english,
};

const CALL: &str = "fetch_library_image_bytes";

struct StripFixture {
    images: Option<ImageStore<FakeImages>>,
    groups: Vec<LightboxGroup<LightboxItem>>,
    current: &'static str,
    strings: Strings,
}

impl StripFixture {
    fn empty() -> Self {
        Self { images: None, groups: Vec::new(), current: "shown", strings: english() }
    }
}

impl Render for StripFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        // A lightbox draws its strip once it has pictures to list.
        let strip = self.images.clone().filter(|_| !self.groups.is_empty()).map(|images| {
            GpuiThumbnailStrip::new(
                self.groups.clone(),
                self.current.to_owned(),
                images,
                dark_theme(AccentChoice::Mint),
                |_, _, _| (),
                |_, _| (),
            )
            .element("strip", &self.strings, window, cx)
        });
        ViewWorkCounter::root(gpui::div().size_full().children(strip), cx)
    }
}

fn content(id: &str) -> ImageContent {
    BridgeCoverImageSource::Library {
        image: BridgeImageRef {
            id: id.to_owned(),
            version: "1".to_owned(),
            image_type: BridgeLibraryImageType::Cover,
        },
    }
    .into()
}

fn item(id: &str) -> LightboxItem {
    LightboxItem { id: id.to_owned(), label: id.to_owned(), image: content(id) }
}

fn group(title: &str, ids: &[&str], waiting: bool) -> LightboxGroup<LightboxItem> {
    LightboxGroup {
        title: title.to_owned(),
        items: ids.iter().map(|id| item(id)).collect(),
        waiting,
    }
}

fn picture(width: u32, height: u32) -> Vec<u8> {
    let mut png = Cursor::new(Vec::new());
    image::RgbaImage::new(width, height).write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

/// A strip on the library's pictures, which `answers` gives each a width and a height.
struct StripWindow {
    component: ComponentWindow<StripFixture>,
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
            fake.answer_image(&content(id), pixels, Ok(Some(picture(*width, *height))));
        }
        let images = ImageStore::new(fake, component.app.cx.executor());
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
        Self { component, images, settling }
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

    fn settle(&self) {
        let images = &self.images;
        self.settling.wait(&self.component.app.cx, |_| images.unanswered_images()).unwrap();
    }

    fn select(&mut self, id: &'static str) {
        let window = self.component.window;
        self.component
            .app
            .cx
            .update(|cx| {
                window.update(cx, |fixture, _, cx| {
                    fixture.current = id;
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
async fn thumbnails_keep_their_pictures_shapes(_cx: &mut TestAppContext) {
    let mut strip = StripWindow::open(&[("shown", 64, 64), ("spread", 128, 64)]).await;
    strip.show(vec![group("Pictures", &["shown", "spread"], false)]);
    strip.settle();

    assert_eq!(strip.thumbnail("thumbnail-1").size, size(px(56.), px(56.)));
    assert_eq!(strip.thumbnail("thumbnail-2").size, size(px(112.), px(56.)));
    strip.component.finish();
}

#[gpui::test]
async fn resize_builds_no_thumbnail(_cx: &mut TestAppContext) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();
    let asked = strip.component.app.host.line.calls().len();

    strip.component.input("Narrow the window", |input| input.resize(size(px(500.), px(600.))));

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

    strip.component.input("Narrow the window", |input| input.resize(size(px(500.), px(600.))));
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
    strip.component.finish();
}

#[gpui::test]
async fn a_newly_shown_thumbnail_jumps_there_with_reduced_motion(_cx: &mut TestAppContext) {
    let ids = ["one", "two", "shown", "four"];
    let mut strip = StripWindow::open(&ids.map(|id| (id, 64, 64))).await;
    strip.show(vec![group("Pictures", &ids, false)]);
    strip.settle();

    strip.select("one");
    assert_eq!(strip.thumbnail("thumbnail-1").center().x, px(400.));
    strip.component.finish();
}

/// Whether a strip whose one picture is still downloading paints anything that moves.
fn moves_while_downloading(reduce_motion: bool) -> bool {
    let mut painter = Painter::new();
    let line = OwedAnswers::default();
    line.hold(CALL);
    let images =
        ImageStore::new(Arc::new(FakeImages::new(line)), painter.cx.background_executor().clone());
    painter.cx.update(|cx| cx.set_reduce_motion(reduce_motion));
    let painted = painter.paint(|_, cx| {
        cx.new(|_| StripFixture {
            images: Some(images),
            groups: vec![group("Pictures", &["shown"], false)],
            current: "shown",
            strings: english(),
        })
    });
    painted.sprites.iter().any(|sprite| sprite.animation != SpriteAnimationId::NONE)
}

#[test]
fn a_downloading_thumbnail_pulses() {
    assert!(moves_while_downloading(false));
}

#[test]
fn a_downloading_thumbnail_rests_with_reduced_motion() {
    assert!(!moves_while_downloading(true));
}
