use std::{borrow::Cow, error::Error};

use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearance,
    fonts::load_bundled_fonts,
    strings::{system_locale_preferences, LocalePreferences, Strings},
    text,
    text_direction::TextDirection,
    theme::GpuiWindowTheme,
    CauseChain,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    focus::{self, CloseWindow},
    shot_elements::shot_root,
    AlertButtonRole, GpuiAlert, GpuiAlertButton, GpuiErrorDetails,
};
use gpui::{
    div, px, size, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Styled, Task, Window, WindowBounds, WindowHandle,
    WindowOptions,
};

use crate::{
    diagnostics,
    instance::{Edition, LaunchError},
    window_frame,
};

/// What closing a notice saves, and what the notice says when that can't be saved.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "windows")),
    expect(dead_code, reason = "only Windows and Linux have a notice with something to save")
)]
struct Dismiss {
    /// Saves that the person closed the notice, so that no later launch shows it again.
    save: Box<dyn Fn() -> Result<(), Box<dyn Error>>>,
    not_saved: SharedString,
    /// A save failed and the notice said so, so the next close closes it either way.
    failed: bool,
}

pub fn show_launch_error(
    edition: Edition,
    error: &LaunchError,
    appearance: GpuiAppearance,
    reporter: &diagnostics::Reporter,
) {
    let strings = notice_strings(reporter);
    let copy = NoticeCopy::from_error(&strings, error);
    let platform = gpui_platform::current_platform(false);
    let bundled_fonts =
        notice_fonts_loaded(reporter, load_bundled_fonts(platform.text_system().as_ref()));
    gpui::Application::with_platform(platform)
        .with_quit_mode(gpui::QuitMode::LastWindowClosed)
        .run(move |cx| {
            cx.set_app_identity(edition.app_id(), edition.name());
            strings.set_layout_direction(cx);
            let theme = move |window: &mut Window, cx: &mut App| {
                GpuiWindowTheme::follow_system(appearance, window, cx)
            };
            let opening = open_notice(cx, edition, copy, theme, bundled_fonts, None);
            cx.spawn(async move |cx| {
                if let Err(error) = opening.await {
                    diagnostics::window_open_failed(error.as_ref());
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
        });
}

/// Whether the notice draws with the bundled fonts, which `loaded` says were loaded. Fonts that
/// are compiled into the program and don't load are a bug, which goes to the crash reporter.
fn notice_fonts_loaded(reporter: &diagnostics::Reporter, loaded: std::io::Result<()>) -> bool {
    loaded.inspect_err(|error| diagnostics::report_font(reporter, error)).is_ok()
}

/// Say that bae was asked to open a folder while no library is open.
pub(super) fn show_folder_without_library(
    cx: &mut App,
    edition: Edition,
    reporter: &diagnostics::Reporter,
) {
    let strings = notice_strings(reporter);
    let copy = NoticeCopy::new(
        &strings,
        text!(strings, Core, "ui.folder_open.no_library.title"),
        text!(strings, Core, "ui.folder_open.no_library"),
        None,
    );
    let opening = open_notice(cx, edition, copy, GpuiWindowTheme::observe, true, None);
    cx.spawn(async move |_| {
        if let Err(error) = opening.await {
            diagnostics::window_open_failed(error.as_ref());
        }
    })
    .detach();
}

pub(super) enum ReopenFailure<'a> {
    ListenerStopped(&'a (dyn Error + 'static)),
    Window(&'a (dyn Error + 'static)),
}

