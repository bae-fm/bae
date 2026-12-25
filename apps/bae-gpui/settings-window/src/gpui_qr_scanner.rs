use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    shot_elements::{labelled_image, shown_text},
    view_work_counter::ViewWorkCounter,
    GpuiSpinner,
};
use bae_gpui_services::scanner_camera::{CameraFailure, CameraFrame};
use gpui::{
    div, img, px, Context, Entity, ImageSource, IntoElement, ObjectFit, ParentElement, Pixels,
    Render, Styled, StyledImage, Subscription, Window,
};

pub(crate) const HEIGHT: Pixels = px(300.);

/// What the scanner shows: the camera's picture, or why there is none.
pub enum QrScannerState {
    Starting,
    Failed(CameraFailure),
    Camera(CameraFrame),
}

/// The camera's picture for one scan. A new picture draws this view alone.
pub struct GpuiQrScanner {
    state: QrScannerState,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    _changes: [Subscription; 2],
}

impl GpuiQrScanner {
    pub fn new(
        state: QrScannerState,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let changes = [
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe(&strings, |_, _, cx| cx.notify()),
        ];
        // The window keeps each picture it painted until it is told to drop it.
        cx.on_release_in(window, |scanner, window, cx| scanner.drop_picture(window, cx)).detach();
        Self { state, theme, strings, _changes: changes }
    }

    pub fn state(&self) -> &QrScannerState {
        &self.state
    }

    pub fn show(&mut self, state: QrScannerState, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_picture(window, cx);
        self.state = state;
        cx.notify();
    }

    fn drop_picture(&self, window: &mut Window, cx: &mut gpui::App) {
        if let QrScannerState::Camera(frame) = &self.state {
            cx.drop_image(frame.picture().clone(), Some(window));
        }
    }
}

impl Render for GpuiQrScanner {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let area = div().w_full().h(HEIGHT).rounded(ThemeRadius::CARD);
        let failure = match &self.state {
            QrScannerState::Camera(frame) => {
                let label = text!(strings, Localizable, "Camera").into_owned().into();
                let picture = img(ImageSource::Render(frame.picture().clone()))
                    .w_full()
                    .h(HEIGHT)
                    .rounded(ThemeRadius::CARD)
                    .object_fit(ObjectFit::Cover);
                // Dark behind the picture, where it does not reach.
                return area.bg(theme.color(GpuiThemeColor::BACKDROP)).child(labelled_image(
                    "qr-scanner-camera",
                    label,
                    picture,
                    cx,
                ));
            }
            QrScannerState::Starting => None,
            QrScannerState::Failed(failure) => Some(*failure),
        };
        let area = area
            .flex()
            .items_center()
            .justify_center()
            .px(ThemeSpace::EDGE)
            .bg(theme.surfaces().well);
        let Some(failure) = failure else {
            let label = text!(strings, Localizable, "Starting camera…").into_owned();
            return area.child(GpuiSpinner::new(label, theme));
        };
        let message = match failure {
            CameraFailure::AccessOff if cfg!(target_os = "windows") => {
                text!(strings, Core, "ui.gpui.scanner.access_off_windows")
            }
            CameraFailure::AccessOff => text!(strings, Core, "ui.gpui.scanner.access_off"),
            CameraFailure::Unavailable => text!(strings, Core, "ui.gpui.scanner.no_camera"),
            CameraFailure::NoMediaFoundation => {
                text!(strings, Core, "ui.gpui.scanner.no_media_foundation")
            }
        };
        area.child(
            GpuiThemeTextStyle::BODY
                .styled_div(true)
                .w_full()
                .text_center()
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(message.into_owned(), cx)),
        )
    }
}
