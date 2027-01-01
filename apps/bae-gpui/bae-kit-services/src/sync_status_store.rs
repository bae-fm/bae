use bae_gpui_bae_kit::{
    BridgeCloudHome, BridgeError, BridgeSyncCause, BridgeSyncShown, BridgeSyncStatusSnapshot,
};
use gpui::{App, AppContext, Entity};

use crate::playback_store::write;

/// The sync status, which the subscriptions write.
#[derive(Clone)]
pub struct SyncStatusStore {
    snapshot: Entity<Option<BridgeSyncStatusSnapshot>>,
    /// Why the sync status couldn't be read, until the next read succeeds.
    read_error: Entity<Option<BridgeError>>,
}

impl SyncStatusStore {
    pub fn new(cx: &mut App) -> Self {
        Self { snapshot: cx.new(|_| None), read_error: cx.new(|_| None) }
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

    /// The computer that keeps the library, while it does not answer.
    pub fn computer_away<'a>(&self, cx: &'a App) -> Option<&'a str> {
        match &self.shown(cx)?.cause {
            Some(BridgeSyncCause::ComputerNotReached { computer, .. }) => Some(computer),
            _ => None,
        }
    }

    /// Whether the library has storage recorded or a setup of it runs, false until the status
    /// is first read.
    pub fn has_cloud_home(&self, cx: &App) -> bool {
        let snapshot = self.snapshot.read(cx).as_ref();
        snapshot.is_some_and(|snapshot| snapshot.cloud_home != BridgeCloudHome::Absent)
    }

    /// Whether the status couldn't be read, until a read succeeds.
    pub fn unreadable(&self, cx: &App) -> bool {
        self.read_error.read(cx).is_some()
    }

    pub fn apply(&self, snapshot: BridgeSyncStatusSnapshot, cx: &mut App) {
        write(&self.snapshot, Some(snapshot), cx);
        write(&self.read_error, None, cx);
    }

    pub fn fail(&self, error: BridgeError, cx: &mut App) {
        write(&self.read_error, Some(error), cx);
    }
}
