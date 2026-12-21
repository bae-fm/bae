//! bae's Windows and Linux app, drawn with GPUI.

pub mod diagnostics;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub mod instance;
mod startup_failure;

use std::{borrow::Cow, cell::Cell, io, rc::Rc};

use bae_gpui_bae_kit::{
    diagnostics::{report_error, report_locale},
    strings::{
        system_locale_preferences, LocalePreferences, LocaleReadError, MessageBugs, Strings,
    },
    text,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    CauseChain,
};
use bae_gpui_bae_kit_views::{
    focus::{self, CloseWindow},
    GpuiSpinner,
};
use bae_gpui_services::file_panels::FilePanels;
use gpui::{
    div, App, AppContext, Application, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, Styled, Subscription, Task, Window, WindowHandle,
};
use startup_failure::StartupFailure;

const WINDOW_TITLE: &str = "bae";

/// The opening window observes the app's strings and the window's theme.
pub struct RootView {
    focus: FocusHandle,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    opening: Opening,
    _theme_observer: Subscription,
    file_panels: FilePanels,
}

enum Opening {
    FindingLibraries,
    Failed(Entity<StartupFailure>),
}

impl RootView {
    fn finding_libraries_line(&self, cx: &App) -> Cow<'static, str> {
        text!(self.strings.read(cx), Localizable, "Finding your libraries…")
    }
}

impl Render for RootView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = self.theme.read(cx).theme();
        let content = match &self.opening {
            Opening::FindingLibraries => div()
                .p(ThemeSpace::EDGE)
                .child(GpuiSpinner::new(self.finding_libraries_line(cx), theme))
                .into_any_element(),
            Opening::Failed(failure) => failure.clone().into_any_element(),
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
        .on_action(cx.listener(|view, _: &CloseWindow, window, _| {
            if view.file_panels.can_close() {
                window.remove_window();
            }
        }))
    }
}

/// Run the app and return the launch status after GPUI shuts down.
pub fn run(
    application: Application,
    open: impl FnOnce(&mut App) -> Task<gpui::Result<WindowHandle<RootView>>> + 'static,
) -> u8 {
    let exit_code = Rc::new(Cell::new(0));
    let launch_exit = exit_code.clone();
    application.run(move |cx| {
        cx.on_app_quit(|_| async {
            tracing::info!(target: "bae_gpui", "Closing bae");
        })
        .detach();
        let opening = open(cx);
        finish_opening(cx, opening, launch_exit);
        cx.activate(true);
    });
    exit_code.get()
}

fn finish_opening(
    cx: &mut App,
    opening: Task<gpui::Result<WindowHandle<RootView>>>,
    exit_code: Rc<Cell<u8>>,
) {
    cx.spawn(async move |cx| {
        if let Err(error) = opening.await {
            diagnostics::window_open_failed(error.as_ref());
            exit_code.set(1);
            cx.update(|cx| cx.quit());
        }
    })
    .detach();
}

pub fn open_window(
    cx: &mut App,
    fonts: io::Result<()>,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, system_locale_preferences, bugs, fonts, GpuiWindowTheme::observe)
}

/// Opens the window after taking its first locale snapshot. Tests and shots
/// supply their own preference source.
pub fn open_window_with_locales(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, preferences, bugs, Ok(()), GpuiWindowTheme::observe)
}

/// Opens a window in the theme supplied by a shot or test.
pub fn open_fixed_window(
    theme: GpuiTheme,
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    open_themed_window(cx, preferences, bugs, Ok(()), move |_, cx| {
        GpuiWindowTheme::fixed(theme, cx)
    })
}

fn open_themed_window(
    cx: &mut App,
    preferences: impl Fn() -> Result<LocalePreferences, LocaleReadError> + 'static,
    bugs: MessageBugs,
    fonts: io::Result<()>,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
) -> Task<gpui::Result<WindowHandle<RootView>>> {
    let font_failure = match fonts {
        Ok(()) => None,
        Err(error) => {
            report_error("Load bundled fonts", &error);
            Some(CauseChain(&error).to_string())
        }
    };
    let (initial, mut last_locale_failure) = match preferences() {
        Ok(preferences) => (preferences, None),
        Err(error) => {
            report_locale(&error);
            let english =
                LocalePreferences { languages: vec!["en-US".into()], ..Default::default() };
            (english, Some(CauseChain(&error).to_string()))
        }
    };
    let strings = cx.new(|_| Strings::new(initial.resolve(), bugs));
    focus::bind_keys(cx);
    cx.open_window(Default::default(), move |window, cx| {
        window.set_window_title(WINDOW_TITLE);
        let theme = window_theme(window, cx);
        let opening = match (&font_failure, &last_locale_failure) {
            (None, None) => Opening::FindingLibraries,
            (fonts, locale) => {
                let causes = fonts.iter().chain(locale).cloned().collect::<Vec<_>>().join("\n");
                Opening::Failed(cx.new(|cx| {
                    StartupFailure::new(strings.clone(), theme.clone(), fonts.is_none(), causes, cx)
                }))
            }
        };
        cx.new(|cx: &mut Context<RootView>| {
            cx.observe(&strings, |_, _, cx| cx.notify()).detach();
            cx.observe_window_activation(window, move |view, window, cx| {
                if window.is_window_active() {
                    match preferences() {
                        Ok(preferences) => {
                            last_locale_failure = None;
                            view.strings.update(cx, |strings, cx| {
                                strings.refresh(preferences.resolve(), cx)
                            });
                        }
                        Err(error) => {
                            let detail = CauseChain(&error).to_string();
                            if last_locale_failure.as_ref() != Some(&detail) {
                                report_locale(&error);
                                last_locale_failure = Some(detail);
                            }
                        }
                    }
                }
            })
            .detach();
            let focus = cx.focus_handle();
            window.focus(&focus, cx);
            let observer = cx.observe_in(&theme, window, |_, _, window, _| window.refresh());
            RootView {
                focus,
                strings,
                theme,
                opening,
                _theme_observer: observer,
                file_panels: FilePanels::new(window, cx),
            }
        })
    })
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

#[cfg(all(test, target_os = "linux"))]
mod desktop_picker_result_tests;
