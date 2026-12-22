use std::{sync::Arc, time::Instant};

use bae_gpui_bae_kit::{
    app_icon::app_icon,
    assets::LOGO_WORD,
    theme::{GpuiTheme, GpuiThemeColor},
};
use gpui::{
    canvas, div, img, point, prelude::FluentBuilder, px, radians, size, svg, AnyElement, App,
    Bounds, Corners, DevicePixels, ElementId, Global, ParentElement, Pixels, RenderImage, Rgba,
    Styled, SvgSize, Transformation, Window,
};

use crate::{logo_motion::LogoPose, shot_elements::labelled_image};

pub struct Logo {
    pub side: Pixels,
    pub bob: bool,
    pub glow: bool,
    pub theme: GpuiTheme,
}

struct LogoEpoch(Instant);

impl Global for LogoEpoch {}

struct LogoRaster {
    key: LogoRasterKey,
    sheep: Arc<RenderImage>,
    glow: Option<Arc<RenderImage>>,
}

#[derive(Clone, Copy, PartialEq)]
struct LogoRasterKey {
    sheep: DevicePixels,
    glow: Option<(DevicePixels, GpuiTheme)>,
}

impl LogoRaster {
    fn new(key: LogoRasterKey, cx: &App) -> Self {
        Self {
            key,
            sheep: app_icon(key.sheep, cx),
            glow: key.glow.map(|(pixels, theme)| rasterize_glow(pixels, theme, cx)),
        }
    }
}

const SHEEP_ASPECT: f32 = 545. / 584.;
const GLOW_WIDTH: f32 = 2.6;
const GLOW_CENTRE: f32 = 0.65;
const POOL_CENTRE: f32 = 0.90;

impl Logo {
    pub fn word_width(side: Pixels) -> Pixels {
        px((f32::from(side) * 0.52).round())
    }

    pub fn element(self, id: ElementId, window: &mut Window, cx: &mut App) -> AnyElement {
        let Logo { side, bob, glow, theme } = self;
        let sheep_height = side * SHEEP_ASPECT;
        let word_width = Self::word_width(side);
        let word_height = px((f32::from(word_width) * (736. / 1556.)).round());
        let gap = px((f32::from(side) * 0.06).round());
        let scale = window.scale_factor();
        let device_pixels =
            |side: Pixels| DevicePixels::from((f32::from(side) * scale).round() as i32);
        let glow_side = side * GLOW_WIDTH;
        let key = LogoRasterKey {
            sheep: device_pixels(side),
            glow: glow.then(|| (device_pixels(glow_side), theme)),
        };
        let cache = window.use_keyed_state(id, cx, |_, cx| LogoRaster::new(key, cx));
        if cache.read(cx).key != key {
            cache.update(cx, |raster, cx| {
                *raster = LogoRaster::new(key, cx);
            });
        }
        let image = cache.read(cx).sheep.clone();
        let glow_drawing = cache.read(cx).glow.clone().map(|image| {
            img(image)
                .absolute()
                .left((side - glow_side) / 2.)
                .top(sheep_height * GLOW_CENTRE - glow_side / 2.)
                .size(glow_side)
        });
        let now = cx.background_executor().now();
        let animate = bob && !cx.reduce_motion();
        let elapsed = if animate {
            if !cx.has_global::<LogoEpoch>() {
                cx.set_global(LogoEpoch(now));
            }
            Some((now - cx.global::<LogoEpoch>().0).as_secs_f64())
        } else {
            None
        };
        let sheep = LogoPose::at(elapsed, sheep_height, 0.04, 0.);
        let word = LogoPose::at(elapsed, word_height, 0.15, 2.);
        let sheep_drawing = canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let visible = bounds.intersect(&window.content_mask().bounds);
                if !visible.is_empty() {
                    if animate {
                        window.request_animation_frame();
                    }
                    let bounds =
                        Bounds::new(bounds.origin + point(px(0.), sheep.rise), bounds.size);
                    window
                        .paint_image(bounds, bounds, Corners::default(), image, 0, false)
                        .expect("the bundled logo paints");
                }
            },
        )
        .w(side)
        .h(sheep_height);
        let word_drawing = |edge: bool| {
            let color = if edge {
                GpuiThemeColor::LOGO_WORD_EDGE
            } else if glow {
                GpuiThemeColor::LOGO_WORD
            } else {
                GpuiThemeColor::TEXT_PRIMARY
            };
            let offset = if edge { px(1.) } else { px(0.) };
            svg()
                .data(LOGO_WORD)
                .w(word_width)
                .h(word_height)
                .text_color(theme.color(color))
                .with_transformation(
                    Transformation::translate(point(offset, word.rise + offset))
                        .with_rotation(radians(word.radians)),
                )
        };
        let mark = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(gap)
            .child(div().relative().children(glow_drawing).child(sheep_drawing))
            .child(
                div()
                    .relative()
                    .w(word_width)
                    .h(word_height)
                    .when(glow, |word| {
                        word.child(div().absolute().inset_0().child(word_drawing(true)))
                    })
                    .child(word_drawing(false)),
            );
        labelled_image("logo", "bae".into(), mark, cx)
    }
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
