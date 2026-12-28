//! The shown picture: what the library answered for it and how far it is zoomed, and the view
//! that draws its pixels under the stage. A pan or a zoom draws that view and leaves the stage.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::AppBug,
    theme::{GpuiTheme, GpuiThemeColor},
    BridgeError, BridgePictureFit, BridgePictureTiles, BridgePictureTurn,
};
use bae_gpui_bae_kit_services::{
    ImageContent, ImageCore, ImageResult, ImageStore, LightboxFailure, PictureTileSource,
};
use bae_gpui_bae_kit_store::{LatestFeed, LatestSource, LatestStream};
use bae_gpui_bae_kit_views::{css_shadow, view_work_counter::ViewWorkCounter};
use bae_gpui_services::artwork::PictureTextReader;
use gpui::{
    canvas, div, fill, point, px, size, AnyElement, App, AppContext, AvailableSpace, Bounds,
    ContentMask, Context, Corners, CursorStyle, DispatchPhase, Entity, EventEmitter,
    HitboxBehavior, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ParentElement, PinchEvent, Pixels, Point, Render, RenderImage, ScrollEvent,
    Styled, Window,
};

use super::zoom::{Frame, Zoom};
use crate::PictureLoad;
use picture_text::{PictureText, Screen};

mod picture_text;

/// How far a Ctrl-wheel turns to zoom the picture by a factor of e.
const WHEEL_ZOOM: f32 = 200.;

/// An image and where in the window it is painted.
type Placed = (Bounds<Pixels>, Arc<RenderImage>);

/// What the stage shows of the picture changed: its copy arrived, or it failed or is asked for
/// again. A pan or a zoom changes its pixels alone.
pub(super) struct Changed;

impl<H: ImageCore> EventEmitter<Changed> for ShownPicture<H> {}

/// Set on a test's app, fails each paint of a picture, as a window does that cannot upload it.
#[cfg(feature = "test-utils")]
pub struct FailingPicturePaint;

#[cfg(feature = "test-utils")]
impl gpui::Global for FailingPicturePaint {}

/// The shown picture as the library answers for it.
pub(super) struct ShownPicture<H> {
    source: ImageContent,
    /// Asked once the picture's view knows its size, and again for each other size of it.
    load: Option<PictureLoad<H>>,
    /// How far the library's read of the picture has got, for the stage's ring: one stream for
    /// the picture's whole life, which holds a share while a load fetches.
    share: LatestStream<f64>,
    /// Fills `share` while the picture loads.
    share_feed: Option<LatestFeed<f64>>,
    /// None while the picture is fitted.
    zoom: Option<Zoom>,
    /// Where the pointer last was while it drags the picture.
    drag: Option<Point<Pixels>>,
    /// Made once the picture is first zoomed, so that opening a picture reads no tiles.
    tiles: Option<Entity<PictureTileSource<H>>>,
    /// Whether the window failed to paint the picture, which is a bug in the viewer.
    unpainted: bool,
    /// The text read of the picture, and what is selected of it.
    text: PictureText,
    /// Takes the bugs the picture's tiles find.
    report_bug: Rc<dyn Fn(AppBug)>,
}

impl<H: ImageCore> ShownPicture<H> {
    pub(super) fn new(
        source: ImageContent,
        reader: Arc<dyn PictureTextReader>,
        report_bug: Rc<dyn Fn(AppBug)>,
    ) -> Self {
        Self {
            source,
            load: None,
            share: LatestStream::default(),
            share_feed: None,
            zoom: None,
            drag: None,
            tiles: None,
            unpainted: false,
            text: PictureText::new(reader),
            report_bug,
        }
    }

    /// The text the person selected in the picture.
    pub(super) fn selected_text(&self) -> Option<String> {
        self.text.selected()
    }

    /// The share of the library's read of the picture, which the stage's ring follows.
    pub(super) fn share(&self) -> LatestSource<f64> {
        self.share.only()
    }

