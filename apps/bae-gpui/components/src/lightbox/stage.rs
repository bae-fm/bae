//! The stage over the lightbox's foot: Close, the arrows and the picture, or what stands for
//! it. Its one element gives them in the order a screen reader reads them, and paints a picture's
//! pixels before them, so that an arrow stays over a picture wide enough to reach it.
//!
//! The stage is a cached view while no screen reader reads the window, so that a frame of the
//! strip's glide leaves it as it is. GPUI finds a view's last drawing by the view's id and drops a notice sent while the window draws,
//! which is when the caller gives the lightbox its place. So the lightbox makes a new stage when
//! what the stage draws from the place differs.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
    BridgePictureTiles, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageContent, ImageCore, ImageResult, ImageStore, LightboxFailure, PictureTileSource,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::labelled_image, view_work_counter::ViewWorkCounter,
    ButtonAction, GpuiNotice, GpuiSpinner, NoticeAction, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening,
};
use bae_gpui_services::lightbox_place::{LightboxImage, LightboxNeighbors};
use gpui::{
    canvas, div, point, px, relative, size, AnyElement, App, AppContext, AvailableSpace, Bounds,
    BoxShadow, Context, Corners, DispatchPhase, Element, ElementId, Entity, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ObjectFit, ParentElement, PinchEvent, Pixels,
    Point, Render, RenderImage, ScrollEvent, SharedString, Style, Styled, WeakEntity, Window,
};

use super::{
    zoom::{Frame, Zoom},
    GpuiLightbox, Lightbox, ARROW, CLOSE,
};
use crate::{GpuiIconButton, IconButtonLook, PictureLoad};

/// How far a Ctrl-wheel turns to zoom the picture by a factor of e.
const WHEEL_ZOOM: f32 = 200.;

/// The height of the row Close is in.
fn top_row() -> Pixels {
    CLOSE + ThemeSpace::GROUP * 2.
}

type Part = (Bounds<Pixels>, AnyElement);
/// An image and where in the window it is painted.
type Placed = (Bounds<Pixels>, Arc<RenderImage>);

/// What the stage draws.
pub(super) struct Parts {
    /// The shown picture's pixels, painted under the parts.
    under: Option<Part>,
    /// In reading order.
    parts: Vec<Part>,
}

/// The focus of each of the stage's controls, which lasts from one stage to the next.
#[derive(Clone)]
pub(super) struct Controls {
    close: FocusHandle,
    previous: FocusHandle,
    next: FocusHandle,
    retry: FocusHandle,
    details: FocusHandle,
}

impl Controls {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            close: cx.focus_handle(),
            previous: cx.focus_handle(),
            next: cx.focus_handle(),
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
        }
    }

    /// Whether a control of a failed picture has the keys.
    pub(super) fn failure_focused(&self, window: &Window) -> bool {
        self.retry.is_focused(window) || self.details.is_focused(window)
    }
}

/// The shown picture as the library answers for it.
pub(super) struct ShownPicture<H> {
    source: ImageContent,
    /// Asked once the stage knows its size.
    load: Option<PictureLoad<H>>,
    /// None while the picture is fitted.
    zoom: Option<Zoom>,
    /// Where the pointer last was while it drags the picture.
    drag: Option<Point<Pixels>>,
    /// Made once the picture is first zoomed, so that opening a picture reads no tiles.
    tiles: Option<Entity<PictureTileSource<H>>>,
}

impl<H: ImageCore> ShownPicture<H> {
    pub(super) fn new(source: ImageContent) -> Self {
        Self { source, load: None, zoom: None, drag: None, tiles: None }
    }

    pub(super) fn shows(&self, source: &ImageContent) -> bool {
        self.source == *source
    }

    /// Ask for the picture drawn `side` points wide, if nothing has yet.
    fn ask(&mut self, images: &ImageStore<H>, side: Pixels, scale: f32, cx: &mut Context<Self>) {
        if self.load.is_some() {
            return;
        }
        self.load = Some(PictureLoad::ask(
            images,
            self.source.clone(),
            side,
            scale,
            ImageTurn::Focused,
            cx,
            Self::answered,
        ));
    }

    fn answered(&mut self, answer: ImageResult, cx: &mut Context<Self>) {
        let load = self.load.as_mut().expect("only the picture asked for answers");
        load.answer(answer);
        if let Some(failure) = load.lightbox_failure() {
            tracing::warn!(?failure, picture = ?self.source, "Lightbox picture failed");
        }
        cx.notify();
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        *self = Self::new(self.source.clone());
        cx.notify();
    }

