use std::collections::HashSet;

use bae_gpui_bae_kit::{BridgeError, BridgeSubsonicStatus, BridgeSyncIndicator};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityProblemId {
    SignInSettings,
    LibraryLoad,
    SyncStatusUnread,
    SyncFailure,
    /// A full disk stopped a write that nobody waited for.
    FullDisk,
    SubsonicNotRunning,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppProblem {
    pub id: ActivityProblemId,
    pub title: String,
    pub advice: Option<String>,
    pub error: BridgeError,
}

#[derive(Default)]
pub struct ActivityProblems {
    listed: Vec<ActivityProblemId>,
    dismissed: HashSet<ActivityProblemId>,
}

impl ActivityProblems {
    /// List the problems there are now, and say whether they are others than before.
    pub fn update(
        &mut self,
        app: &[AppProblem],
        indicator: Option<&BridgeSyncIndicator>,
        status_error: Option<&BridgeError>,
        subsonic: &BridgeSubsonicStatus,
    ) -> bool {
        use ActivityProblemId::*;
        let before = std::mem::take(&mut self.listed);
        self.listed = app.iter().map(|problem| problem.id).collect();
        if status_error.is_some_and(has_diagnostic) {
            self.listed.push(SyncStatusUnread);
        }
        if indicator.and_then(|indicator| indicator.failure.as_ref()).is_some_and(has_diagnostic) {
            self.listed.push(SyncFailure);
        }
        if indicator.and_then(|indicator| indicator.full_disk.as_ref()).is_some_and(has_diagnostic)
        {
            self.listed.push(FullDisk);
        }
        if matches!(subsonic, BridgeSubsonicStatus::NotRunning { .. }) {
            self.listed.push(SubsonicNotRunning);
        }
        self.dismissed.retain(|id| self.listed.contains(id));
        self.listed != before
    }

    pub fn listed(&self) -> &[ActivityProblemId] {
        &self.listed
    }

    pub fn shown(&self) -> impl Iterator<Item = ActivityProblemId> + '_ {
        self.listed.iter().copied().filter(|id| !self.dismissed.contains(id))
    }

    pub fn needs_attention(&self) -> bool {
        self.shown().next().is_some()
    }

    pub fn dismiss(&mut self, id: ActivityProblemId) {
        if self.listed.contains(&id) {
            self.dismissed.insert(id);
        }
    }
}

fn has_diagnostic(error: &BridgeError) -> bool {
    !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown)
}
