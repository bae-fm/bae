//! The stage over the lightbox's foot: Close, the arrows and the picture, or what stands for
//! it. Its one element gives them in the order a screen reader reads them, and paints a picture
//! before them, so that an arrow stays over a picture wide enough to reach it.
//!
//! The stage is a cached view while no screen reader reads the window, so that a frame of the
//! strip's glide leaves it as it is. GPUI finds a view's last drawing by the view's id and drops a notice sent while the window draws,
//! which is when the caller gives the lightbox its place. So the lightbox makes a new stage when
//! what the stage draws from the place differs.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{
    ImageContent, ImageCore, ImageResult, ImageStore, LightboxFailure,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::labelled_image, view_work_counter::ViewWorkCounter,
    ButtonAction, GpuiNotice, GpuiSpinner, NoticeAction, NoticeDetails, NoticeHeading, NoticeLook,
    NoticeOpening,
};
use bae_gpui_services::lightbox_place::{LightboxImage, LightboxNeighbors};
use gpui::{
    div, img, point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, BoxShadow,
    Context, Element, ElementId, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, MouseButton, ObjectFit, ParentElement, Pixels,
    Render, SharedString, Size, Style, Styled, StyledImage, WeakEntity, Window,
};

use super::{GpuiLightbox, Lightbox, ARROW, CLOSE};
use crate::{GpuiIconButton, IconButtonLook, PictureLoad};

/// The height of the row Close is in.
fn top_row() -> Pixels {
    CLOSE + ThemeSpace::GROUP * 2.
}

/// The stage's parts, in reading order.
pub(super) struct Parts {
    parts: Vec<(Bounds<Pixels>, AnyElement)>,
    /// The part that is painted under the others, when the stage has a picture.
    picture: Option<usize>,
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
}

impl<H: ImageCore> ShownPicture<H> {
    pub(super) fn new(source: ImageContent) -> Self {
        Self { source, load: None }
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
        self.load = None;
        cx.notify();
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

    /// Lay the stage's parts out in a stage of `stage`'s size, asking for the shown picture if
    /// nothing has yet.
    fn parts(&mut self, stage: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Parts {
        let images = self.images.clone();
        self.picture.update(cx, |picture, cx| {
            picture.ask(&images, stage.width.max(stage.height), window.scale_factor(), cx);
        });
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let rtl = direction.is_rtl();
        let top = top_row();
        let below = stage.height - top;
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
        let load = self.picture.read(cx).load.as_ref();
        let ready = load.is_some_and(|load| load.image().is_some());
        let picture = ready.then_some(parts.len());
        parts.push(self.picture(Bounds::new(point(px(0.), top), size(stage.width, below)), cx));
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
        Parts { parts, picture }
    }

    /// The picture in `below`, the stage under Close's row, or the spinner or notice in its
    /// place, with where it stands.
    fn picture(&self, below: Bounds<Pixels>, cx: &Context<Self>) -> (Bounds<Pixels>, AnyElement) {
        let picture = self.picture.read(cx);
        let load = picture.load.as_ref().expect("the stage asks before it draws the picture");
        if let Some(failure) = load.lightbox_failure() {
            return (below, self.failed(&failure, cx));
        }
        let Some(image) = load.image() else {
            let strings = self.strings.read(cx);
            let words = text!(strings, Localizable, "Loading the image…");
            let spinner = GpuiSpinner::new(words, self.theme);
            let centred = div().size_full().flex().items_center().justify_center().child(spinner);
            return (below, centred.into_any_element());
        };
        let pixels = image.size(0);
        let area = size(
            below.size.width - ThemeSpace::PAGE * 2.,
            below.size.height - ThemeSpace::EDGE * 2.,
        );
        let fitted = ObjectFit::Contain
            .get_bounds(Bounds::new(point(px(0.), px(0.)), area), pixels)
            .size
            .map(|side| side.round());
        let origin = below.origin
            + point(
                (below.size.width - fitted.width) / 2.,
                (below.size.height - fitted.height) / 2.,
            );
        let label = self.label.clone();
        let shadow = BoxShadow {
            color: self.theme.color(GpuiThemeColor::SHADOW).into(),
            offset: point(px(0.), px(0.)),
            blur_radius: px(20.),
            spread_radius: px(0.),
            inset: false,
        };
        let element = div()
            .id("lightbox-picture-box")
            .size_full()
            .shadow(vec![shadow])
            // A press on the picture is not a click beside it.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .debug_selector(|| "lightbox-picture".into())
            .child(labelled_image(
                "lightbox-picture",
                label,
                img(image.clone()).w(fitted.width).h(fitted.height).object_fit(ObjectFit::Contain),
                cx,
            ))
            .into_any_element();
        (Bounds::new(origin, fitted), element)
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
        let mut stage = self.stage.update(cx, |stage, cx| stage.parts(bounds.size, window, cx));
        for (place, part) in &mut stage.parts {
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
        if let Some(picture) = stage.picture {
            stage.parts[picture].1.paint(window, cx);
        }
        for (index, (_, part)) in stage.parts.iter_mut().enumerate() {
            if stage.picture != Some(index) {
                part.paint(window, cx);
            }
        }
    }
}
