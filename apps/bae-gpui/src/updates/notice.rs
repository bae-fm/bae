//! The window that says what the update check finds.

use std::{borrow::Cow, error::Error};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError, strings::Strings, text, text_direction::TextDirection,
    theme::GpuiWindowTheme,
};
use bae_gpui_bae_kit_views::{
    control::Control,
    focus::{self, CloseWindow},
    shot_elements::shot_root,
    view_work_counter::ViewWorkCounter,
    AlertButtonRole, GpuiAlert, GpuiAlertButton, GpuiErrorDetails,
};
use bae_gpui_services::app_error_alert::AppErrorAlert;
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, SharedString, Styled, Task, Window, WindowHandle, WindowId,
};
use semver::Version;

use super::{
    app_updates::{AppUpdates, UpdateStatus},
    installation::update_folder_name,
    UpdateError,
};
use crate::{
    instance::Edition,
    launch_notice::{error_causes, notice_window_options},
    window_frame, window_titles,
};

/// What the notice takes from the window whose control asked.
#[derive(Clone)]
pub(crate) struct NoticeLook {
    pub strings: Entity<Strings>,
    pub bundled_fonts: bool,
    pub alert: Entity<AppErrorAlert>,
}

impl NoticeLook {
    /// Say in the window `asking` that the notice's window did not open.
    pub(super) fn report_unopened(&self, asking: WindowId, error: &dyn Error, cx: &mut App) {
        let line = text!(self.strings.read(cx), Core, "core.error.category.internal").into_owned();
        let detail = Some(error.to_string());
        let error = DisplayError { detail, offers_retry: false, ..DisplayError::new(line) };
        self.alert.update(cx, |alert, cx| alert.report(asking, error, None, cx));
    }
}

pub(super) fn open(
    updates: Entity<AppUpdates>,
    edition: Edition,
    look: NoticeLook,
    cx: &mut App,
) -> Task<gpui::Result<WindowHandle<UpdateNotice>>> {
    let options = notice_window_options(edition, cx);
    window_frame::open(cx, options, move |window, cx| {
        let theme = GpuiWindowTheme::observe(window, cx);
        notice_root(updates, edition, look, theme, window, cx)
    })
}

