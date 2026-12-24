//! The button of a sync state's fix, and the progress or failure of what it runs.

use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, DisplayName, LocalizedFailure, SyncRetryFailure},
    diagnostics::{error_failed_call, report_bug},
    strings::Strings,
    text,
    theme::ThemeSpace,
    BridgeError, BridgeStorageSetupProgress, BridgeSyncFix, BridgeSyncResetCause,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, StorageSetupEnd, StorageSetupRunner, Sync as LibrarySync,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, GpuiButton,
    WindowAction,
};
use bae_gpui_components::{GpuiProgressContainer, ProgressLook, ProgressStep};
use bae_gpui_services::{
    cloud_sync_setup::CloudSyncSetup,
    web_links::{open_website, OpenPage},
};
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, SharedString, StyleRefinement, Styled, Subscription, Window,
};

use crate::{
    cloud_home::FolderPage, gpui_invite_parts::sheet_failure,
    settings_pane_parts::SettingsPaneParts,
};

/// A [`WindowAction`] that takes why this computer needs a reset.
type ResetAction = Rc<dyn Fn(BridgeSyncResetCause, &mut Window, &mut App)>;

/// What the fixes of the Sync page that the app carries out ask it for.
#[derive(Clone)]
pub struct SyncFixActions {
    /// Shows the screen that offers resetting this computer's copy of the open library, for
    /// why the fix says it needs one.
    pub reset_device: ResetAction,
    /// Closes the open library and asks for the person's new restore code, after another of
    /// their devices made it.
    pub restore_from_code: WindowAction,
    /// Closes the open library, which the welcome then offers to remove.
    pub remove_library: WindowAction,
}

/// What a fix calls and reads.
pub(crate) struct SyncFixParts<S, C> {
    parts: SettingsPaneParts,
    pub(crate) sync: Arc<S>,
    pub(crate) cloud: Arc<C>,
    /// The zone a wait's end is written in.
    pub(crate) zone: Entity<DeviceTimeZone>,
    pub(crate) actions: SyncFixActions,
    /// Opens the S3 key sheet.
    pub(crate) enter_access_key: WindowAction,
}

impl<S, C> SyncFixParts<S, C> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        sync: Arc<S>,
        cloud: Arc<C>,
        zone: Entity<DeviceTimeZone>,
        actions: SyncFixActions,
        enter_access_key: WindowAction,
    ) -> Self {
        Self { parts, sync, cloud, zone, actions, enter_access_key }
    }
}

/// The button of one fix. The page makes another for another fix, and dropping it cancels a
/// sign-in that runs.
pub(crate) struct SyncFixButton<S: LibrarySync, C> {
    fix: BridgeSyncFix,
    of: SyncFixParts<S, C>,
    bugs: Arc<dyn bae_gpui_bae_kit::BugReporter>,
    /// The sign-in again, while one runs.
    sign_in: Entity<StorageSetupRunner>,
    steps: Option<Entity<GpuiProgressContainer>>,
    /// The folder's page at its provider.
    folder: Entity<FolderPage>,
    open_page: OpenPage,
    /// Why the last press failed, until the next one.
    error: Option<DisplayError>,
    /// How many times the button was pressed, which tells a call's answer whether a later
    /// press has replaced it.
    presses: u64,
    focus: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 5],
}

