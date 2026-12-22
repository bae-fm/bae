//! bae's Windows and Linux app, drawn with GPUI.

mod app_runtime;
mod app_screen;
mod app_service;
pub mod diagnostics;
pub mod instance;
mod launch_notice;
mod launch_window;
mod library_open_progress;
#[cfg(unix)]
pub mod private_directory;
mod startup_failure;

pub use app_runtime::{AppRuntime, SwitchLibraryError};
pub use launch_notice::show_launch_error;
pub use launch_window::run;

use std::sync::Arc;
use std::{borrow::Cow, io};

use app_runtime::LibraryLifecycle;
use app_screen::AppScreen;
use bae_gpui_bae_kit::{
    strings::{
        system_locale_preferences, LocalePreferences, LocaleReadError, MessageBugs, Strings,
    },
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeHost, CauseChain,
};
#[cfg(any(test, feature = "test-support"))]
use bae_gpui_bae_kit_services::HostWiring;
use bae_gpui_bae_kit_services::LibraryHost;
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow},
    GpuiSpinner,
};
use bae_gpui_services::file_panels::FilePanels;
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Subscription, Task, Window, WindowHandle,
};
use startup_failure::StartupFailure;

const WINDOW_TITLE: &str = "bae";

/// The opening window observes the app's strings and the window's theme.
pub struct RootView<H: LibraryHost = BridgeHost> {
    focus: FocusHandle,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    reporter: diagnostics::Reporter,
    screen: AppScreen,
    lifecycle: LibraryLifecycle<H>,
    retry_focus: FocusHandle,
    details_focus: FocusHandle,
    copy_focus: FocusHandle,
    dismiss_focus: FocusHandle,
    _theme_observer: Subscription,
    file_panels: FilePanels,
    #[cfg(any(test, feature = "test-support"))]
    render_count: usize,
}

impl<H: LibraryHost> RootView<H> {
    fn finding_libraries_line(&self, cx: &App) -> Cow<'static, str> {
        text!(self.strings.read(cx), Localizable, "Finding your libraries…")
    }
}

impl<H: LibraryHost> Render for RootView<H> {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(any(test, feature = "test-support"))]
        {
            self.render_count += 1;
        }
        let theme = self.theme.read(cx).theme();
        let content = match &self.screen {
            AppScreen::FindingLibraries => div()
                .p(ThemeSpace::EDGE)
                .child(GpuiSpinner::new(self.finding_libraries_line(cx), theme))
                .into_any_element(),
            AppScreen::StartupFailure(failure) => failure.clone().into_any_element(),
            AppScreen::Progress { view, .. } => view.clone().into_any_element(),
            AppScreen::Idle => div().into_any_element(),
            AppScreen::Home => self.profile_view().expect("the library screen has an open session"),
            AppScreen::EmptyLibraryList => {
                let style = bae_gpui_bae_kit::theme::GpuiThemeTextStyle::BODY;
                div()
                    .p(ThemeSpace::EDGE)
                    .font(style.font())
                    .text_size(style.size)
                    .text_color(theme.color(bae_gpui_bae_kit::theme::GpuiThemeColor::TEXT_PRIMARY))
                    .child(text!(self.strings.read(cx), Core, "ui.gpui.no_libraries"))
                    .into_any_element()
            }
            AppScreen::Notice(notice) => notice.render(self, theme, cx).into_any_element(),
        };
        focus::window_root(
            div()
                .size_full()
                .bg(theme.surfaces().background)
                .flex()
                .items_center()
                .justify_center()
                .child(content),
            &self.focus,
        )
        .on_action(cx.listener(|view, _: &CloseWindow, window, cx| {
            if view.should_close(window.window_handle(), cx) {
                window.remove_window();
            }
        }))
    }
}

/// Opens the player window and starts its library host.
pub fn open_window(
    cx: &mut App,
    fonts: io::Result<()>,
    reporter: diagnostics::Reporter,
    runtime: AppRuntime,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let bugs = reporter.message_bugs();
    open_themed_window(
        cx,
        system_locale_preferences,
        bugs,
        reporter,
        fonts,
        GpuiWindowTheme::observe,
        move |root, cx| root.start(runtime, cx),
    )
}

/// Opens the window after taking its first locale snapshot. Tests and shots
/// supply their own preference source.
pub fn open_window_with_locales(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(
        cx,
        preferences,
        bugs,
        diagnostics::Reporter::new(None),
        Ok(()),
        GpuiWindowTheme::observe,
        |_, _| {},
    )
}

/// Opens a window in the theme supplied by a shot or test.
pub fn open_fixed_window(
    theme: GpuiTheme,
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(
        cx,
        preferences,
        bugs,
        diagnostics::Reporter::new(None),
        Ok(()),
        move |_, cx| GpuiWindowTheme::fixed(theme, cx),
        |_, _| {},
    )
}

