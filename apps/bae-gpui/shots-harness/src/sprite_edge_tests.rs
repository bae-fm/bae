//! What the renderer draws along the edges of a sprite that it samples from an atlas.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit_views::shot_elements::shot_root;
use gpui::{
    black, canvas, div, point, px, rgb, size, App, AppContext, Bounds, Context, Corners,
    IntoElement, ParentElement, Pixels, Point, Render, RenderImage, Styled, TransformationMatrix,
    Window,
};
use image::RgbaImage;

use crate::{component_settle, BaeShotLook, BoardSize, ShotRenderer};

/// Draws on a canvas, given the canvas's top left corner.
type Paint = dyn Fn(Point<Pixels>, &mut Window, &mut App);

/// A white window that its `Paint` draws on.
struct Painted(Rc<Paint>);

impl Render for Painted {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let paint = self.0.clone();
        let canvas =
            canvas(|_, _, _| (), move |bounds, (), window, cx| paint(bounds.origin, window, cx));
        shot_root(div().size_full().bg(rgb(0xffffff)).child(canvas.size_full()), cx)
    }
}

/// The pixels of a frame that `paint` draws at two device pixels a point.
fn painted(paint: impl Fn(Point<Pixels>, &mut Window, &mut App) + 'static) -> RgbaImage {
    ShotRenderer::new()
        .unwrap()
        .capture(
            "gpui.sprite-edges",
            BoardSize { width: 70., height: 40. },
            BaeShotLook::COMPONENT,
            |_, cx| cx.new(|_| Painted(Rc::new(paint))),
            component_settle,
        )
        .unwrap()
        .pixels
}

/// Each pixel on the edges of the square of `side` device pixels at (`x`, `y`) has `colour`.
fn assert_edges(frame: &RgbaImage, x: u32, y: u32, side: u32, colour: [u8; 4]) {
    for along in 0..side {
        for (column, row) in [(along, 0), (along, side - 1), (0, along), (side - 1, along)] {
            assert_eq!(
                frame.get_pixel(x + column, y + row).0,
                colour,
                "pixel ({column}, {row}) of the square at ({x}, {y})",
            );
        }
    }
}

#[test]
fn an_upscaled_picture_shows_its_own_colour_to_its_edges() {
    // GPUI takes a picture's bytes as BGRA.
    let pictures = [[10, 50, 230, 255], [40, 160, 20, 255]].map(|bgra| {
        let pixels = RgbaImage::from_pixel(4, 4, image::Rgba(bgra));
        Arc::new(RenderImage::new([image::Frame::new(pixels)]))
    });
    // Each 4 by 4 picture fills 40 by 40 device pixels, and the atlas packs the two side by side.
    let frame = painted(move |origin, window, _| {
        for (picture, left) in pictures.iter().zip([px(10.), px(40.)]) {
            let square = Bounds::new(origin + point(left, px(10.)), size(px(20.), px(20.)));
            window
                .paint_image(square, square, Corners::default(), picture.clone(), 0, false)
                .unwrap();
        }
    });
    assert_edges(&frame, 20, 20, 40, [230, 50, 10, 255]);
    assert_edges(&frame, 80, 20, 40, [20, 160, 40, 255]);
}

/// The atlas has an SVG at twice the size it is drawn, so a shift by a fraction of a device pixel
/// puts the samples of an edge row within half a texel of the next tile.
#[test]
fn a_shifted_svg_shows_its_own_colour_to_its_edges() {
    const SQUARE: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20">
        <rect width="20" height="20"/>
    </svg>"#;
    let frame = painted(|origin, window, cx| {
        let square = Bounds::new(origin + point(px(10.), px(10.)), size(px(20.), px(20.)));
        let shift = TransformationMatrix::unit()
            .translate(point(px(-0.2), px(-0.2)).scale(window.scale_factor()));
        window.paint_svg(square, "square".into(), Some(SQUARE), shift, black(), cx).unwrap();
    });
    assert_edges(&frame, 20, 20, 40, [0, 0, 0, 255]);
}
