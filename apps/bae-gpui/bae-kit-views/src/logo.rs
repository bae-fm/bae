use std::{sync::Arc, time::Instant};

use bae_gpui_bae_kit::{
    app_icon::app_icon,
    assets::LOGO_WORD,
    theme::{GpuiTheme, GpuiThemeColor},
};
use gpui::{
    canvas, point, px, radians, size, AnyElement, App, Bounds, Corners, DevicePixels, ElementId,
    Global, ObjectFit, Pixels, RenderImage, Rgba, SharedString, Size, Styled, SvgSize,
    TransformationMatrix, Window,
};

use crate::{logo_motion::LogoPose, shot_elements::labelled_image, MotionSettings};

pub struct Logo {
    pub side: Pixels,
    pub bob: bool,
    pub glow: bool,
    pub theme: GpuiTheme,
}

/// Where a logo paints its sheep and its word at one moment.
pub struct LogoPieces {
    /// The sheep's box while it holds still.
    pub sheep_rest: Bounds<Pixels>,
    /// The sheep's box, as far up as it has risen.
    pub sheep: Bounds<Pixels>,
    /// The box of the word's drawing before `word_transformation`.
    pub word: Bounds<Pixels>,
    /// Raises and tilts the word's drawing, in device pixels.
    pub word_transformation: TransformationMatrix,
}

struct LogoEpoch(Instant);

impl Global for LogoEpoch {}

struct LogoRaster {
    key: LogoRasterKey,
    sheep: Arc<RenderImage>,
    word: WordMask,
    glow: Option<Arc<RenderImage>>,
}

#[derive(Clone, Copy, PartialEq)]
struct LogoRasterKey {
    sheep: DevicePixels,
    word: Size<Pixels>,
    glow: Option<(DevicePixels, GpuiTheme)>,
}

impl LogoRaster {
    fn new(key: LogoRasterKey, cx: &App) -> Self {
        Self {
            key,
            sheep: app_icon(key.sheep, cx),
            word: WordMask::new(key.word),
            glow: key.glow.map(|(pixels, theme)| rasterize_glow(pixels, theme, cx)),
        }
    }
}

#[derive(Clone)]
struct WordMask {
    path: SharedString,
    svg: SharedString,
}

impl WordMask {
    fn new(size: Size<Pixels>) -> Self {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let word = std::str::from_utf8(LOGO_WORD).expect("the bundled word is UTF-8");
        Self {
            path: format!("logo-word-{width}-{height}").into(),
            // The word keeps its aspect ratio inside the whole pixels of this size.
            svg: format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}">{word}</svg>"#
            )
            .into(),
        }
    }
}

const SHEEP_ASPECT: f32 = 545. / 584.;
/// The width and height of the word's drawing, its SVG's view box.
const WORD_VIEW_BOX: Size<DevicePixels> =
    Size { width: DevicePixels(1556), height: DevicePixels(736) };
const GLOW_WIDTH: f32 = 2.6;
const GLOW_CENTRE: f32 = 0.65;
const POOL_CENTRE: f32 = 0.90;

impl Logo {
    pub fn word_width(side: Pixels) -> Pixels {
        px((f32::from(side) * 0.52).round())
    }

    /// The box the logo takes: its sheep over its word.
    pub fn size(side: Pixels) -> Size<Pixels> {
        let drawn_shape = WORD_VIEW_BOX.height.0 as f32 / WORD_VIEW_BOX.width.0 as f32;
        let word_height = px((f32::from(Self::word_width(side)) * drawn_shape).round());
        let gap = px((f32::from(side) * 0.06).round());
        size(side, side * SHEEP_ASPECT + gap + word_height)
    }