pub(super) fn show_reopen_error(
    cx: &mut App,
    edition: Edition,
    failure: ReopenFailure<'_>,
    reporter: &diagnostics::Reporter,
) {
    let copy = NoticeCopy::from_reopen_failure(&notice_strings(reporter), failure);
    let opening = open_notice(cx, edition, copy, GpuiWindowTheme::observe, true, None);
    cx.spawn(async move |_| {
        if let Err(error) = opening.await {
            diagnostics::window_open_failed(error.as_ref());
        }
    })
    .detach();
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn show_update_failure(
    cx: &mut App,
    edition: Edition,
    reporter: &diagnostics::Reporter,
    version: String,
    dismiss: impl Fn() -> Result<(), Box<dyn Error>> + 'static,
) {
    let strings = notice_strings(reporter);
    let copy = NoticeCopy::from_failed_update(&strings, &version);
    let dismiss = Dismiss::new(&strings, dismiss);
    let opening = open_notice(cx, edition, copy, GpuiWindowTheme::observe, true, Some(dismiss));
    cx.spawn(async move |_| {
        if let Err(error) = opening.await {
            diagnostics::window_open_failed(error.as_ref());
        }
    })
    .detach();
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(super) fn show_media_failure(
    cx: &mut App,
    edition: Edition,
    strings: &gpui::Entity<Strings>,
    error: &(dyn Error + 'static),
) {
    let strings = strings.read(cx);
    let copy = NoticeCopy::new(
        strings,
        text!(strings, Core, "ui.gpui.media_controls.failed"),
        text!(strings, Core, "ui.gpui.media_controls.recovery"),
        Some(error_causes(error)),
    );
    let opening = open_notice(cx, edition, copy, GpuiWindowTheme::observe, true, None);
    cx.spawn(async move |_| {
        if let Err(error) = opening.await {
            diagnostics::window_open_failed(error.as_ref());
        }
    })
    .detach();
}

fn notice_strings(reporter: &diagnostics::Reporter) -> Strings {
    let preferences = match system_locale_preferences() {
        Ok(preferences) => preferences,
        Err(error) => {
            diagnostics::report_locale(reporter, &error);
            LocalePreferences::default()
        }
    };
    Strings::new(preferences.resolve(), reporter.message_bugs())
}

/// The options of a notice's window.
pub(crate) fn notice_window_options(edition: Edition, cx: &App) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size(px(480.), px(360.)), cx)),
        app_id: Some(edition.app_id().into()),
        ..WindowOptions::default()
    }
}

fn open_notice(
    cx: &mut App,
    edition: Edition,
    copy: NoticeCopy,
    window_theme: impl FnOnce(&mut Window, &mut App) -> Entity<GpuiWindowTheme> + 'static,
    bundled_fonts: bool,
    dismiss: Option<Dismiss>,
) -> Task<gpui::Result<WindowHandle<LaunchNotice>>> {
    focus::bind_keys(cx);
    let options = notice_window_options(edition, cx);
    window_frame::open(cx, options, move |window, cx| {
        let theme = window_theme(window, cx);
        notice_root(edition, copy, theme, bundled_fonts, dismiss, window, cx)
    })
}

