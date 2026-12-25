use std::{cell::RefCell, future::Future, rc::Rc};

use bae_gpui_bae_kit::diagnostics::warn_unsent_write;
use bae_gpui_services::commit_fields::{FieldNotStored, Stored};
use futures_util::future::{FutureExt, Shared};
use gpui::{App, Context, Task, Window};

use crate::{
    editing_commit_commands::{CommitRequest, WeakCommitRequest},
    EditingCommitCommands,
};

/// Answers once each of `writes` has, in their order: whether core stored each.
pub(crate) async fn all_stored(
    writes: impl IntoIterator<Item = impl Future<Output = Stored>>,
) -> Stored {
    let mut stored = Ok(());
    for write in writes {
        stored = stored.and(write.await);
    }
    stored
}

/// Writes that leave one at a time, in the order they were asked for. Clones share the order.
#[derive(Clone, Default)]
pub struct WriteQueue {
    /// The writes that had not answered when the latest one was asked for, and that one, in
    /// their order.
    writes: Rc<RefCell<Vec<Shared<Task<Stored>>>>>,
    /// The commit requests that wait until no write is unanswered.
    requests: Rc<RefCell<Vec<WeakCommitRequest>>>,
}

impl WriteQueue {
    /// Starts `write` once the writes before it have answered, and returns its own answer. The
    /// write goes on when the caller drops the answer.
    pub fn push(
        &self,
        write: impl FnOnce(&mut Window, &mut App) -> Task<Stored> + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<Stored>> {
        self.writes.borrow_mut().retain(|write| write.peek().is_none());
        let previous = self.writes.borrow().last().cloned();
        let task = window
            .spawn(cx, async move |cx| {
                if let Some(previous) = previous {
                    // Its own caller hears whether it was stored.
                    let (Ok(()) | Err(FieldNotStored)) = previous.await;
                }
                match cx.update(write) {
                    Ok(write) => write.await,
                    Err(error) => {
                        warn_unsent_write(&error);
                        Err(FieldNotStored)
                    }
                }
            })
            .shared();
        cx.spawn({
            let task = task.clone();
            async move |_| task.await
        })
        .detach();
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

    /// Has `request` wait until this queue has no unanswered write: it gets the writes that
    /// have not answered now, and each one asked for while it waits.
    fn join(&self, request: &CommitRequest) {
        for write in self.unanswered() {
            request.add(write);
        }
        self.requests.borrow_mut().push(request.downgrade());
    }

    /// Has each request of `commands` also wait until this queue has no unanswered write, for
    /// the requests that arrive while the view that follows lives.
    pub fn follow<T: 'static>(&self, commands: &EditingCommitCommands, cx: &mut Context<T>) {
        let queue = self.clone();
        cx.subscribe(commands.requests(), move |_, _, request, _| queue.join(request)).detach();
    }
}