    pub(super) fn shows(&self, source: &ImageContent) -> bool {
        self.source == *source
    }

    /// Ask for the picture drawn `side` points wide at `scale`, unless that is what was asked
    /// last. Until the library answers, the copy of the size before stays. A picture that
    /// shows why it failed is asked again only by its Retry.
    fn ask(&mut self, images: &ImageStore<H>, side: Pixels, scale: f32, cx: &mut Context<Self>) {
        let fit = BridgePictureFit::Contain;
        let asked = |load: &PictureLoad<H>| load.asks_for(images, &self.source, side, fit, scale);
        if self.failure(cx).is_some() || self.load.as_ref().is_some_and(asked) {
            return;
        }
        let earlier = self.load.take();
        let source = self.source.clone();
        let turn = BridgePictureTurn::Focused;
        let receive = Self::answered;
        let load =
            PictureLoad::ask_after(earlier, images, source, side, fit, scale, turn, cx, receive);
        // The feed of the load before goes first: dropping it clears the stream.
        self.share_feed = None;
        if load.loading() {
            let pixels = ImageStore::<H>::pixel_width(side.into(), scale);
            let report_bug = self.report_bug.clone();
            let failed = move |error: BridgeError, _: &mut App| {
                report_bug(AppBug::of_error("The picture's read share feed failed", &error));
            };
            self.share_feed =
                images.follow_read(&self.source, pixels, fit, &self.share, failed, cx);
        }
        self.load = Some(load);
    }

    fn answered(&mut self, answer: ImageResult, cx: &mut Context<Self>) {
        let load = self.load.as_mut().expect("only the picture asked for answers");
        load.answer(answer);
        self.share_feed = None;
        if let Some(failure) = load.lightbox_failure() {
            tracing::warn!(?failure, picture = ?self.source, "Lightbox picture failed");
        }
        cx.emit(Changed);
        cx.notify();
    }

    pub(super) fn retry(&mut self, cx: &mut Context<Self>) {
        // The stream stays, which the stage's ring follows; it holds no share, as each load
        // drops its feed with its answer.
        let share = self.share.clone();
        *self = Self::new(self.source.clone(), self.text.reader(), self.report_bug.clone());
        self.share = share;
        cx.emit(Changed);
        cx.notify();
    }

    /// The fitted copy, once the library answered with it.
    pub(super) fn image(&self) -> Option<&Arc<RenderImage>> {
        self.load.as_ref().and_then(PictureLoad::image)
    }

    /// Why the picture or its tiles could not be had, or shown.
    pub(super) fn failure(&self, cx: &App) -> Option<LightboxFailure> {
        if self.unpainted {
            return Some(LightboxFailure::Bug);
        }
        let load = self.load.as_ref().and_then(PictureLoad::lightbox_failure);
        load.or_else(|| self.tiles.as_ref().and_then(|tiles| tiles.read(cx).failure().cloned()))
    }

    fn failed_to_paint(&mut self, cx: &mut Context<Self>) {
        self.unpainted = true;
        cx.emit(Changed);
        cx.notify();
    }

    /// A press on the picture: the second of a double-click zooms it about the pointer, or fits
    /// it again. A press on recognized text starts a selection, and another press may start a
    /// drag that pans.
    fn pressed(
        &mut self,
        frame: Frame,
        press: &MouseDownEvent,
        images: &ImageStore<H>,
        cx: &mut Context<Self>,
    ) {
        if press.click_count == 2 {
            let zoom = match self.zoom {
                Some(_) => None,
                None => Some(Zoom::double_click(frame, press.position)),
            };
            self.set_zoom(zoom, images, cx);
        } else if self.text.press(self.placed(frame, cx), press.position) {
            cx.notify();
            return;
        }
        self.text.clear();
        self.drag = Some(press.position);
    }

    /// Where the whole picture stands in `frame`.
    fn placed(&self, frame: Frame, cx: &App) -> Bounds<Pixels> {
        Zoom::place(self.zoom, frame, self.levels(cx)).1
    }

