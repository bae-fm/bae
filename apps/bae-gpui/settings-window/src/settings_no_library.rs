//! The Settings window with no library open.

use bae_gpui_bae_kit::{strings::Strings, text, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_views::{
    focus, shot_elements, view_work_counter::ViewWorkCounter, Presentations,
};
use bae_gpui_components::{ErrorAlert, GpuiContentUnavailable, GpuiWindow, WindowFrame};
use bae_gpui_services::app_error_alert::AppErrorAlert;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Subscription, Window,
};

/// What the Settings window shows while no library is open. A write that fails as its library
/// closes shows in this window's alert.
pub struct GpuiSettingsNoLibrary {
    focus: FocusHandle,
    frame: GpuiWindow,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    presentations: Entity<Presentations>,
    _error_alert: Entity<ErrorAlert>,
    _subscriptions: [Subscription; 2],
}

impl GpuiSettingsNoLibrary {
    /// `theme` is this window's.
    pub fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        bundled_fonts: bool,
        alert: Entity<AppErrorAlert>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        let presentations = cx.new(|cx| {
            Presentations::new(
                focus.clone(),
                theme.clone(),
                strings.clone(),
                bundled_fonts,
                window,
                cx,
            )
        });
        let error_alert =
            cx.new(|cx| ErrorAlert::new(alert, presentations.clone(), strings.clone(), window, cx));
        let subscriptions = [
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
        ];
        window.focus(&focus, cx);
        Self {
            focus,
            frame: GpuiWindow::after_content(cx),
            strings,
            theme,
            presentations,
            _error_alert: error_alert,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for GpuiSettingsNoLibrary {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let unavailable = GpuiContentUnavailable {
            title: text!(strings, Localizable, "No library loaded").into_owned().into(),
            description: Some(
                text!(strings, Localizable, "Open a library first to access settings")
                    .into_owned()
                    .into(),
            ),
            actions: Vec::new(),
        };
        let body = div()
            .flex_1()
            .min_h_0()
            .flex()
            .items_center()
            .justify_center()
            .child(unavailable.element(theme, cx));
        let frame = self.frame.frame(WindowFrame::for_window(window), body, theme, strings, cx);
        // Drawn last, so that an alert covers the window.
        let frame = frame.child(self.presentations.clone());
        let root = focus::window_root(frame, &self.focus);
        let root = ViewWorkCounter::root(root, cx);
        shot_elements::shot_root(root, cx)
    }
}