fn notice_root(
    updates: Entity<AppUpdates>,
    edition: Edition,
    look: NoticeLook,
    theme: Entity<GpuiWindowTheme>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<UpdateNotice> {
    window_titles::set_window_title(window, edition.name(), cx);
    cx.new(|cx| UpdateNotice::new(updates, edition, look, theme, window, cx))
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub enum ShotUpdateNotice {
    Checking,
    Downloading,
    Current,
    Ready,
    Failed,
    ReleasePage,
    /// The release page of a release whose installation failed its checks.
    ReleasePageCheckFailed,
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub fn update_notice_for_shot(
    state: ShotUpdateNotice,
    appearance: bae_gpui_bae_kit::appearance_preferences::GpuiAppearance,
    strings: Strings,
    window: &mut Window,
    cx: &mut App,
) -> Entity<impl Render> {
    let edition = Edition::Bae;
    let status = match state {
        ShotUpdateNotice::Checking => UpdateStatus::Checking,
        ShotUpdateNotice::Downloading => UpdateStatus::Downloading(Version::new(0, 12, 0)),
        ShotUpdateNotice::Current => UpdateStatus::Current(Version::new(0, 11, 0)),
        ShotUpdateNotice::Ready => UpdateStatus::Ready(Version::new(0, 12, 0)),
        ShotUpdateNotice::Failed => UpdateStatus::Failed(std::sync::Arc::new(
            UpdateError::NetworkBody(std::io::Error::other("connection reset by peer")),
        )),
        ShotUpdateNotice::ReleasePage => UpdateStatus::ReleasePage {
            copy: super::ReleaseCopy::linux(edition),
            check_failure: None,
            failure: None,
        },
        ShotUpdateNotice::ReleasePageCheckFailed => UpdateStatus::ReleasePage {
            copy: super::ReleaseCopy::linux(edition),
            check_failure: Some(std::sync::Arc::new(UpdateError::Folder(
                std::io::ErrorKind::PermissionDenied.into(),
            ))),
            failure: None,
        },
    };
    let updates = AppUpdates::showing(status, cx);
    let look = NoticeLook {
        strings: cx.new(|_| strings),
        bundled_fonts: true,
        alert: cx.new(AppErrorAlert::new),
    };
    let theme = GpuiWindowTheme::follow_system(appearance, window, cx);
    notice_root(updates, edition, look, theme, window, cx)
}

/// One of the notice's buttons.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Press {
    Close,
    Later,
    RestartNow,
    Details,
    Retry,
}

impl Press {
    fn id(self) -> &'static str {
        match self {
            Self::Close => "update-close",
            Self::Later => "update-later",
            Self::RestartNow => "update-restart",
            Self::Details => "update-details",
            Self::Retry => "update-retry",
        }
    }
}

/// The words and buttons of one status, the default button first.
struct Words {
    title: SharedString,
    message: Option<SharedString>,
    spinner: bool,
    buttons: Vec<(Press, AlertButtonRole)>,
}

pub(crate) struct UpdateNotice {
    updates: Entity<AppUpdates>,
    edition: Edition,
    look: NoticeLook,
    theme: Entity<GpuiWindowTheme>,
    root_focus: FocusHandle,
    /// The focus of each button, by its place; the first is the default.
    focus: [FocusHandle; 3],
    copy_focus: FocusHandle,
    details_visible: bool,
}

impl UpdateNotice {
    fn new(
        updates: Entity<AppUpdates>,
        edition: Edition,
        look: NoticeLook,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus: [FocusHandle; 3] = std::array::from_fn(|_| cx.focus_handle().tab_stop(true));
        window.focus(&focus[0], cx);
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&look.strings, |_, _, cx| cx.notify()).detach();
        cx.observe_in(&updates, window, |view, updates, window, cx| {
            if updates.read(cx).status().is_none() {
                window.remove_window();
                return;
            }
            // The buttons change with the status, and the default takes the keys.
            view.details_visible = false;
            window.focus(&view.focus[0], cx);
            cx.notify();
        })
        .detach();
        Self {
            updates,
            edition,
            look,
            theme,
            root_focus: cx.focus_handle(),
            focus,
            copy_focus: cx.focus_handle().tab_stop(true),
            details_visible: false,
        }
    }

    fn words(&self, status: &UpdateStatus, strings: &Strings) -> Words {
        use AlertButtonRole::{Action, Cancel};
        let edition = self.edition.name();
        let close = vec![(Press::Close, Action)];
        let (title, message, spinner, buttons) = match status {
            UpdateStatus::Checking => {
                (text!(strings, Core, "ui.gpui.update.checking"), None, true, close)
            }
            UpdateStatus::Downloading(version) => (
                text!(strings, Core, "ui.gpui.update.downloading", edition, number(version)),
                None,
                true,
                close,
            ),
            UpdateStatus::Current(version) => (
                text!(strings, Core, "ui.gpui.update.current", edition),
                Some(text!(strings, Localizable, "Version %@", number(version))),
                false,
                close,
            ),
            UpdateStatus::Ready(version) => (
                text!(strings, Core, "ui.gpui.update.ready.title", edition, number(version)),
                Some(text!(strings, Core, "ui.gpui.update.ready.message", edition)),
                false,
                vec![(Press::RestartNow, Action), (Press::Later, Cancel)],
            ),
            UpdateStatus::Failed(error) => {
                let close_first = vec![(Press::Close, Action), (Press::Details, Action)];
                let (line, buttons) = match **error {
                    // A check that could not reach GitHub may reach it on the next try.
                    UpdateError::Network(_) | UpdateError::NetworkBody(_) => (
                        text!(strings, Core, "ui.gpui.update.check_failed.network", edition),
                        vec![
                            (Press::Retry, Action),
                            (Press::Details, Action),
                            (Press::Close, Cancel),
                        ],
                    ),
                    UpdateError::Files(_)
                    | UpdateError::Folder(_)
                    | UpdateError::FolderCreation(_) => (
                        text!(strings, Core, "ui.gpui.update.check_failed.files", edition),
                        close_first,
                    ),
                    UpdateError::Configuration(_)
                    | UpdateError::Listing(_)
                    | UpdateError::Release(_)
                    | UpdateError::Signature(_)
                    | UpdateError::Feed(_)
                    | UpdateError::Package(_)
                    | UpdateError::Velopack(_)
                    | UpdateError::Spawn(_) => {
                        (text!(strings, Core, "ui.gpui.update.check_failed.release"), close_first)
                    }
                    UpdateError::Cancelled => unreachable!("a cancelled check ends with no status"),
                };
                (text!(strings, Core, "ui.gpui.update.check_failed"), Some(line), false, buttons)
            }
            UpdateStatus::ReleasePage { copy, check_failure, failure } => {
                let mut message = text!(
                    strings,
                    Core,
                    "ui.gpui.update.download.choose",
                    edition,
                    copy.system(),
                    copy.cpu_name()
                )
                .into_owned();
                let mut buttons = close;
                if let Some(error) = check_failure {
                    message.push('\n');
                    // The person can fix a folder that bae cannot make or use, and no other
                    // failure here.
                    let why = match **error {
                        UpdateError::Folder(_) => {
                            let folder = update_folder_name(self.edition);
                            text!(strings, Core, "ui.gpui.update.folder_unusable", edition, folder)
                        }
                        UpdateError::FolderCreation(_) => {
                            text!(strings, Core, "ui.gpui.update.folder_not_created", edition)
                        }
                        _ => text!(strings, Core, "core.error.category.internal"),
                    };
                    message.push_str(&why);
                    buttons.push((Press::Details, Action));
                }
                if let Some(failure) = failure {
                    message.push('\n');
                    message.push_str(&failure.message(strings));
                }
                (
                    text!(strings, Core, "ui.gpui.update.download.title"),
                    Some(Cow::Owned(message)),
                    false,
                    buttons,
                )
            }
        };
        Words {
            title: title.into_owned().into(),
            message: message.map(|message| message.into_owned().into()),
            spinner,
            buttons,
        }
    }

    fn label(&self, press: Press, strings: &Strings) -> SharedString {
        match press {
            Press::Close => text!(strings, Localizable, "Close"),
            Press::Later => text!(strings, Core, "ui.gpui.update.later"),
            Press::RestartNow => text!(strings, Core, "ui.gpui.update.restart"),
            Press::Details => text!(strings, Localizable, "Details"),
            Press::Retry => text!(strings, Localizable, "Retry"),
        }
        .into_owned()
        .into()
    }

    fn press(&mut self, press: Press, window: &mut Window, cx: &mut Context<Self>) {
        match press {
            Press::Close | Press::Later => window.remove_window(),
            Press::RestartNow => self.updates.update(cx, |updates, cx| updates.restart(cx)),
            Press::Details => {
                self.details_visible = true;
                window.focus(&self.focus[0], cx);
                cx.notify();
            }
            Press::Retry => self.updates.update(cx, |updates, cx| updates.retry(cx)),
        }
    }
}

