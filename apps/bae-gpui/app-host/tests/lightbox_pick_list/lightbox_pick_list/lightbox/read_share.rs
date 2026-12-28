//! The stage's ring follows how far the library's read of the shown picture has got.

use std::{rc::Rc, sync::Arc};

use bae_gpui_app_test_support::painted_elements;
use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiThemeColor},
    BridgePictureFit, ShareChange,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiLightbox;
use bae_gpui_fake_core::{FakeImages, FakePictureText, OwedAnswers};
use bae_gpui_services::lightbox_place::{LightboxItem, LightboxPlace};
use bae_gpui_test_support::Settling;
use gpui::{
    point, px, size, AnyWindowHandle, AppContext, Background, Context, Entity, FocusHandle,
    InputEvent, IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Point, Render, Styled, Window,
};

use super::{busy, picture};
use crate::{
    component_window::dark_theme,
    painted_scene::{Painted, Painter, SCALE},
    pictures::cover,
    test_strings::english,
};

const CALL: &str = "fetch_library_image_bytes";

/// A lightbox of one picture.
struct OnePicture {
    images: ImageStore<FakeImages>,
    strings: Entity<Strings>,
    text_reader: Arc<FakePictureText>,
    lightbox: FocusHandle,
}

impl Render for OnePicture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let item = LightboxItem {
            id: "front".to_owned(),
            label: "front.jpg".to_owned(),
            image: cover("front", "1"),
        };
        let place = LightboxPlace::of_images(vec![item.clone()], item, None, self.strings.read(cx));
        let lightbox = GpuiLightbox::new(
            place,
            self.images.clone(),
            self.strings.clone(),
            dark_theme(AccentChoice::Mint),
            self.lightbox.clone(),
            |_, _, _| unreachable!("the lightbox has one picture"),
            |_, _| unreachable!("the person does not close the lightbox"),
            |_, _, _, _| unreachable!("the failure has no causes to show"),
            |bug| panic!("{bug}"),
            self.text_reader.clone(),
            Rc::new(|_, _, _| unreachable!("the picture names no web page")),
        );
        let lightbox = lightbox.element("lightbox", window, cx);
        ViewWorkCounter::root(gpui::div().size_full().child(lightbox), cx)
    }
}

/// Where the ring's accent stroke ends, from the ring's middle, in device pixels, with the
/// ring's radius; no ends while the ring turns. `None` while the window paints no ring.
fn ring(painted: &Painted) -> Option<(Vec<Point<f32>>, f32)> {
    let theme = dark_theme(AccentChoice::Mint);
    let hairline = Background::from(theme.color(GpuiThemeColor::HAIRLINE));
    let track = painted.paths.iter().find(|path| path.color == hairline)?;
    let center = track.bounds.center();
    let ends = painted
        .paths
        .iter()
        .filter(|path| path.color == Background::from(theme.accent()))
        .flat_map(|path| &path.curve_ends)
        .map(|end| point(end.x - center.x.as_f32(), end.y - center.y.as_f32()))
        .collect();
    Some((ends, track.bounds.size.width.as_f32() / 2.))
}

/// Hands the newest picture read's `share` to the app.
fn share(painter: &mut Painter, line: &OwedAnswers, fake: &FakeImages, share: f64) {
    fake.read_shares().owe(Ok(vec![ShareChange { key: Vec::new(), value: Some(share) }]));
    painter.cx.run_until_parked();
    assert!(line.hand_on_next(), "the share is handed on");
}

/// Answers the picture read that waits.
fn answer_read(painter: &mut Painter, line: &OwedAnswers) {
    line.release(CALL);
    assert!(line.hand_on(CALL), "the picture's read waits");
    painter.cx.run_until_parked();
}

/// Clicks the button `name` of `window`.
fn click(painter: &mut Painter, window: AnyWindowHandle, name: &str) {
    painter
        .cx
        .update_window(window, |_, window, cx| {
            let elements = painted_elements(window, cx);
            let found = elements.iter().find(|(_, label, _)| label == name);
            let position = found.unwrap_or_else(|| panic!("no {name}: {elements:?}")).2.center();
            let down = MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::none(),
                click_count: 1,
                first_mouse: false,
            };
            window.dispatch_event(down.to_platform_input(), cx);
            let up = MouseUpEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::none(),
                click_count: 1,
            };
            window.dispatch_event(up.to_platform_input(), cx);
        })
        .expect("the window is open");
    painter.cx.run_until_parked();
}

#[test]
fn the_lightbox_ring_follows_the_pictures_read_and_retry_starts_with_none() {
    let mut painter = Painter::new();
    let line = OwedAnswers::default();
    line.hold(CALL);
    let fake = Arc::new(FakeImages::new(line.clone()));
    // The stage is the window's width.
    let pixels = ImageStore::<FakeImages>::pixel_width(800., SCALE);
    let front = cover("front", "1");
    fake.answer_image(&front, pixels, BridgePictureFit::Contain, Err(busy()));
    let images = ImageStore::new(fake.clone(), painter.cx.background_executor().clone());
    let shown = images.clone();
    let window = painter.open(size(px(800.), px(600.)), |_, cx| {
        let strings = cx.new(|_| english());
        cx.new(|cx| OnePicture {
            images,
            strings,
            text_reader: Arc::default(),
            lightbox: cx.focus_handle(),
        })
    });
    // The stroke's round ends reach half its width past the share's, 1.75 device pixels, and
    // half a pixel is the renderer's rounding.
    let (past, edge) = (2.25, 0.5);

    let (ends, _) = ring(&painter.capture(window)).expect("the stage paints a ring");
    assert_eq!(ends, [], "the arc turns with no share");

    share(&mut painter, &line, &fake, 0.25);
    let (ends, radius) = ring(&painter.capture(window)).expect("the stage paints a ring");
    assert!(
        ends.iter().all(|end| end.x >= -past && end.y <= past),
        "a quarter stays in the upper right: {ends:?}"
    );
    assert!(
        ends.iter().any(|end| (end.x - radius).abs() <= edge && end.y.abs() <= edge),
        "a quarter ends at the right edge: {ends:?} of radius {radius}"
    );

    answer_read(&mut painter, &line);
    assert_eq!(ring(&painter.capture(window)), None, "the failure takes the ring's place");

    line.hold(CALL);
    fake.answer_image(&front, pixels, BridgePictureFit::Contain, Ok(Some(picture(64, 64))));
    click(&mut painter, window, "Retry");
    let (ends, _) = ring(&painter.capture(window)).expect("the stage paints a ring");
    assert_eq!(ends, [], "Retry starts with no share");

    share(&mut painter, &line, &fake, 0.5);
    let (ends, radius) = ring(&painter.capture(window)).expect("the stage paints a ring");
    assert!(
        ends.iter().any(|end| end.x.abs() <= edge && (end.y - radius).abs() <= edge),
        "a half ends at the bottom: {ends:?} of radius {radius}"
    );

    let settling = painter.cx.update(|cx| Settling::install(cx, line.clone()));
    answer_read(&mut painter, &line);
    // A decode worker makes the picture, which the settling waits for.
    settling.wait_for_shot(&mut painter.cx, None, |_| shown.unanswered_images()).unwrap();
    assert_eq!(ring(&painter.capture(window)), None, "the picture takes the ring's place");

    // Each load followed the read of the picture in its stage's size.
    let followed = line.calls_of("feed_picture_read_share");
    assert_eq!(followed.len(), 2);
    assert_eq!(followed[0], followed[1]);
    assert!(followed[0].arguments.contains("front"), "{followed:?}");
}