    /// Why the picture or its tiles could not be had.
    fn failure(&self, cx: &App) -> Option<LightboxFailure> {
        let load = self.load.as_ref().and_then(PictureLoad::lightbox_failure);
        load.or_else(|| self.tiles.as_ref().and_then(|tiles| tiles.read(cx).failure().cloned()))
    }

    /// A press on the picture: the second of a double-click zooms it about the pointer, or fits
    /// it again, and each press may start a drag.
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
        }
        self.drag = Some(press.position);
    }

    /// Pan by as far as the dragging pointer moved.
    fn dragged(
        &mut self,
        frame: Frame,
        to: Point<Pixels>,
        images: &ImageStore<H>,
        cx: &mut Context<Self>,
    ) {
        if let Some(from) = self.drag.replace(to) {
            self.pan(frame, to - from, images, cx);
        }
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
            let tiles = cx.new(|_| PictureTileSource::new(picture.clone(), images.clone()));
            cx.observe(&tiles, |_, _, cx| cx.notify()).detach();
            self.tiles = Some(tiles);
        }
        self.zoom = zoom;
        cx.notify();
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
        let (times, picture) = match self.zoom {
            Some(zoom) => zoom.placed(frame, levels),
            None => (1., frame.rest()),
        };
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
        let tiles = match self.zoom {
            None => Vec::new(),
            Some(_) => source
                .read(cx)
                .tiles()
                .map(|(tile, image)| {
                    let origin = picture.origin + tile.origin.map(|at| at * times);
                    (Bounds::new(origin, tile.size.map(|side| side * times)), image.clone())
                })
                .collect(),
        };
        (picture, tiles)
    }
}

pub(super) struct Stage<Item: LightboxImage, H> {
    picture: Entity<ShownPicture<H>>,
    label: SharedString,
    neighbors: Option<LightboxNeighbors<Item::Id>>,
    theme: GpuiTheme,
    images: ImageStore<H>,
    /// The focus of the lightbox, which takes back the keys of a control that leaves.
    focus: FocusHandle,
    controls: Controls,
    strings: Entity<Strings>,
    /// Whose caller the controls ask.
    lightbox: WeakEntity<Lightbox<Item, H>>,
}

struct StageElement<Item: LightboxImage, H> {
    stage: Entity<Stage<Item, H>>,
}