/// Opens the player over a supplied host and appearance.
#[cfg(any(test, feature = "test-support"))]
pub fn open_window_with_host<H: LibraryHost>(
    cx: &mut App,
    theme: GpuiTheme,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    host: Arc<H>,
) -> Task<gpui::Result<WindowHandle<RootView<H>>>> {
    open_themed_window(
        cx,
        preferences,
        bugs,
        diagnostics::Reporter::new(None),
        Ok(()),
        move |_, cx| GpuiWindowTheme::fixed(theme, cx),
        move |root, cx| root.load_host(HostWiring::new(host), cx),
    )
}

fn open_themed_window<H: LibraryHost>(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    reporter: diagnostics::Reporter,
    fonts: io::Result<()>,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
    start: impl FnOnce(&mut RootView<H>, &mut Context<RootView<H>>) + 'static,
) -> Task<gpui::Result<WindowHandle<RootView<H>>>> {
    let font_failure = match fonts {
        Ok(()) => None,
        Err(error) => {
            diagnostics::report_font(&reporter, &error);
            Some(format!("{:#}", CauseChain(&error)))
        }
    };
    let (initial, locale_failure) = match preferences() {
        Ok(preferences) => (preferences, None),
        Err(error) => {
            diagnostics::report_locale(&reporter, &error);
            let english =
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
            (english, Some(format!("{:#}", CauseChain(&error))))
        }
    };
    let strings = cx.new(|_| Strings::new(initial.resolve(), bugs));
    focus::bind_keys(cx);
    cx.open_window(Default::default(), move |window, cx| {
        window.set_window_title(WINDOW_TITLE);
        let theme = window_theme(window, cx);
        let opening = match (&font_failure, &locale_failure) {
            (None, None) => AppScreen::FindingLibraries,
            (fonts, locale) => {
                let causes = fonts.iter().chain(locale).cloned().collect::<Vec<_>>().join("\n");
                AppScreen::StartupFailure(cx.new(|cx| {
                    StartupFailure::new(strings.clone(), theme.clone(), fonts.is_none(), causes, cx)
                }))
            }
        };
        cx.new(|cx: &mut Context<RootView<H>>| {
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            let library_reporter = reporter.clone();
            cx.observe_window_activation(window, move |view, window, cx| {
                if window.is_window_active() {
                    match preferences() {
                        Ok(preferences) => {
                            view.strings.update(cx, |strings, cx| {
                                strings.refresh(preferences.resolve(), cx)
                            });
                        }
                        Err(error) => diagnostics::report_locale(&reporter, &error),
                    }
                }
            })
            .detach();
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let observer = cx.observe_in(&theme, window, |_, _, window, _| window.refresh());
            let file_panels = FilePanels::new(window, cx);
            let weak = cx.weak_entity();
            window.on_window_should_close(cx, move |window, cx| {
                weak.update(cx, |view, cx| view.should_close(window.window_handle(), cx))
                    .unwrap_or(true)
            });
            cx.on_app_quit(|view, cx| view.shutdown(cx)).detach();
            cx.on_release(|view, cx| view.shutdown(cx).detach()).detach();
            let mut root = RootView {
                focus,
                strings,
                theme,
                reporter: library_reporter,
                screen: opening,
                lifecycle: LibraryLifecycle::new(),
                retry_focus: cx.focus_handle().tab_stop(true),
                details_focus: cx.focus_handle().tab_stop(true),
                copy_focus: cx.focus_handle().tab_stop(true),
                dismiss_focus: cx.focus_handle().tab_stop(true),
                _theme_observer: observer,
                file_panels,
                #[cfg(any(test, feature = "test-support"))]
                render_count: 0,
            };
            if matches!(root.screen, AppScreen::FindingLibraries) {
                start(&mut root, cx);
            }
            root
        })
    })
}

#[cfg(any(test, feature = "test-support"))]
pub mod test_support {
    use gpui::TestAppContext;

    use super::*;

    pub fn assert_render_budget<H: LibraryHost>(
        cx: &TestAppContext,
        root: &Entity<RootView<H>>,
        budget: usize,
        interaction: impl FnOnce(),
    ) {
        let counts = || {
            cx.read(|cx| {
                let root = root.read(cx);
                let failure = match &root.screen {
                    AppScreen::StartupFailure(failure) => Some(failure.read(cx).render_count),
                    _ => None,
                };
                (root.render_count, failure)
            })
        };
        let (root_before, failure_before) = counts();
        interaction();
        let (root_after, failure_after) = counts();
        let root_renders = root_after - root_before;
        assert!(
            root_renders <= budget,
            "window root rendered {root_renders} times, budget {budget}"
        );
        if let Some((before, after)) = failure_before.zip(failure_after) {
            let failure_renders = after - before;
            assert!(
                failure_renders <= budget,
                "startup failure rendered {failure_renders} times, budget {budget}"
            );
        }
    }
}

#[cfg(test)]
mod desktop_move_words;

#[cfg(test)]
mod desktop_strings_tests;

#[cfg(test)]
mod focus_tests;

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

#[cfg(test)]
mod library_session_tests;

#[cfg(all(test, target_os = "linux"))]
mod desktop_picker_result_tests;