impl<S, C> SyncFixButton<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    pub(crate) fn new(
        fix: BridgeSyncFix,
        of: SyncFixParts<S, C>,
        bugs: Arc<dyn bae_gpui_bae_kit::BugReporter>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        // iCloud alone signs in from the system's settings, and these desktops have none.
        if fix == BridgeSyncFix::OpenSystemSettings {
            let detail = "Sync asks for the system's settings on a computer with no iCloud";
            report_bug(bugs.as_ref(), "Offer a sync fix", detail, detail);
        }
        let sign_in = cx.new(|_| StorageSetupRunner::default());
        let folder = cx.new(|_| FolderPage::default());
        let subscriptions = [
            cx.observe(&of.parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&of.parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&folder, |_, _, cx| cx.notify()),
            cx.observe(&sign_in, |button, sign_in, cx| {
                if !sign_in.read(cx).is_running() {
                    button.steps = None;
                }
                cx.notify();
            }),
            cx.subscribe_in(&sign_in, window, |button, _, end, _, cx| {
                if let StorageSetupEnd::Failed(error) = end {
                    button.error = error.display_error(button.of.parts.strings.read(cx));
                    cx.notify();
                }
            }),
        ];
        Self {
            fix,
            of,
            bugs,
            sign_in,
            steps: None,
            folder,
            open_page: std::rc::Rc::new(open_website),
            error: None,
            presses: 0,
            focus: cx.focus_handle(),
            details: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    /// The button's words, which are this computer's own; none for a fix it can't carry out.
    fn title(&self, strings: &Strings) -> Option<String> {
        Some(match &self.fix {
            BridgeSyncFix::RetryNow => text!(strings, Core, "core.activity.retry_now").into_owned(),
            BridgeSyncFix::Reconnect => {
                text!(strings, Core, "core.pending.action.reconnect").into_owned()
            }
            // The app has no update command.
            BridgeSyncFix::CheckForUpdates | BridgeSyncFix::OpenSystemSettings => return None,
            BridgeSyncFix::SignIn { provider } => {
                let provider = provider.display_name(strings).into_owned();
                text!(strings, Localizable, "Sign in to %@…", provider).into_owned()
            }
            BridgeSyncFix::EnterAccessKey => {
                text!(strings, Localizable, "Sign in to S3…").into_owned()
            }
            BridgeSyncFix::ResetDevice { .. } => {
                text!(strings, Core, "core.sync.reset_from_cloud").into_owned()
            }
            BridgeSyncFix::EnterRestoreCode => {
                text!(strings, Core, "core.sync.enter_restore_code").into_owned()
            }
            BridgeSyncFix::RemoveFromThisDevice => {
                text!(strings, Core, "ui.gpui.sync.remove_from_computer").into_owned()
            }
            BridgeSyncFix::OpenInBrowser { .. } => {
                text!(strings, Localizable, "Open in browser").into_owned()
            }
        })
    }

    fn press(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.presses += 1;
        self.error = None;
        match self.fix.clone() {
            BridgeSyncFix::RetryNow => {
                let call = self.of.sync.clone().retry_now();
                self.run("Retry sync now", call, cx, |button, outcome, cx| {
                    let zone = button.of.zone.read(cx).snapshot();
                    outcome.failure(button.of.parts.strings.read(cx), zone.as_ref())
                });
            }
            BridgeSyncFix::Reconnect => {
                let call = self.of.sync.clone().reconnect_sync();
                self.run("Reconnect sync", call, cx, |_, (), _| None);
            }
            BridgeSyncFix::SignIn { .. } => self.sign_in_again(cx),
            BridgeSyncFix::EnterAccessKey => (self.of.enter_access_key)(window, cx),
            BridgeSyncFix::ResetDevice { cause } => {
                (self.of.actions.reset_device)(cause, window, cx)
            }
            BridgeSyncFix::EnterRestoreCode => (self.of.actions.restore_from_code)(window, cx),
            BridgeSyncFix::RemoveFromThisDevice => (self.of.actions.remove_library)(window, cx),
            BridgeSyncFix::OpenInBrowser { folder } => {
                let (bugs, open_page) = (self.bugs.clone(), self.open_page.clone());
                self.folder.update(cx, |page, cx| {
                    page.open(&folder.web_url, &bugs, &open_page, window, cx)
                });
            }
            BridgeSyncFix::CheckForUpdates | BridgeSyncFix::OpenSystemSettings => {
                unreachable!("a fix with no button is not pressed")
            }
        }
        cx.notify();
    }

    /// Send `call`, and show the failure that `answered` finds in its answer or that the call
    /// ends with, unless the person pressed again since. The task is detached so that the call
    /// finishes when the button goes: a reconnect changes the status that the button is for.
    fn run<T: 'static>(
        &mut self,
        operation: &'static str,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        cx: &mut Context<Self>,
        answered: fn(&mut Self, T, &mut App) -> Option<DisplayError>,
    ) {
        let mut command = self.of.parts.command();
        let press = self.presses;
        cx.spawn(async move |button, cx| {
            let answer = command.run(call).await;
            if let Err(error) = &answer {
                error_failed_call(operation, error);
            }
            drop(button.update(cx, |button, cx| {
                if button.presses != press {
                    return;
                }
                button.error = match answer {
                    Ok(answer) => answered(button, answer, cx),
                    Err(error) => error.display_error(button.of.parts.strings.read(cx)),
                };
                cx.notify();
            }));
            drop(command);
        })
        .detach();
    }

    /// Sign in to the library's provider again and connect the recorded location.
    fn sign_in_again(&mut self, cx: &mut Context<Self>) {
        let (sync, cancel) = (self.of.sync.clone(), self.of.sync.clone());
        let cloud = self.of.cloud.clone();
        let unanswered = self.of.parts.unanswered().clone();
        let bugs = self.bugs.clone();
        let read_failed = move |error: BridgeError| {
            let detail = error.to_string();
            report_bug(bugs.as_ref(), "Follow a sign-in to storage", &detail, &detail);
        };
        self.sign_in.update(cx, |runner, cx| {
            runner.run(
                move || sync.follow_storage_setup(),
                move |run| cloud.sign_in_again(run),
                move || cancel.cancel_storage_setup(),
                &unanswered,
                read_failed,
                cx,
            )
        });
        let steps = self.sign_in.read(cx).steps(cx).expect("the sign-in just started has steps");
        let (strings, theme) = (self.of.parts.strings.clone(), self.of.parts.theme.clone());
        let progress = cx.new(|cx| {
            let idle = |_: &Strings, _: &App| div().into_any_element();
            GpuiProgressContainer::new(strings, theme, ProgressLook::Line, idle, cx)
        });
        let step = |step: Option<&BridgeStorageSetupProgress>| step.map(ProgressStep::setup);
        GpuiProgressContainer::follow_values(&progress, &steps, step, cx);
        self.steps = Some(progress);
    }
}

impl<S, C> Render for SyncFixButton<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.of.parts.theme.read(cx).theme();
        let strings = self.of.parts.strings.read(cx);
        let title: Option<SharedString> = self.title(strings).map(Into::into);
        let error = self
            .error
            .clone()
            .or_else(|| self.folder.read(cx).failure_line(strings).map(DisplayError::new));
        let button = title.map(|title| {
            let button = cx.weak_entity();
            let enabled = !self.sign_in.read(cx).is_running();
            div().flex().child(
                GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
                    Control::new("sync-fix", title, &self.focus).enabled(enabled),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| {
                        // A released button has left the page.
                        drop(button.update(cx, |button, cx| button.press(window, cx)));
                    },
                    cx,
                ),
            )
        });
        let steps = self.steps.clone().map(|steps| {
            let line = StyleRefinement::default().w_full().h(GpuiProgressContainer::line_height());
            AnyView::from(steps).cached(line)
        });
        let failure = error.map(|error| {
            sheet_failure(
                "sync-fix-failure",
                &error,
                &self.details,
                &self.of.parts.presentations.downgrade(),
                theme,
                &self.of.parts.strings,
                cx,
            )
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .children(button)
            .children(steps)
            .children(failure)
    }
}
