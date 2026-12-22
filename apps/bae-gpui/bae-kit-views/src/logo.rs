use std::{sync::Arc, time::Instant};

use bae_gpui_bae_kit::{
    app_icon::app_icon,
    assets::LOGO_WORD,
    theme::{GpuiTheme, GpuiThemeColor},
};
use gpui::{
    canvas, div, point, prelude::FluentBuilder, px, radians, size, svg, AnyElement, App, Bounds,
    Corners, DevicePixels, ElementId, Global, ParentElement, Pixels, RenderImage, Styled,
    Transformation, Window,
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
    side: DevicePixels,
    image: Arc<RenderImage>,
}

impl Logo {
    pub fn word_width(side: Pixels) -> Pixels {
        px((f32::from(side) * 0.52).round())
    }

    pub fn element(self, id: ElementId, window: &mut Window, cx: &mut App) -> AnyElement {
        let Logo { side, bob, glow, theme } = self;
        let sheep_height = side * (545. / 584.);
        let word_width = Self::word_width(side);
        let word_height = px((f32::from(word_width) * (736. / 1556.)).round());
        let gap = px((f32::from(side) * 0.06).round());
        let scale = window.scale_factor();
        let pixels = DevicePixels::from((f32::from(side) * scale).round() as i32);
        let cache = window.use_keyed_state(id, cx, |_, cx| LogoRaster {
            side: pixels,
            image: app_icon(pixels, cx),
        });
        if cache.read(cx).side != pixels {
            cache.update(cx, |raster, cx| {
                *raster = LogoRaster { side: pixels, image: app_icon(pixels, cx) };
            });
        }
        let image = cache.read(cx).image.clone();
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
            .child(
                div()
                    .relative()
                    .when(glow, |sheep| sheep.child(logo_glow(side, sheep_height, theme)))
                    .child(sheep_drawing),
            )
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

fn logo_glow(side: Pixels, height: Pixels, theme: GpuiTheme) -> impl gpui::IntoElement {
    let glow_side = side * 2.6;
    let pool = size(side * 1.25, height * 0.34);
    let glow_mask = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100"><defs><radialGradient id="halo"><stop stop-opacity="1"/><stop offset=".3" stop-opacity=".69"/><stop offset=".55" stop-opacity=".38"/><stop offset=".8" stop-opacity=".13"/><stop offset="1" stop-opacity="0"/></radialGradient></defs><rect width="100" height="100" fill="url(#halo)"/></svg>"#;
    let pool_mask = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 150 40" preserveAspectRatio="none"><defs><radialGradient id="pool"><stop stop-opacity="1"/><stop offset="1" stop-opacity="0"/></radialGradient></defs><rect width="150" height="40" fill="url(#pool)"/></svg>"#;
    div()
        .absolute()
        .inset_0()
        .child(
            svg()
                .absolute()
                .left((side - glow_side) / 2.)
                .top(height * 0.65 - glow_side / 2.)
                .size(glow_side)
                .data(glow_mask)
                .text_color(theme.color(GpuiThemeColor::LOGO_GLOW_CENTRE)),
        )
        .child(
            svg()
                .absolute()
                .left((side - pool.width) / 2.)
                .top(height * 0.90 - pool.height / 2.)
                .w(pool.width)
                .h(pool.height)
                .data(pool_mask)
                .text_color(theme.color(GpuiThemeColor::LOGO_POOL_CENTRE)),
        )
}