    /// The pieces of a logo `side` wide with its box at `bounds`, `elapsed` seconds into its
    /// motion, or at rest with no time.
    pub fn pieces(
        bounds: Bounds<Pixels>,
        side: Pixels,
        elapsed: Option<f64>,
        window: &Window,
    ) -> LogoPieces {
        let sheep_height = side * SHEEP_ASPECT;
        let word_width = Self::word_width(side);
        let gap = px((f32::from(side) * 0.06).round());
        let word_height = Self::size(side).height - sheep_height - gap;
        let sheep_rest = Bounds::new(bounds.origin, size(side, sheep_height));
        let rise = LogoPose::rise_at(elapsed, sheep_height, 0.04, 0.);
        let word = fitted_word(
            Bounds::new(
                bounds.origin + point((side - word_width) / 2., sheep_height + gap),
                size(word_width, word_height),
            ),
            window,
        );
        let pose = LogoPose::at(elapsed, word_height, 0.15, 2.);
        LogoPieces {
            sheep_rest,
            sheep: Bounds::new(sheep_rest.origin + point(px(0.), rise), sheep_rest.size),
            word,
            word_transformation: centre_transform(word, pose, window.scale_factor()),
        }
    }

    /// The logo in a box of its own, which the view that holds it draws.
    pub fn element(self, id: ElementId, cx: &App) -> AnyElement {
        let box_size = Self::size(self.side);
        let mark =
            canvas(|_, _, _| (), move |bounds, (), window, cx| self.paint(id, bounds, window, cx))
                .w(box_size.width)
                .h(box_size.height)
                .flex_none();
        labelled_image("logo", "bae".into(), mark, cx)
    }

    /// Paint the logo with its box at `bounds`, and its glow around it. While it moves, ask for
    /// the next frame, which draws the current view again.
    pub fn paint(self, id: ElementId, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
        let Logo { side, bob, glow, theme } = self;
        let animate =
            bob && !cx.reduce_motion() && !MotionSettings::for_window(window, cx).is_fixed();
        let epoch = animate.then(|| {
            if !cx.has_global::<LogoEpoch>() {
                cx.set_global(LogoEpoch(cx.background_executor().now()));
            }
            cx.global::<LogoEpoch>().0
        });
        let elapsed = epoch.map(|epoch| (cx.background_executor().now() - epoch).as_secs_f64());
        let pieces = Self::pieces(bounds, side, elapsed, window);
        let scale = window.scale_factor();
        let device_pixels =
            |side: Pixels| DevicePixels::from((f32::from(side) * scale).round() as i32);
        let glow_side = side * GLOW_WIDTH;
        let word = pieces.word;
        let key = LogoRasterKey {
            sheep: device_pixels(side),
            word: word.size,
            glow: glow.then(|| (device_pixels(glow_side), theme)),
        };
        let cache = window.use_keyed_state(id, cx, |_, cx| LogoRaster::new(key, cx));
        if cache.read(cx).key != key {
            cache.update(cx, |raster, cx| {
                *raster = LogoRaster::new(key, cx);
            });
        }
        let image = cache.read(cx).sheep.clone();
        let word_mask = cache.read(cx).word.clone();
        if let Some(glow_image) = cache.read(cx).glow.clone() {
            let sheep_height = pieces.sheep_rest.size.height;
            let origin = bounds.origin
                + point((side - glow_side) / 2., sheep_height * GLOW_CENTRE - glow_side / 2.);
            let glow_bounds = Bounds::new(origin, size(glow_side, glow_side));
            window
                .paint_image(glow_bounds, glow_bounds, Corners::default(), glow_image, 0, false)
                .expect("the bundled logo's glow paints");
        }
        let word_color = if glow {
            theme.color(GpuiThemeColor::LOGO_WORD)
        } else {
            theme.color(GpuiThemeColor::TEXT_PRIMARY)
        };
        let clip = window.content_mask().bounds;
        let sheep_visible = !pieces.sheep_rest.intersect(&clip).is_empty();
        let word_visible = !word.intersect(&clip).is_empty();
        if animate && (sheep_visible || word_visible) {
            window.request_animation_frame();
        }
        if sheep_visible {
            let sheep = pieces.sheep;
            window
                .paint_image(sheep, sheep, Corners::default(), image, 0, false)
                .expect("the bundled logo paints");
        }
        if word_visible {
            let transformation = pieces.word_transformation;
            if glow {
                let edge = TransformationMatrix::unit()
                    .translate(point(px(1.), px(1.)).scale(scale))
                    .compose(transformation);
                window
                    .paint_svg(
                        word,
                        word_mask.path.clone(),
                        Some(word_mask.svg.as_bytes()),
                        edge,
                        theme.color(GpuiThemeColor::LOGO_WORD_EDGE).into(),
                        cx,
                    )
                    .expect("the bundled word edge paints");
            }
            window
                .paint_svg(
                    word,
                    word_mask.path.clone(),
                    Some(word_mask.svg.as_bytes()),
                    transformation,
                    word_color.into(),
                    cx,
                )
                .expect("the bundled word paints");
        }
    }
}

