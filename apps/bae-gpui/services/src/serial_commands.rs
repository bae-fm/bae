//! Commands sent one at a time, in the order the person asked for them, and the commit requests
//! that wait for them.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    future::Future,
    rc::{Rc, Weak},
};

use bae_gpui_bae_kit::diagnostics::warn_unsent_write;
use bae_gpui_bae_kit_store::await_answer;
use futures_util::future::{FutureExt, Shared};
use gpui::{App, Task, Window};

use crate::commit_fields::{FieldNotStored, Stored};

/// Answers once each of `writes` has, in their order: whether core stored each.
pub async fn all_stored(writes: impl IntoIterator<Item = impl Future<Output = Stored>>) -> Stored {
    let mut stored = Ok(());
    for write in writes {
        stored = stored.and(write.await);
    }
    stored
}

/// Answers once the write before has, whose own caller hears whether it was stored.
async fn wait_for(previous: Option<Shared<Task<Stored>>>) {
    if let Some(previous) = previous {
        let (Ok(()) | Err(FieldNotStored)) = previous.await;
    }
}

/// `stored`, counted in `refused` when core did not store the write.
fn count_refusal(refused: &Cell<usize>, stored: Stored) -> Stored {
    if stored.is_err() {
        refused.set(refused.get() + 1);
    }
    stored
}

/// The writes a commit request has yet to wait for.
type Awaited = RefCell<Vec<Shared<Task<Stored>>>>;

/// One request to finish the active field edits of a form. Each field that takes it adds the
/// wait for its writes, and each [`SerialCommands`] that joins it adds its writes that have not
/// answered, and then each write asked for while the request waits.
#[derive(Clone, Default)]
pub struct CommitRequest {
    writes: Rc<Awaited>,
    /// Whether the request asks for the fields' texts alone, so that no [`SerialCommands`]
    /// joins it.
    texts_only: bool,
}

impl CommitRequest {
    /// A request for the fields' texts alone.
    pub fn for_texts() -> Self {
        Self { texts_only: true, ..Self::default() }
    }

    /// Whether the request asks for the fields' texts alone.
    pub fn is_for_texts(&self) -> bool {
        self.texts_only
    }

    pub fn add(&self, write: Shared<Task<Stored>>) {
        self.writes.borrow_mut().push(write);
    }

    /// Whether the request has a write it has yet to wait for.
    pub fn is_waiting(&self) -> bool {
        !self.writes.borrow().is_empty()
    }

    /// Answers once each write of the request has, those added while this waits included:
    /// whether core stored each.
    pub async fn answered(&self) -> Stored {
        let mut stored = Ok(());
        // Each write asked for while this waits is added, so an empty list says that none has
        // an unanswered write.
        loop {
            let writes = std::mem::take(&mut *self.writes.borrow_mut());
            if writes.is_empty() {
                return stored;
            }
            stored = stored.and(all_stored(writes).await);
        }
    }

    /// A handle the commands keep to add their later writes, which does not keep the request
    /// waiting.
    fn downgrade(&self) -> WeakCommitRequest {
        WeakCommitRequest(Rc::downgrade(&self.writes))
    }
}

struct WeakCommitRequest(Weak<Awaited>);

impl WeakCommitRequest {
    /// The request, unless it has answered or nothing waits for its answer any more.
    fn upgrade(&self) -> Option<CommitRequest> {
        // No commands join a request for texts, so none keeps a handle to one.
        self.0.upgrade().map(|writes| CommitRequest { writes, texts_only: false })
    }
}

/// Writes that leave one at a time, in the order they were asked for. Clones share the order.
#[derive(Clone, Default)]
pub struct SerialCommands {
    /// The writes that had not answered when the latest one was asked for, and that one, in
    /// their order.
    writes: Rc<RefCell<Vec<Shared<Task<Stored>>>>>,
    /// The commit requests that wait until no write is unanswered.
    requests: Rc<RefCell<Vec<WeakCommitRequest>>>,
    /// How many writes core has refused, one that did not run because core refused a write
    /// before it included.
    refused: Rc<Cell<usize>>,
}

/// `task`, shared, which runs to its end also when whoever awaits it drops it.
pub(crate) fn run_to_its_end<T: Clone + 'static>(task: Task<T>, cx: &App) -> Shared<Task<T>> {
    let task = task.shared();
    cx.spawn({
        let task = task.clone();
        async move |_| task.await
    })
    .detach();
    task
}