fn notice_root(
    edition: Edition,
    copy: NoticeCopy,
    theme: Entity<GpuiWindowTheme>,
    bundled_fonts: bool,
    dismiss: Option<Dismiss>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<LaunchNotice> {
    crate::window_titles::set_window_title(window, edition.name(), cx);
    let notice = cx.new(|cx| LaunchNotice::new(copy, theme, bundled_fonts, dismiss, window, cx));
    let closing = notice.clone();
    window.on_window_should_close(cx, move |_, cx| closing.update(cx, LaunchNotice::may_close));
    notice
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub enum ShotLaunchFailure<'a> {
    Launch(&'a LaunchError),
    ListenerStopped(&'a (dyn Error + 'static)),
    FailedUpdate { version: &'a str },
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub fn launch_notice_for_shot(
    failure: ShotLaunchFailure<'_>,
    appearance: GpuiAppearance,
    strings: &Strings,
    details: bool,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Entity<impl Render> {
    let copy = match failure {
        ShotLaunchFailure::Launch(error) => NoticeCopy::from_error(strings, error),
        ShotLaunchFailure::ListenerStopped(error) => {
            NoticeCopy::from_reopen_failure(strings, ReopenFailure::ListenerStopped(error))
        }
        ShotLaunchFailure::FailedUpdate { version } => {
            NoticeCopy::from_failed_update(strings, version)
        }
    };
    let theme = GpuiWindowTheme::follow_system(appearance, window, cx);
    let root = notice_root(Edition::Bae, copy, theme, true, None, window, cx);
    if details {
        root.update(cx, |view, cx| view.show_details(cx));
    }
    root
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
impl Dismiss {
    fn new(strings: &Strings, save: impl Fn() -> Result<(), Box<dyn Error>> + 'static) -> Self {
        let not_saved = text!(strings, Core, "ui.gpui.update.not_dismissed").into_owned().into();
        Self { save: Box::new(save), not_saved, failed: false }
    }
}

struct NoticeCopy {
    title: SharedString,
    recovery: SharedString,
    close: SharedString,
    details: SharedString,
    copy: SharedString,
    cause: Option<SharedString>,
    /// The direction that the words read in.
    direction: TextDirection,
}

impl NoticeCopy {
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    fn from_failed_update(strings: &Strings, version: &str) -> Self {
        Self::new(
            strings,
            text!(strings, Core, "ui.gpui.update.failed.title"),
            text!(strings, Core, "ui.gpui.update.failed.recovery"),
            Some(format!("The installed version did not reach {version}").into()),
        )
    }

    fn from_error(strings: &Strings, error: &LaunchError) -> Self {
        let (title, recovery, causes) = match error {
            LaunchError::OtherEdition(edition) => (
                text!(strings, Core, "ui.gpui.launch.other_edition.title"),
                text!(strings, Core, "ui.gpui.launch.other_edition", edition.name()),
                None,
            ),
            LaunchError::Handoff(source) => {
                return Self::could_not_reopen(strings, error_causes(source));
            }
            LaunchError::Rejected(reason) => {
                return Self::could_not_reopen(strings, (*reason).into());
            }
            LaunchError::Uncertain(source) => (
                text!(strings, Core, "ui.gpui.launch.delivery_uncertain.title"),
                text!(strings, Core, "ui.gpui.launch.delivery_uncertain"),
                Some(error_causes(source)),
            ),
            LaunchError::Setup(source) => (
                text!(strings, Core, "ui.load_error.startup.title"),
                text!(strings, Core, "ui.load_error.startup.line"),
                Some(error_causes(source)),
            ),
        };
        Self::new(strings, title, recovery, causes)
    }

    fn from_reopen_failure(strings: &Strings, failure: ReopenFailure<'_>) -> Self {
        match failure {
            ReopenFailure::ListenerStopped(error) => Self::new(
                strings,
                text!(strings, Core, "ui.gpui.launch.listener_failed.title"),
                text!(strings, Core, "ui.gpui.launch.listener_failed"),
                Some(error_causes(error)),
            ),
            ReopenFailure::Window(error) => Self::could_not_reopen(strings, error_causes(error)),
        }
    }

    fn could_not_reopen(strings: &Strings, cause: SharedString) -> Self {
        Self::new(
            strings,
            text!(strings, Core, "ui.gpui.launch.handoff_failed.title"),
            text!(strings, Core, "ui.gpui.launch.handoff_failed"),
            Some(cause),
        )
    }

    /// Add `words`, which say that the dismissal was not saved, with `error` among the details.
    fn say_not_saved(&mut self, words: &str, error: &(dyn Error + 'static)) {
        self.recovery = format!("{}\n\n{words}", self.recovery).into();
        let causes = error_causes(error);
        self.cause = Some(match &self.cause {
            Some(cause) => format!("{cause}\n{causes}").into(),
            None => causes,
        });
    }

    fn new(
        strings: &Strings,
        title: Cow<'static, str>,
        recovery: Cow<'static, str>,
        cause: Option<SharedString>,
    ) -> Self {
        Self {
            title: title.into_owned().into(),
            recovery: recovery.into_owned().into(),
            close: text!(strings, Localizable, "Close").into_owned().into(),
            details: text!(strings, Localizable, "Details").into_owned().into(),
            copy: text!(strings, Localizable, "Copy details").into_owned().into(),
            cause,
            direction: TextDirection::translated(strings),
        }
    }
}

/// `error` and each of its causes on a line of its own, as a notice shows and copies them.
pub(crate) fn error_causes(error: &(dyn Error + 'static)) -> SharedString {
    format!("{:#}", CauseChain(error)).into()
}

struct LaunchNotice {
    copy: NoticeCopy,
    theme: Entity<GpuiWindowTheme>,
    bundled_fonts: bool,
    close_focus: FocusHandle,
    root_focus: FocusHandle,
    details_focus: FocusHandle,
    copy_focus: FocusHandle,
    details_visible: bool,
    dismiss: Option<Dismiss>,
}

impl LaunchNotice {
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.may_close(cx) {
            window.remove_window();
        }
    }

    /// Save the dismissal and say whether the window may close now. The first time it can't be
    /// saved, the notice stays to say so. The next close saves it again and closes the notice
    /// either way: a later launch shows one that stayed unsaved.
    fn may_close(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(dismiss) = &mut self.dismiss else { return true };
        let Err(error) = (dismiss.save)() else { return true };
        diagnostics::log_failure("Dismiss a notice", error.as_ref());
        if std::mem::replace(&mut dismiss.failed, true) {
            return true;
        }
        self.copy.say_not_saved(&dismiss.not_saved, error.as_ref());
        cx.notify();
        false
    }

    fn new(
        copy: NoticeCopy,
        theme: Entity<GpuiWindowTheme>,
        bundled_fonts: bool,
        dismiss: Option<Dismiss>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let close_focus = cx.focus_handle().tab_stop(true);
        window.focus(&close_focus, cx);
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        Self {
            copy,
            theme,
            bundled_fonts,
            close_focus,
            root_focus: cx.focus_handle(),
            details_focus: cx.focus_handle().tab_stop(true),
            copy_focus: cx.focus_handle().tab_stop(true),
            details_visible: false,
            dismiss,
        }
    }

    fn show_details(&mut self, cx: &mut Context<Self>) {
        self.details_visible = true;
        cx.notify();
    }
}

impl Render for LaunchNotice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let details = self.copy.cause.clone().filter(|_| self.details_visible).map(|causes| {
            let copy = self.copy.copy.clone();
            let focus = self.copy_focus.clone();
            GpuiErrorDetails::new(causes, None, copy, focus, self.copy.direction)
        });
        let close = cx.listener(|view, _: &(), window, cx| view.close(window, cx));
        let mut actions = vec![GpuiAlertButton::new(
            Control::new("launch-close", self.copy.close.clone(), &self.close_focus),
            AlertButtonRole::Action,
            move |window, cx| close(&(), window, cx),
        )];
        if self.copy.cause.is_some() && !self.details_visible {
            let show = cx.listener(|view, _: &(), window, cx| {
                window.focus(&view.close_focus, cx);
                view.show_details(cx);
            });
            actions.push(GpuiAlertButton::new(
                Control::new("launch-details", self.copy.details.clone(), &self.details_focus),
                AlertButtonRole::Action,
                move |window, cx| show(&(), window, cx),
            ));
        }
        let root = focus::window_root(
            div().tab_group().relative().size_full().bg(theme.surfaces().background).child(
                GpuiAlert {
                    theme,
                    title: self.copy.title.clone(),
                    message: Some(self.copy.recovery.clone()),
                    spinner: false,
                    details,
                    suppression: None,
                    actions,
                    bundled_fonts: self.bundled_fonts,
                    dimmed: false,
                },
            ),
            &self.root_focus,
        )
        .on_action(cx.listener(|view, _: &CloseWindow, window, cx| view.close(window, cx)));
        let root = bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::root(root, cx);
        shot_root(root, cx)
    }
}

#[cfg(test)]
#[path = "launch_notice_tests.rs"]
mod tests;
