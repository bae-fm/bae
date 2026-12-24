//! What a storage action acts on, and how that is read again once a prompt is accepted.

use bae_gpui_bae_kit::BridgeReleaseStorageAction;
use bae_gpui_bae_kit_services::{PendingStorageAction, StorageManagerStore};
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

/// The releases as they stood when the person asked for an action.
#[derive(Clone)]
pub(crate) struct Asked {
    release_ids: Vec<String>,
    /// What an Unpin alert asks about.
    unpin: PendingUnpin,
    selection: Option<(Entity<StorageManagerStore>, PendingStorageAction)>,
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
                selection: None,
            }),
            Self::Selection(manager) => {
                let store = manager.read(cx);
                let pending = match action {
                    Some(action) => store.begin_action(action),
                    None => store.begin_output(),
                }?;
                let held = store.held_selection()?;
                let release_ids = held.release_ids.clone();
                let unpin = match &held.sole {
                    Some(sole) => PendingUnpin::Release { title: sole.album_title.clone() },
                    None => PendingUnpin::Releases { count: release_ids.len() as i64 },
                };
                Some(Asked { release_ids, unpin, selection: Some((manager, pending)) })
            }
        }
    }
}

impl Asked {
    pub(crate) fn unpin(&self) -> &PendingUnpin {
        &self.unpin
    }

    /// The releases, for an action that opens no prompt.
    pub(crate) fn into_release_ids(self) -> Vec<String> {
        self.release_ids
    }

    /// The person accepted the action's prompt: run `act` on the releases it still applies to.
    /// Core reads a selection again first, and a different list or selection ends the action.
    pub(crate) fn accept(self, cx: &mut App, act: impl FnOnce(Vec<String>, &mut App) + 'static) {
        let Some((manager, pending)) = self.selection else { return act(self.release_ids, cx) };
        let app = cx.to_async();
        manager.update(cx, |manager, cx| {
            let act = move |release_ids| {
                // The store is being updated as it answers, so the action runs after it.
                app.spawn(async move |cx| cx.update(|cx| act(release_ids, cx))).detach();
            };
            manager.confirm_action(pending, act, cx);
        });
    }
}
