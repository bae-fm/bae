use bae_gpui_bae_kit::{
    BridgeError, BridgeSyncShown, BridgeSyncStatusSnapshot, BridgeSyncStatusWord,
};
use gpui::{App, AppContext, Entity};

use crate::playback_store::write;

/// The sync status, which the subscriptions write.
#[derive(Clone)]
pub struct SyncStatusStore {
    snapshot: Entity<Option<BridgeSyncStatusSnapshot>>,
    /// Why the sync status couldn't be read, until the next read succeeds.
    read_error: Entity<Option<BridgeError>>,
    /// Whether the sync state says this device can't reach its storage, which notifies only
    /// when that changes, not with each status.
    offline: Entity<bool>,
}

impl SyncStatusStore {
    pub fn new(cx: &mut App) -> Self {
        Self {
            snapshot: cx.new(|_| None),
            read_error: cx.new(|_| None),
            offline: cx.new(|_| false),
        }
    }

    pub fn snapshot(&self) -> &Entity<Option<BridgeSyncStatusSnapshot>> {
        &self.snapshot
    }

    pub fn read_error(&self) -> &Entity<Option<BridgeError>> {
        &self.read_error
    }

    /// What the Sync page's top block shows: nothing until the status is first read, and nothing
    /// after a read failed, which the page says in its own words.
    pub fn shown<'a>(&self, cx: &'a App) -> Option<&'a BridgeSyncShown> {
        if self.unreadable(cx) {
            return None;
        }
        self.snapshot.read(cx).as_ref().map(|snapshot| &snapshot.shown)
    }

    /// Whether the status couldn't be read, until a read succeeds.
    pub fn unreadable(&self, cx: &App) -> bool {
        self.read_error.read(cx).is_some()
    }

    /// Whether the sync state says this device can't reach its storage.
    pub fn offline(&self, cx: &App) -> bool {
        *self.offline.read(cx)
    }

    /// [`Self::offline`] for a view that draws nothing else of the status to observe.
    pub fn offline_state(&self) -> &Entity<bool> {
        &self.offline
    }

    pub fn apply(&self, snapshot: BridgeSyncStatusSnapshot, cx: &mut App) {
        write(&self.snapshot, Some(snapshot), cx);
        write(&self.read_error, None, cx);
        self.follow_offline(cx);
    }

    pub fn fail(&self, error: BridgeError, cx: &mut App) {
        write(&self.read_error, Some(error), cx);
        self.follow_offline(cx);
    }

    fn follow_offline(&self, cx: &mut App) {
        let offline = self.shown(cx).is_some_and(|shown| {
            matches!(
                shown.status,
                BridgeSyncStatusWord::Offline | BridgeSyncStatusWord::OfflineWithUnsentChanges
            )
        });
        write(&self.offline, offline, cx);
    }
}