/// Where the word's drawing fills `slot`: the largest rectangle of the drawing's shape, centred,
/// and a whole number of device pixels wide and high, as the board's browser draws it.
fn fitted_word(slot: Bounds<Pixels>, window: &Window) -> Bounds<Pixels> {
    let exact = ObjectFit::Contain.get_bounds(slot, WORD_VIEW_BOX);
    Bounds::new(exact.origin, exact.size.map(|side| window.pixel_snap(side)))
}

fn centre_transform(bounds: Bounds<Pixels>, pose: LogoPose, scale: f32) -> TransformationMatrix {
    let centre = bounds.center();
    TransformationMatrix::unit()
        .translate((centre + point(px(0.), pose.rise)).scale(scale))
        .rotate(radians(pose.radians))
        .translate((point(px(0.), px(0.)) - centre).scale(scale))
}

fn rasterize_glow(pixels: DevicePixels, theme: GpuiTheme, cx: &App) -> Arc<RenderImage> {
    let color = |role| theme.color(role);
    let outer = color(GpuiThemeColor::LOGO_GLOW_OUTER);
    let pool_middle = color(GpuiThemeColor::LOGO_POOL_MIDDLE);
    let centre = GLOW_WIDTH / 2.;
    let pool_y = centre + SHEEP_ASPECT * (POOL_CENTRE - GLOW_CENTRE);
    let pool_rx = 1.25 / 2.;
    let pool_ry = SHEEP_ASPECT * 0.34 / 2.;
    let pool_reach = 50. * 2.0_f32.sqrt();
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {GLOW_WIDTH} {GLOW_WIDTH}">
            <defs>
                <radialGradient id="halo">{}{}{}{}{}</radialGradient>
                <radialGradient id="pool" r="{pool_reach}%">{}{}{}</radialGradient>
            </defs>
            <circle cx="{centre}" cy="{centre}" r="{centre}" fill="url(#halo)"/>
            <ellipse cx="{centre}" cy="{pool_y}" rx="{pool_rx}" ry="{pool_ry}" fill="url(#pool)"/>
        </svg>"#,
        gradient_stop(0, color(GpuiThemeColor::LOGO_GLOW_CENTRE)),
        gradient_stop(30, color(GpuiThemeColor::LOGO_GLOW_INNER)),
        gradient_stop(55, color(GpuiThemeColor::LOGO_GLOW_MIDDLE)),
        gradient_stop(80, outer),
        gradient_stop(100, outer.alpha(0.)),
        gradient_stop(0, color(GpuiThemeColor::LOGO_POOL_CENTRE)),
        gradient_stop(50, pool_middle),
        gradient_stop(72, pool_middle.alpha(0.)),
    );
    let renderer = cx.svg_renderer();
    let svg = renderer.parse_svg(svg.as_bytes()).expect("the logo glow is valid SVG");
    renderer
        .render_parsed(&svg, SvgSize::ExactSize(size(pixels, pixels)))
        .expect("the logo glow renders")
}

fn gradient_stop(offset: u8, color: Rgba) -> String {
    let rgb = u32::from(color) >> 8;
    let alpha = color.a;
    format!(r##"<stop offset="{offset}%" stop-color="#{rgb:06x}" stop-opacity="{alpha}"/>"##)
}