/// The version as releases number it.
fn number(version: &Version) -> String {
    format!("0.{}", version.minor)
}

impl Render for UpdateNotice {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let status = self.updates.read(cx).status().cloned();
        let strings = self.look.strings.read(cx);
        // The observer closes a notice with no status, before another frame needs it.
        let alert = status.map(|status| {
            let words = self.words(&status, strings);
            let details = match &status {
                UpdateStatus::Failed(error)
                | UpdateStatus::ReleasePage { check_failure: Some(error), .. }
                    if self.details_visible =>
                {
                    Some(GpuiErrorDetails::new(
                        error_causes(&**error),
                        None,
                        text!(strings, Localizable, "Copy details").into_owned().into(),
                        self.copy_focus.clone(),
                        TextDirection::translated(strings),
                    ))
                }
                _ => None,
            };
            let shown = words
                .buttons
                .into_iter()
                .filter(|(press, _)| !(*press == Press::Details && self.details_visible));
            let actions = shown
                .zip(&self.focus)
                .map(|((press, role), focus)| {
                    let view = cx.weak_entity();
                    GpuiAlertButton::new(
                        Control::new(press.id(), self.label(press, strings), focus),
                        role,
                        move |window, cx| {
                            // A released view has no window left to act in.
                            view.update_unless_released(cx, |view, cx| {
                                view.press(press, window, cx)
                            });
                        },
                    )
                })
                .collect();
            GpuiAlert {
                theme,
                title: words.title,
                message: words.message,
                spinner: words.spinner,
                details,
                suppression: None,
                actions,
                bundled_fonts: self.look.bundled_fonts,
                dimmed: false,
            }
        });
        let root = focus::window_root(
            div()
                .tab_group()
                .relative()
                .size_full()
                .bg(theme.surfaces().background)
                .children(alert),
            &self.root_focus,
        )
        .on_action(|_: &CloseWindow, window, _| window.remove_window());
        shot_root(ViewWorkCounter::root(root, cx), cx)
    }
}
