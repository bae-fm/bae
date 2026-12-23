use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeOpacity, ThemeRadius},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::shot_elements::labelled_image;
use gpui::{
    div, fill, img, point, prelude::FluentBuilder, px, svg, AnyElement, App, Bounds, BoxShadow,
    Easing, ElementId, IntoElement, ObjectFit, ParentElement, Pixels, RenderImage, SharedString,
    Styled, StyledImage, TimedTransformation, Transformation, Window,
};

use crate::artwork_picture::{ArtworkPicture, PictureSlot};

const RING_GAP: Pixels = px(4.5);
const RING_WIDTH: Pixels = px(3.);

/// What a picture says while it loads and after its load fails.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct LoadWords {
    pub(crate) loading: SharedString,
    pub(crate) retry: SharedString,
    pub(crate) retry_help: SharedString,
}

impl LoadWords {
    pub(crate) fn new(strings: &Strings) -> Self {
        Self {
            loading: text!(strings, Localizable, "Fetching pictures…").into(),
            retry: text!(strings, Localizable, "Try loading the image again").into(),
            retry_help: text!(
                strings,
                Localizable,
                "Could not load the image. Click to try again."
            )
            .into(),
        }
    }
}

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
    /// The frame is a square as wide as its container, and `side` is the side
    /// the picture decodes at.
    pub fills_width: bool,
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
            fills_width: false,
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
        images: &ImageStore<H>,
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
                words: LoadWords::new(strings),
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
        images: &ImageStore<H>,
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

    /// Draw artwork inside a custom element at its prepaint bounds.
    pub fn paint(
        self,
        bounds: Bounds<Pixels>,
        image: Option<&Arc<RenderImage>>,
        window: &mut Window,
    ) -> gpui::Result<()> {
        let radius = self.mask.radius(self.side);
        if let Some(shadow) = self.drop_shadow() {
            window.paint_drop_shadows(bounds, radius.into(), &[shadow]);
        }
        if self.selected {
            let ring_outset = RING_GAP + RING_WIDTH;
            window.paint_quad(
                fill(bounds.dilate(ring_outset), self.theme.accent())
                    .corner_radii(radius + ring_outset),
            );
            window.paint_quad(
                fill(bounds.dilate(RING_GAP), self.theme.surfaces().background)
                    .corner_radii(radius + RING_GAP),
            );
        }
        if let Some(image) = image {
            let fit = if self.fit { ObjectFit::Contain } else { ObjectFit::Cover };
            let image_bounds = fit.get_bounds(bounds, image.size(0));
            window.paint_image(bounds, image_bounds, radius.into(), image.clone(), 0, false)?;
        } else {
            window.paint_quad(fill(bounds, self.missing_fill()).corner_radii(radius));
        }
        if self.dimmed {
            window.paint_quad(fill(bounds, self.dim_fill()).corner_radii(radius));
        }
        Ok(())
    }

    fn drop_shadow(self) -> Option<BoxShadow> {
        let (y, blur) = match self.shadow.filter(|_| !self.selected)? {
            ArtworkShadow::Tile => (9., 14.),
            ArtworkShadow::Bar => (4., 8.),
        };
        Some(BoxShadow {
            color: self.theme.color(GpuiThemeColor::SHADOW).into(),
            offset: point(px(0.), px(y)),
            blur_radius: px(blur),
            spread_radius: px(0.),
            inset: false,
        })
    }

    fn dim_fill(self) -> gpui::Rgba {
        self.theme.surfaces().background.opacity(1. - ThemeOpacity::DIMMED)
    }

    pub(crate) fn loading(self, label: Option<SharedString>, cx: &App) -> AnyElement {
        let radius = self.mask.radius(self.side);
        if !self.pulses_while_loading || cx.reduce_motion() {
            return self.face(None, label, cx);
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
        match label {
            Some(label) => labelled_image("artwork", label, self.frame(tile), cx),
            None => self.frame(tile),
        }
    }

    pub(crate) fn frame(self, picture: impl IntoElement) -> AnyElement {
        let radius = self.mask.radius(self.side);
        let ring_outset = RING_GAP + RING_WIDTH;
        div()
            .relative()
            .map(|frame| match self.fills_width {
                true => frame.w_full().aspect_square(),
                false => frame.size(self.side),
            })
            .flex_none()
            .rounded(radius)
            .when_some(self.drop_shadow(), |frame, shadow| frame.shadow(vec![shadow]))
            .when(self.selected, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .inset(-RING_GAP)
                        .rounded(radius + RING_GAP)
                        .bg(self.theme.surfaces().background),
                )
            })
            .child(picture)
            .when(self.dimmed, |frame| {
                frame.child(div().absolute().inset_0().rounded(radius).bg(self.dim_fill()))
            })
            .when(self.selected, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .inset(-ring_outset)
                        .rounded(radius + ring_outset)
                        .border(RING_WIDTH)
                        .border_color(self.theme.accent()),
                )
            })
            .into_any_element()
    }
}