    /// Extend the selection to the dragging pointer, or pan by as far as it moved.
    fn dragged(
        &mut self,
        frame: Frame,
        to: Point<Pixels>,
        images: &ImageStore<H>,
        cx: &mut Context<Self>,
    ) {
        if self.text.drag(self.placed(frame, cx), to) {
            cx.notify();
            return;
        }
        let Some(from) = self.drag else { return };
        self.drag = Some(to);
        self.pan(frame, to - from, images, cx);
    }

    fn pan(
        &mut self,
        frame: Frame,
        by: Point<Pixels>,
        images: &ImageStore<H>,
        cx: &mut Context<Self>,
    ) {
        if let Some(zoom) = self.zoom {
            let zoom = zoom.panned(frame, self.levels(cx), by);
            self.set_zoom(Some(zoom), images, cx);
        }
    }

    fn scale(
        &mut self,
        frame: Frame,
        factor: f32,
        about: Point<Pixels>,
        images: &ImageStore<H>,
        cx: &mut Context<Self>,
    ) {
        let zoom = Zoom::scaled(self.zoom, frame, self.levels(cx), factor, about);
        self.set_zoom(zoom, images, cx);
    }

    fn levels<'a>(&self, cx: &'a App) -> Option<&'a BridgePictureTiles> {
        self.tiles.as_ref().and_then(|tiles| tiles.read(cx).levels())
    }

    /// Zoom a picture that has tiles.
    fn set_zoom(&mut self, zoom: Option<Zoom>, images: &ImageStore<H>, cx: &mut Context<Self>) {
        let Some(picture) = self.source.tiled_source() else { return };
        if zoom.is_some() && self.tiles.is_none() {
            let report_bug = self.report_bug.clone();
            let tiles =
                cx.new(|_| PictureTileSource::new(picture.clone(), images.clone(), report_bug));
            cx.observe(&tiles, |_, tiles, cx| {
                if tiles.read(cx).failure().is_some() {
                    cx.emit(Changed);
                }
                cx.notify();
            })
            .detach();
            self.tiles = Some(tiles);
        }
        self.zoom = zoom;
        cx.notify();
    }

    /// The button is up: neither a pan nor a selection follows the pointer.
    fn released(&mut self) {
        self.drag = None;
        self.text.release();
    }

    /// Where the picture is drawn in `frame`, after asking for the tiles that stand in its area
    /// and one tile beyond, and those tiles as far as they arrived.
    fn drawn(
        &self,
        frame: Frame,
        copy: &RenderImage,
        cx: &mut App,
    ) -> (Bounds<Pixels>, Vec<Placed>) {
        let levels = self.levels(cx);
        let (times, picture) = Zoom::place(self.zoom, frame, levels);
        let Some(source) = self.tiles.clone() else { return (picture, Vec::new()) };
        // The tiles of the area, and one tile of the picture's own size beyond it. A fitted
        // picture is its copy alone, so it asks for no area and the reads stop.
        let area = match (self.zoom, levels) {
            (None, _) => Bounds::default(),
            (Some(_), levels) => {
                let visible = frame.area.intersect(&picture);
                let area = Bounds::new(
                    point(
                        (visible.origin.x - picture.origin.x) / times,
                        (visible.origin.y - picture.origin.y) / times,
                    ),
                    visible.size.map(|side| side / times),
                );
                let margin = levels.map_or(px(0.), |levels| {
                    let tile = levels.tile_edge as f32 / levels.levels[0].width as f32;
                    frame.fitted.width * tile
                });
                area.dilate(margin)
            }
        };
        let pixels = copy.size(0);
        let longest = pixels.width.0.max(pixels.height.0) as u32;
        source.update(cx, |source, cx| {
            source.show(frame.fitted, longest, frame.density * times, area, cx);
        });
        let tiles = source
            .read(cx)
            .tiles()
            .map(|(tile, image)| {
                let origin = picture.origin + tile.origin.map(|at| at * times);
                (Bounds::new(origin, tile.size.map(|side| side * times)), image.clone())
            })
            .collect();
        (picture, tiles)
    }
}

