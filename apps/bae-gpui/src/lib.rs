//! bae's Windows and Linux app, drawn with GPUI.

use std::borrow::Cow;

use bae_gpui_bae_kit::{
    diagnostics::report_locale,
    strings::{
        system_locale_preferences, LocalePreferences, LocaleReadError, MessageBugs, Strings,
    },
    text,
    theme::{install_inter, SurfaceTone, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow},
    GpuiSpinner,
};
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Task, Window, WindowHandle,
};

const WINDOW_TITLE: &str = "bae";

/// The opening window observes the strings used by the app.
pub struct RootView {
    focus: FocusHandle,
    strings: Entity<Strings>,
}

impl RootView {
    fn opening_line(&self, cx: &App) -> Cow<'static, str> {
        text!(self.strings.read(cx), Localizable, "Finding your libraries…")
    }
}

impl Render for RootView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let surfaces = SurfaceTone::STANDARD.surfaces(window.appearance());
        focus::window_root(
            div()
                .size_full()
                .bg(surfaces.background)
                .p(ThemeSpace::EDGE)
                .flex()
                .items_center()
                .justify_center()
                .child(GpuiSpinner::new(self.opening_line(cx))),
            &self.focus,
        )
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
    }
}

pub fn open_window(cx: &mut App, bugs: MessageBugs) -> Task<gpui::Result<WindowHandle<RootView>>> {
    if let Err(error) = install_inter(cx) {
        return Task::ready(Err(error));
    }
    open_window_with_locales(cx, system_locale_preferences, bugs)
}

/// Opens the window after taking its first locale snapshot. Tests and shots
/// supply their own preference source.
pub fn open_window_with_locales(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let initial = match preferences() {
        Ok(preferences) => preferences.resolve(),
        Err(error) => return Task::ready(Err(error.into())),
    };
    let strings = cx.new(|_| Strings::new(initial, bugs));
    focus::bind_keys(cx);
    cx.open_window(Default::default(), move |window, cx| {
        window.set_window_title(WINDOW_TITLE);
        window.observe_window_appearance(|window, _| window.refresh()).detach();
        cx.new(|cx: &mut Context<RootView>| {
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            cx.observe_window_activation(window, move |view, window, cx| {
                if window.is_window_active() {
                    match preferences() {
                        Ok(preferences) => view
                            .strings
                            .update(cx, |strings, cx| strings.refresh(preferences.resolve(), cx)),
                        Err(error) => report_locale(&error),
                    }
                }
            })
            .detach();
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            RootView { focus, strings }
        })
    })
}

#[cfg(test)]
mod desktop_strings_tests;

#[cfg(test)]
mod focus_tests;
