//! The stage over the lightbox's foot: Close, the arrows and the picture, or what stands for
//! it. Its one element gives them in the order a screen reader reads them, and paints a picture
//! before them, so that an arrow stays over a picture wide enough to reach it.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeIcon, ThemeSpace},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, LightboxFailure};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, GpuiNotice, GpuiSpinner, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening,
};
use bae_gpui_services::lightbox_place::LightboxImage;
use gpui::{
    div, img, point, px, relative, size, AnyElement, App, AvailableSpace, Bounds, BoxShadow,
    Context, Element, ElementId, Entity, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, MouseButton, ObjectFit, ParentElement, Pixels, Role,
    SharedString, Size, StatefulInteractiveElement, Style, Styled, StyledImage, Window,
};

use super::{Lightbox, Load, ARROW, CLOSE};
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

pub(super) struct StageElement<Item: LightboxImage, H> {
    lightbox: Entity<Lightbox<Item, H>>,
}

impl<Item: LightboxImage, H> StageElement<Item, H> {
    pub(super) fn new(lightbox: Entity<Lightbox<Item, H>>) -> Self {
        Self { lightbox }
    }
}

impl<Item: LightboxImage + 'static, H: ImageCore> Lightbox<Item, H>
where
    Item::Id: 'static,
{
    /// Lay the stage's parts out in a stage of `stage`'s size, asking for the shown picture if
    /// nothing has yet.
    fn parts(&mut self, stage: Size<Pixels>, window: &mut Window, cx: &mut Context<Self>) -> Parts {
        if self.load.is_none() {
            let lightbox = self.bound.as_ref().expect("a lightbox binds before it draws");
            let image = lightbox.place.current.image().clone();
            let picture = PictureLoad::ask(
                &lightbox.images,
                image.clone(),
                stage.width.max(stage.height),
                window.scale_factor(),
                ImageTurn::Focused,
                cx,
                |leaf: &mut Self, answer, cx| leaf.answered(answer, cx),
            );
            self.load = Some(Load { image, picture, failure: None });
        }
        let lightbox = self.bound.as_ref().expect("a lightbox binds before it draws");
        let theme = lightbox.theme;
        let strings = lightbox.strings.read(cx);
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

        let dismiss = lightbox.on_dismiss.clone();
        let close = GpuiIconButton {
            control: Control::new(
                "lightbox-close",
                text!(strings, Localizable, "Close"),
                &self.close,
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
            let select = lightbox.on_select.clone();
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
                    select(to.clone(), window, cx);
                },
                cx,
            );
            let place = point(side(leading, ThemeSpace::EDGE, ARROW), top + (below - ARROW) / 2.);
            (Bounds::new(place, size(ARROW, ARROW)), element)
        };
        let neighbors = lightbox.place.neighbors.as_ref();
        if let Some(neighbors) = neighbors {
            parts.push(arrow(
                "lightbox-previous",
                text!(strings, Localizable, "Previous").into(),
                direction.back_symbol(),
                &self.previous,
                true,
                neighbors.previous.clone(),
            ));
        }
        let shown = self.load.as_ref().is_some_and(|load| load.picture.image().is_some());
        let picture = shown.then_some(parts.len());
        parts.push(self.picture(Bounds::new(point(px(0.), top), size(stage.width, below)), cx));
        if let Some(neighbors) = neighbors {
            parts.push(arrow(
                "lightbox-next",
                text!(strings, Localizable, "Next").into(),
                direction.forward_symbol(),
                &self.next,
                false,
                neighbors.next.clone(),
            ));
        }
        Parts { parts, picture }
    }

    /// The picture in `below`, the stage under Close's row, or the spinner or notice in its
    /// place, with where it stands.
    fn picture(&self, below: Bounds<Pixels>, cx: &Context<Self>) -> (Bounds<Pixels>, AnyElement) {
        let load = self.load.as_ref().expect("the stage asks before it draws the picture");
        if let Some(failure) = &load.failure {
            return (below, self.failed(failure, cx));
        }
        let lightbox = self.bound.as_ref().expect("a lightbox binds before it draws");
        let Some(image) = load.picture.image() else {
            let strings = lightbox.strings.read(cx);
            let spinner =
                GpuiSpinner::new(text!(strings, Localizable, "Loading the image…"), lightbox.theme);
            let centred = div().size_full().flex().items_center().justify_center().child(spinner);
            return (below, centred.into_any_element());
        };
        let pixels = image.size(0);
        let natural = size(px(pixels.width.0 as f32), px(pixels.height.0 as f32));
        let area = size(
            below.size.width - ThemeSpace::PAGE * 2.,
            below.size.height - ThemeSpace::EDGE * 2.,
        );
        let scale = (area.width / natural.width).min(area.height / natural.height);
        let fitted = size((natural.width * scale).round(), (natural.height * scale).round());
        let origin = below.origin
            + point(
                (below.size.width - fitted.width) / 2.,
                (below.size.height - fitted.height) / 2.,
            );
        let label = SharedString::from(lightbox.place.current.label().to_owned());
        let shadow = BoxShadow {
            color: lightbox.theme.color(GpuiThemeColor::SHADOW).into(),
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
            .child(
                div()
                    .id("lightbox-picture")
                    .size_full()
                    .role(Role::Image)
                    .aria_label(label)
                    .child(img(image.clone()).size_full().object_fit(ObjectFit::Contain)),
            )
            .into_any_element();
        (Bounds::new(origin, fitted), element)
    }

    fn failed(&self, failure: &LightboxFailure, cx: &Context<Self>) -> AnyElement {
        let lightbox = self.bound.as_ref().expect("a lightbox binds before it draws");
        let theme = lightbox.theme;
        let strings = lightbox.strings.read(cx);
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
            let leaf = cx.weak_entity();
            notice.action = Some(NoticeAction::new(
                Control::new("lightbox-retry", label, &self.retry),
                move |window, cx| {
                    cx.stop_propagation();
                    drop(leaf.update(cx, |leaf, cx| leaf.retry(window, cx)));
                },
            ));
        }
        notice.details = failure.display_error(strings).map(|error| {
            let open = lightbox.open_causes.clone();
            NoticeDetails {
                opening: NoticeOpening::Button,
                focus: self.details.clone(),
                tab_stop: true,
                open: Rc::new(move |window, cx| {
                    cx.stop_propagation();
                    open(title.clone(), &error, window, cx);
                }),
            }
        });
        let notice = notice.element(theme, strings, cx);
        div().size_full().flex().flex_col().justify_center().child(notice).into_any_element()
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
        style.flex_grow = 1.;
        style.min_size.height = px(0.).into();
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
        let mut stage = self.lightbox.update(cx, |leaf, cx| leaf.parts(bounds.size, window, cx));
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