impl<Item: LightboxImage + 'static, H: ImageCore> Stage<Item, H>
where
    Item::Id: 'static,
{
    /// The stage of what `asked` gives its lightbox, whose shown picture is `picture`.
    pub(super) fn new(
        asked: &GpuiLightbox<Item, H>,
        picture: Entity<ShownPicture<H>>,
        controls: Controls,
        lightbox: WeakEntity<Lightbox<Item, H>>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&picture, |_, _, cx| cx.notify()).detach();
        cx.observe(&asked.strings, |_, _, cx| cx.notify()).detach();
        Self {
            picture,
            label: SharedString::from(asked.place.current.label().to_owned()),
            neighbors: asked.place.neighbors.clone(),
            theme: asked.theme,
            images: asked.images.clone(),
            focus: asked.focus.clone(),
            controls,
            strings: asked.strings.clone(),
            lightbox,
        }
    }

    /// Whether the stage already draws what `asked` gives its lightbox.
    pub(super) fn draws(
        &self,
        asked: &GpuiLightbox<Item, H>,
        picture: &Entity<ShownPicture<H>>,
    ) -> bool {
        self.picture == *picture
            && self.label.as_ref() == asked.place.current.label()
            && self.neighbors == asked.place.neighbors
            && self.theme == asked.theme
            && self.focus == asked.focus
            && self.images.same_store(&asked.images)
    }

    /// Lay the stage's parts out in the stage at `bounds`, asking for the shown picture if
    /// nothing has yet.
    fn parts(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Parts {
        let stage = bounds.size;
        let images = self.images.clone();
        self.picture.update(cx, |picture, cx| {
            picture.ask(&images, stage.width.max(stage.height), window.scale_factor(), cx);
        });
        let theme = self.theme;
        let top = top_row();
        let below = stage.height - top;
        let (under, picture) = self.picture(
            bounds.origin,
            Bounds::new(point(px(0.), top), size(stage.width, below)),
            window,
            cx,
        );
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let rtl = direction.is_rtl();
        // Where a part of width `wide` stands `inset` from the leading or the trailing side.
        let side = |leading: bool, inset: Pixels, wide: Pixels| {
            if leading != rtl {
                inset
            } else {
                stage.width - inset - wide
            }
        };

        let lightbox = self.lightbox.clone();
        let close = GpuiIconButton {
            control: Control::new(
                "lightbox-close",
                text!(strings, Localizable, "Close"),
                &self.controls.close,
            ),
            icon: "close.svg",
            icon_size: GpuiThemeIcon::SMALL,
            help: None,
            look: IconButtonLook::Stage(CLOSE),
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| {
                cx.stop_propagation();
                let dismiss = Lightbox::asked(&lightbox, cx, |asked| asked.on_dismiss.clone());
                dismiss(window, cx);
            },
            cx,
        );
        let mut parts = vec![(
            Bounds::new(
                point(side(false, ThemeSpace::GROUP, CLOSE), ThemeSpace::GROUP),
                size(CLOSE, CLOSE),
            ),
            close,
        )];

        let arrow = |name: &'static str,
                     label: SharedString,
                     icon: &'static str,
                     focus: &FocusHandle,
                     leading: bool,
                     to: Item::Id| {
            let lightbox = self.lightbox.clone();
            let element = GpuiIconButton {
                control: Control::new(name, label, focus),
                icon,
                icon_size: GpuiThemeIcon::STAGE_ARROW,
                help: None,
                look: IconButtonLook::Stage(ARROW),
                theme,
            }
            .element(
                ButtonAction::Press,
                move |window, cx| {
                    cx.stop_propagation();
                    let select = Lightbox::asked(&lightbox, cx, |asked| asked.on_select.clone());
                    select(to.clone(), window, cx);
                },
                cx,
            );
            let place = point(side(leading, ThemeSpace::EDGE, ARROW), top + (below - ARROW) / 2.);
            (Bounds::new(place, size(ARROW, ARROW)), element)
        };
        let neighbors = self.neighbors.as_ref();
        if let Some(neighbors) = neighbors {
            parts.push(arrow(
                "lightbox-previous",
                text!(strings, Localizable, "Previous").into(),
                direction.back_symbol(),
                &self.controls.previous,
                true,
                neighbors.previous.clone(),
            ));
        }
        parts.push(picture);
        if let Some(neighbors) = neighbors {
            parts.push(arrow(
                "lightbox-next",
                text!(strings, Localizable, "Next").into(),
                direction.forward_symbol(),
                &self.controls.next,
                false,
                neighbors.next.clone(),
            ));
        }
        Parts { under, parts }
    }

    /// The picture in `below`, the stage under Close's row, as its pixels and the part that names
    /// it, or the spinner or notice in its place. `stage` is where the stage stands in the window.
    fn picture(
        &self,
        stage: Point<Pixels>,
        below: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Option<Part>, Part) {
        let picture = self.picture.read(cx);
        if let Some(failure) = picture.failure(cx) {
            return (None, (below, self.failed(&failure, cx)));
        }
        let load = picture.load.as_ref().expect("the stage asks before it draws the picture");
        let Some(image) = load.image().cloned() else {
            let strings = self.strings.read(cx);
            let words = text!(strings, Localizable, "Loading the image…");
            let spinner = GpuiSpinner::new(words, self.theme);
            let centred = div().size_full().flex().items_center().justify_center().child(spinner);
            return (None, (below, centred.into_any_element()));
        };
        let area = size(
            below.size.width - ThemeSpace::PAGE * 2.,
            below.size.height - ThemeSpace::EDGE * 2.,
        );
        let fitted = ObjectFit::Contain
            .get_bounds(Bounds::new(point(px(0.), px(0.)), area), image.size(0))
            .size
            .map(|side| side.round());
        let frame = Frame {
            area: Bounds::new(
                stage + below.origin + point(ThemeSpace::PAGE, ThemeSpace::EDGE),
                area,
            ),
            fitted,
            density: window.scale_factor(),
        };
        let shown = self.picture.clone();
        let (drawn, tiles) = shown.update(cx, |picture, cx| picture.drawn(frame, &image, cx));
        let visible = frame.area.intersect(&drawn);
        let shadow = BoxShadow {
            color: self.theme.color(GpuiThemeColor::SHADOW).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(20.),
            spread_radius: px(0.),
            inset: false,
        };
        let painted = self
            .gestures(div().id("lightbox-picture-box"), frame)
            .relative()
            .size_full()
            .shadow(vec![shadow])
            .debug_selector(|| "lightbox-picture".into())
            .child(self.pixels(frame, image, drawn, visible, tiles))
            .into_any_element();
        let named = labelled_image(
            "lightbox-picture",
            self.label.clone(),
            div().w(visible.size.width).h(visible.size.height),
            cx,
        );
        let place = Bounds::new(visible.origin - stage, visible.size);
        (Some((place, painted)), (place, named))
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
        let images = self.images.clone();
        let pixels = canvas(
            |_, _, _| (),
            move |whole, (), window, _| {
                for (bounds, image) in std::iter::once((whole, copy)).chain(tiles) {
                    let corners = Corners::default();
                    if let Err(error) =
                        window.paint_image(visible, bounds, corners, image, 0, false)
                    {
                        tracing::error!(%error, "Could not paint the lightbox's picture");
                    }
                }
                window.on_mouse_event(move |moved: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        dragged.update(cx, |picture, cx| {
                            if moved.pressed_button == Some(MouseButton::Left) {
                                picture.dragged(frame, moved.position, &images, cx);
                            } else {
                                picture.drag = None;
                            }
                        });
                    }
                });
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        released.update(cx, |picture, _| picture.drag = None);
                    }
                });
            },
        )
        .size_full();
        // The whole picture's place, which reaches past its box once zoomed.
        div()
            .absolute()
            .left(drawn.origin.x - visible.origin.x)
            .top(drawn.origin.y - visible.origin.y)
            .w(drawn.size.width)
            .h(drawn.size.height)
            .debug_selector(|| "lightbox-drawn".into())
            .child(pixels)
    }

    fn failed(&self, failure: &LightboxFailure, cx: &Context<Self>) -> AnyElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let title = SharedString::from(
            text!(strings, Localizable, "Could not load the image").into_owned(),
        );
        let heading =
            NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() };
        let mut notice = GpuiNotice::new(
            "lightbox-failure",
            heading,
            StatusTone::Danger,
            NoticeLook::CenteredOnStage(Default::default()),
        );
        if failure.offers_retry() {
            let label = text!(strings, Localizable, "Retry").into_owned();
            let picture = self.picture.clone();
            let focus = self.focus.clone();
            notice.action = Some(NoticeAction::new(
                Control::new("lightbox-retry", label, &self.controls.retry),
                move |window, cx| {
                    cx.stop_propagation();
                    // Retry leaves the screen, so the lightbox takes its keys back.
                    window.focus(&focus, cx);
                    picture.update(cx, |picture, cx| picture.retry(cx));
                },
            ));
        }
        notice.details = failure.display_error(strings).map(|error| {
            let lightbox = self.lightbox.clone();
            NoticeDetails {
                opening: NoticeOpening::Button,
                focus: self.controls.details.clone(),
                tab_stop: true,
                open: Rc::new(move |window, cx| {
                    cx.stop_propagation();
                    let open = Lightbox::asked(&lightbox, cx, |asked| asked.open_causes.clone());
                    open(title.clone(), &error, window, cx);
                }),
            }
        });
        let notice = notice.element(theme, strings, cx);
        div().size_full().flex().flex_col().justify_center().child(notice).into_any_element()
    }
}

impl<Item: LightboxImage + 'static, H: ImageCore> Render for Stage<Item, H>
where
    Item::Id: 'static,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        StageElement { stage: cx.entity() }
    }
}

impl<Item: LightboxImage + 'static, H: ImageCore> Element for StageElement<Item, H>
where
    Item::Id: 'static,
{
    type RequestLayoutState = ();
    type PrepaintState = Parts;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Parts {
        let mut stage = self.stage.update(cx, |stage, cx| stage.parts(bounds, window, cx));
        for (place, part) in stage.under.iter_mut().chain(&mut stage.parts) {
            let available = size(
                AvailableSpace::Definite(place.size.width),
                AvailableSpace::Definite(place.size.height),
            );
            part.prepaint_as_root(bounds.origin + place.origin, available, window, cx);
        }
        stage
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        stage: &mut Parts,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (_, part) in stage.under.iter_mut().chain(&mut stage.parts) {
            part.paint(window, cx);
        }
    }
}
