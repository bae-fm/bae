//! The queues of each found folder's changes, which the import list and the folder's pane share.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use bae_gpui_components::{all_stored, WriteQueue};
use bae_gpui_services::commit_fields::{CommitFields, FieldNotStored, Stored};
use futures_util::future::FutureExt;
use gpui::{App, Task, Window};

use crate::ReleaseFieldWriter;

/// The queues of one found folder's changes that core has not answered. The folder's editors
/// share them, also after the person showed another folder and returned, and their commit
/// requests wait for them.
#[derive(Clone)]
pub struct FolderChanges {
    /// The changes to the draft and the commands that replace it.
    pub writer: ReleaseFieldWriter,
    /// The writes of the pictures dropped on the cover, one at a time: core refuses a cover write
    /// that another one overtook. core runs one to its end, so nothing cancels one, and the
    /// person is told of a refused one whatever the pane shows by then.
    pub covers: WriteQueue,
}

/// The queues of the changes to each found folder, by its candidate key. The import list and the
/// pane share them, so each change to a folder goes through that folder's queues.
pub struct FolderQueues {
    /// Stores the text of the field with the focus.
    commit: CommitFields,
    /// A writer of changes to the folder of the candidate with a key.
    writer_of: Box<dyn Fn(Vec<u8>) -> ReleaseFieldWriter>,
    folders: RefCell<HashMap<Vec<u8>, FolderChanges>>,
}

impl FolderQueues {
    pub fn new(
        commit: CommitFields,
        writer_of: impl Fn(Vec<u8>) -> ReleaseFieldWriter + 'static,
    ) -> Self {
        Self { commit, writer_of: Box::new(writer_of), folders: RefCell::default() }
    }

    /// The queues of the folder of the candidate at `key`, the same ones for as long as these
    /// last.
    pub fn of(&self, key: &[u8]) -> FolderChanges {
        self.folders
            .borrow_mut()
            .entry(key.to_vec())
            .or_insert_with(|| FolderChanges {
                writer: (self.writer_of)(key.to_vec()),
                covers: WriteQueue::default(),
            })
            .clone()
    }

    /// Runs `action`, which replaces the drafts of the folders at `keys`, as one change to each
    /// of them. It takes the task that answers whether core stored the text of the field with the
    /// focus and the changes and dropped covers of each folder sent before it, and answers the
    /// keys of the folders core failed on, or `None` when it ends with no answer from core. The
    /// commit requests and later changes of each folder wait for that answer, and take a folder
    /// core did not change as a refused change.
    pub fn replace_drafts(
        self: &Rc<Self>,
        keys: Vec<Vec<u8>>,
        window: &Window,
        cx: &mut App,
        action: impl FnOnce(Task<Stored>, &mut App) -> Task<Option<Vec<Vec<u8>>>> + 'static,
    ) {
        // Asked only to send the field's text. The answer waits until no change is unanswered, so
        // the action would wait for itself.
        drop((self.commit)(cx));
        let queues = self.clone();
        // The field takes the commit request before this runs.
        window.defer(cx, move |window, cx| {
            // Taken before the action joins the queues, so that it does not wait for itself.
            let sent: Vec<_> = queues
                .folders
                .borrow()
                .values()
                .flat_map(|changes| {
                    [changes.covers.drain().boxed_local(), changes.writer.drain().boxed_local()]
                })
                .collect();
            let before = cx.spawn(async move |_| all_stored(sent).await);
            let answered = action(before, cx).shared();
            for key in keys {
                let changes = queues.of(&key);
                let answered = answered.clone();
                let change = cx.spawn(async move |_| match answered.await {
                    Some(failed) if !failed.contains(&key) => Ok(()),
                    Some(_) | None => Err(FieldNotStored),
                });
                drop(changes.writer.run(move |_, _| change, window, cx));
            }
        });
    }
}
