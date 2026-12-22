use bae_gpui_bae_kit::{strings::Strings, text};
use gpui::{
    canvas, div, fill, point, px, size, App, Bounds, InteractiveElement, IntoElement,
    ParentElement, Pixels, Rgba, SharedString, Styled, Window,
};
use qrcode::{Color, EcLevel, QrCode};

use crate::shot_elements::labelled_image;

/// The smallest a module is drawn, in points: the 360 points a version 20 code
/// (105 modules with its quiet zone) takes for a phone camera to resolve it
/// from 25 to 30 cm.
const MODULE_SIDE: f32 = 360. / 105.;
/// The margin the QR standard requires around a symbol, in modules.
const QUIET_ZONE: usize = 4;

const WHITE: Rgba = Rgba { r: 1., g: 1., b: 1., a: 1. };
const BLACK: Rgba = Rgba { r: 0., g: 0., b: 0., a: 1. };

/// A string drawn as a QR code for another device's camera: dark square modules
/// on white at the low error correction level, whose fewer and larger modules
/// a camera resolves from further away, inside its quiet zone, and as wide as
/// its modules need. A reader hears one image.
pub struct GpuiQrCode(pub SharedString);

/// A symbol's modules, row by row, without the quiet zone.
struct Modules {
    side: usize,
    dark: Vec<bool>,
}

impl GpuiQrCode {
    pub fn element(self, strings: &Strings, window: &mut Window, cx: &mut App) -> gpui::AnyElement {
        let payload = self.0;
        let modules = window.use_keyed_state(payload.clone(), cx, |_, _| encode(&payload));
        let Some(modules) = modules.read(cx).as_ref() else {
            return div().into_any_element();
        };
        let side = px((modules.side + 2 * QUIET_ZONE) as f32 * MODULE_SIDE);
        let count = modules.side;
        let dark = modules.dark.clone();
        let drawing =
            canvas(|_, _, _| (), move |bounds, (), window, _| paint(bounds, count, &dark, window))
                .size(side)
                .flex_none();
        let label = text!(strings, Localizable, "QR code").into_owned().into();
        div()
            .debug_selector(|| "qr-code".into())
            .flex_none()
            .child(labelled_image("qr-code", label, drawing, cx))
            .into_any_element()
    }
}

fn encode(payload: &str) -> Option<Modules> {
    match QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::L) {
        Ok(code) => Some(Modules {
            side: code.width(),
            dark: code.to_colors().into_iter().map(|color| color == Color::Dark).collect(),
        }),
        Err(error) => {
            tracing::error!("No QR symbol holds a {}-byte payload: {error}", payload.len());
            None
        }
    }
}

fn paint(bounds: Bounds<Pixels>, count: usize, dark: &[bool], window: &mut Window) {
    window.paint_quad(fill(bounds, WHITE));
    let scale = window.scale_factor();
    // Each edge lands on the device's pixel grid, so neighbors share it and the
    // modules stay sharp.
    let edge =
        |index: usize| px(((index + QUIET_ZONE) as f32 * MODULE_SIDE * scale).round() / scale);
    for (module, _) in dark.iter().enumerate().filter(|(_, dark)| **dark) {
        let (row, column) = (module / count, module % count);
        let (left, top) = (edge(column), edge(row));
        let module = Bounds::new(
            bounds.origin + point(left, top),
            size(edge(column + 1) - left, edge(row + 1) - top),
        );
        window.paint_quad(fill(module, BLACK));
    }
}