impl SerialCommands {
    /// Starts `write` once the writes before it have answered, and returns its own answer. The
    /// write goes on when the caller drops the answer.
    pub fn push(
        &self,
        write: impl FnOnce(&mut Window, &mut App) -> Task<Stored> + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<Stored>> {
        let previous = self.latest();
        let refused = self.refused.clone();
        let task = window.spawn(cx, async move |cx| {
            wait_for(previous).await;
            let stored = match cx.update(write) {
                Ok(write) => write.await,
                Err(error) => {
                    warn_unsent_write(&error);
                    Err(FieldNotStored)
                }
            };
            count_refusal(&refused, stored)
        });
        self.follow(task, cx)
    }

    /// Starts the write that `write` builds once the writes before it have answered, and answers
    /// what it answers. It needs no window, so the write also starts once the window that asked
    /// for it has closed, and it goes on when the caller drops the answer.
    pub fn push_answering<T: 'static, E: 'static, W>(
        &self,
        write: impl FnOnce(&mut App) -> W + 'static,
        cx: &App,
    ) -> impl Future<Output = Result<T, E>> + 'static
    where
        W: Future<Output = Result<T, E>> + 'static,
    {
        let previous = self.latest();
        let refused = self.refused.clone();
        let answer = Rc::new(Cell::new(None));
        let answered = answer.clone();
        let task = cx.spawn(async move |cx| {
            wait_for(previous).await;
            let result = cx.update(write).await;
            // The caller takes the error with the answer.
            let stored = if result.is_ok() { Ok(()) } else { Err(FieldNotStored) };
            answered.set(Some(result));
            count_refusal(&refused, stored)
        });
        let task = self.follow(task, cx);
        async move {
            // The answer says why a write stored nothing.
            let (Ok(()) | Err(FieldNotStored)) = await_answer(task).await;
            answer.take().expect("a write's task ends once it has set the write's answer")
        }
    }

    /// The write that the next one waits for.
    fn latest(&self) -> Option<Shared<Task<Stored>>> {
        self.writes.borrow_mut().retain(|write| write.peek().is_none());
        self.writes.borrow().last().cloned()
    }

    /// Takes `task` as the latest write, which runs to its end.
    fn follow(&self, task: Task<Stored>, cx: &App) -> Shared<Task<Stored>> {
        let task = run_to_its_end(task, cx);
        self.writes.borrow_mut().push(task.clone());
        self.requests.borrow_mut().retain(|request| {
            let Some(request) = request.upgrade() else { return false };
            request.add(task.clone());
            true
        });
        task
    }

    /// Does what [`Self::push`] does, unless core refuses one of the writes that have not
    /// answered when this one is asked for: then `write` never starts, and its answer is a
    /// refusal too.
    pub fn push_if_stored(
        &self,
        write: impl FnOnce(&mut Window, &mut App) -> Task<Stored> + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<Stored>> {
        let ahead = self.unanswered();
        self.push(
            move |window, cx| {
                // `push` starts a write once each write ahead of it has answered.
                if ahead.iter().all(|write| matches!(write.peek(), Some(Ok(())))) {
                    write(window, cx)
                } else {
                    Task::ready(Err(FieldNotStored))
                }
            },
            window,
            cx,
        )
    }

    /// How many writes core has refused, which tells a command that waits for the writes before
    /// it whether core refused one of them.
    pub fn refused(&self) -> usize {
        self.refused.get()
    }

    /// Answers once core has answered the writes that have not answered now: whether it stored
    /// each.
    pub fn drain(&self) -> impl Future<Output = Stored> + 'static {
        all_stored(self.unanswered())
    }

    /// The writes that have not answered, in their order.
    fn unanswered(&self) -> Vec<Shared<Task<Stored>>> {
        let writes = self.writes.borrow();
        writes.iter().filter(|write| write.peek().is_none()).cloned().collect()
    }

    /// Has `request` wait until no write is unanswered here: it gets the writes that have not
    /// answered now, and each one asked for while it waits.
    pub fn join(&self, request: &CommitRequest) {
        if request.texts_only {
            return;
        }
        for write in self.unanswered() {
            request.add(write);
        }
        self.requests.borrow_mut().push(request.downgrade());
    }
}

/// A [`SerialCommands`] for each release candidate, by its key, so that the writes for one
/// candidate are sent one at a time while those for others go on meanwhile. Clones share them.
#[derive(Clone, Default)]
pub struct KeyedSerialCommands {
    commands: Rc<RefCell<HashMap<Vec<u8>, SerialCommands>>>,
}

impl KeyedSerialCommands {
    /// The commands of the candidate at `key`, the same ones for as long as these last.
    pub fn of(&self, key: &[u8]) -> SerialCommands {
        self.commands.borrow_mut().entry(key.to_vec()).or_default().clone()
    }

    /// The commands of each candidate that has some.
    pub fn all(&self) -> Vec<SerialCommands> {
        self.commands.borrow().values().cloned().collect()
    }
}
