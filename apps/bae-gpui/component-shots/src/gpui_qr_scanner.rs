use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_services::scanner_camera::{CameraFailure, CameraFrame};
use bae_gpui_settings_window::{GpuiQrScanner, QrScannerState};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, AppContext, IntoElement, ParentElement, Styled, Window};
use image::RgbImage;

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.qr-scanner.starting", |window, cx| {
        scanner("starting", || QrScannerState::Starting, window, cx)
    }),
    component("gpui.component.qr-scanner.camera-access-off", |window, cx| {
        scanner("denied", || QrScannerState::Failed(CameraFailure::AccessOff), window, cx)
    }),
    component("gpui.component.qr-scanner.no-camera", |window, cx| {
        scanner("unavailable", || QrScannerState::Failed(CameraFailure::Unavailable), window, cx)
    }),
    component("gpui.component.qr-scanner.no-media-feature-pack", |window, cx| {
        let missing = || QrScannerState::Failed(CameraFailure::NoMediaFoundation);
        scanner("no-media-feature-pack", missing, window, cx)
    }),
    component("gpui.component.qr-scanner.camera", |window, cx| {
        // A dark picture, as the board's camera view is.
        let dark = || QrScannerState::Camera(CameraFrame::new(RgbImage::new(64, 36)));
        scanner("camera", dark, window, cx)
    }),
];

fn scanner(
    key: &'static str,
    state: fn() -> QrScannerState,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = GpuiWindowTheme::fixed(look.theme(), cx);
    let strings = cx.new(|_| look.strings());
    let scanner = window.use_keyed_state(key, cx, |window, cx| {
        GpuiQrScanner::new(state(), theme, strings, window, cx)
    });
    preview(div().w(px(360.)).child(scanner).into_any_element())
}
