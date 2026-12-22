//! bae's Windows and Linux app, drawn with GPUI.

pub mod diagnostics;

use std::{borrow::Cow, io};

use bae_gpui_bae_kit::{
    diagnostics::{report_error, report_locale},
    strings::{
        system_locale_preferences, LocalePreferences, LocaleReadError, MessageBugs, Strings,
    },
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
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
    opening: Opening,
    _theme_observer: Subscription,
}

enum Opening {
    FindingLibraries,
    Failed { bundled_fonts: bool },
}

impl RootView {
    fn opening_line(&self, cx: &App) -> Cow<'static, str> {
        let strings = self.strings.read(cx);
        match self.opening {
            Opening::FindingLibraries => text!(strings, Localizable, "Finding your libraries…"),
            Opening::Failed { .. } => text!(strings, Core, "core.error.category.internal"),
        }
    }
}

impl Render for RootView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.read(cx).theme();
        let line = self.opening_line(cx);
        let content = match self.opening {
            Opening::FindingLibraries => GpuiSpinner::new(line, theme).into_any_element(),
            Opening::Failed { bundled_fonts } => {
                let body = GpuiThemeTextStyle::BODY;
                let message = div()
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .text_size(body.size)
                    .child(line);
                let message = if bundled_fonts { message.font(body.font()) } else { message };
                message.into_any_element()
            }
        };
        focus::window_root(
            div()
                .size_full()
                .bg(theme.surfaces().background)
                .p(ThemeSpace::EDGE)
                .flex()
                .items_center()
                .justify_center()
                .child(content),
            &self.focus,
        )
        .on_action(|_: &CloseWindow, window, _| window.remove_window())
    }
}

pub fn open_window(
    cx: &mut App,
    fonts: io::Result<()>,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let bundled_fonts =
        fonts.inspect_err(|error| report_error("Load bundled fonts", error)).is_ok();
    open_themed_window(cx, system_locale_preferences, bugs, bundled_fonts, GpuiWindowTheme::observe)
}

/// Opens the window after taking its first locale snapshot. Tests and shots
/// supply their own preference source.
pub fn open_window_with_locales(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, preferences, bugs, true, GpuiWindowTheme::observe)
}

/// Opens a window in the theme supplied by a shot or test.
pub fn open_fixed_window(
    theme: GpuiTheme,
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, preferences, bugs, true, move |_, cx| GpuiWindowTheme::fixed(theme, cx))
}

fn open_themed_window(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    bundled_fonts: bool,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let (initial, opening) = match preferences() {
        Ok(preferences) if bundled_fonts => (preferences, Opening::FindingLibraries),
        Ok(preferences) => (preferences, Opening::Failed { bundled_fonts }),
        Err(error) => {
            report_locale(&error);
            let english = LocalePreferences { languages: vec!["en-US".into()], numbers: None };
            (english, Opening::Failed { bundled_fonts })
        }
    };
    let strings = cx.new(|_| Strings::new(initial.resolve(), bugs));
    focus::bind_keys(cx);
    cx.open_window(Default::default(), move |window, cx| {
        window.set_window_title(WINDOW_TITLE);
        let theme = window_theme(window, cx);
        cx.new(|cx: &mut Context<RootView>| {
            if matches!(opening, Opening::FindingLibraries) {
                cx.observe(&strings, |_, _, cx| cx.notify()).detach();
                cx.observe_window_activation(window, move |view, window, cx| {
                    if window.is_window_active() {
                        match preferences() {
                            Ok(preferences) => view.strings.update(cx, |strings, cx| {
                                strings.refresh(preferences.resolve(), cx)
                            }),
                            Err(error) => report_locale(&error),
                        }
                    }
                })
                .detach();
            }
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let observer = cx.observe_in(&theme, window, |_, _, window, _| window.refresh());
            RootView { focus, strings, theme, opening, _theme_observer: observer }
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
