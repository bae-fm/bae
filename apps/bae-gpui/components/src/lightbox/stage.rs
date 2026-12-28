//! The stage over the lightbox's foot: Close, the arrows and the picture's name, or what stands
//! for the picture. Its one element gives them in the order a screen reader reads them. The
//! picture's pixels are a view under the stage, so that an arrow stays over a picture wide enough
//! to reach it.
//!
//! The stage is a cached view, so that a frame of the strip's glide, or a pan or a zoom, leaves it
//! as it is. GPUI finds a view's last drawing by the view's id and drops a notice sent while the
//! window draws, which is when the caller gives the lightbox its place. So the lightbox makes a
//! new stage when what the stage draws from the place differs.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeIcon, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, LightboxFailure};
use bae_gpui_bae_kit_store::RingShare;
use bae_gpui_bae_kit_views::{
    control::Control, named_wait, shot_elements::labelled_image,
    view_work_counter::ViewWorkCounter, ButtonAction, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening,
};
use bae_gpui_services::lightbox_place::{LightboxImage, LightboxNeighbors};
use gpui::{
    div, point, px, relative, size, AnyElement, App, AppContext, AvailableSpace, Bounds, Context,
    Element, ElementId, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, MouseButton, ParentElement, Pixels, Render,
    SharedString, Style, Styled, WeakEntity, Window,
};

use super::{
    shown_picture::{Changed, ShownPicture},
    zoom::Frame,
    GpuiLightbox, Lightbox, ARROW, CLOSE,
};
use crate::{GpuiIconButton, GpuiProgressRing, IconButtonLook};

/// The height of the row Close is in.
pub(super) fn top_row() -> Pixels {
    CLOSE + ThemeSpace::GROUP * 2.
}

type Part = (Bounds<Pixels>, AnyElement);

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

pub(super) struct Stage<Item: LightboxImage, H> {
    picture: Entity<ShownPicture<H>>,
    /// The ring beside "Loading the image…", which follows the picture's read share.
    ring: Entity<GpuiProgressRing>,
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
        cx.subscribe(&picture, |_, _, _: &Changed, cx| cx.notify()).detach();
        cx.observe(&asked.strings, |_, _, cx| cx.notify()).detach();
        let (theme, source) = (GpuiWindowTheme::fixed(asked.theme, cx), picture.read(cx).share());
        let ring = cx.new(|cx| {
            let mut ring = GpuiProgressRing::new(theme, cx);
            ring.show(RingShare::Followed { source, turns_without_share: true }, cx);
            ring
        });
        Self {
            picture,
            ring,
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

    /// The stage's parts in the stage at `bounds`, in reading order.
    fn parts(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Part> {
        let stage = bounds.size;
        let theme = self.theme;
        let top = top_row();
        let below = stage.height - top;
        let picture = self.picture(bounds, window, cx);
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        // Where a part of width `wide` stands `inset` from the leading or the trailing side.
        let side = |leading: bool, inset: Pixels, wide: Pixels| {
            let from_leading = if leading { inset } else { stage.width - inset - wide };
            direction.left_edge(from_leading, wide, stage.width)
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
            value: None,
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
                value: None,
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
            // A zoomed or wide picture lies under an arrow, which takes its own press. A wheel
            // and a pinch over it still move the picture.
            let element = div()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(element);
            (Bounds::new(place, size(ARROW, ARROW)), element.into_any_element())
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
        parts
    }

    /// The part that names the picture, over its fitted place, or the ring or notice in its
    /// place. `stage` is where the stage stands in the window.
    fn picture(&self, stage: Bounds<Pixels>, window: &Window, cx: &mut Context<Self>) -> Part {
        let top = top_row();
        let below =
            Bounds::new(point(px(0.), top), size(stage.size.width, stage.size.height - top));
        let picture = self.picture.read(cx);
        if let Some(failure) = picture.failure(cx) {
            return (below, self.failed(&failure, cx));
        }
        let Some(image) = picture.image() else {
            let strings = self.strings.read(cx);
            let words = text!(strings, Localizable, "Loading the image…");
            let ring = self.ring.clone();
            let wait = named_wait("lightbox-loading", words.into(), ring, self.theme, cx);
            let centred = div().size_full().flex().items_center().justify_center().child(wait);
            return (below, centred.into_any_element());
        };
        let fitted = Frame::in_stage(stage, image, window.scale_factor()).rest();
        let named = labelled_image(
            "lightbox-picture",
            self.label.clone(),
            div().w(fitted.size.width).h(fitted.size.height),
            cx,
        );
        (Bounds::new(fitted.origin - stage.origin, fitted.size), named)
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
    type PrepaintState = Vec<Part>;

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
    ) -> Vec<Part> {
        let mut parts = self.stage.update(cx, |stage, cx| stage.parts(bounds, window, cx));
        for (place, part) in &mut parts {
            let available = size(
                AvailableSpace::Definite(place.size.width),
                AvailableSpace::Definite(place.size.height),
            );
            part.prepaint_as_root(bounds.origin + place.origin, available, window, cx);
        }
        parts
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        parts: &mut Vec<Part>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for (_, part) in parts {
            part.paint(window, cx);
        }
    }
}
