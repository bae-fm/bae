use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeError, BridgeInvite, BugReporter,
};
use bae_gpui_bae_kit_services::{MembershipReads, MembershipStore, Shown, SyncStatusStore};
use bae_gpui_bae_kit_store::{UnansweredCommand, UnansweredCount};
use bae_gpui_bae_kit_views::{FailureNotice, NoticeLook, Presentations};
use bae_gpui_services::ui_store::UiStore;
use gpui::{AnyElement, App, Entity, FocusHandle, WeakEntity, WindowId};

/// What the invitation sheets take from the window that opens them.
pub struct GpuiInviteParts<S, R: MembershipReads> {
    pub(crate) sync: Arc<S>,
    membership: Entity<MembershipStore<R>>,
    pub(crate) sync_status: SyncStatusStore,
    /// Shows a call that failed after its sheet closed.
    pub(crate) ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    pub(crate) bug_reporter: Arc<dyn BugReporter>,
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
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        bug_reporter: Arc<dyn BugReporter>,
        stack: WeakEntity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        Self { sync, membership, sync_status, ui, unanswered, bug_reporter, stack, theme, strings }
    }

    /// Counts a call that a sheet sends the library, until the call ends.
    pub(crate) fn command(&self) -> UnansweredCommand {
        self.unanswered.command()
    }

    /// The read of the invite the code's sheet shows.
    pub(crate) fn invite<'a>(&self, cx: &'a App) -> &'a Entity<ShownInvite> {
        self.membership.read(cx).invite()
    }

    /// Why that read last failed.
    pub(crate) fn invite_error<'a>(
        &self,
        cx: &'a App,
    ) -> &'a Entity<Option<Shown<String, BridgeError>>> {
        self.membership.read(cx).invite_error()
    }

    pub(crate) fn show_invite(&self, invite_id: String, cx: &mut App) {
        self.membership.update(cx, |store, cx| store.show_invite(invite_id, cx));
    }

    pub(crate) fn hide_invite(&self, cx: &mut App) {
        self.membership.update(cx, |store, cx| store.hide_invite(cx));
    }

    pub(crate) fn hold_invite_screen_sync(&self, cx: &App) -> R::InviteHold {
        self.membership.read(cx).hold_invite_screen_sync()
    }
}

/// The invite's read: the id it last answered for, and the invite, none once it has ended.
pub(crate) type ShownInvite = Option<Shown<String, Option<BridgeInvite>>>;

/// A failure as a sheet states it: quietly, with *Details* for its causes.
pub(crate) fn sheet_failure(
    error: &DisplayError,
    details_focus: &FocusHandle,
    stack: &WeakEntity<Presentations>,
    theme: GpuiTheme,
    strings: &Entity<Strings>,
    cx: &App,
) -> AnyElement {
    FailureNotice {
        id: "invite-failure",
        title: None,
        error,
        look: NoticeLook::Quiet(Default::default()),
        retry: None,
        details_focus: details_focus.clone(),
    }
    .element(stack.clone(), strings, theme, cx)
}

/// Shows in the app's alert a call that failed once its sheet was gone, under
/// `title`, its line worded by `reword`. A cancelled call shows nothing.
pub(crate) fn alert_failure(
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    error: &BridgeError,
    title: Option<String>,
    reword: impl FnOnce(&Strings, &str) -> String,
    cx: &mut App,
) {
    let strings = strings.read(cx);
    let Some(error) = error.display_error(strings) else { return };
    let error = error.rewording(|line| reword(strings, line));
    ui.update(cx, |ui, cx| ui.show_error(window, error, title, cx));
}
