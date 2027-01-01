//! The button of a sync state's fix, and the failure of what it runs.

use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{
        BridgeErrorDetails, DisplayError, DisplayName, LocalizedFailure, SyncRetryFailure,
    },
    strings::Strings,
    text,
    theme::ThemeSpace,
    BridgeError, BridgeMessage, BridgeStoredAt, BridgeSyncFix, BridgeSyncResetCause,
};
use bae_gpui_bae_kit::{diagnostics::BugReports, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::{DeviceTimeZone, Sync as LibrarySync};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton, WindowAction,
};
use bae_gpui_services::{
    cloud_sync_setup::CloudSyncSetup,
    web_links::{open_website, OpenPage},
};
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window,
};

use crate::{
    cloud_home::FolderPage, gpui_invite_parts::sheet_failure,
    settings_pane_parts::SettingsPaneParts, sync_sign_in::SyncSignIn,
};

/// A [`WindowAction`] that takes why this computer needs a reset, and from where the reset loads
/// the library.
type ResetAction = Rc<dyn Fn(BridgeSyncResetCause, BridgeStoredAt, &mut Window, &mut App)>;

/// A [`WindowAction`] that takes what the restore does to this computer's copy, which its screen
/// says first.
type RestoreAction = Rc<dyn Fn(BridgeMessage, &mut Window, &mut App)>;

/// What the fixes of the Sync page that the app carries out ask it for.
#[derive(Clone)]
pub struct SyncFixActions {
    /// Shows the screen that offers resetting this computer's copy of the open library, for
    /// why the fix says it needs one.
    pub reset_device: ResetAction,
    /// Closes the open library and asks for the person's new restore code, after another of
    /// their devices made it.
    pub restore_from_code: RestoreAction,
    /// Closes the open library, which the welcome then offers to remove.
    pub remove_library: WindowAction,
    /// Checks for an update, none in a build that has no updates.
    pub check_for_updates: Option<WindowAction>,
}

/// What a fix calls and reads.
pub(crate) struct SyncFixParts<S, C> {
    parts: SettingsPaneParts,
    pub(crate) sync: Arc<S>,
    /// The page's sign-in, which the sign-in fix starts.
    sign_in: Entity<SyncSignIn<S, C>>,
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
        sign_in: Entity<SyncSignIn<S, C>>,
        zone: Entity<DeviceTimeZone>,
        actions: SyncFixActions,
        enter_access_key: WindowAction,
    ) -> Self {
        Self { parts, sync, sign_in, zone, actions, enter_access_key }
    }
}

/// The button of one fix. The page makes another for another fix. A sign-in that a button
/// starts is the page's, so it runs on as the button goes.
pub(crate) struct SyncFixButton<S: LibrarySync, C> {
    fix: BridgeSyncFix,
    of: SyncFixParts<S, C>,
    bugs: BugReports,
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
    _subscriptions: [Subscription; 4],
}

impl<S, C> SyncFixButton<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    pub(crate) fn new(
        fix: BridgeSyncFix,
        of: SyncFixParts<S, C>,
        bugs: BugReports,
        cx: &mut Context<Self>,
    ) -> Self {
        // iCloud alone signs in from the system's settings, and these desktops have none. Nor do
        // they ask the person whether bae may use the local network.
        if matches!(fix, BridgeSyncFix::OpenSystemSettings | BridgeSyncFix::TurnOnLocalNetwork) {
            let detail = "Sync asks for a system's setting that this computer does not have";
            bugs.report("Offer a sync fix", detail);
        }
        let folder = cx.new(|_| FolderPage::default());
        let subscriptions = [
            cx.observe(&of.parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&of.parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&folder, |_, _, cx| cx.notify()),
            cx.observe(&of.sign_in, |_, _, cx| cx.notify()),
        ];
        Self {
            fix,
            of,
            bugs,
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
            BridgeSyncFix::CheckForUpdates => text!(strings, Localizable, "Update…").into_owned(),
            BridgeSyncFix::OpenSystemSettings | BridgeSyncFix::TurnOnLocalNetwork => return None,
            BridgeSyncFix::SignIn { provider } => {
                let provider = provider.display_name(strings).into_owned();
                text!(strings, Localizable, "Sign in to %@…", provider).into_owned()
            }
            BridgeSyncFix::EnterAccessKey => {
                text!(strings, Localizable, "Sign in to S3…").into_owned()
            }
            BridgeSyncFix::ResetDevice { words, .. } => strings.message(words).into_owned(),
            BridgeSyncFix::EnterRestoreCode { .. } => {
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
            BridgeSyncFix::SignIn { .. } => {
                self.of.sign_in.update(cx, |sign_in, cx| sign_in.start(cx))
            }
            BridgeSyncFix::EnterAccessKey => (self.of.enter_access_key)(window, cx),
            BridgeSyncFix::ResetDevice { cause, from, .. } => {
                (self.of.actions.reset_device)(cause, from, window, cx)
            }
            BridgeSyncFix::EnterRestoreCode { warning } => {
                (self.of.actions.restore_from_code)(warning, window, cx)
            }
            BridgeSyncFix::RemoveFromThisDevice => (self.of.actions.remove_library)(window, cx),
            BridgeSyncFix::OpenInBrowser { folder } => {
                let (bugs, open_page) = (self.bugs.clone(), self.open_page.clone());
                self.folder.update(cx, |page, cx| {
                    page.open(&folder.web_url, &bugs, &open_page, window, cx)
                });
            }
            BridgeSyncFix::CheckForUpdates => {
                let check = self.of.actions.check_for_updates.as_ref();
                check.expect("the button is off with no update check")(window, cx);
            }
            BridgeSyncFix::OpenSystemSettings | BridgeSyncFix::TurnOnLocalNetwork => {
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
                error.log_failure(operation);
            }
            button.update_unless_released(cx, |button, cx| {
                if button.presses != press {
                    return;
                }
                button.error = match answer {
                    Ok(answer) => answered(button, answer, cx),
                    Err(error) => error.display_error(button.of.parts.strings.read(cx)),
                };
                cx.notify();
            });
            drop(command);
        })
        .detach();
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
            let checks = self.fix != BridgeSyncFix::CheckForUpdates
                || self.of.actions.check_for_updates.is_some();
            let enabled = checks && !self.of.sign_in.read(cx).is_running(cx);
            div().flex().child(
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("sync-fix", title, &self.focus).enabled(enabled),
                        theme,
                        ButtonAction::Press,
                        move |window, cx| {
                            // A released button has left the page.
                            button
                                .update_unless_released(cx, |button, cx| button.press(window, cx));
                        },
                        cx,
                    ),
            )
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
        div().w_full().flex().flex_col().gap(ThemeSpace::RELATED).children(button).children(failure)
    }
}
