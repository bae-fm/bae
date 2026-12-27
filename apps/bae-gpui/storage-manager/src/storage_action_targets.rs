//! What a storage action acts on.

use bae_gpui_bae_kit::BridgeReleaseStorageAction;
use bae_gpui_bae_kit_services::StorageManagerStore;
use gpui::{App, Entity};

use crate::PendingUnpin;

/// The releases a storage action acts on.
#[derive(Clone)]
pub enum StorageActionTargets {
    /// One release a screen names, by its album's title.
    Release { release_id: String, title: String },
    /// The releases selected in the Storage Manager's list.
    Selection(Entity<StorageManagerStore>),
}

/// The releases as they stood when the person asked for an action, which is what a prompt
/// names and what core is told to act on.
#[derive(Clone)]
pub(crate) struct Asked {
    release_ids: Vec<String>,
    /// What an Unpin alert asks about.
    unpin: PendingUnpin,
}

impl StorageActionTargets {
    /// The releases `action` is asked of, where no action is an export or a release's save.
    /// None when the selection has no release, or doesn't allow the action.
    pub(crate) fn asked(
        self,
        action: Option<BridgeReleaseStorageAction>,
        cx: &App,
    ) -> Option<Asked> {
        match self {
            Self::Release { release_id, title } => Some(Asked {
                release_ids: vec![release_id],
                unpin: PendingUnpin::Release { title },
            }),
            Self::Selection(manager) => {
                let held = manager.read(cx).held_selection()?;
                if action.is_some_and(|action| !held.actions.contains(&action)) {
                    return None;
                }
                let unpin = match &held.sole {
                    Some(sole) => PendingUnpin::Release { title: sole.album_title.clone() },
                    None => PendingUnpin::Releases { count: held.release_count },
                };
                Some(Asked { release_ids: held.release_ids.clone(), unpin })
            }
        }
    }
}

impl Asked {
    pub(crate) fn unpin(&self) -> &PendingUnpin {
        &self.unpin
    }

    pub(crate) fn into_release_ids(self) -> Vec<String> {
        self.release_ids
    }
}
