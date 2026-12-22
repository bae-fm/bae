use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeOpacity, ThemeRadius},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, LibraryImages};
use bae_gpui_bae_kit_views::shot_elements::labelled_image;
use gpui::{
    div, img, point, prelude::FluentBuilder, px, svg, AnyElement, App, BoxShadow, Easing,
    ElementId, IntoElement, ObjectFit, ParentElement, Pixels, RenderImage, SharedString, Styled,
    StyledImage, TimedTransformation, Transformation, Window,
};

use crate::artwork_picture::{ArtworkPicture, PictureSlot};

#[derive(Clone, Copy, PartialEq)]
pub enum ArtworkMask {
    Rounded(Pixels),
    Round,
}

impl ArtworkMask {
    pub(crate) fn radius(self, side: Pixels) -> Pixels {
        match self {
            Self::Rounded(radius) => radius,
            Self::Round => side / 2.,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ArtworkShadow {
    Tile,
    Bar,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Artwork {
    pub side: Pixels,
    pub mask: ArtworkMask,
    pub fit: bool,
    pub selected: bool,
    pub shadow: Option<ArtworkShadow>,
    pub dimmed: bool,
    pub pulses_while_loading: bool,
    pub theme: GpuiTheme,
}

impl Artwork {
    pub fn square(side: Pixels, theme: GpuiTheme) -> Self {
        Self {
            side,
            mask: ArtworkMask::Rounded(ThemeRadius::COVER),
            fit: false,
            selected: false,
            shadow: None,
            dimmed: false,
            pulses_while_loading: false,
            theme,
        }
    }

    pub fn load<H: ImageCore>(
        self,
        id: impl Into<ElementId>,
        source: Option<ImageContent>,
        turn: ImageTurn,
        images: &LibraryImages<H>,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Some(source) = source else {
            return self.face(
                None,
                Some(text!(strings, Localizable, "No cover art available").into()),
                cx,
            );
        };
        self.load_slot(
            id.into(),
            source,
            turn,
            images,
            PictureSlot::Cover {
                missing: text!(strings, Localizable, "No cover art available").into(),
                loading: text!(strings, Localizable, "Fetching pictures…").into(),
                retry: text!(strings, Localizable, "Try loading the image again").into(),
                retry_help: text!(
                    strings,
                    Localizable,
                    "Could not load the image. Click to try again."
                )
                .into(),
            },
            window,
            cx,
        )
    }

    pub(crate) fn load_slot<H: ImageCore>(
        self,
        id: ElementId,
        source: ImageContent,
        turn: ImageTurn,
        images: &LibraryImages<H>,
        slot: PictureSlot,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let leaf =
            window.use_keyed_state(id, cx, |_, cx| ArtworkPicture::new(self, slot.clone(), cx));
        leaf.update(cx, |leaf, cx| {
            leaf.bind(self, slot, images, source, window.scale_factor(), turn, cx);
        });
        leaf.into_any_element()
    }

    /// Draw an available picture or a missing tile in the slot's geometry.
    pub fn face(
        self,
        image: Option<Arc<RenderImage>>,
        label: Option<SharedString>,
        cx: &App,
    ) -> AnyElement {
        let face = self.frame(match image {
            Some(image) => img(image)
                .size_full()
                .rounded(self.mask.radius(self.side))
                .object_fit(if self.fit { ObjectFit::Contain } else { ObjectFit::Cover })
                .into_any_element(),
            None => div()
                .size_full()
                .rounded(self.mask.radius(self.side))
                .bg(self.missing_fill())
                .into_any_element(),
        });
        match label {
            Some(label) => labelled_image("artwork", label, face, cx),
            None => face,
        }
    }

    pub(crate) fn missing_fill(self) -> gpui::Rgba {
        self.theme.surfaces().missing_art
    }

    pub(crate) fn loading(self, label: SharedString, cx: &App) -> AnyElement {
        let radius = self.mask.radius(self.side);
        if !self.pulses_while_loading || cx.reduce_motion() {
            return self.face(None, Some(label), cx);
        }
        let side = f32::from(self.side);
        let radius = f32::from(radius);
        let bytes = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}"><rect width="{side}" height="{side}" rx="{radius}"/></svg>"#,
        );
        let tile = svg()
            .data(bytes.as_bytes())
            .size_full()
            .text_color(self.missing_fill())
            .with_timed_transformation(
                TimedTransformation::new(Duration::from_millis(1300))
                    .to(Transformation::alpha(0.45))
                    .with_alpha_easing(Easing::EaseInOut)
                    .alternate(),
            );
        labelled_image("artwork", label, self.frame(tile), cx)
    }

    pub(crate) fn frame(self, picture: impl IntoElement) -> AnyElement {
        let radius = self.mask.radius(self.side);
        let ring_gap = px(4.5);
        let ring_width = px(3.);
        let ring_outset = ring_gap + ring_width;
        div()
            .relative()
            .size(self.side)
            .flex_none()
            .rounded(radius)
            .when_some(self.shadow.filter(|_| !self.selected), |frame, shadow| {
                let (y, blur) = match shadow {
                    ArtworkShadow::Tile => (9., 14.),
                    ArtworkShadow::Bar => (4., 8.),
                };
                frame.shadow(vec![BoxShadow {
                    color: self.theme.color(GpuiThemeColor::SHADOW).into(),
                    offset: point(px(0.), px(y)),
                    blur_radius: px(blur),
                    spread_radius: px(0.),
                    inset: false,
                }])
            })
            .when(self.selected, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .inset(-ring_gap)
                        .rounded(radius + ring_gap)
                        .bg(self.theme.surfaces().background),
                )
            })
            .child(picture)
            .when(self.dimmed, |frame| {
                frame.child(
                    div().absolute().inset_0().rounded(radius).bg(self
                        .theme
                        .surfaces()
                        .background
                        .opacity(1. - ThemeOpacity::DIMMED)),
                )
            })
            .when(self.selected, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .inset(-ring_outset)
                        .rounded(radius + ring_outset)
                        .border(ring_width)
                        .border_color(self.theme.accent()),
                )
            })
            .into_any_element()
    }
}
