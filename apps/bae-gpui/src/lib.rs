//! bae's Windows and Linux app, drawn with GPUI.

pub mod diagnostics;

use std::borrow::Cow;

use bae_gpui_bae_kit::{
    diagnostics::report_locale,
    strings::{
        system_locale_preferences, LocalePreferences, LocaleReadError, MessageBugs, Strings,
    },
    text,
    theme::{GpuiTheme, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow},
    GpuiSpinner,
};
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Subscription, Task, Window, WindowHandle,
};

const WINDOW_TITLE: &str = "bae";

/// The opening window observes the app's strings and the window's theme.
pub struct RootView {
    focus: FocusHandle,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    _theme_observer: Subscription,
}

impl RootView {
    fn opening_line(&self, cx: &App) -> Cow<'static, str> {
        text!(self.strings.read(cx), Localizable, "Finding your libraries…")
    }
}

impl Render for RootView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.read(cx).theme();
        let body = GpuiThemeTextStyle::BODY;
        focus::window_root(
            div()
                .size_full()
                .bg(theme.surfaces().background)
                .p(ThemeSpace::EDGE)
                .font(body.font())
                .text_size(body.size)
                .flex()
                .items_center()
                .justify_center()
                .child(GpuiSpinner::new(self.opening_line(cx), theme)),
            &self.focus,
        )
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
    }
}

pub fn open_window(cx: &mut App, bugs: MessageBugs) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_window_with_locales(cx, system_locale_preferences, bugs)
}

/// Opens the window after taking its first locale snapshot. Tests and shots
/// supply their own preference source.
pub fn open_window_with_locales(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, preferences, bugs, GpuiWindowTheme::observe)
}

/// Opens a window in the theme supplied by a shot or test.
pub fn open_fixed_window(
    theme: GpuiTheme,
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, preferences, bugs, move |_, cx| GpuiWindowTheme::fixed(theme, cx))
}

fn open_themed_window(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let initial = match preferences() {
        Ok(preferences) => preferences.resolve(),
        Err(error) => return Task::ready(Err(error.into())),
    };
    let strings = cx.new(|_| Strings::new(initial, bugs));
    focus::bind_keys(cx);
    cx.open_window(Default::default(), move |window, cx| {
        window.set_window_title(WINDOW_TITLE);
        let theme = window_theme(window, cx);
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
            let observer = cx.observe_in(&theme, window, |_, _, window, _| window.refresh());
            RootView { focus, strings, theme, _theme_observer: observer }
        })
    })
}

#[cfg(test)]
mod desktop_strings_tests;

#[cfg(test)]
mod focus_tests;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