/// The view of the shown picture's pixels, which fills the stage under its controls.
pub(super) struct PictureView<H> {
    picture: Entity<ShownPicture<H>>,
    images: ImageStore<H>,
    theme: GpuiTheme,
    report_bug: Rc<dyn Fn(AppBug)>,
}

impl<H: ImageCore> Clone for PictureView<H> {
    fn clone(&self) -> Self {
        Self {
            picture: self.picture.clone(),
            images: self.images.clone(),
            theme: self.theme,
            report_bug: self.report_bug.clone(),
        }
    }
}

impl<H: ImageCore> PictureView<H> {
    pub(super) fn new(
        picture: Entity<ShownPicture<H>>,
        images: ImageStore<H>,
        theme: GpuiTheme,
        report_bug: Rc<dyn Fn(AppBug)>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&picture, |_, _, cx| cx.notify()).detach();
        Self { picture, images, theme, report_bug }
    }

    /// The picture's box in the stage at `stage`, laid out, once there is a picture to draw.
    /// Asks for the picture at the stage's size and the window's scale.
    fn element(
        &self,
        stage: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let scale = window.scale_factor();
        let longest = stage.size.width.max(stage.size.height);
        self.picture.update(cx, |picture, cx| picture.ask(&self.images, longest, scale, cx));
        let shown = self.picture.read(cx);
        if shown.failure(cx).is_some() {
            return None;
        }
        let image = shown.image()?.clone();
        let frame = Frame::in_stage(stage, &image, scale);
        let (drawn, tiles) =
            self.picture.update(cx, |picture, cx| picture.drawn(frame, &image, cx));
        let visible = frame.area.intersect(&drawn);
        self.picture.update(cx, |picture, cx| {
            let layers = std::iter::once((drawn, image.clone())).chain(tiles.iter().cloned());
            let screen = Screen {
                drawn,
                visible,
                layers: layers.collect(),
                density: frame.density,
                zoomed: picture.zoom.is_some(),
                reading_tiles: picture.tiles.as_ref().is_some_and(|tiles| tiles.read(cx).reading()),
            };
            picture.text.show(screen, &image, &self.report_bug, cx);
        });
        // The Mac app gives this shadow a SwiftUI radius of 20, a CSS blur of 40.
        let shadow = css_shadow(self.theme.color(GpuiThemeColor::SHADOW), px(0.), px(40.), px(0.));
        let mut painted = self
            .gestures(div().id("lightbox-picture-box"), frame)
            .relative()
            .size_full()
            .shadow(vec![shadow])
            .debug_selector(|| "lightbox-picture".into())
            .child(self.pixels(frame, image, drawn, visible, tiles))
            .into_any_element();
        let available = size(
            AvailableSpace::Definite(visible.size.width),
            AvailableSpace::Definite(visible.size.height),
        );
        painted.prepaint_as_root(visible.origin, available, window, cx);
        Some(painted)
    }

    /// The picture's box, which a double-click, a pinch and a Ctrl-wheel zoom, and a wheel
    /// pans once it is zoomed.
    fn gestures<E: InteractiveElement>(&self, element: E, frame: Frame) -> E {
        let (picture, images) = (self.picture.clone(), self.images.clone());
        let (pressed, pinched) = (picture.clone(), picture.clone());
        let (press_images, pinch_images) = (images.clone(), images.clone());
        element
            // A press on the picture is not a click beside it.
            .on_mouse_down(MouseButton::Left, move |press, _, cx| {
                cx.stop_propagation();
                pressed.update(cx, |picture, cx| {
                    picture.pressed(frame, press, &press_images, cx);
                });
            })
            .on_scroll(move |wheel: &ScrollEvent, window, cx| {
                let by = wheel.delta.pixel_delta(window.line_height());
                cx.stop_propagation();
                picture.update(cx, |picture, cx| {
                    if wheel.modifiers.control {
                        let factor = (f32::from(by.y) / WHEEL_ZOOM).exp();
                        picture.scale(frame, factor, wheel.position, &images, cx);
                    } else {
                        picture.pan(frame, by, &images, cx);
                    }
                });
            })
            .on_pinch(move |pinch: &PinchEvent, _, cx| {
                cx.stop_propagation();
                pinched.update(cx, |picture, cx| {
                    let factor = 1. + pinch.delta;
                    picture.scale(frame, factor, pinch.position, &pinch_images, cx);
                });
            })
    }

    /// The fitted copy drawn at `drawn` and the tiles over it, clipped to `visible`, the
    /// picture's box, where they also follow the pointer's drag.
    fn pixels(
        &self,
        frame: Frame,
        copy: Arc<RenderImage>,
        drawn: Bounds<Pixels>,
        visible: Bounds<Pixels>,
        tiles: Vec<Placed>,
    ) -> impl IntoElement {
        let (dragged, released) = (self.picture.clone(), self.picture.clone());
        let (images, report_bug) = (self.images.clone(), self.report_bug.clone());
        let unpainted = self.picture.clone();
        let (lined, marked) = (self.picture.clone(), self.picture.clone());
        // The mark over the picture's selected text shows the picture under it.
        let mark = self.theme.accent().opacity(0.25);
        let pixels = canvas(
            // A place for each line of text, where the pointer is a text cursor.
            move |whole, window, cx| {
                let lines = lined.read(cx).text.line_places(whole);
                let lines = lines.into_iter().map(|line| line.intersect(&visible));
                lines
                    .map(|line| window.insert_hitbox(line, HitboxBehavior::Normal))
                    .collect::<Vec<_>>()
            },
            move |whole, lines, window, cx| {
                let painted =
                    std::iter::once((whole, copy)).chain(tiles).try_for_each(|(bounds, image)| {
                        #[cfg(feature = "test-utils")]
                        if cx.has_global::<FailingPicturePaint>() {
                            return Err(std::io::Error::other("a test failed the paint").into());
                        }
                        window.paint_image(visible, bounds, Corners::default(), image, 0, false)
                    });
                if let Err(error) = painted {
                    report_bug(AppBug::with_local_detail(
                        "The lightbox could not paint its picture",
                        error,
                    ));
                    // GPUI drops a notice sent while the window draws, so the notice waits.
                    window.defer(cx, move |_, cx| {
                        unpainted.update(cx, ShownPicture::failed_to_paint);
                    });
                }
                for line in &lines {
                    window.set_cursor_style(CursorStyle::IBeam, line);
                }
                let marks = marked.read(cx).text.highlights(whole);
                window.with_content_mask(Some(ContentMask { bounds: visible }), |window| {
                    for place in marks {
                        window.paint_quad(fill(place, mark));
                    }
                });
                window.on_mouse_event(move |moved: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        dragged.update(cx, |picture, cx| {
                            if moved.pressed_button == Some(MouseButton::Left) {
                                picture.dragged(frame, moved.position, &images, cx);
                            } else {
                                picture.released();
                            }
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        released.update(cx, |picture, _| picture.released());
                    }
                });
            },
        )
        .size_full();
        // The whole picture's place, which reaches past its box once zoomed.
        #[expect(
            clippy::disallowed_methods,
            reason = "a picture's zoom and pan are measured from the left in each language"
        )]
        let place = div().absolute().left(drawn.origin.x - visible.origin.x);
        place
            .top(drawn.origin.y - visible.origin.y)
            .w(drawn.size.width)
            .h(drawn.size.height)
            .debug_selector(|| "lightbox-drawn".into())
            .child(pixels)
    }
}

impl<H: ImageCore> Render for PictureView<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let view = self.clone();
        canvas(
            move |stage, window, cx| view.element(stage, window, cx),
            |_, painted, window, cx| {
                if let Some(mut painted) = painted {
                    painted.paint(window, cx);
                }
            },
        )
        .size_full()
    }
}
