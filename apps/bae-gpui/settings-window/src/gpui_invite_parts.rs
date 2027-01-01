use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    diagnostics::BugReports,
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeError,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, MembershipReads, MembershipStore, Shown, ShownInvite, SyncStatusStore,
};
use bae_gpui_bae_kit_store::{UnansweredCommand, UnansweredCount};
use bae_gpui_bae_kit_views::{FailureNotice, NoticeLook, Presentations};
use bae_gpui_services::ui_store::UiStore;
use gpui::{AnyElement, App, Entity, EntityId, FocusHandle, WeakEntity};

/// What the invitation sheets take from the window that opens them.
pub struct GpuiInviteParts<S, R: MembershipReads> {
    pub(crate) sync: Arc<S>,
    membership: Entity<MembershipStore<R>>,
    /// Says whether the computer that keeps the library answers.
    pub(crate) sync_status: SyncStatusStore,
    /// The zone of an invite's times.
    pub(crate) zone: Entity<DeviceTimeZone>,
    /// Shows a call that failed after its sheet closed.
    pub(crate) ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    pub(crate) bug_reporter: BugReports,
    /// The window's stack, which keeps the sheets it shows.
    pub(crate) stack: WeakEntity<Presentations>,
    pub(crate) theme: Entity<GpuiWindowTheme>,
    pub(crate) strings: Entity<Strings>,
}

impl<S, R: MembershipReads + 'static> GpuiInviteParts<S, R> {
    pub fn new(
        sync: Arc<S>,
        membership: Entity<MembershipStore<R>>,
        sync_status: SyncStatusStore,
        zone: Entity<DeviceTimeZone>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        bug_reporter: BugReports,
        stack: WeakEntity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        Self {
            sync,
            membership,
            sync_status,
            zone,
            ui,
            unanswered,
            bug_reporter,
            stack,
            theme,
            strings,
        }
    }

    /// Counts a call that a sheet sends the library, until the call ends.
    pub(crate) fn command(&self) -> UnansweredCommand {
        self.unanswered.command()
    }

    /// The read of the invite that the code's sheet `sheet` shows, until it is hidden.
    pub(crate) fn invite<'a>(
        &self,
        sheet: EntityId,
        cx: &'a App,
    ) -> Option<&'a Entity<ShownInvite>> {
        self.membership.read(cx).invite(sheet)
    }

    /// Why that read last failed.
    pub(crate) fn invite_error<'a>(
        &self,
        sheet: EntityId,
        cx: &'a App,
    ) -> Option<&'a Entity<Option<Shown<String, BridgeError>>>> {
        self.membership.read(cx).invite_error(sheet)
    }

    pub(crate) fn show_invite(
        &self,
        sheet: EntityId,
        invite_id: String,
        cx: &mut App,
    ) -> Entity<ShownInvite> {
        self.membership.update(cx, |store, cx| store.show_invite(sheet, invite_id, cx))
    }

    pub(crate) fn hide_invite(&self, sheet: EntityId, cx: &mut App) {
        self.membership.update(cx, |store, cx| store.hide_invite(sheet, cx));
    }

    pub(crate) fn hold_invite_screen_sync(&self, cx: &App) -> R::InviteHold {
        self.membership.read(cx).hold_invite_screen_sync()
    }
}

/// A failure as a sheet states it: quietly, with *Details* for its causes.
pub(crate) fn sheet_failure(
    id: &'static str,
    error: &DisplayError,
    details_focus: &FocusHandle,
    stack: &WeakEntity<Presentations>,
    theme: GpuiTheme,
    strings: &Entity<Strings>,
    cx: &App,
) -> AnyElement {
    FailureNotice {
        id,
        title: None,
        error,
        look: NoticeLook::Quiet(Default::default()),
        retry: None,
        details_focus: details_focus.clone(),
    }
    .element(stack.clone(), strings, theme, cx)
}
