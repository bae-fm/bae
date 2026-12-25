use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeOpacity, ThemeRadius},
    BridgePictureFit, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{css_shadow, rounded, shot_elements::labelled_image, MotionSettings};
use gpui::{
    div, fill, img, prelude::FluentBuilder, px, svg, AnyElement, App, Bounds, BoxShadow, Corners,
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
    /// A radius for each corner, as a cell of a picture made of four has.
    Corners(Corners<Pixels>),
}

impl ArtworkMask {
    /// The radius of each corner of a picture `side` wide.
    pub fn corners(self, side: Pixels) -> Corners<Pixels> {
        match self {
            Self::Rounded(radius) => Corners::all(radius),
            Self::Round => Corners::all(side / 2.),
            Self::Corners(corners) => corners,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ArtworkShadow {
    Tile,
    Bar,
    /// The cover on the open album's panel.
    Panel,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Artwork {
    pub side: Pixels,
    /// The frame is a square as wide as its container, and `side` is the side
    /// the picture decodes at.
    pub fills_width: bool,
    /// The picture keeps its own shape, `side` tall and at most this wide, and a wider one is
    /// shorter. It decodes at twice `side`. Until it arrives its frame is the square.
    pub own_shape: Option<Pixels>,
    pub mask: ArtworkMask,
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
            own_shape: None,
            mask: ArtworkMask::Rounded(ThemeRadius::COVER),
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
        let face = match image {
            Some(image) => match self.own_shape {
                Some(max_width) => self.shaped(image, max_width),
                None => self.frame(
                    img(image)
                        .size_full()
                        .map(|image| rounded(image, self.mask.corners(self.side)))
                        .object_fit(ObjectFit::Cover),
                ),
            },
            None => self.frame(
                div()
                    .size_full()
                    .map(|tile| rounded(tile, self.mask.corners(self.side)))
                    .bg(self.missing_fill()),
            ),
        };
        match label {
            Some(label) => labelled_image("artwork", label, face, cx),
            None => face,
        }
    }

    /// The side the picture is asked for at.
    pub fn decode_side(self) -> Pixels {
        match self.own_shape {
            // Twice the height, so that a wide picture is decoded sharp across its width.
            Some(_) => self.side * 2.,
            None => self.side,
        }
    }

    /// How the picture is shown in the frame: a picture in its own shape is drawn whole,
    /// and a square frame crops it.
    pub fn picture_fit(self) -> BridgePictureFit {
        match self.own_shape {
            Some(_) => BridgePictureFit::Contain,
            None => BridgePictureFit::Cover,
        }
    }

    /// The width of `image` over its height.
    pub fn shape(image: &RenderImage) -> f32 {
        let size = image.size(0);
        size.width.0 as f32 / size.height.0 as f32
    }

    /// The width of a picture `shape` times as wide as it is tall, drawn in its own shape:
    /// `side` tall unless that makes it wider than `max_width`.
    pub fn shaped_width(self, shape: f32, max_width: Pixels) -> Pixels {
        (self.side * shape).min(max_width)
    }

    /// `image` in its own shape, `side` tall unless that makes it wider than `max_width`.
    fn shaped(self, image: Arc<RenderImage>, max_width: Pixels) -> AnyElement {
        let ratio = Self::shape(&image);
        let width = self.shaped_width(ratio, max_width);
        img(image)
            .flex_none()
            .w(width)
            .h(width / ratio)
            .map(|image| rounded(image, self.mask.corners(self.side)))
            .object_fit(ObjectFit::Contain)
            .into_any_element()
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
        let corners = self.mask.corners(self.side);
        if let Some(shadow) = self.drop_shadow() {
            window.paint_drop_shadows(bounds, corners, &[shadow]);
        }
        if self.selected {
            let ring_outset = RING_GAP + RING_WIDTH;
            window.paint_quad(
                fill(bounds.dilate(ring_outset), self.theme.accent())
                    .corner_radii(corners.map(|radius| *radius + ring_outset)),
            );
            window.paint_quad(
                fill(bounds.dilate(RING_GAP), self.theme.surfaces().background)
                    .corner_radii(corners.map(|radius| *radius + RING_GAP)),
            );
        }
        if let Some(image) = image {
            let image_bounds = ObjectFit::Cover.get_bounds(bounds, image.size(0));
            window.paint_image(bounds, image_bounds, corners, image.clone(), 0, false)?;
        } else {
            window.paint_quad(fill(bounds, self.missing_fill()).corner_radii(corners));
        }
        if self.dimmed {
            window.paint_quad(fill(bounds, self.dim_fill()).corner_radii(corners));
        }
        Ok(())
    }

    fn drop_shadow(self) -> Option<BoxShadow> {
        let (y, blur) = match self.shadow.filter(|_| !self.selected)? {
            ArtworkShadow::Tile => (9., 14.),
            ArtworkShadow::Bar => (4., 8.),
            ArtworkShadow::Panel => (12., 20.),
        };
        Some(css_shadow(self.theme.color(GpuiThemeColor::SHADOW), px(y), px(blur), px(0.)))
    }

    fn dim_fill(self) -> gpui::Rgba {
        self.theme.surfaces().background.opacity(1. - ThemeOpacity::DIMMED)
    }

    pub(crate) fn loading(
        self,
        label: Option<SharedString>,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        if !self.pulses_while_loading
            || cx.reduce_motion()
            || MotionSettings::for_window(window, cx).is_fixed()
        {
            return self.face(None, label, cx);
        }
        let side = f32::from(self.side);
        let corners = self.mask.corners(self.side);
        let [top_left, top_right, bottom_right, bottom_left] =
            [corners.top_left, corners.top_right, corners.bottom_right, corners.bottom_left]
                .map(f32::from);
        // The tile's outline, clockwise, with an arc at each corner.
        let outline = format!(
            "M{top_left},0 H{} A{top_right},{top_right} 0 0 1 {side},{top_right} V{} \
             A{bottom_right},{bottom_right} 0 0 1 {},{side} H{bottom_left} \
             A{bottom_left},{bottom_left} 0 0 1 0,{} V{top_left} \
             A{top_left},{top_left} 0 0 1 {top_left},0 Z",
            side - top_right,
            side - bottom_right,
            side - bottom_right,
            side - bottom_left,
        );
        let bytes = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {side} {side}"><path d="{outline}"/></svg>"#,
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
        let corners = self.mask.corners(self.side);
        let ring_outset = RING_GAP + RING_WIDTH;
        div()
            .relative()
            .map(|frame| match self.fills_width {
                true => frame.w_full().aspect_square(),
                false => frame.size(self.side),
            })
            .flex_none()
            .map(|frame| rounded(frame, corners))
            .when_some(self.drop_shadow(), |frame, shadow| frame.shadow(vec![shadow]))
            .when(self.selected, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .inset(-RING_GAP)
                        .map(|ring| rounded(ring, corners.map(|radius| *radius + RING_GAP)))
                        .bg(self.theme.surfaces().background),
                )
            })
            .child(picture)
            .when(self.dimmed, |frame| {
                frame.child(rounded(div().absolute().inset_0(), corners).bg(self.dim_fill()))
            })
            .when(self.selected, |frame| {
                frame.child(
                    div()
                        .absolute()
                        .inset(-ring_outset)
                        .map(|ring| rounded(ring, corners.map(|radius| *radius + ring_outset)))
                        .border(RING_WIDTH)
                        .border_color(self.theme.accent()),
                )
            })
            .into_any_element()
    }
}
